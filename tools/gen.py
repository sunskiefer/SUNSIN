#!/usr/bin/env python3
"""SUNSIN: layout/layout.txt (where every control sits: the one placement file) + the lists below (what they are)
-> params.json, layout.conf, vst.json (the MPC side: invisible knobs under the drawn ones) and plugin/src/gen.rs (what is drawn and touched)."""
import json, os, re
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); J = lambda *a: os.path.join(R, *a); os.makedirs(J("build"), exist_ok=True)
VER = open(J("VERSION")).read().strip()
PAGES = ["HOME", "VCO", "MIX", "RCO", "WAVE", "FILTER", "POLES", "ENV", "LFO", "ROUTING", "CTRL", "VELO", "PATCHES", "ROM", "ANALYZER", "SETUP"]
CV = ["VCO1 PI", "VCO2 PI", "RCO1 PI", "RCO2 PI", "VCO1 PW", "VCO2 PW", "VCO1 LV", "VCO2 LV", "NOISE", "RCO1 LV", "RCO2 LV", "ATT 1", "DEC 1", "SUS 1", "REL 1", "ATT 2", "DEC 2", "SUS 2", "REL 2", "CUTOFF", "POLE 1", "POLE 2", "POLE 3", "POLE 4", "ENV 1", "RES", "VCA", "R1 AMT", "R2 AMT", "R3 AMT", "KEY", "R4 AMT"]
S1 = ["OFF", "VCO1 SAW", "VCO1 PLS", "RCO1", "ENV1", "VCO1 KEY", "VCO1 PV", "NOISE", "LFO1"]; S2 = ["OFF", "VCO2 SAW", "VCO2 PLS", "RCO2", "ENV2", "VCO2 KEY", "VCO2 PV", "EXT IN", "LFO2"]
MO = ["OFF", "CONST", "VCO1 SAW", "VCO2 PLS", "ENV1", "ENV2", "RCO1", "LFO1", "LFO2"]; DS = ["OFF", "VCO1 FM", "VCO2 FM", "VCO1 PW", "VCO2 PW", "CUTOFF", "RESO", "VCF IN", "VCA AM"]
CRV = ["LIN", "LOG", "EXP1", "EXP2"]; OO = ["OFF", "ON"]; LW = ["SAW DN", "SAW UP", "TRI", "SQR", "S&H"]; OC = ["32'", "16'", "8'", "4'", "2'"]; RO = ["-1 OCT", "0 OCT", "+1 OCT"]
# ---- host parameters. Never reorder (params.lock). kind: (min, max, default) or an option list
N = lambda k, n, lo=0, hi=127, d=0: dict(key=k, name=n, min=lo, max=hi, default=d, display="int", dynamic_display=True)
O = lambda k, n, o, d=0: dict(key=k, name=n, options=o, default=d, qlink_ticks=3)
P = [O("inst", "SUNSIN", [str(i) for i in range(1, 9)]), O("view", "VIEW", ["Main", "List"]), dict(key="wheel", name="LIST", min=0, max=100, default=50, dynamic_display=True), dict(N("preset", "PRESET", 0, 383), nudge_pct=2),
     N("cutoff", "CUTOFF", d=72), N("res", "RESONANCE"), N("morph", "MORPH"), N("fenv", "ENV 1 AMT", d=40), N("att1", "ATTACK 1"), N("dec1", "DECAY 1", d=64), N("sus1", "SUSTAIN 1", d=64), N("rel1", "RELEASE 1"),
     N("att2", "ATTACK 2"), N("dec2", "DECAY 2", d=127), N("sus2", "SUSTAIN 2", d=127), N("rel2", "RELEASE 2"), N("vca", "VCA AMT", d=127), N("vol", "VOLUME", d=127),
     N("pw1", "VCO 1 PW", d=58), N("pw2", "VCO 2 PW", d=58), N("tune", "VCO 2 TUNE", 0, 15), N("detune", "VCO 2 DETUNE"), N("glide", "GLIDE"),
     N("lv1", "VCO 1 LEVEL", d=127), N("lv2", "VCO 2 LEVEL", d=127), N("rlv1", "RCO 1 LEVEL", d=127), N("rlv2", "RCO 2 LEVEL", d=127), N("noise", "NOISE LEVEL"), N("extin", "EXT IN LEVEL"),
     N("wave1", "RCO 1 WAVE", 0, 251, 2), N("wave2", "RCO 2 WAVE", 0, 251, 2), N("fine1", "RCO 1 FINE", -128, 127), N("fine2", "RCO 2 FINE", -128, 127), N("rfm", "RCO 1 TO 2 FM", 0, 250), N("start", "SAMPLE START", 0, 251), N("loop", "LOOP START", 0, 251), N("floop", "FINE LOOP", 0, 255)]
