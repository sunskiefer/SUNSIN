//! SUNSIN (L'Cronx): the same samples as [`SunboxEngine::render_stereo`], worked out on two cores.
//!
//! The chips only ever write to the voice cards; nothing they read depends on a card. So a block goes
//! in two steps: the chips run through it alone and their writes to the cards are noted with their
//! sample, then the cards replay them. Cards 1 to 4 and 5 to 8 share nothing but the "previous
//! voice" routing sources, so each half gets a core. A block in which card 1 or 5 listens to its
//! neighbour, or may start to, is worked out on one core instead.
//!
//! Every sum is taken in the original's order, so the output is the same bit for bit.

use std::cell::UnsafeCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::thread::{JoinHandle, Thread};

use exco::Quartet;

use crate::engine::SunboxEngine;
use crate::vcf::FilterBank;
use crate::voice::{AnalogVoice, Feed, NUM_VOICES};

/// Longest block worked out at once.
pub const BLOCK: usize = 64;
/// Register number of a write to a card's pan voltage in the log.
pub const PAN: u8 = 0xFF;
const HALF: usize = NUM_VOICES / 2;

#[derive(Debug, Clone, Copy)]
struct Write {
    sample: u8,
    voice: u8,
    reg: u8,
    word: u16,
}

/// The chips' writes to the voice cards over one block.
#[derive(Debug, Clone, Default)]
pub struct VoiceLog {
    pub on: bool,
    sample: u8,
    writes: Vec<Write>,
}

impl VoiceLog {
    #[inline]
    pub fn push(&mut self, voice: usize, reg: u8, word: u16) {
        self.writes.push(Write { sample: self.sample, voice: voice as u8, reg, word });
    }
}

type Feeds = [[Feed; NUM_VOICES]; BLOCK];
type Panned = [[(f64, f64); HALF]; BLOCK];

fn apply(card: &mut AnalogVoice, w: &Write) -> bool {
    if w.reg == PAN {
        card.pan_cv = w.word as u8;
        return false;
    }
    card.write_mmio(usize::from(w.reg), w.word)
}

/// Works out four cards over a block. `sounding` says whose samples in `out` count.
struct Half {
    cards: *mut [AnalogVoice; HALF],
    quartet: *mut Quartet,
    writes: *const [Write],
    feeds: *const Feeds,
    out: *mut Panned,
    sounding: *mut [u8; BLOCK],
    first: usize,
    n: usize,
    active: u8,
}

impl Half {
    /// # Safety
    /// The pointers are valid, and nobody else uses the cards, quartet and outputs meanwhile.
    unsafe fn run(&mut self) {
        let (cards, quartet, writes, feeds, out, sounds) = unsafe {
            (&mut *self.cards, &mut *self.quartet, &*self.writes, &*self.feeds, &mut *self.out, &mut *self.sounding)
        };
        let mut next = writes.iter().filter(|w| usize::from(w.voice) / HALF == self.first / HALF).peekable();
        for i in 0..self.n {
            while let Some(w) = next.next_if(|w| usize::from(w.sample) <= i) {
                let l = usize::from(w.voice) % HALF;
                if apply(&mut cards[l], w) {
                    self.active |= 1 << l;
                }
            }
            let mut sounding = 0;
            for l in 0..HALF {
                if self.active >> l & 1 == 0 {
                    continue;
                }
                let prev = if l > 0 { AnalogVoice::saws_before(cards, l) } else { [0.0; 2] };
                sounding |= u8::from(cards[l].drive_filter(feeds[i][self.first + l], prev)) << l;
                if cards[l].is_fully_idle() {
                    self.active &= !(1 << l);
                }
            }
            let amped = FilterBank::process_quartet(quartet, cards, sounding);
            for l in 0..HALF {
                if sounding >> l & 1 == 1 {
                    out[i][l] = cards[l].pan_out(amped[l]);
                }
            }
            sounds[i] = sounding;
        }
    }
}

struct Shared {
    job: UnsafeCell<Option<Half>>,
    asked: AtomicU32,
    done: AtomicU32,
    asleep: AtomicBool,
    quit: AtomicBool,
    /// Nanoseconds the helper worked, for the load display.
    busy_ns: AtomicU64,
}
// Safety: `job` belongs to the helper between `asked` and `done`, and to the renderer otherwise.
unsafe impl Sync for Shared {}
unsafe impl Send for Shared {}

/// The second core: one thread that waits for the other half of each block.
pub struct Helper {
    shared: Arc<Shared>,
    thread: Thread,
    join: Option<JoinHandle<()>>,
}

