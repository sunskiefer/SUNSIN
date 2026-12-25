//! Preset banks, the OS and the waves on disk. Everything the user has is in `user/` of the plugin's data folder:
//! `os.mid`, `waves.bin`, `banks/<name>.syx` (plain JoMoX dumps, so they also load on the instrument) and `export/`.
use crate::patch::{self, Words};
use std::fs; use std::path::{Path, PathBuf}; use std::sync::{Arc, Mutex, MutexGuard, atomic::{AtomicU32, Ordering::*}};
use sunbox_core::{FirmwareImage, sysex_messages, cc0_rom::WaveFlash};

pub type Multi = [u16; 34];
#[derive(Clone, Default)] pub struct Bank { pub name: String, pub file: Option<PathBuf>, pub singles: Vec<Words>, pub multis: Vec<Multi> }
#[derive(Default)] pub struct Lib { pub dir: PathBuf, pub banks: Vec<Arc<Bank>>, pub os: Option<Arc<FirmwareImage>>, pub rom: Option<Arc<Vec<u8>>>, pub flash: Option<Arc<WaveFlash>>, pub custom: bool, pub ready: bool }
static LIB: Mutex<Option<Lib>> = Mutex::new(None);
/// Counts up when the OS, the waves or the banks change: every instance looks.
pub static OS_REV: AtomicU32 = AtomicU32::new(0); pub static ROM_REV: AtomicU32 = AtomicU32::new(0); pub static BANK_REV: AtomicU32 = AtomicU32::new(0);
pub const MINE: &str = "MY PRESETS";
static BUILTIN: &[u8] = include_bytes!("../../art/sunsin-bank.syx");