P += [N("pole%d" % i, "POLE %d" % i) for i in (1, 2, 3, 4)] + [N("key", "KEY TRACK", d=64), N("spd1", "LFO 1 SPEED", d=32), N("dly1", "LFO 1 DELAY"), N("spd2", "LFO 2 SPEED", d=32), N("dly2", "LFO 2 DELAY"), N("panlfo", "PAN LFO"), N("panst", "PAN STEREO", 0, 255)]
P += [N("amt%d" % i, "R%d AMOUNT" % i) for i in (1, 2, 3, 4)] + [N("camt%d" % i, "CTRL %d AMOUNT" % i, -128, 127) for i in (1, 2, 3, 4)] + [N("vamt%d" % i, "VELO %d AMOUNT" % i, -128, 127) for i in range(1, 9)]
P += [O("vw1", "VCO 1 WAVE", ["SAW", "PULSE"]), O("vw2", "VCO 2 WAVE", ["SAW", "PULSE"]), O("restart", "VCO 1 RESTART", OO), O("sync", "VCO 2 SYNC", OO), O("oct1", "VCO 1 OCTAVE", OC, 1), O("oct2", "VCO 2 OCTAVE", OC, 1),
      O("glon", "GLIDE ON", OO), O("pink", "PINK NOISE", OO, 1), O("keym", "KEY MODE", ["PO CYC", "PO FIX", "MO RTR", "MO LEG"]), O("glm", "GLIDE MODE", ["NORMAL", "FINGER", "AUTO", "GLISS"]), O("out", "OUTPUT", ["MIX"] + ["OUT %d" % i for i in range(1, 9)]),
      O("wbank", "WAVE BANK", ["B%d" % i for i in range(1, 9)]), O("roct1", "RCO 1 OCTAVE", RO, 1), O("roct2", "RCO 2 OCTAVE", RO, 1), N("lrng1", "RCO 1 LOOP", 0, 255), N("lrng2", "RCO 2 LOOP", 0, 255)]
P += [O("lp%d" % i, "POLE %d TYPE" % i, ["HP", "LP"], 1) for i in (1, 2, 3, 4)] + [O("slope", "FILTER MODE", ["2-POLE", "4-POLE"], 1), O("inv", "ENV 1 INVERT", OO)]
for i in (1, 2): P += [O("lw%d" % i, "LFO %d WAVE" % i, LW), O("lkey%d" % i, "LFO %d KEY" % i, OO), O("lfast%d" % i, "LFO %d FAST" % i, OO), O("lclk%d" % i, "LFO %d CLOCK" % i, OO)]
P += [O("clkdiv", "CLOCK DIVIDE", ["32TH", "16TH", "16T-3", "8TH", "8TH*", "4TH", "1/2", "1/1"]), N("arpdiv", "ARP DIVIDE", 0, 234)]
for i in (1, 2, 3, 4): P += [O("r%ds1" % i, "R%d SOURCE 1" % i, S1), O("r%ds2" % i, "R%d SOURCE 2" % i, S2), O("r%dmod" % i, "R%d MODIFIER" % i, MO), O("r%ddst" % i, "R%d DEST" % i, DS)]
for i in (1, 2, 3, 4): P += [N("csrc%d" % i, "CTRL %d SOURCE" % i, 0, 130), O("cdst%d" % i, "CTRL %d DEST" % i, CV), O("ccrv%d" % i, "CTRL %d CURVE" % i, CRV)]
for i in range(1, 9): P += [O("vdst%d" % i, "VELO %d DEST" % i, CV), O("vcrv%d" % i, "VELO %d CURVE" % i, CRV)]
IX = {p["key"]: i for i, p in enumerate(P)}
# ---- controls: page, id, type, label, key. Places are in layout/layout.txt
col = lambda i, n: int(28 + 1224 * (i + .5) / n + .5)
C = []; D = {}   # D: first places, used only when layout.txt has none
def add(pg, i, t, l, key, *at): C.append((pg, i, t, l, key)); D[pg, i] = at
def row(pg, ks, y, r):
    for n, (k, l) in enumerate(ks): add(pg, k, "knob", l, k, col(n, len(ks)) - r, y - r, 2 * r, 2 * r + 52)