/// How often to look for work before going to sleep: long enough for the chips' part of a block.
const SPINS: u32 = 20_000;

impl Helper {
    /// `setup` runs first on the new thread (scheduling class, core).
    pub fn new(setup: impl FnOnce() + Send + 'static) -> std::io::Result<Self> {
        let shared = Arc::new(Shared {
            job: UnsafeCell::new(None),
            asked: AtomicU32::new(0),
            done: AtomicU32::new(0),
            asleep: AtomicBool::new(false),
            quit: AtomicBool::new(false),
            busy_ns: AtomicU64::new(0),
        });
        let s = Arc::clone(&shared);
        let join = std::thread::Builder::new().name("sunsin-voices".into()).stack_size(8 << 20).spawn(move || {
            setup();
            let mut seen = 0;
            loop {
                let mut spins = 0;
                while s.asked.load(Ordering::SeqCst) == seen {
                    if s.quit.load(Ordering::Relaxed) {
                        return;
                    }
                    spins += 1;
                    if spins < SPINS {
                        std::hint::spin_loop();
                        continue;
                    }
                    s.asleep.store(true, Ordering::SeqCst);
                    if s.asked.load(Ordering::SeqCst) == seen && !s.quit.load(Ordering::SeqCst) {
                        std::thread::park();
                    }
                    s.asleep.store(false, Ordering::SeqCst);
                }
                seen = seen.wrapping_add(1);
                let t = std::time::Instant::now();
                // Safety: `asked` moved, so the job is ours until `done` does.
                if let Some(job) = unsafe { (*s.job.get()).as_mut() } {
                    unsafe { job.run() };
                }
                s.busy_ns.fetch_add(t.elapsed().as_nanos() as u64, Ordering::Relaxed);
                s.done.store(seen, Ordering::Release);
            }
        })?;
        let thread = join.thread().clone();
        Ok(Self { shared, thread, join: Some(join) })
    }

    pub fn take_busy_ns(&self) -> u64 {
        self.shared.busy_ns.swap(0, Ordering::Relaxed)
    }

    fn start(&self, job: Half) {
        // Safety: the last job is done (`finish`), so the slot is ours.
        unsafe { *self.shared.job.get() = Some(job) };
        self.shared.asked.fetch_add(1, Ordering::SeqCst);
        if self.shared.asleep.load(Ordering::SeqCst) {
            self.thread.unpark();
        }
    }

