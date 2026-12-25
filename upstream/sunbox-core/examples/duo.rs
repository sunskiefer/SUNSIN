// duo <preset> <frames> : original render against the two-core one, bit for bit, with notes, controllers and program changes on the way
use sunbox_core::{SunboxEngine, duo::{Helper, Scratch}};
use sunbox_core::loader::{FirmwareImage, sysex_messages};
fn words(m: &[u8]) -> Vec<u16> { m[5..m.len() - 1].chunks_exact(4).map(|q| u16::from_le_bytes([(q[0] << 7) | q[1], (q[2] << 7) | q[3]])).collect() }
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let d = std::env::var("SUNSYN_FILES").expect("SUNSYN_FILES: the folder with your SunSyn files") + "/"; let d = d.as_str();
    let mk = || { let mut e = SunboxEngine::new(44_100.0);
        e.load_firmware(&FirmwareImage::from_file(format!("{d}SUNOS_202.MID")).unwrap()).unwrap();
        for m in sysex_messages(&std::fs::read(format!("{d}SunSyn20WaveSet.mid")).unwrap()).unwrap() { if m[2] & 0x40 != 0 && m[4] & 0x30 == 0x20 {
            let s = usize::from(m[2] & 7) * 65_536 + 0x400; for (x, w) in e.bus.wave_flash.banks[s..].iter_mut().take(65_536 - 0x400).zip(words(&m)) { *x = w; } } } e };
    let mut p = Vec::new();
    for m in sysex_messages(&std::fs::read(format!("{d}Sun20FactPresets.mid")).unwrap()).unwrap() { if m[2] & 0x40 != 0 && m[4] & 0x30 == 0 { p = words(&m); } }
    let get = |k: usize| -> [u16; 64] { p[k * 64..][..64].try_into().unwrap() };
    let (mut x, mut y) = (mk(), mk());
    let h = Helper::new(|| {}).unwrap(); let mut sc = Scratch::default();
    for e in [&mut x, &mut y] { e.send_sysex_single_patch_live(0, &get(a[0])); }
    let (mut t, mut bad, mut pk) = (0usize, 0usize, 0f32);
    let mut k = 0usize;
    while t < a[1] {
        let n = [128, 37, 64, 200, 1][k % 5];
        let note = 36 + (k * 7 % 48) as u8;
        for e in [&mut x, &mut y] {
            if k % 3 == 0 { e.note_on(0, note, 60 + (k % 60) as u8); }
            if k % 11 == 5 { e.note_off(0, 36 + ((k - 5) * 7 % 48) as u8, 0); }
            if k % 13 == 2 { e.control_change(0, 14, (k * 5 % 128) as u8); }
            if k == 60 { e.send_sysex_single_patch_live(0, &get((a[0] + 77) % 256)); }
        }
        let (mut l, mut r, mut l2, mut r2) = (vec![0f32; n], vec![0f32; n], vec![0f32; n], vec![0f32; n]);
        x.render_stereo(&mut l, &mut r); y.render_duo(&h, &mut sc, &mut l2, &mut r2);
        bad += l.iter().zip(&l2).chain(r.iter().zip(&r2)).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
        for v in &l { pk = pk.max(v.abs()); }
        t += n; k += 1;
    }
    println!("{:03} {} samples, different: {bad}, peak {pk:.3}, voices {}, blocks on two cores {} / one {}", a[0], t, x.active_voices(), sc.split, sc.joined);
}