pub struct LibG(MutexGuard<'static, Option<Lib>>);
impl std::ops::Deref for LibG { type Target = Lib; fn deref(&self) -> &Lib { self.0.as_ref().unwrap() } } impl std::ops::DerefMut for LibG { fn deref_mut(&mut self) -> &mut Lib { self.0.as_mut().unwrap() } }
pub fn lib() -> LibG { let mut g = LIB.lock().unwrap_or_else(|e| e.into_inner()); if g.is_none() { *g = Some(Lib::default()); } LibG(g) }

fn words(m: &[u8]) -> Option<Vec<u16>> { let p = m.get(5..m.len().checked_sub(1)?)?; if *m.last()? != 0xF7 || p.len() % 4 != 0 { return None; } Some(p.chunks_exact(4).map(|q| u16::from_le_bytes([q[0] << 7 | q[1], q[2] << 7 | q[3]])).collect()) }
pub fn dump(w: &[u16]) -> Vec<u8> { let mut o = vec![0xF0, 0x31, 0x40, 0x66, 0]; for x in w { let [l, h] = x.to_le_bytes(); o.extend([l >> 7, l & 127, h >> 7, h & 127]); } o.push(0xF7); o }
fn bank_words(b: &Bank) -> Vec<u16> { let mut w = b.singles.concat(); if !b.multis.is_empty() { w.resize(256 * 64, 0); w.extend(b.multis.as_flattened()); } w }
fn write(p: &Path, d: &[u8]) -> Result<(), String> { if let Some(f) = p.parent() { fs::create_dir_all(f).map_err(|e| e.to_string())?; } let t = p.with_extension("new"); fs::write(&t, d).and_then(|()| fs::File::open(&t)?.sync_all()).and_then(|()| fs::rename(&t, p)).map_err(|e| e.to_string()) }

pub enum Found { Os(FirmwareImage), Waves(Vec<(usize, Vec<u16>)>), Rom(Vec<u8>), Bank(Vec<Words>, Vec<Multi>), Single(Words), Wav }
/// What a file holds, by its content: names and endings don't matter (a phone may add one).
pub fn look(d: &[u8]) -> Result<Vec<Found>, String> {
    if d.starts_with(b"RIFF") { return Ok(vec![Found::Wav]); }
    if d.len() == 1 << 20 || d.len() == 1 << 17 { return Ok(vec![Found::Rom(d.to_vec())]); }
    let (mut out, mut waves, mut os) = (vec![], vec![], false);
    for m in sysex_messages(d).map_err(|_| "NOTHING FOR SUNSIN IN THIS FILE".to_string())? {
        let &[0xF0, 0x31, cmd, 0x66, fl, ..] = &m[..] else { continue }; if cmd & 0x40 == 0 { continue; }
        match fl & 0x30 {
            0 => { let w = words(&m).ok_or("THE PRESETS ARE DAMAGED")?; let s = w[..w.len().min(256 * 64)].as_chunks::<64>().0.to_vec(); let mu = w.get(256 * 64..).unwrap_or(&[]).as_chunks::<34>().0.iter().take(128).copied().collect(); if s.len() == 1 { out.push(Found::Single(s[0])); } else if !s.is_empty() { out.push(Found::Bank(s, mu)); } }
            0x20 => waves.push((usize::from(cmd & 7), words(&m).ok_or("THE WAVES ARE DAMAGED")?)), _ => os = true,
        }
    }
    if !waves.is_empty() { out.push(Found::Waves(waves)); }
    if os { out.push(Found::Os(FirmwareImage::from_bytes(d).map_err(|e| e.to_string().to_uppercase())?)); }
    if out.is_empty() { Err("NOTHING FOR SUNSIN IN THIS FILE".into()) } else { Ok(out) }
}
fn set_rom(l: &mut Lib, rom: Vec<u8>, custom: bool) { let mut f = WaveFlash::generate_cc0(); for (d, c) in f.banks.iter_mut().zip(rom.chunks_exact(2)) { *d = u16::from_le_bytes([c[0], c[1]]); } l.flash = Some(Arc::new(f)); l.rom = Some(Arc::new(rom)); l.custom = custom; ROM_REV.fetch_add(1, SeqCst); }
fn cc0() -> Vec<u8> { WaveFlash::generate_cc0().to_le_bytes() }
fn clean(s: &str) -> String { let t: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || " -_".contains(c) { c } else { ' ' }).collect(); let t = t.split_whitespace().collect::<Vec<_>>().join(" "); if t.is_empty() { "BANK".into() } else { t.chars().take(24).collect() } }
fn free_name(l: &Lib, n: &str) -> String { let mut k = 1; loop { let t = if k == 1 { n.to_string() } else { format!("{n} {k}") }; if !l.banks.iter().any(|b| b.name.eq_ignore_ascii_case(&t)) { return t; } k += 1; } }
fn save(l: &mut Lib, i: usize) -> Result<(), String> { let b = &l.banks[i]; let p = b.file.clone().unwrap_or_else(|| l.dir.join("banks").join(format!("{}.syx", b.name))); write(&p, &dump(&bank_words(b)))?; Arc::make_mut(&mut l.banks[i]).file = Some(p); BANK_REV.fetch_add(1, SeqCst); Ok(()) }
fn sort(l: &mut Lib) { l.banks[1..].sort_by_key(|b| (!b.name.starts_with(MINE), b.name.to_lowercase())); }

