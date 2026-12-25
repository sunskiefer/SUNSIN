//! The 64 words of a Single patch, seen as host parameters. Where each setting lives follows Sunbox's
//! `patch_model.rs` and `params.rs` (Zerosize Audio), checked there against the OS.
use crate::gen_::{K, N, PRM};

pub type Words = [u16; 64];

/// The controller number of a level that velocity modulates (low byte of words 0x04..=0x1F).
pub const LEVEL_CC: [u8; 28] = [26, 25, 21, 22, 20, 23, 24, 44, 45, 46, 47, 48, 49, 50, 51, 14, 55, 56, 57, 58, 52, 15, 54, 40, 41, 42, 53, 43];
pub fn level_cc(word: usize) -> Option<u8> { word.checked_sub(4).and_then(|i| LEVEL_CC.get(i)).copied() }

enum At { Level(usize), Lo(usize), Hi(usize), SLo(usize), Bits(usize, u32, u32), Inv(usize, u32), Speed(usize), Delay(u32), Half(usize), None }
fn at(k: usize) -> At {
    use K::*; let is = |x: K| k == x as usize; let from = |x: K, n: usize, by: usize| (k >= x as usize && k < x as usize + n * by && (k - x as usize) % by == 0).then(|| (k - x as usize) / by);
    for (x, w) in [(cutoff, 0x13), (res, 0x19), (fenv, 0x18), (att1, 0x0B), (dec1, 0x0C), (sus1, 0x0D), (rel1, 0x0E), (att2, 0x0F), (dec2, 0x10), (sus2, 0x11), (rel2, 0x12), (vca, 0x1A), (pw1, 4), (pw2, 5), (lv1, 6), (lv2, 7), (noise, 8), (rlv1, 9), (rlv2, 0xA), (key, 0x1E), (amt1, 0x1B), (amt2, 0x1C), (amt3, 0x1D), (amt4, 0x1F)] { if is(x) { return At::Level(w); } }
    for (x, w) in [(wave1, 0x27), (wave2, 0x28), (arpdiv, 3)] { if is(x) { return At::Lo(w); } }
    for (x, w) in [(tune, 0x26), (rfm, 0xA), (start, 9), (loop_, 8), (floop, 0xB), (panst, 0x35), (lrng1, 0x27), (lrng2, 0x28), (oct1, 0), (oct2, 1), (wbank, 2), (clkdiv, 3)] { if is(x) { return At::Hi(w); } }
    for (x, w, s, n) in [(glide, 0x25, 8, 7), (glon, 0x25, 15, 1), (keym, 2, 2, 2), (glm, 2, 0, 2), (roct1, 2, 4, 2), (roct2, 2, 6, 2), (vw1, 0x20, 6, 1), (vw2, 0x20, 7, 1), (restart, 0x22, 7, 1), (sync, 0x21, 14, 1), (inv, 0x21, 15, 1), (pink, 0x24, 7, 1),
        (lp1, 0x20, 8, 1), (lp2, 0x20, 9, 1), (lp3, 0x20, 10, 1), (lp4, 0x20, 11, 1), (lw1, 0x29, 0, 3), (lkey1, 0x29, 3, 1), (lclk1, 0x29, 6, 1), (lw2, 0x29, 8, 3), (lkey2, 0x29, 11, 1), (lclk2, 0x29, 14, 1)] { if is(x) { return At::Bits(w, s, n); } }
    if is(slope) { return At::Inv(0x20, 12); } if is(lfast1) { return At::Inv(0x29, 4); } if is(lfast2) { return At::Inv(0x29, 12); }
    if is(morph) { return At::Half(0x25); } if is(detune) { return At::Half(0x26); }
    if is(fine1) { return At::SLo(0); } if is(fine2) { return At::SLo(1); }
    if is(spd1) { return At::Speed(0); } if is(spd2) { return At::Speed(1); } if is(dly1) { return At::Delay(0); } if is(dly2) { return At::Delay(8); }
    if let Some(i) = from(pole1, 4, 1) { return At::Level(0x14 + i); } if let Some(i) = from(camt1, 4, 1) { return At::SLo(0x36 + i); } if let Some(i) = from(vamt1, 8, 1) { return At::SLo(0x2D + i); }
    if let Some(i) = from(cdst1, 4, 3) { return At::Bits(4 + i, 8, 5); } if let Some(i) = from(ccrv1, 4, 3) { return At::Bits(4 + i, 14, 2); }
    if let Some(i) = from(vdst1, 8, 2) { return At::Bits(0x2D + i, 8, 5); } if let Some(i) = from(vcrv1, 8, 2) { return At::Bits(0x2D + i, 14, 2); }
    At::None
}
fn speed_word(v: i32, fast: bool) -> u16 { let v = v as u32; if fast { (((v >> 3) + 1) * v * 2).max(1) as u16 } else { v as u16 + 1 } }
fn speed_of(raw: u16, fast: bool) -> i32 { if !fast { return i32::from(raw.saturating_sub(1).min(127)); } (0..128).min_by_key(|&v| u32::from(speed_word(v, true)).abs_diff(u32::from(raw))).unwrap_or(0) }

