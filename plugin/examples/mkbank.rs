// presets/sunsin.txt -> art/sunsin-bank.syx
use sunsin::{gen_::PRM, patch, store};
#[unsafe(no_mangle)] extern "C" fn screen_start() {} #[unsafe(no_mangle)] extern "C" fn screen_stop() {}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut w: Vec<u16> = vec![];
    for l in std::fs::read_to_string(&a[1]).unwrap().lines().filter(|l| l.contains('|') && !l.starts_with('#')) { let (n, s) = l.split_once('|').unwrap(); let mut p = patch::plain(); let mut r = [[0i32; 4]; 4];
        for kv in s.split_whitespace() { let (k, v) = kv.split_once('=').unwrap(); let k = PRM.iter().position(|p| p.key == k).unwrap_or_else(|| panic!("{n}: {k}")); let v: i32 = v.parse().unwrap(); assert!(v >= PRM[k].min && v <= PRM[k].max, "{n}: {kv}"); if let Some((e, f)) = patch::routing_of(k) { r[e][f] = v; patch::set_routing(&mut p, e, r[e]); } else { patch::set(&mut p, k, v); assert_eq!(patch::get(&p, k), v, "{n}: {kv}"); } }
        for e in 0..4 { if r[e] != [0; 4] { assert_eq!(patch::routing(&p, e), r[e], "{n}"); } }
        patch::set_name(&mut p[0x3A..], n.trim()); w.extend(p); }
    std::fs::write(&a[2], store::dump(&w)).unwrap(); println!("{} presets", w.len() / 64);
}