/// Reads everything once per process. Files dropped loose into `user/` are imported.
pub fn open(data: &Path) {
    let mut l = lib(); if l.ready { return; } l.ready = true; l.dir = data.join("user"); let dir = l.dir.clone(); let _ = fs::create_dir_all(dir.join("banks"));
    if let Ok(v) = look(BUILTIN) { for f in v { if let Found::Bank(s, m) = f { l.banks.push(Arc::new(Bank { name: "SUNSIN".into(), file: None, singles: s, multis: m })); } } }
    if l.banks.is_empty() { l.banks.push(Arc::new(Bank { name: "SUNSIN".into(), file: None, singles: vec![patch::plain()], multis: vec![] })); }
    let mut fs_: Vec<_> = fs::read_dir(dir.join("banks")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "syx")).collect(); fs_.sort();
    for p in fs_ { let n = p.file_stem().unwrap_or_default().to_string_lossy().to_string(); if let Ok(v) = fs::read(&p).map_err(|e| e.to_string()).and_then(|d| look(&d)) { for f in v { let (s, m) = match f { Found::Bank(s, m) => (s, m), Found::Single(s) => (vec![s], vec![]), _ => continue }; l.banks.push(Arc::new(Bank { name: n.clone(), file: Some(p.clone()), singles: s, multis: m })); } } }
    sort(&mut l);
    match fs::read(dir.join("waves.bin")) { Ok(r) if r.len() == 1 << 20 => set_rom(&mut l, r, true), _ => set_rom(&mut l, cc0(), false) }
    if let Ok(d) = fs::read(dir.join("os.mid")) { if let Ok(i) = FirmwareImage::from_bytes(&d) { l.os = Some(Arc::new(i)); OS_REV.fetch_add(1, SeqCst); } }
    BANK_REV.fetch_add(1, SeqCst); drop(l);
    let mut loose: Vec<_> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && !["os.mid", "waves.bin", "README.txt", "sunsin.log", "settings.txt", "imported.txt"].contains(&p.file_name().unwrap_or_default().to_string_lossy().as_ref())).collect(); loose.sort();
    let had = fs::read_to_string(dir.join("imported.txt")).unwrap_or_default(); let mut now = had.clone();
    for p in loose { let key = format!("{}:{}", p.file_name().unwrap_or_default().to_string_lossy(), fs::metadata(&p).map_or(0, |m| m.len())); if had.lines().any(|x| x == key) { continue; } if import(&p, None).is_ok() { now += &key; now.push('\n'); } }
    if now != had { let _ = write(&dir.join("imported.txt"), now.as_bytes()); }
}
/// Takes whatever `p` holds. `slot`: where a WAV goes (bank, wave, many pages, loop). Returns what to tell the user.
pub fn import(p: &Path, slot: Option<(usize, usize, bool, bool)>) -> Result<String, String> {
    if fs::metadata(p).map_err(|e| e.to_string())?.len() > 64 << 20 { return Err("THE FILE IS TOO BIG".into()); }
    let d = fs::read(p).map_err(|e| e.to_string())?; let mut say = vec![]; let stem = p.file_name().unwrap_or_default().to_string_lossy().to_string(); let stem = stem.split('.').next().unwrap_or("BANK").to_string();
    for f in look(&d)? { let mut l = lib(); let dir = l.dir.clone(); match f {
        Found::Os(i) => { write(&dir.join("os.mid"), &d)?; say.push(format!("OS {}", i.description.trim())); l.os = Some(Arc::new(i)); OS_REV.fetch_add(1, SeqCst); }
        Found::Rom(r) => { let mut rom = l.rom.as_ref().map_or_else(cc0, |r| r.to_vec()); rom[..r.len()].copy_from_slice(&r); write(&dir.join("waves.bin"), &rom)?; set_rom(&mut l, rom, true); say.push("WAVES LOADED".into()); }
        Found::Waves(v) => { let mut rom = l.rom.as_ref().map_or_else(cc0, |r| r.to_vec()); let n = v.len(); for (b, w) in v { let a = (b * 65536 + 0x400) * 2; let e = (b + 1) * 65536 * 2; for (d, x) in rom[a..e].chunks_exact_mut(2).zip(w) { d.copy_from_slice(&x.to_le_bytes()); } } write(&dir.join("waves.bin"), &rom)?; set_rom(&mut l, rom, true); say.push(format!("{n} WAVE BANKS LOADED")); }
        Found::Bank(s, m) => { let n = free_name(&l, &clean(&stem)); let t = format!("{}: {} SINGLES, {} MULTIS", n, s.len(), m.len()); l.banks.push(Arc::new(Bank { name: n, file: None, singles: s, multis: m })); let i = l.banks.len() - 1; save(&mut l, i)?; sort(&mut l); BANK_REV.fetch_add(1, SeqCst); say.push(t); }
        Found::Single(w) => { drop(l); let (b, i) = add(&w)?; say.push(format!("{} IS NOW {b} {:03}", patch::name(&w[0x3A..]), i + 1)); }
        Found::Wav => { let (b, wv, many, lp) = slot.ok_or("A WAV GOES INTO A WAVE: USE THE ROM PAGE")?; let w = crate::wav_rom::decode_wav(&d)?; let r = crate::wav_rom::build_wave_pages(&w, if many { crate::wav_rom::WaveImportMode::MultiPagePcm } else { crate::wav_rom::WaveImportMode::SingleCycle }, wv as u8, lp);
            let mut rom = l.rom.as_ref().map_or_else(cc0, |r| r.to_vec()); let mut fl = WaveFlash::generate_cc0(); for (d, c) in fl.banks.iter_mut().zip(rom.chunks_exact(2)) { *d = u16::from_le_bytes([c[0], c[1]]); }
            let n = r.pages.len().min(252 - wv); for (i, pg) in r.pages.iter().take(n).enumerate() { fl.write_wave_page(b as u8, (wv + i) as u8, pg); } rom = fl.to_le_bytes(); write(&dir.join("waves.bin"), &rom)?; set_rom(&mut l, rom, true); say.push(format!("{n} WAVE{} IN B{} FROM #{:03}", if n == 1 { "" } else { "S" }, b + 1, wv + 1)); }
    } }
    Ok(say.join(" - "))
}
pub fn free_waves() { let mut l = lib(); let _ = fs::remove_file(l.dir.join("waves.bin")); set_rom(&mut l, cc0(), false); }
/// Adds a patch to the user's own bank; a full one (256) gets a successor. Returns the bank and slot.
pub fn add(w: &Words) -> Result<(String, usize), String> {
    let mut l = lib(); let i = l.banks.iter().position(|b| b.name.starts_with(MINE) && b.singles.len() < 256); let i = match i { Some(i) => i, None => { let n = free_name(&l, MINE); l.banks.push(Arc::new(Bank { name: n, ..Bank::default() })); l.banks.len() - 1 } };
    let b = Arc::make_mut(&mut l.banks[i]); b.singles.push(*w); let r = (b.name.clone(), b.singles.len() - 1); save(&mut l, i)?; sort(&mut l); BANK_REV.fetch_add(1, SeqCst); Ok(r)
}
pub fn replace(bank: &str, slot: usize, w: &Words) -> Result<(), String> { let mut l = lib(); let i = l.banks.iter().position(|b| b.name == bank && b.file.is_some()).ok_or("THIS BANK CAN'T BE CHANGED")?; let b = Arc::make_mut(&mut l.banks[i]); *b.singles.get_mut(slot).ok_or("NO SUCH PRESET")? = *w; save(&mut l, i) }
pub fn delete(bank: &str) -> Result<(), String> { let mut l = lib(); let i = l.banks.iter().position(|b| b.name == bank && b.file.is_some()).ok_or("THIS BANK STAYS")?; if let Some(f) = &l.banks[i].file { fs::remove_file(f).map_err(|e| e.to_string())?; } l.banks.remove(i); BANK_REV.fetch_add(1, SeqCst); Ok(()) }
pub fn export_single(w: &Words) -> Result<String, String> { let d = lib().dir.join("export"); let n = clean(&patch::name(&w[0x3A..])); write(&d.join(format!("{n}.syx")), &dump(w))?; Ok(format!("SAVED user/export/{n}.syx")) }
pub fn export_rom() -> Result<String, String> { let (d, r) = { let l = lib(); (l.dir.join("export"), l.rom.clone()) }; write(&d.join("SUNSIN waves.bin"), &r.ok_or("NO WAVES")?)?; Ok("SAVED user/export/SUNSIN waves.bin".into()) }
pub fn bank(name: &str) -> Option<Arc<Bank>> { lib().banks.iter().find(|b| b.name == name).cloned() }

