//! One instance: the settings the pages and MPC share, the sound threads, and the calls of the MPC wrapper (wrapper/engine.h).
//!
//! Two threads make the sound on the fast cores (upstream/sunbox-core/src/duo.rs) into a short ring; MPC's audio thread only
//! copies from it, so a heavy patch can never hold up MPC itself. Notes keep their exact distance: each is played a fixed
//! time (the ring's length) after it came in.
use crate::gen_::{K, N, PRM, VERSION}; use crate::patch::{self, Words}; use crate::store::{self, Bank, Multi};
use std::cell::UnsafeCell; use std::ffi::{CStr, c_char, c_int, c_void}; use std::sync::{Arc, Mutex, MutexGuard, atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering::*}}; use std::thread::{JoinHandle, Thread};
use sunbox_core::{SingleEdit, SunboxEngine, duo::{Helper, Scratch}};

pub const RING: usize = 8192;
#[derive(Clone)] pub struct M {
    pub w: Words, pub reference: Words, pub vol: i32, pub extin: i32, pub panlfo: i32, pub r: [[i32; 4]; 4],
    pub multi: bool, pub mw: Multi, pub prog: usize, pub bank: Arc<Bank>, pub midich: i32, pub rev: u32, pub load: u32, pub ext_rev: u32, pub undo: Vec<Words>,
}
impl M {
    pub fn get(&self, k: usize) -> i32 { if let Some((r, f)) = patch::routing_of(k) { return self.r[r][f]; } if k == K::vol as usize { self.vol } else if k == K::extin as usize { self.extin } else if k == K::panlfo as usize { self.panlfo } else if k == K::preset as usize { self.prog as i32 } else { patch::get(&self.w, k) } }
    pub fn load_words(&mut self, w: Words) { self.w = w; self.r = std::array::from_fn(|r| patch::routing(&w, r)); self.multi = false; self.load += 1; self.rev += 1; }
    pub fn name(&self) -> String { let n = patch::name(if self.multi { &self.mw[0x1C..] } else { &self.w[0x3A..] }); if n.is_empty() { "No name".into() } else { n } }
}
pub enum Cmd { Audition(bool), Panic }
pub struct Ov { pub kind: u8, pub title: String, pub path: Vec<(String, std::path::PathBuf)>, pub list: Vec<(String, bool, std::path::PathBuf)>, pub sel: usize, pub top: usize, pub text: String, pub job: u8, pub busy: bool }
/// What the pages remember per instance.
pub struct Ui { pub sel: Option<usize>, pub slot: usize, pub cur: usize, pub show_multi: bool, pub bank: String, pub amount: i32, pub scope: i32, pub rbank: i32, pub rwave: i32, pub wmode: i32, pub wloop: i32, pub fft: i32, pub hold: bool, pub audition: bool, pub ov: Option<Ov>, pub msg: String, pub msg_until: f64, pub last: Vec<(String, std::path::PathBuf)> }
pub struct Inst {
    pub id: AtomicI32, pub m: Mutex<M>, pub ui: Mutex<Ui>, pub cmds: Mutex<Vec<Cmd>>, pub changed: [AtomicU8; N], pub report: AtomicI32, pub fingers: AtomicI32, pub page: AtomicI32, pub wheel: AtomicI32, pub wheel_acc: AtomicI32,
    ring: Box<[AtomicU64]>, pub wpos: AtomicU64, rpos: AtomicU64, target: AtomicUsize, block: AtomicUsize, ev: Ev, quit: AtomicBool, thread: Mutex<(Option<Thread>, Option<JoinHandle<()>>)>, wake: std::sync::OnceLock<Thread>,
    pub status: AtomicU8, pub voices: AtomicU8, pub load: AtomicU32, pub speed: AtomicU32, pub underruns: AtomicU32, pub split: AtomicU32, state: Mutex<Option<String>>,
}
struct Ev { q: Box<[UnsafeCell<(u64, [u8; 3])>]>, w: AtomicU64, r: AtomicU64 }
unsafe impl Sync for Ev {} // one writer (MPC's calls, one at a time per instance), one reader (the sound thread)