fn latch(w: &Words, i: usize) -> u8 { w[0x20 + i / 2].to_le_bytes()[i & 1] }
fn set_latch(w: &mut Words, i: usize, v: u8) { let mut b = w[0x20 + i / 2].to_le_bytes(); b[i & 1] = v; w[0x20 + i / 2] = u16::from_le_bytes(b); }
/// Routing element `r` as [source 1, source 2, modifier, destination], 0 = off.
pub fn routing(w: &Words, r: usize) -> [i32; 4] {
    let l = |i| latch(w, i); let src = l([0, 2, 3, 4][r]); let off = l(8) >> r & 1 != 0; let so = l(9) >> (2 * r);
    let m = [l(5) & 7, l(5) >> 6 & 3 | (l(6) & 1) << 2, l(6) >> 4 & 7, l(7) >> 2 & 7][r];
    let d = [!l(5) >> 3 & 7, !l(6) >> 1 & 7, !l(6) >> 7 & 1 | (!l(7) & 3) << 1, !l(7) >> 5 & 7][r];
    let dec = |v: u8, off: bool| if off { 0 } else { i32::from(v & 7) + 1 };
    [dec(src, so & 1 != 0), dec(src >> 3, so & 2 != 0), dec(m, off), dec(d, off)]
}
pub fn set_routing(w: &mut Words, r: usize, v: [i32; 4]) {
    let off = v[2] == 0 || v[3] == 0 || (v[0] == 0 && v[1] == 0); let e = |x: i32| if x == 0 { 0 } else { (x - 1) as u8 & 7 }; let (m, d) = (e(v[2]), !e(v[3]) & 7);
    let i = [0, 2, 3, 4][r]; let s = latch(w, i) & 0xC0 | e(v[0]) | e(v[1]) << 3; set_latch(w, i, s);
    match r {
        0 => { let x = latch(w, 5) & 0xC0 | m | d << 3; set_latch(w, 5, x); }
        1 => { let x = latch(w, 5) & 0x3F | m << 6; set_latch(w, 5, x); let y = latch(w, 6) & 0xF0 | m >> 2 | d << 1; set_latch(w, 6, y); }
        2 => { let x = latch(w, 6) & 0x0F | m << 4 | d << 7; set_latch(w, 6, x); let y = latch(w, 7) & 0xFC | d >> 1; set_latch(w, 7, y); }
        _ => { let x = latch(w, 7) & 3 | m << 2 | d << 5; set_latch(w, 7, x); }
    }
    let a = latch(w, 8) & !(1 << r) | u8::from(off) << r; set_latch(w, 8, a);
    let b = latch(w, 9) & !(3 << (2 * r)) | (u8::from(v[0] == 0) | u8::from(v[1] == 0) << 1) << (2 * r); set_latch(w, 9, b);
}
/// Which routing element and field a parameter is.
pub fn routing_of(k: usize) -> Option<(usize, usize)> { let a = K::r1s1 as usize; (k >= a && k < a + 16).then(|| ((k - a) / 4, (k - a) % 4)) }
/// Whether the parameter is part of a patch.
pub fn in_patch(k: usize) -> bool { !matches!(at(k), At::None) || routing_of(k).is_some() || ctrl_src(k).is_some() || k == K::out as usize }
fn ctrl_src(k: usize) -> Option<usize> { let a = K::csrc1 as usize; (k >= a && k < a + 12 && (k - a) % 3 == 0).then(|| (k - a) / 3) }