mw = lambda s: int(len(s) * 18)
def pills(pg, x, y, ks, g=12):
    for (k, l) in ks: w = mw(l) + 76; add(pg, k.replace("=", "_"), "pill", l, k, x, y, w, 56); x += w + g
add("HOME", "init", "btn", "INIT", "", 744, 12, 116, 56); add("HOME", "audition", "pill", "AUDITION", "", 872, 12, 228, 56); add("HOME", "panic", "btn", "PANIC", "", 1112, 12, 140, 56)
add("HOME", "prev", "chev", "<", "", 20, 98, 72, 110); add("HOME", "next", "chev", ">", "", 360, 98, 72, 110); add("HOME", "amount", "slider", "AMOUNT", "", 590, 176, 200, 52)
add("HOME", "scope", "step", "", "@scope", 896, 102, 356, 60); add("HOME", "random", "btn1", "RANDOM", "", 896, 174, 200, 56); add("HOME", "undo", "btn", "UNDO", "", 1108, 174, 144, 56)
row("HOME", [("cutoff", "CUTOFF"), ("res", "RES"), ("morph", "MORPH"), ("fenv", "ENV 1"), ("att1", "ATTACK"), ("dec1", "DECAY"), ("rel2", "REL"), ("vol", "VOL")], 452, 66)
pills("VCO", 28, 132, [("vw1=0", "SAW"), ("vw1=1", "PULSE"), ("restart", "RESTART")]); pills("VCO", 658, 132, [("vw2=0", "SAW"), ("vw2=1", "PULSE"), ("sync", "SYNC")])
add("VCO", "oct1", "seg", "", "oct1", 164, 202, 440, 60); add("VCO", "oct2", "seg", "", "oct2", 794, 202, 440, 60)
row("VCO", [("pw1", "VCO1 PW"), ("pw2", "VCO2 PW"), ("tune", "V2 TUNE"), ("detune", "DETUNE"), ("glide", "GLIDE")], 420, 92)
pills("MIX", 28, 112, [("glon", "GLIDE"), ("pink", "PINK NOISE")]); add("MIX", "keym", "step", "KEY", "keym", 506, 120, 226, 60); add("MIX", "glm", "step", "GLIDE MODE", "glm", 760, 120, 234, 60); add("MIX", "out", "step", "OUTPUT", "out", 1022, 120, 230, 60)
row("MIX", [("lv1", "VCO 1"), ("lv2", "VCO 2"), ("rlv1", "RCO 1"), ("rlv2", "RCO 2"), ("noise", "NOISE"), ("extin", "EXT IN")], 376, 86)
add("RCO", "wbank", "seg", "", "wbank", 224, 84, 800, 60)
for i, x in ((1, 136), (2, 780)): add("RCO", "roct%d" % i, "step", "", "roct%d" % i, x, 156, 218, 60); add("RCO", "lrng%d" % i, "step", "", "lrng%d" % i, x + 232, 156, 240, 60)
row("RCO", [("wave1", "WAVE 1"), ("fine1", "FINE 1"), ("rlv1", "LEVEL 1"), ("wave2", "WAVE 2"), ("fine2", "FINE 2"), ("rlv2", "LEVEL 2")], 396, 86)
row("WAVE", [("rfm", "1>2 FM"), ("start", "START"), ("loop", "LOOP"), ("floop", "F.LOOP")], 440, 84)
row("FILTER", [("cutoff", "CUTOFF"), ("res", "RES"), ("morph", "MORPH"), ("fenv", "ENV 1"), ("key", "KEY")], 440, 84)
pills("POLES", 28, 106, [("lp%d" % i, "POLE %d LP" % i) for i in (1, 2, 3, 4)], 56); add("POLES", "slope", "seg", "", "slope", 130, 180, 640, 60); row("POLES", [("pole%d" % i, "POLE %d" % i) for i in (1, 2, 3, 4)], 406, 92)
add("ENV", "inv", "pill", "INVERT", "inv", 436, 86, 184, 56)
row("ENV", [("att1", "ATT 1"), ("dec1", "DEC 1"), ("sus1", "SUS 1"), ("rel1", "REL 1"), ("att2", "ATT 2"), ("dec2", "DEC 2"), ("sus2", "SUS 2"), ("rel2", "REL 2"), ("vca", "VCA")], 430, 60)
for i, x in ((1, 28), (2, 672)): add("LFO", "lw%d" % i, "seg", "", "lw%d" % i, x + 118, 76, 470, 56); pills("LFO", x, 140, [("lkey%d" % i, "KEY"), ("lfast%d" % i, "FAST"), ("lclk%d" % i, "CLK")], 10)
add("LFO", "clkdiv", "step", "", "clkdiv", 170, 214, 220, 60); add("LFO", "arpdiv", "step", "", "arpdiv", 814, 214, 220, 60)
row("LFO", [("spd1", "SPEED 1"), ("dly1", "DELAY 1"), ("spd2", "SPEED 2"), ("dly2", "DELAY 2"), ("panlfo", "PAN LFO"), ("panst", "PAN ST")], 424, 82)
for i in range(4): add("ROUTING", "card%d" % (i + 1), "card", str(i), "", 28 + i * 311, 88, 291, 128); add("ROUTING", ["src1", "src2", "mod", "dest"][i], "step", ["SOURCE 1", "SOURCE 2", "MODIFIER", "DEST"][i], "@r" + ["s1", "s2", "mod", "dst"][i], 28 + i * 311, 268, 291, 60)
row("ROUTING", [("amt%d" % i, "R%d AMT" % i) for i in (1, 2, 3, 4)], 454, 72)
for i in range(4):
    y = 122 + i * 125; n = str(i + 1); add("CTRL", "csrc" + n, "step", "", "csrc" + n, 150, y + 28, 270, 60); add("CTRL", "cdst" + n, "step", "", "cdst" + n, 440, y + 28, 310, 60); add("CTRL", "ccrv" + n, "step", "", "ccrv" + n, 772, y + 28, 230, 60); add("CTRL", "camt" + n, "knobv", "", "camt" + n, 1140, y + 8, 100, 100)