pub static REG: Mutex<Vec<Arc<Inst>>> = Mutex::new(vec![]);
pub fn reg() -> MutexGuard<'static, Vec<Arc<Inst>>> { REG.lock().unwrap_or_else(|e| e.into_inner()) }
pub fn log(s: &str) {
    static L: Mutex<(u64, Option<std::fs::File>)> = Mutex::new((0, None)); use std::io::Write; let mut g = L.lock().unwrap_or_else(|e| e.into_inner()); if g.0 > 200_000 { return; }
    if g.1.is_none() { let d = store::lib().dir.clone(); if d.as_os_str().is_empty() { return; } g.1 = std::fs::File::create(d.join("sunsin.log")).ok(); }
    let t = now(); if let Some(f) = &mut g.1 { let _ = writeln!(f, "[{:9.3}] {s}", t / 1e3); } g.0 += s.len() as u64 + 14;
}
pub fn now() -> f64 { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) }; t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 / 1e6 }
/// Work that may take time (files): one thread for all instances, off the sound and the screen.
pub fn job(f: impl FnOnce() + Send + 'static) { use std::sync::mpsc::*; static Q: Mutex<Option<Sender<Box<dyn FnOnce() + Send>>>> = Mutex::new(None); let mut g = Q.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() { let (s, r) = channel::<Box<dyn FnOnce() + Send>>(); let _ = std::thread::Builder::new().name("sunsin-files".into()).spawn(move || for f in r { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); }); *g = Some(s); } let _ = g.as_ref().unwrap().send(Box::new(f)); }

impl Inst {
    fn new() -> Self {
        let bank = store::lib().banks.first().cloned().unwrap_or_default(); let w = bank.singles.first().copied().unwrap_or_else(patch::plain);
        Self { id: AtomicI32::new(-1), m: Mutex::new(M { w, reference: w, vol: 127, extin: 0, panlfo: 0, r: std::array::from_fn(|r| patch::routing(&w, r)), multi: false, mw: [0; 34], prog: 0, bank: bank.clone(), midich: 0, rev: 1, load: 1, ext_rev: 0, undo: vec![] }),
            ui: Mutex::new(Ui { sel: None, slot: 0, cur: 0, show_multi: false, bank: bank.name.clone(), amount: 25, scope: 0, rbank: 0, rwave: 2, wmode: 0, wloop: 0, fft: 1, hold: false, audition: false, ov: None, msg: String::new(), msg_until: 0.0, last: vec![] }),
            cmds: Mutex::new(vec![]), changed: [const { AtomicU8::new(0) }; N], report: AtomicI32::new(0), fingers: AtomicI32::new(0), page: AtomicI32::new(-1), wheel: AtomicI32::new(5000), wheel_acc: AtomicI32::new(0),
            ring: (0..RING).map(|_| AtomicU64::new(0)).collect(), wpos: AtomicU64::new(0), rpos: AtomicU64::new(0), target: AtomicUsize::new(256), block: AtomicUsize::new(128), ev: Ev { q: (0..1024).map(|_| UnsafeCell::new((0, [0; 3]))).collect(), w: AtomicU64::new(0), r: AtomicU64::new(0) },
            quit: AtomicBool::new(false), thread: Mutex::new((None, None)), wake: std::sync::OnceLock::new(), status: AtomicU8::new(0), voices: AtomicU8::new(0), load: AtomicU32::new(0), speed: AtomicU32::new(0), underruns: AtomicU32::new(0), split: AtomicU32::new(100), state: Mutex::new(None) }
    }
    pub fn m(&self) -> MutexGuard<'_, M> { self.m.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn ui(&self) -> MutexGuard<'_, Ui> { self.ui.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn tell(&self, k: usize) { self.changed[k].store(1, Relaxed); }
    pub fn tell_all(&self) { for k in K::preset as usize..N { self.tell(k); } }
    pub fn rd(&self) -> u64 { self.rpos.load(Acquire) }
    pub fn say(&self, s: impl Into<String>, secs: f64) { let mut u = self.ui(); u.msg = s.into(); u.msg_until = now() + secs * 1e3; }
    /// Changes one setting; `ui`: from the pages, so MPC hears of it.
    pub fn set(&self, k: usize, v: i32, ui: bool) {
        let v = v.clamp(PRM[k].min, PRM[k].max); let mut m = self.m(); if m.get(k) == v { return; }
        if let Some((r, f)) = patch::routing_of(k) { m.r[r][f] = v; if f != 2 && v != 0 && m.r[r][2] == 0 { m.r[r][2] = 1; self.tell(K::r1s1 as usize + r * 4 + 2); } let x = m.r[r]; patch::set_routing(&mut m.w, r, x); }
        else if k == K::vol as usize { m.vol = v; m.ext_rev += 1; } else if k == K::extin as usize { m.extin = v; m.ext_rev += 1; } else if k == K::panlfo as usize { m.panlfo = v; m.ext_rev += 1; }
        else if k == K::preset as usize { drop(m); self.program(v as usize); return; } else { patch::set(&mut m.w, k, v); }
        m.rev += 1; drop(m); if ui { self.tell(k); }
    }
    /// Loads preset 0..=255 (single) or 256..=383 (multi) of the open bank.
    pub fn program(&self, p: usize) {
        { let mut m = self.m(); let b = m.bank.clone(); if p < 256 { let Some(w) = b.singles.get(p) else { drop(m); self.tell(K::preset as usize); return }; m.prog = p; m.reference = *w; m.load_words(*w); } else { let Some(w) = b.multis.get(p - 256) else { drop(m); self.tell(K::preset as usize); return }; m.prog = p; m.mw = *w; m.multi = true; m.load += 1; m.rev += 1; } m.undo.clear(); }
        { let mut u = self.ui(); let b = self.m().bank.name.clone(); u.cur = p % 256; u.show_multi = p >= 256; u.bank = b; } self.tell_all();
    }
    pub fn open_bank(&self, name: &str, p: usize) { if let Some(b) = store::bank(name) { self.m().bank = b; self.program(p); } }
    pub fn load_patch(&self, w: Words) { { let mut m = self.m(); let old = m.w; m.undo.push(old); if m.undo.len() > 32 { m.undo.remove(0); } m.load_words(w); } self.tell_all(); }
    /// The latest `n` samples (left, right), oldest first.
    pub fn tap(&self, out: &mut [(f32, f32)]) { let r = self.rpos.load(Acquire); let n = out.len() as u64; for (i, o) in out.iter_mut().enumerate() { let v = self.ring[((r.wrapping_sub(n) + i as u64) % RING as u64) as usize].load(Relaxed); *o = (f32::from_bits(v as u32), f32::from_bits((v >> 32) as u32)); } }
    fn text(&self, k: usize) -> String { let v = self.m().get(k); show(k, v) }
    fn state(&self) -> String {
        let hex = |w: &[u16]| w.iter().map(|x| format!("{x:04x}")).collect::<String>(); let m = self.m();
        let mut s = format!("SUNSIN 1\nw {}\nref {}\nglobal {} {} {} {}\nprog {}\nbank {}\nr {}\n", hex(&m.w), hex(&m.reference), m.vol, m.extin, m.panlfo, m.midich, m.prog, m.bank.name, m.r.as_flattened().iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" "));
        if m.multi { s += &format!("multi {}\n", hex(&m.mw)); for p in 0..8 { let i = m.mw[p / 2].to_le_bytes()[p & 1]; if let Some(w) = m.bank.singles.get(usize::from(i)) { s += &format!("part {i} {}\n", hex(w)); } } } s
    }
    fn restore(&self, t: &str) {
        fn un(s: &str) -> Vec<u16> { s.as_bytes().chunks_exact(4).filter_map(|c| u16::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()).collect() }
        if !t.starts_with("SUNSIN ") { return; } let mut parts = vec![]; let mut bank = None; let (mut multi, mut m) = (None, self.m()); let mut r = None;
        for l in t.lines() { let (k, v) = l.split_once(' ').unwrap_or((l, "")); let n: Vec<i32> = v.split(' ').filter_map(|x| x.parse().ok()).collect(); match k {
            "w" => if let Ok(w) = <Words>::try_from(un(v)) { m.load_words(w); }, "ref" => if let Ok(w) = <Words>::try_from(un(v)) { m.reference = w; },
            "global" if n.len() == 4 => { m.vol = n[0].clamp(0, 127); m.extin = n[1].clamp(0, 127); m.panlfo = n[2].clamp(0, 127); m.midich = n[3].clamp(0, 16); m.ext_rev += 1; } "prog" if n.len() == 1 => m.prog = n[0].clamp(0, 383) as usize, "bank" => bank = Some(v.to_string()),
            "r" if n.len() == 16 => r = Some(std::array::from_fn(|i| std::array::from_fn(|j| n[i * 4 + j].clamp(0, 8)))), "multi" => multi = Multi::try_from(un(v)).ok(), "part" => if let Some((i, w)) = v.split_once(' ') { if let (Ok(i), Ok(w)) = (i.parse::<usize>(), <Words>::try_from(un(w))) { parts.push((i, w)); } }, _ => {} } }
        if let Some(r) = r { m.r = r; } if let Some(b) = bank.as_deref().and_then(store::bank) { m.bank = b; }
        else if !parts.is_empty() { let mut b = Bank { name: bank.clone().unwrap_or_default(), ..Bank::default() }; for (i, w) in &parts { if b.singles.len() <= *i { b.singles.resize(i + 1, patch::plain()); } b.singles[*i] = *w; } m.bank = Arc::new(b); }
        if let Some(w) = multi { m.mw = w; m.multi = true; m.load += 1; } m.rev += 1; let (n, p) = (m.bank.name.clone(), m.prog); drop(m); { let mut u = self.ui(); u.bank = n; u.cur = p % 256; u.show_multi = p >= 256; } self.tell_all();
    }
}
/// A value as the knobs show it.
pub fn show(k: usize, v: i32) -> String {
    use K::*; let p = &PRM[k]; if !p.opts.is_empty() { return p.opts[v.clamp(0, p.opts.len() as i32 - 1) as usize].into(); } let is = |x: K| k == x as usize;
    if is(pw1) || is(pw2) { format!("{}%", v * 100 / 127) } else if is(tune) { format!("+{v} ST") } else if is(wave1) || is(wave2) || is(start) || is(loop_) { format!("#{:03}", v + 1) } else if is(morph) { match v * 100 / 127 { 0 => "A".into(), 100 => "B".into(), x => format!("{x}%") } }
    else if is(lrng1) || is(lrng2) { format!("L {:02}/{:02}", (v >> 4) + 1, (v & 15) + 1) } else if is(arpdiv) { format!("{v:03}") } else if k >= csrc1 as usize && k < csrc1 as usize + 12 { match v { 128 => "AFTER".into(), 129 => "PITCH".into(), 130 => "PRESS".into(), c => format!("CC {c:03}") } }
    else if p.min < 0 && v > 0 { format!("+{v}") } else { v.to_string() }
}

// ---------------------------------------------------------------- the sound threads
/// The fast cores that are free for us: MPC keeps "Audio Processing" on the last one (open-mpc wrapper/fast_cores.h).
fn cores() -> Vec<usize> { let f: Vec<i64> = (0..64).map_while(|n| std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{n}/cpufreq/cpuinfo_max_freq")).ok()).map(|s| s.trim().parse().unwrap_or(0)).collect(); let best = f.iter().copied().max().unwrap_or(0); let mut v: Vec<usize> = (0..f.len()).filter(|&i| f[i] == best).collect(); if v.len() == f.len() { return vec![]; } if v.len() >= 3 { v.pop(); } v }
fn sound_class(who: &str) {
    let c = cores(); let pinned = !c.is_empty() && unsafe { let mut s: libc::cpu_set_t = std::mem::zeroed(); for i in &c { libc::CPU_SET(*i, &mut s); } libc::sched_setaffinity(0, size_of::<libc::cpu_set_t>(), &s) == 0 };
    // below MPC's own audio threads (round robin, 20), above everything ordinary
    let p = libc::sched_param { sched_priority: 12 }; let rt = unsafe { libc::pthread_setschedparam(libc::pthread_self(), libc::SCHED_FIFO, &p) == 0 }; log(&format!("{who}: cores {c:?}{}, real-time {rt}", if pinned { "" } else { " (not pinned)" }));
}
fn sound(s: &Arc<Inst>) {
    sound_class("sound 1"); let helper = match Helper::new(|| sound_class("sound 2")) { Ok(h) => h, Err(e) => { log(&format!("no second thread: {e}")); return; } };
    let mut e = Box::new(SunboxEngine::new(44_100.0)); let mut sc = Scratch::default(); let (mut os, mut rom, mut rev, mut load, mut ext) = (0, 0, 0, 0, 0); let mut have: Words = [0; 64]; let mut bank: Option<Arc<Bank>> = None; let (mut l, mut r) = ([0f32; 64], [0f32; 64]);
    let (mut busy, mut made, mut worst, mut sp0) = (0f64, 0f64, 0f64, (0, 0)); let mut ccs = [-1i32; 128];
    while !s.quit.load(Relaxed) {
        // the OS and the waves
        if store::ROM_REV.load(Relaxed) != rom { rom = store::ROM_REV.load(SeqCst); let d = store::lib().rom.clone(); if let Some(d) = d { let _ = e.load_wave_rom_bytes(&d); } }
        if store::OS_REV.load(Relaxed) != os { os = store::OS_REV.load(SeqCst); let i = store::lib().os.clone(); if let Some(i) = i { s.status.store(1, Relaxed); match e.load_firmware(&i) { Ok(b) => { log(&format!("OS running after {:.0} ms", b.wall_ms)); s.status.store(2, Relaxed); load = 0; ext = u32::MAX; bank = None; ccs = [-1; 128]; } Err(x) => { log(&format!("OS: {x}")); s.status.store(3, Relaxed); } } } }
        // changed settings
        if e.is_booted() { if let Ok(m) = s.m.try_lock() {
            if m.multi && bank.as_ref().is_none_or(|b| !Arc::ptr_eq(b, &m.bank)) { for (i, w) in m.bank.singles.iter().enumerate().take(256) { e.store_single_preset_words(i as u8, w); } bank = Some(m.bank.clone()); }
            if m.load != load { load = m.load; if m.multi { e.apply_multi_mode(0, true, (m.prog % 256).min(127) as u8, &m.mw); } else { e.send_sysex_single_patch_live(0, &m.w); } have = m.w; rev = m.rev; }
            else if m.rev != rev && !m.multi { rev = m.rev; let mut a = have; let w = m.w;
                for i in 4..0x20 { if (have[i] ^ w[i]) & 0xFF != 0 { if let Some(c) = patch::level_cc(i) { e.control_change(0, c, (w[i] & 0xFF) as u8 >> 1); } a[i] = a[i] & 0xFF00 | w[i] & 0xFF; } }
                let ed = SingleEdit::between(&a, &w); if !ed.is_empty() && !e.edit_single(&ed) { e.send_sysex_single_patch_live(0, &w); } have = w; }
            if m.ext_rev != ext { ext = m.ext_rev; for (c, v) in [(7, m.vol), (13, m.extin), (10, m.panlfo)] { if ccs[c] != v && !(ccs[c] < 0 && c == 10 && v == 0) { ccs[c] = v; e.control_change(0, c as u8, v as u8); } } }
        } }
        if let Ok(mut c) = s.cmds.try_lock() { for c in c.drain(..) { match c { Cmd::Audition(on) => for n in [48, 55, 60, 64] { if on { e.note_on(0, n, 108); } else { e.note_off(0, n, 0); } }, Cmd::Panic => { for n in 0..128 { e.note_off(0, n, 0); } e.control_change(0, 123, 0); } } } }
        // sound, as far ahead as the ring's length
        let (w, rd) = (s.wpos.load(Relaxed), s.rpos.load(Acquire)); let ahead = w.wrapping_sub(rd) as usize; let target = s.target.load(Relaxed);
        if ahead >= target { std::thread::park_timeout(std::time::Duration::from_millis(2)); continue; }
        let mut n = (target - ahead).min(64);
        loop { let i = s.ev.r.load(Relaxed); if i == s.ev.w.load(Acquire) { break; } let (t, b) = unsafe { *s.ev.q[(i % 1024) as usize].get() }; if t > w { n = n.min((t - w) as usize); break; } s.ev.r.store(i + 1, Release); if e.is_booted() { midi(&mut e, s, b); } }
        let t = now(); e.render_duo(&helper, &mut sc, &mut l[..n], &mut r[..n]); let t = now() - t;
        for i in 0..n { s.ring[((w + i as u64) % RING as u64) as usize].store(u64::from(l[i].to_bits()) | u64::from(r[i].to_bits()) << 32, Relaxed); } s.wpos.store(w + n as u64, Release);
        busy += t; let len = n as f64 / 44.1; made += len; if n == 64 { worst = worst.max(t / len); }
        if made > 500.0 { let f = busy / made; s.load.store((f * 100.0) as u32, Relaxed); s.speed.store((100.0 / f.max(0.001)).min(9999.0) as u32, Relaxed); s.voices.store(e.active_voices() as u8, Relaxed); let (a, b) = (sc.split - sp0.0, sc.joined - sp0.1); sp0 = (sc.split, sc.joined); s.split.store((a * 100 / (a + b).max(1)) as u32, Relaxed); let _ = worst; busy = 0.0; made = 0.0; worst = 0.0; }
    }
}
fn midi(e: &mut SunboxEngine, s: &Inst, b: [u8; 3]) {
    let Ok(m) = s.m.try_lock() else { return send(e, b, false) }; let ch = i32::from(b[0] & 15) + 1; if m.midich != 0 && m.midich != ch { return; } let multi = m.multi; drop(m); send(e, b, multi);
}
fn send(e: &mut SunboxEngine, b: [u8; 3], multi: bool) { let st = if multi { b[0] } else { b[0] & 0xF0 }; let n = if matches!(b[0] & 0xF0, 0xC0 | 0xD0) { 2 } else { 3 }; e.send_midi(&[st, b[1], b[2]][..n]); }

// ---------------------------------------------------------------- the wrapper's calls
#[repr(C)] pub struct Api { create: extern "C" fn(*const c_char) -> *mut c_void, destroy: extern "C" fn(*mut c_void), midi: extern "C" fn(*mut c_void, *const u8, c_int), set: extern "C" fn(*mut c_void, *const c_char, *const c_char), get: extern "C" fn(*mut c_void, *const c_char, *mut c_char, c_int) -> c_int, render: extern "C" fn(*mut c_void, *mut i16, c_int), process: *const c_void, song: extern "C" fn(*mut c_void, f64, f64, c_int, c_int) }
unsafe impl Sync for Api {}
static API: Api = Api { create, destroy, midi: midi_in, set: set_param, get: get_param, render, process: std::ptr::null(), song };
#[unsafe(no_mangle)] pub extern "C" fn mpc_engine() -> *const Api { &API }
unsafe extern "C" { fn screen_start(); fn screen_stop(); }
fn me<'a>(p: *mut c_void) -> &'a Arc<Inst> { unsafe { &*(p as *const Arc<Inst>) } }
fn cs<'a>(p: *const c_char) -> &'a str { unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("") }
fn find(k: &str) -> Option<usize> { static T: std::sync::OnceLock<std::collections::HashMap<&'static str, usize>> = std::sync::OnceLock::new(); T.get_or_init(|| PRM.iter().enumerate().map(|(i, p)| (p.key, i)).collect()).get(k).copied() }

extern "C" fn create(d: *const c_char) -> *mut c_void {
    store::open(std::path::Path::new(if d.is_null() { "." } else { cs(d) })); log(&format!("SUNSIN {VERSION}")); let s = Arc::new(Inst::new());
    { let mut g = reg(); let id = (0..8).find(|i| !g.iter().any(|x| x.id.load(Relaxed) == *i)).unwrap_or(-1); s.id.store(id, Relaxed); g.push(s.clone()); }
    let t = s.clone(); if let Ok(j) = std::thread::Builder::new().name("sunsin-sound".into()).stack_size(16 << 20).spawn(move || sound(&t)) { let _ = s.wake.set(j.thread().clone()); *s.thread.lock().unwrap() = (None, Some(j)); }
    unsafe { screen_start() }; Box::into_raw(Box::new(s)) as *mut c_void
}
extern "C" fn destroy(p: *mut c_void) {
    let s = unsafe { *Box::from_raw(p as *mut Arc<Inst>) }; let last = { let mut g = reg(); g.retain(|x| !Arc::ptr_eq(x, &s)); g.is_empty() }; if last { unsafe { screen_stop() }; }
    s.quit.store(true, SeqCst); if let Some(t) = s.wake.get() { t.unpark(); } let j = s.thread.lock().unwrap().1.take(); if let Some(j) = j { let _ = j.join(); }
}
extern "C" fn midi_in(p: *mut c_void, m: *const u8, n: c_int) {
    let s = me(p); if n < 1 { return; } let mut b = [0u8; 3]; for i in 0..(n as usize).min(3) { b[i] = unsafe { *m.add(i) }; } if b[0] < 0x80 || b[0] >= 0xF0 { return; }
    if b[0] & 0xF0 == 0xC0 { s.program(usize::from(b[1])); return; }
    if b[0] & 0xF0 == 0xB0 { if let Some((k, v)) = cc_param(s, b[1], b[2]) { s.set(k, v, true); if !(0..4).any(|i| s.m().get(K::csrc1 as usize + i * 3) == i32::from(b[1])) { return; } } }
    let w = s.ev.w.load(Relaxed); if w - s.ev.r.load(Acquire) >= 1024 { return; } let t = s.rpos.load(Relaxed) + s.target.load(Relaxed) as u64; unsafe { *s.ev.q[(w % 1024) as usize].get() = (t, b) }; s.ev.w.store(w + 1, Release);
}
/// The instrument's own controller numbers move the matching settings, so the pages follow.
fn cc_param(s: &Inst, c: u8, v: u8) -> Option<(usize, i32)> {
    use K::*; let v = i32::from(v); let on = i32::from(v >= 64);
    if let Some(i) = patch::LEVEL_CC.iter().position(|x| *x == c) { static BY: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new(); let t = BY.get_or_init(|| (4..0x20).map(|w| (0..N).find(|&k| { let mut a = [0u16; 64]; patch::routing_of(k).is_none() && patch::in_patch(k) && { patch::set(&mut a, k, PRM[k].max); a[w] & 0xFE == 0xFE && a.iter().enumerate().all(|(i, x)| i == w || *x == 0) } }).unwrap_or(0)).collect()); return (t[i] != 0).then(|| (t[i], v)); }
    Some(match c { 7 => (vol as usize, v), 13 => (extin as usize, v), 10 => (panlfo as usize, v), 5 => (glide as usize, v), 65 => (glon as usize, on), 27 => (tune as usize, v >> 3), 28 => (detune as usize, v), 61 => (morph as usize, v), 102 => (wave1 as usize, v), 103 => (wave2 as usize, v), 29 => (spd1 as usize, v), 59 => (dly1 as usize, v), 30 => (spd2 as usize, v), 60 => (dly2 as usize, v),
        88 => match v { 0 | 1 => (sync as usize, v), 2 | 3 => (inv as usize, v - 2), 4 | 5 => (vw1 as usize, v - 4), 6 | 7 => (vw2 as usize, v - 6), 8..=15 => (lp1 as usize + (v as usize - 8) / 2, 1 - (v & 1)), 16 | 17 => (slope as usize, 17 - v), 18..=22 => (lw1 as usize, v - 18), 23..=27 => (lw2 as usize, v - 23), 28 | 29 => (lkey1 as usize, v - 28), 30 | 31 => (lkey2 as usize, v - 30), 32 | 33 => (pink as usize, v - 32), 34..=38 => (oct1 as usize, v - 34), 39..=43 => (oct2 as usize, v - 39), _ => return None },
        _ => { let _ = s; return None } })
}
extern "C" fn set_param(p: *mut c_void, k: *const c_char, v: *const c_char) {
    let (s, key, val) = (me(p), cs(k), cs(v)); if key == "state" { s.restore(val); return; } let Some(k) = find(key) else { return }; let x: f32 = val.parse().unwrap_or(0.0);
    if k == K::inst as usize || k == K::view as usize { s.tell(k); return; }
    if k == K::wheel as usize { let n = (x * 100.0) as i32; let d = n - s.wheel.swap(n, Relaxed); if d != 0 && d.abs() < 4000 && s.fingers.load(Relaxed) <= 0 { s.wheel_acc.fetch_add(d, Relaxed); } if !(1500..=8500).contains(&n) { s.wheel.store(5000, Relaxed); s.tell(k); } return; }
    s.set(k, x.round() as i32, false);
}
fn put(b: *mut c_char, n: c_int, s: &str) -> c_int { if s.len() as c_int >= n { return 0; } unsafe { std::ptr::copy_nonoverlapping(s.as_ptr() as *const c_char, b, s.len()); *b.add(s.len()) = 0; } s.len() as c_int }
extern "C" fn get_param(p: *mut c_void, k: *const c_char, b: *mut c_char, n: c_int) -> c_int {
    let (s, key) = (me(p), cs(k));
    if key == "state_size" { let t = s.state(); let l = t.len(); *s.state.lock().unwrap() = Some(t); return put(b, n, &l.to_string()); }
    if key == "state" { let t = s.state.lock().unwrap().take().unwrap_or_else(|| s.state()); return put(b, n, &t); }
    if let Some(i) = key.strip_prefix("preset:") { let i: usize = i.parse().unwrap_or(0); let m = s.m(); let t = if i < 256 { m.bank.singles.get(i).map(|w| patch::name(&w[0x3A..])) } else { m.bank.multis.get(i - 256).map(|w| format!("M {}", patch::name(&w[0x1C..]))) }; return put(b, n, &t.unwrap_or_else(|| "-".into())); }
    let (key, disp) = key.strip_suffix("_display").map_or((key, false), |k| (k, true)); let Some(k) = find(key) else { return 0 };
    if k == K::inst as usize { return if disp { 0 } else { put(b, n, &s.id.load(Relaxed).max(0).to_string()) }; }
    if k == K::view as usize { return if disp { 0 } else { put(b, n, if s.ui().ov.is_some() { "1" } else { "0" }) }; }
    if k == K::wheel as usize { return if disp { put(b, n, "LIST") } else { put(b, n, &format!("{}", s.wheel.load(Relaxed) as f32 / 100.0)) }; }
    if disp { let t = if k == K::preset as usize { s.m().name() } else { s.text(k) }; return put(b, n, &t); } let v = s.m().get(k); put(b, n, &v.to_string())
}
extern "C" fn song(p: *mut c_void, _: f64, _: f64, _: c_int, frames: c_int) { let s = me(p); s.report.store(6, Relaxed); let f = frames.max(1) as usize; if s.block.swap(f, Relaxed) != f { s.target.store((f + 128).clamp(256, 4096), Relaxed); } }
extern "C" fn render(p: *mut c_void, out: *mut i16, n: c_int) {
    let s = me(p); let n = n as usize; let o = unsafe { std::slice::from_raw_parts_mut(out, n * 2) }; let r = s.rpos.load(Relaxed); let have = (s.wpos.load(Acquire).wrapping_sub(r) as usize).min(n);
    for i in 0..have { let v = s.ring[((r + i as u64) % RING as u64) as usize].load(Relaxed); for (c, x) in [v as u32, (v >> 32) as u32].into_iter().enumerate() { o[i * 2 + c] = (f32::from_bits(x).clamp(-1.0, 1.0) * 32767.0).round() as i16; } }
    o[have * 2..].fill(0); if have < n && s.status.load(Relaxed) == 2 { s.underruns.fetch_add(1, Relaxed); } s.rpos.store(r + have as u64, Release); if let Some(t) = s.wake.get() { t.unpark(); }
}
#[unsafe(no_mangle)] pub extern "C" fn mpc_engine_changed(p: *mut c_void, key: *mut c_char, len: c_int) -> c_int {
    let s = me(p); if s.report.load(Relaxed) <= 0 { return 0; } for k in 0..N { if s.changed[k].load(Relaxed) != 0 && s.changed[k].swap(0, Relaxed) != 0 { s.report.fetch_sub(1, Relaxed); put(key, len, PRM[k].key); return 1; } } 0
}