    /// Waits for the helper and returns which of its cards are still active.
    fn finish(&self) -> u8 {
        let want = self.shared.asked.load(Ordering::Relaxed);
        let mut spins = 0u32;
        while self.shared.done.load(Ordering::Acquire) != want {
            spins = spins.wrapping_add(1);
            if spins % 4096 == 0 {
                std::thread::yield_now(); // both on one core: let it run
            } else {
                std::hint::spin_loop();
            }
        }
        // Safety: done, so the slot is ours again.
        unsafe { (*self.shared.job.get()).take().map_or(0, |j| j.active) }
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.shared.quit.store(true, Ordering::SeqCst);
        self.thread.unpark();
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

/// Working memory of [`SunboxEngine::render_duo`].
pub struct Scratch {
    feeds: Box<Feeds>,
    master: [u8; BLOCK],
    out: [Box<Panned>; 2],
    sounding: [[u8; BLOCK]; 2],
    writes: Vec<Write>,
    /// Blocks worked out on two cores and on one.
    pub split: u64,
    pub joined: u64,
}

impl Default for Scratch {
    fn default() -> Self {
        let out = || Box::new([[(0.0, 0.0); HALF]; BLOCK]);
        Self {
            feeds: Box::new([[Feed::default(); NUM_VOICES]; BLOCK]),
            master: [0; BLOCK],
            out: [out(), out()],
            sounding: [[0; BLOCK]; 2],
            writes: Vec::with_capacity(8192),
            split: 0,
            joined: 0,
        }
    }
}

impl SunboxEngine {
    /// [`Self::render_stereo`] on two cores.
    pub fn render_duo(&mut self, helper: &Helper, s: &mut Scratch, left: &mut [f32], right: &mut [f32]) {
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            self.duo_block(helper, s, l, r);
        }
    }

    fn duo_block(&mut self, helper: &Helper, s: &mut Scratch, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if !self.booted {
            left.fill(0.0);
            right.fill(0.0);
            return;
        }
        let dt = 1.0 / self.sample_rate_hz;

        // The chips.
        self.bus.voice_log.on = true;
        for i in 0..n {
            self.bus.voice_log.sample = i as u8;
            self.pic_cyc_acc += self.pic_cycles_per_sample;
            let cyc_todo = self.pic_cyc_acc as u64;
            if cyc_todo > 0 {
                self.pic_cyc_acc -= cyc_todo as f64;
                if self.pending_edit.is_none() {
                    self.cpu.run_cycles(cyc_todo, &mut self.bus);
                } else {
                    self.run_cycles_with_edit(cyc_todo);
                }
            }
            self.rco_phase_acc += self.rco_frames_per_sample;
            while self.rco_phase_acc >= 1.0 {
                self.rco_phase_acc -= 1.0;
                self.bus.dsp.run_one_frame(&self.bus.wave_flash);
            }
            let rco_frac = self.rco_phase_acc as f32;
            self.bus.lfo.step_sample(dt);
            let dsp = &self.bus.dsp;
            let rco = |c: usize| f64::from(dsp.dac_prev[c] + rco_frac * (dsp.dac_out[c] - dsp.dac_prev[c]));
            for (v, f) in s.feeds[i].iter_mut().enumerate() {
                *f = Feed { rco: [rco(2 * v), rco(2 * v + 1)], lfo: self.bus.lfo.voice_outputs(v).into() };
            }
            s.master[i] = self.bus.master_vol;
        }
        self.bus.voice_log.on = false;
        std::mem::swap(&mut s.writes, &mut self.bus.voice_log.writes);

        // The cards.
        let bus = &mut self.bus;
        let joined = [0, HALF].iter().any(|&v| {
            bus.voices[v].hears_neighbour()
                || s.writes.iter().any(|w| usize::from(w.voice) == v && w.reg != PAN && bus.voices[v].changes_latches(w.reg, w.word))
        });
        let mut sums = [(0.0, 0.0); BLOCK];
        if joined {
            s.joined += 1;
            let mut next = s.writes.iter().peekable();
            for i in 0..n {
                while let Some(w) = next.next_if(|w| usize::from(w.sample) <= i) {
                    if apply(&mut bus.voices[usize::from(w.voice)], w) {
                        bus.active_voice_mask |= 1 << w.voice;
                    }
                }
                sums[i] = AnalogVoice::step_all(&mut bus.voices, &mut bus.filters, &mut bus.active_voice_mask, |v| s.feeds[i][v]);
            }
        } else {
            s.split += 1;
            let mask = bus.active_voice_mask;
            let [ca, cb] = bus.voices.as_chunks_mut::<HALF>().0 else { unreachable!() };
            let [qa, qb] = bus.filters.halves();
            let [oa, ob] = &mut s.out;
            let [sa, sb] = &mut s.sounding;
            let half = |cards, quartet, out: &mut Box<Panned>, sounding, first, active| Half {
                cards, quartet, writes: &raw const *s.writes, feeds: &raw const *s.feeds, out: &raw mut **out, sounding, first, n, active,
            };
            let mut a = half(ca, qa, oa, sa, 0, mask & 0xF);
            let b = half(cb, qb, ob, sb, HALF, mask >> 4);
            helper.start(b);
            // Safety: the halves share only the writes and feeds, which nobody changes.
            unsafe { a.run() };
            bus.active_voice_mask = a.active | helper.finish() << 4;
            for (i, sum) in sums[..n].iter_mut().enumerate() {
                for (out, sounding) in s.out.iter().zip(&s.sounding) {
                    for l in 0..HALF {
                        if sounding[i] >> l & 1 == 1 {
                            sum.0 += out[i][l].0;
                            sum.1 += out[i][l].1;
                        }
                    }
                }
            }
        }
        s.writes.clear();
        std::mem::swap(&mut s.writes, &mut self.bus.voice_log.writes);

        // The output stage, as in `render_stereo`.
        let dc_a = self.dc_coeff;
        for i in 0..n {
            let master_target = f64::from(s.master[i]) * (1.0 / 255.0) * 0.56;
            self.master_vol_s += (dt * 500.0).min(1.0) * (master_target - self.master_vol_s);
            let master = self.master_vol_s;
            let (raw_l, raw_r) = (sums[i].0 * master, sums[i].1 * master);
            let y_l = raw_l - self.dc_x_prev[0] + dc_a * self.dc_y_prev[0];
            let y_r = raw_r - self.dc_x_prev[1] + dc_a * self.dc_y_prev[1];
            self.dc_x_prev = [raw_l, raw_r];
            self.dc_y_prev = [y_l, y_r];
            left[i] = self.master_adaa[0].step(y_l) as f32;
            right[i] = self.master_adaa[1].step(y_r) as f32;
        }
    }
}