/// Drives: the machine's own storage and whatever is plugged in.
pub fn drives() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = vec![]; let mut seen = vec![]; let mut add = |n: &str, p: &str| { let Ok(r) = fs::canonicalize(p) else { return false }; if !r.is_dir() || seen.contains(&r) { return false; } seen.push(r); let mut l = n.to_string(); let mut k = 2; while out.iter().any(|x| x.0 == l) { l = format!("{n} {k}"); k += 1; } out.push((l, p.into())); true };
    if let Ok(e) = std::env::var("SUNSIN_TEST_DRIVES") { add("INTERNAL", &e); return out; }
    let _ = add("INTERNAL", "/nvme") || add("INTERNAL", "/sdcard") || add("INTERNAL", "/media/az01-internal");
    for l in fs::read_to_string("/proc/mounts").unwrap_or_default().lines() { let f: Vec<_> = l.split(' ').collect(); if f.len() > 2 && ["vfat", "exfat", "ntfs", "ntfs3", "fuseblk", "ext4", "ext3", "ext2", "f2fs", "hfsplus"].contains(&f[2]) && ["/media", "/mnt", "/run/media", "/sdcard", "/storage", "/nvme"].iter().any(|a| f[1].starts_with(a)) { let p = f[1].replace("\\040", " "); let n = p.rsplit('/').next().unwrap_or("DRIVE").to_string(); add(&n, &p); } }
    out
}