pub fn get(w: &Words, k: usize) -> i32 {
    if let Some((r, f)) = routing_of(k) { return routing(w, r)[f]; }
    if let Some(i) = ctrl_src(k) { return match w[0x36 + i] >> 8 { 0x80 => 128, 0x81 => 129, 0x82 => 130, c => i32::from(c & 0x7F) }; }
    if k == K::out as usize { return match w[0x35] & 0xFF { x @ 0..=7 => i32::from(x) + 1, _ => 0 }; }
    let v = match at(k) {
        At::Level(i) | At::Half(i) => i32::from(w[i] & 0xFF) >> 1, At::Lo(i) => i32::from(w[i] & 0xFF), At::Hi(i) => i32::from(w[i] >> 8), At::SLo(i) => i32::from(w[i] as u8 as i8),
        At::Bits(i, s, n) => i32::from(w[i] >> s & ((1 << n) - 1)), At::Inv(i, s) => i32::from(w[i] >> s & 1 == 0),
        At::Speed(i) => speed_of(w[0x2B + i], w[0x29] >> (4 + 8 * i) & 1 == 0), At::Delay(s) => i32::from(!((w[0x2A] >> s) as u8) >> 1), At::None => 0,
    };
    v.clamp(PRM[k].min, PRM[k].max)
}
pub fn set(w: &mut Words, k: usize, v: i32) {
    let v = v.clamp(PRM[k].min, PRM[k].max);
    if let Some((r, f)) = routing_of(k) { let mut x = routing(w, r); x[f] = v; return set_routing(w, r, x); }
    if let Some(i) = ctrl_src(k) { let c = match v { 128 => 0x80, 129 => 0x81, 130 => 0x82, c => c }; w[0x36 + i] = (c as u16) << 8 | w[0x36 + i] & 0xFF; return; }
    if k == K::out as usize { w[0x35] = w[0x35] & 0xFF00 | if v == 0 { 0xFF } else { v as u16 - 1 }; return; }
    let lo = |w: &mut u16, b: u8| *w = *w & 0xFF00 | u16::from(b); let hi = |w: &mut u16, b: u8| *w = *w & 0xFF | u16::from(b) << 8;
    match at(k) {
        At::Level(i) | At::Half(i) => lo(&mut w[i], (v * 2) as u8), At::Lo(i) => lo(&mut w[i], v as u8), At::Hi(i) => hi(&mut w[i], v as u8), At::SLo(i) => lo(&mut w[i], v as i8 as u8),
        At::Bits(i, s, n) => { let m = ((1u32 << n) - 1) as u16; w[i] = w[i] & !(m << s) | (v as u16 & m) << s; }
        At::Inv(i, s) => { let sp = (i == 0x29).then(|| { let j = usize::from(s > 8); (j, speed_of(w[0x2B + j], w[0x29] >> s & 1 == 0)) }); w[i] = w[i] & !(1 << s) | u16::from(v == 0) << s; if let Some((j, x)) = sp { w[0x2B + j] = speed_word(x, v != 0); } }
        At::Speed(i) => w[0x2B + i] = speed_word(v, w[0x29] >> (4 + 8 * i) & 1 == 0), At::Delay(s) => { let b = !((v * 2) as u8); w[0x2A] = w[0x2A] & !(0xFF << s) | u16::from(b) << s; }
        At::None => {}
    }
}
pub fn name(w: &[u16]) -> String { let s: String = w.iter().flat_map(|x| x.to_be_bytes()).map(|b| if (0x20..0x7F).contains(&b) { b as char } else { ' ' }).collect(); s.split_whitespace().collect::<Vec<_>>().join(" ") }
pub fn set_name(w: &mut [u16], s: &str) { let mut b = [b' '; 12]; for (d, c) in b.iter_mut().zip(s.bytes().filter(|c| (0x20..0x7F).contains(c))) { *d = c; } for (d, p) in w.iter_mut().zip(b.chunks(2)) { *d = u16::from_be_bytes([p[0], p[1]]); } }

/// A plain patch of the port's own, for when no OS is loaded yet and as the base of the built-in bank.
pub fn plain() -> Words {
    let mut w = [0u16; 64]; w[0x24] = 0xFFFF; w[0x35] = 0x80FF;
    for r in 0..4 { set_routing(&mut w, r, [0; 4]); }
    for k in 0..N { if in_patch(k) && routing_of(k).is_none() { set(&mut w, k, PRM[k].def); } }
    set_name(&mut w[0x3A..], "Init Single"); w
}