for i in range(8):
    x, y, n = 28 + i % 2 * 618, 86 + (i >> 1) * 133, str(i + 1); add("VELO", "vdst" + n, "step", "", "vdst" + n, x + 66, y + 30, 228, 60); add("VELO", "vcrv" + n, "step", "", "vcrv" + n, x + 304, y + 30, 158, 60); add("VELO", "vamt" + n, "knobv", "", "vamt" + n, x + 488, y + 10, 100, 100)
add("PATCHES", "mode", "seg", "", "@mode", 262, 12, 330, 56); add("PATCHES", "bank", "step", "", "@bank", 620, 8, 632, 56); add("PATCHES", "list", "list", "", "", 28, 80, 822, 540)
for k, l, x, y, w, t in (("load", "LOAD", 892, 258, 360, "btn1"), ("store", "STORE", 892, 346, 174, "btn"), ("revert", "REVERT", 1078, 346, 174, "btn"), ("import", "IMPORT", 892, 434, 174, "btn"), ("export", "EXPORT", 1078, 434, 174, "btn"), ("name", "NAME", 892, 522, 174, "btn"), ("init2", "INIT", 1078, 522, 174, "btn")): add("PATCHES", k, t, l, "", x, y, w, 72)
add("ROM", "rbank", "seg", "", "@rbank", 224, 84, 800, 60); add("ROM", "rwave", "step", "", "@rwave", 852, 148, 400, 72)
for k, l, x, y, w, t in (("play", "PLAY ON RCO 1", 852, 236, 400, "btn1"), ("free", "USE FREE WAVES", 852, 324, 400, "btn"), ("waveset", "LOAD WAVESET", 852, 440, 400, "btn"), ("wavin", "WAV IN", 852, 528, 194, "btn"), ("wavout", "EXPORT", 1058, 528, 194, "btn")): add("ROM", k, t, l, "", x, y, w, 72)
add("ROM", "wmode", "step", "", "@wmode", 28, 482, 390, 72); add("ROM", "wloop", "step", "", "@wloop", 446, 482, 390, 72)
add("ANALYZER", "hold", "btn", "HOLD", "", 864, 452, 186, 72); add("ANALYZER", "reset", "btn", "RESET", "", 1066, 452, 186, 72); add("ANALYZER", "fft", "step", "", "@fft", 864, 540, 388, 68)
for k, l, y, t in (("osfile", "CHOOSE OS FILE", 94, "btn1"), ("waveset2", "LOAD WAVESET", 206, "btn"), ("import2", "IMPORT PRESETS", 318, "btn"), ("reload", "RELOAD OS", 440, "btn")): add("SETUP", k, t, l, "", 852, y, 400, 72)
add("SETUP", "midich", "step", "", "@midich", 28, 468, 230, 60); add("SETUP", "model", "pill", "SHOWN", "", 620, 470, 166, 56)
# ---- the placement file
LF = J("layout", "layout.txt"); pos, pg = {}, None
if os.path.exists(LF):
    for l in open(LF):
        m = re.match(r"\[(.+)\]", l)
        if m: pg = m.group(1)
        m = re.match(r"(\w+) (-?\d+),(-?\d+),(\d+),(\d+)\s*$", l)
        if m: pos[pg, m.group(1)] = tuple(map(int, m.groups()[1:]))
for k, v in D.items(): pos.setdefault(k, v)
with open(LF, "w") as f:
    f.write("# SUNSIN: where every control sits on its page: id x,y,w,h in page pixels (1280 x 628). Change a line and build again: only that control moves.\n")
    for p in PAGES:
        f.write("\n[%s]\n" % p)
        for (q, i, *_ ) in C:
            if q == p: f.write("%s %d,%d,%d,%d\n" % ((i,) + tuple(pos[p, i])))
# ---- the MPC side
L = ["# SUNSIN: generated by tools/gen.py. MPC's own part of the pages: invisible knobs under the drawn ones", "label_scale=1.7", "theme_bg=060e04", "theme_panel=060e04", "theme_line=060e04", "theme_ink=ede6de", "theme_accent=a82012"]
Q = {p: [k[4] for k in C if k[0] == p and k[2] in ("knob", "knobv")] for p in PAGES}
Q["PATCHES"] = ["wheel"]; Q["ROM"] = ["wave1", "wave2"]; Q["ANALYZER"] = ["vol"]; Q["SETUP"] = ["vol"]
L += ["qlinks_track = " + ",".join(Q["HOME"]), ""]
for p in PAGES:
    L.append("[tab %s]" % p)
    for (q, i, t, l, key) in C:
        if q != p: continue
        x, y, w, h = pos[p, i]
        if t in ("knob", "knobv"): r = w // 2; L.append('knob cx=%d cy=%d r=%d ns=0 vs=0 bw=%d label="" key=%s when=view:Main' % (x + r, y + r + 86, r, 2 * r, key))
        if t in ("step", "seg", "list"): L.append('knob cx=%d cy=%d r=%d ns=0 vs=0 bw=%d label="" key=wheel when=view:Main' % (x + w // 2, y + h // 2 + 86, min(h // 2 - 2, 240), min(w, 960)))
    L += ['knob cx=500 cy=432 r=250 ns=0 vs=0 bw=960 label="" key=wheel when=view:List', 'qlinks "%s" = %s' % (p, ",".join(Q[p])), ""]
open(J("layout.conf"), "w").write("\n".join(L)); json.dump(dict(params=P), open(J("params.json"), "w"), indent=1)
json.dump(dict(name="SUNSIN", vendor="L'Cronx", uid="LcSS", version=int("%d%02d%02d" % tuple(map(int, VER.split(".")))), so="sunsin.so", params="params.json", layout="layout.conf", skin_post="tools/skin_post.py", tile="art/tile.png", programs=dict(param="preset"), targets=["aarch64"],
     defines=dict(SAMPLE_ACCURATE=1, HAS_SONG_POS=1, PARAM_TEXT_MAX=48, MODULE_SUBDIR='"data"')), open(J("vst.json"), "w"), indent=1)
# ---- the plugin side
q = lambda s: json.dumps(s, ensure_ascii=False)
G = ["// Generated by tools/gen.py: do not edit.", "pub const VERSION: &str = %s;" % q(VER), "pub const PAGES: [&str; %d] = %s;" % (len(PAGES), q(PAGES)), "#[derive(Clone, Copy, PartialEq, Eq, Debug)] #[allow(non_camel_case_types, dead_code)] #[repr(usize)] pub enum K { %s }" % ", ".join(p["key"] + ("_" if p["key"] == "loop" else "") for p in P),
     "pub const N: usize = %d;" % len(P), "pub struct Prm { pub key: &'static str, pub name: &'static str, pub min: i32, pub max: i32, pub def: i32, pub opts: &'static [&'static str] }", "pub static PRM: [Prm; N] = ["]
for p in P: o = p.get("options"); G.append("  Prm { key: %s, name: %s, min: %d, max: %d, def: %d, opts: &%s }," % (q(p["key"]), q(p["name"]), 0 if o else p["min"], len(o) - 1 if o else p["max"], p["default"], q(o or [])))
G += ["];", "#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum T { Knob, KnobV, Pill, Step, Seg, Btn, Btn1, Chev, Slider, Card, List }", "/// key: a parameter (n >= 0), one value of it (val >= 0), or something of the pages' own (own)",
      "pub struct Ctl { pub page: usize, pub id: &'static str, pub t: T, pub label: &'static str, pub n: i32, pub val: i32, pub own: &'static str, pub x: i32, pub y: i32, pub w: i32, pub h: i32 }", "pub static CTL: [Ctl; %d] = [" % len(C)]
TN = dict(knob="Knob", knobv="KnobV", pill="Pill", step="Step", seg="Seg", btn="Btn", btn1="Btn1", chev="Chev", slider="Slider", card="Card", list="List")
for (p, i, t, l, key) in C:
    own = key[1:] if key.startswith("@") else ""; k, _, v = ("" if own else key).partition("="); n = IX[k] if k else -1
    G.append("  Ctl { page: %d, id: %s, t: T::%s, label: %s, n: %d, val: %s, own: %s, x: %d, y: %d, w: %d, h: %d }," % ((PAGES.index(p), q(i), TN[t], q(l), n, v or "-1", q(own)) + tuple(pos[p, i])))
open(J("plugin", "src", "gen.rs"), "w").write("\n".join(G) + "\n];\n")
print("gen: %d controls, %d parameters" % (len(C), len(P)))
