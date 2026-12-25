#!/usr/bin/env python3
"""SUNSIN's own 128 presets -> presets/sunsin.txt (name | what differs from the plain patch, keys as in params.json).
plugin/examples/mkbank.rs turns that into art/sunsin-bank.syx, the bank built into the plugin."""
import os
FAM = {
"BASS": "oct1=0 oct2=0 rlv1=0 rlv2=0", "LEAD": "rlv1=0 rlv2=0", "PAD": "att2=80 rel2=92 sus2=120", "KEYS": "dec2=90 sus2=20 rel2=40", "PLUCK": "att2=0 dec2=62 sus2=0 rel2=46",
"TABLE": "", "DRONE": "att2=60 rel2=100", "FX": "", "PERC": "att1=0 att2=0 sus1=0 sus2=0", "PLAY": ""}
SETS = """
[BASS]
Sub Croydon | lv2=0 cutoff=44 fenv=22 dec1=40 sus1=10 rel2=22
Rubber Sun | lv2=90 detune=8 cutoff=34 res=60 fenv=62 dec1=46 sus1=0 rel2=20
Acid Sol | lv2=0 cutoff=30 res=96 fenv=70 dec1=42 sus1=0 rel2=12 glon=1 glide=40 keym=3
Pulse Floor | vw1=1 vw2=1 pw1=40 pw2=80 detune=6 cutoff=42 fenv=40 dec1=50 sus1=20 rel2=20
Reese Dawn | detune=26 cutoff=46 fenv=10 sus1=127 rel2=28 r1s1=8 r1mod=1 r1dst=5 amt1=14 spd1=14
Dub Anchor | oct2=1 lv2=60 cutoff=38 fenv=30 dec1=54 sus1=30 rel2=34 vw1=1 pw1=64
Sync Bass | oct2=1 sync=1 tune=7 cutoff=50 fenv=50 dec1=44 sus1=16 rel2=16 r1s1=4 r1mod=1 r1dst=2 amt1=50
Growl Pit | res=40 cutoff=38 fenv=36 dec1=60 sus1=40 r1s2=2 r1mod=1 r1dst=5 amt1=60 rel2=20
Wood Bass | vw1=1 pw1=30 lv2=50 oct2=1 cutoff=36 fenv=58 dec1=34 sus1=0 dec2=84 sus2=0 rel2=24
Deep Square | vw1=1 lv2=0 pw1=64 cutoff=40 fenv=20 rel2=20
Fat Orbit | detune=14 cutoff=48 res=24 fenv=44 dec1=52 sus1=24 rel2=24 pink=1 noise=8
Hollow Pipe | lp3=0 res=50 cutoff=52 fenv=30 dec1=60 sus1=40 rel2=24
FM Knock | r1s2=1 r1mod=5 r1dst=1 amt1=70 oct2=1 lv2=0 cutoff=60 fenv=30 dec1=30 sus1=0 dec2=70 sus2=60 rel2=18
Moss Bass | lv1=100 lv2=80 detune=10 cutoff=32 res=70 fenv=48 att1=16 dec1=60 sus1=20 rel2=30
Night Bus | glon=1 glide=54 keym=3 detune=12 cutoff=40 res=30 fenv=34 dec1=58 sus1=30 rel2=26
Tar Pit | noise=20 cutoff=30 res=84 fenv=30 dec1=64 sus1=40 rel2=30
Wire Bass | vw1=1 pw1=22 detune=9 cutoff=44 res=46 fenv=50 dec1=48 sus1=10 rel2=18
Low Tide | lv2=70 detune=5 cutoff=36 fenv=20 att1=20 dec1=70 sus1=40 rel2=40
Moon Bass | lv2=0 cutoff=28 res=80 fenv=44 dec1=66 sus1=0 rel2=30 glon=1 glide=30
[LEAD]
Solar Lead | detune=12 cutoff=80 fenv=30 dec1=60 sus1=80 rel2=36 glon=1 glide=30
Sync Flare | sync=1 tune=5 oct2=2 cutoff=90 fenv=20 rel2=34 r1s1=4 r1mod=1 r1dst=2 amt1=70 dec1=74
Thin Air | vw1=1 pw1=20 vw2=1 pw2=100 cutoff=96 fenv=10 rel2=40 oct1=2 oct2=2
Whistle Ray | lv1=30 lv2=0 res=120 cutoff=66 fenv=6 key=127 rel2=50 att2=14
Brass Beam | detune=9 cutoff=52 fenv=62 att1=34 dec1=70 sus1=70 att2=12 rel2=34
Square One | vw1=1 pw1=64 lv2=0 cutoff=88 rel2=30 glon=1 glide=36 keym=2
Laser Moss | sync=1 tune=9 oct2=2 res=50 cutoff=70 fenv=60 dec1=58 sus1=30 rel2=36
Wobble Mono | keym=2 res=70 cutoff=54 r1s1=8 r1mod=1 r1dst=5 amt1=60 spd1=40 rel2=30
Fifth Sun | tune=7 detune=4 cutoff=84 fenv=30 dec1=66 sus1=60 rel2=40
Octave Kite | oct2=2 detune=8 cutoff=78 fenv=26 rel2=42 glon=1 glide=24
Pinhole | lp1=0 lp2=0 cutoff=70 res=60 fenv=20 rel2=36
Ring Runner | r1s1=1 r1mod=3 r1dst=7 amt1=90 lv1=40 lv2=40 tune=3 cutoff=90 rel2=36
Velvet Edge | cutoff=60 fenv=30 att1=20 dec1=80 sus1=60 detune=16 rel2=54
Hard Noon | noise=14 detune=20 res=30 cutoff=100 rel2=24
Cry Wolf | res=100 cutoff=50 fenv=54 att1=50 dec1=70 sus1=30 rel2=44 glon=1 glide=44
Paper Plane | vw1=1 pw1=50 r1s1=8 r1mod=1 r1dst=3 amt1=50 spd1=30 cutoff=90 rel2=44 oct1=2
Two Suns | tune=12 detune=6 cutoff=76 fenv=36 dec1=62 sus1=50 rel2=44
Solo Reed | vw1=1 pw1=30 lv2=0 cutoff=74 fenv=20 att2=18 rel2=30 r1s1=8 r1mod=1 r1dst=1 amt1=6 spd1=46 dly1=60
[PAD]
Evening Set | rlv1=70 rlv2=60 wave1=2 wave2=20 detune=14 cutoff=54 fenv=20 att1=84
Slow Tide | rlv1=0 rlv2=0 detune=18 cutoff=46 fenv=34 att1=100 dec1=100 sus1=50 panst=200
Glass Field | lv1=40 lv2=40 rlv1=110 rlv2=100 wave1=60 wave2=66 fine2=8 cutoff=80 fenv=10
Amber Room | rlv1=80 wave1=30 rlv2=0 detune=10 cutoff=44 res=40 fenv=26 att1=90 r1s1=8 r1mod=1 r1dst=5 amt1=20 spd1=8
Two Horizons | morph=64 lp2=0 res=40 cutoff=56 detune=12 rlv1=60 rlv2=60 fenv=16 att1=80
Choir Hint | lv1=0 lv2=0 rlv1=127 rlv2=120 wave1=90 wave2=92 fine2=6 cutoff=70 res=20 fenv=10 noise=6
Dust Halo | noise=30 res=70 cutoff=58 rlv1=50 rlv2=50 fenv=14 att1=96
Phase Lawn | vw1=1 vw2=1 r1s1=8 r1mod=1 r1dst=3 amt1=50 r2s2=8 r2mod=1 r2dst=4 amt2=50 spd1=12 spd2=9 cutoff=66 rlv1=0 rlv2=0
Warm Static | detune=22 cutoff=50 rlv1=40 rlv2=40 noise=16 fenv=20 att1=70
North Light | oct1=2 oct2=2 rlv1=60 rlv2=60 wave1=10 wave2=14 cutoff=72 fenv=8 detune=9
Low Clouds | oct1=0 rlv1=50 rlv2=30 cutoff=40 fenv=24 att1=104 dec1=110
Silk Road | rlv1=90 rlv2=90 wave1=40 wave2=44 fine1=-5 fine2=5 lv1=60 lv2=60 cutoff=64 fenv=18 panst=220
Far Station | lp1=0 res=60 cutoff=62 noise=22 rlv1=70 wave1=120 rlv2=0 fenv=20 att1=90
Bloom | cutoff=24 fenv=90 att1=108 dec1=100 sus1=80 detune=12 rlv1=40 rlv2=40
Iron Sky | r1s1=1 r1mod=3 r1dst=7 amt1=50 tune=5 cutoff=60 rlv1=0 rlv2=60 fenv=20
Held Breath | lv1=70 lv2=70 noise=26 pink=0 res=80 cutoff=70 key=100 fenv=6 rlv1=0 rlv2=0
Copper Pad | detune=16 cutoff=48 res=20 fenv=28 att1=70 rlv1=30 rlv2=0 wave1=12
Slow Glass | lv1=30 lv2=0 rlv1=110 rlv2=90 wbank=5 wave1=4 wave2=9 fine2=6 cutoff=70
Brass Choir | att2=20 rel2=50 rlv1=0 rlv2=0 detune=12 cutoff=46 fenv=66 att1=40 dec1=80 sus1=70
[KEYS]
Sun Piano | rlv1=100 rlv2=80 wave1=4 wave2=8 lv1=60 lv2=0 cutoff=70 fenv=30 dec1=70 sus1=10
Tine Tone | lv1=0 lv2=0 rlv1=127 rlv2=70 wave1=0 wave2=0 roct2=2 rfm=40 cutoff=84 fenv=20 dec1=60 sus1=0
Clav Snap | vw1=1 pw1=18 vw2=1 pw2=24 rlv1=0 rlv2=0 cutoff=60 res=40 fenv=60 dec1=40 sus1=0 rel2=16
Organ Flat | sus2=127 dec2=127 rel2=14 rlv1=110 rlv2=100 wave1=128 wave2=132 lv1=40 lv2=40 oct2=2 cutoff=90
Toy Keys | oct1=3 vw1=1 pw1=64 lv2=0 rlv1=60 rlv2=0 wave1=3 cutoff=90 dec2=70 sus2=0
Dusty Keys | lv1=0 lv2=0 rlv1=120 rlv2=60 wave1=1 wave2=0 roct2=2 cutoff=62 fenv=20 dec1=56 sus1=0 noise=4
Harpsi Ray | vw1=1 pw1=12 oct2=2 rlv1=70 rlv2=0 wave1=2 cutoff=100 dec2=76 sus2=0 rel2=22
Night Keys | rlv1=80 rlv2=80 wave1=24 wave2=28 detune=10 cutoff=50 fenv=40 dec1=64 sus1=16 rel2=50
Reed Glow | lv1=0 lv2=30 rlv1=120 rlv2=0 wave1=3 cutoff=56 res=30 fenv=40 dec1=50 sus1=20 r1s1=8 r1mod=1 r1dst=8 amt1=30 spd1=44
Ice Keys | rlv1=110 rlv2=110 wave1=162 wave2=166 fine2=9 lv1=0 lv2=0 cutoff=96 dec2=84 sus2=0 rel2=60
Stab Memory | detune=14 rlv1=0 rlv2=0 tune=7 cutoff=56 res=30 fenv=56 dec1=44 sus1=0 dec2=60 sus2=0 rel2=44
Chord Dub | tune=5 detune=6 cutoff=48 res=50 fenv=50 dec1=48 sus1=0 dec2=66 sus2=0 rel2=62 rlv1=40 rlv2=0
Rain Organ | sus2=127 dec2=127 rel2=30 vw1=1 pw1=64 vw2=1 pw2=64 oct2=2 rlv1=60 rlv2=0 wave1=0 cutoff=80 panst=200
[PLUCK]
Pluck Ray | rlv1=0 rlv2=0 cutoff=36 res=40 fenv=80 dec1=36 sus1=0
Kalimba Sun | lv1=0 lv2=0 rlv1=127 rlv2=80 wave1=0 wave2=1 roct2=2 cutoff=80 fenv=20 dec1=30 sus1=0
Bell Orbit | lv1=0 lv2=0 rlv1=120 rlv2=100 wave1=66 wave2=68 rfm=60 roct2=2 cutoff=110 dec2=96 rel2=90
Drip | res=110 cutoff=40 fenv=70 dec1=22 sus1=0 lv1=40 lv2=0 rlv1=0 rlv2=0 dec2=40
Koto Line | vw1=1 pw1=14 lv2=0 rlv1=60 rlv2=0 wave1=70 cutoff=74 fenv=40 dec1=40 sus1=0 dec2=70
Mallet Glow | lv1=50 lv2=0 vw1=1 rlv1=100 rlv2=0 wave1=0 roct1=2 cutoff=60 fenv=40 dec1=28 sus1=0
Chime Rain | lv1=0 lv2=0 rlv1=127 rlv2=127 wave1=165 wave2=170 roct1=2 roct2=2 fine2=12 cutoff=120 dec2=100 rel2=96
Snap String | noise=20 cutoff=50 res=60 fenv=70 dec1=26 sus1=0 rlv1=0 rlv2=0 dec2=58
Metal Leaf | r1s1=1 r1mod=3 r1dst=1 amt1=60 tune=6 cutoff=90 rlv1=0 rlv2=0 dec2=72
Seq Pearl | vw1=1 pw1=50 rlv1=0 rlv2=0 lv2=60 oct2=2 cutoff=44 res=70 fenv=60 dec1=32 sus1=0 dec2=48 rel2=24
Tiny Gong | r1s2=1 r1mod=1 r1dst=1 amt1=80 tune=6 lv2=0 rlv1=0 rlv2=0 cutoff=86 dec2=104 rel2=100
Marimba Dub | lv1=70 lv2=0 rlv1=80 wave1=0 rlv2=0 cutoff=46 fenv=46 dec1=30 sus1=0
Wind Harp | noise=14 res=112 key=127 cutoff=66 fenv=20 lv1=20 lv2=20 rlv1=0 rlv2=0 dec2=96 rel2=90
[TABLE]
Wave Walker | lv1=0 lv2=0 rlv1=120 rlv2=110 wave1=20 wave2=60 lrng1=16 lrng2=16 cutoff=90 rel2=50
Formant One | lv1=0 lv2=0 wbank=1 wave1=40 wave2=44 fine2=5 cutoff=84 rel2=44
Metal Bank | lv1=0 lv2=0 wbank=2 wave1=30 wave2=90 rfm=30 cutoff=96 rel2=44
Hard Table | wbank=3 wave1=10 wave2=50 lv1=60 lv2=0 cutoff=80 fenv=30 rel2=36
Reed Table | lv1=0 lv2=0 wbank=4 wave1=20 wave2=24 cutoff=78 att2=16 rel2=36
Bell Table | lv1=0 lv2=0 wbank=5 wave1=12 wave2=80 roct2=2 dec2=100 sus2=0 rel2=90 cutoff=110
Grit Table | wbank=6 wave1=70 wave2=72 lv1=0 lv2=0 res=40 cutoff=70 fenv=40 dec1=60 sus1=30 rel2=30
Spectral Pad | lv1=0 lv2=0 wbank=7 wave1=8 wave2=16 fine2=7 att2=84 rel2=96 cutoff=76
FM Pair | lv1=0 lv2=0 rlv1=0 rlv2=127 wave1=0 wave2=0 rfm=90 cutoff=100 dec2=100 sus2=70 rel2=50
Table Bass | oct1=0 lv1=70 lv2=0 wbank=6 wave1=5 wave2=5 roct1=0 roct2=0 cutoff=50 fenv=40 dec1=50 sus1=20 rel2=20
Vox Drift | lv1=0 lv2=0 wbank=1 wave1=100 wave2=104 r1s1=8 r1mod=1 r1dst=5 amt1=30 spd1=16 att2=60 rel2=80 cutoff=70
Digital Sun | wbank=6 wave1=120 wave2=128 lv1=30 lv2=30 cutoff=86 fenv=26 dec1=66 sus1=50 rel2=46
[DRONE]
Drone Engine | oct1=0 oct2=0 detune=30 rlv1=80 rlv2=80 wave1=60 wave2=61 roct1=0 roct2=0 r1s1=8 r1mod=1 r1dst=5 amt1=40 spd1=4 cutoff=44 res=60
Tectonic | oct1=0 oct2=0 noise=40 res=90 cutoff=30 r1s1=8 r1mod=1 r1dst=5 amt1=30 spd1=3 rlv1=0 rlv2=0
Solar Wind | lv1=0 lv2=0 rlv1=0 rlv2=0 noise=127 res=96 cutoff=64 r1s1=8 r1mod=1 r1dst=5 amt1=60 spd1=10
Reactor | sync=1 tune=4 r1s1=8 r1mod=1 r1dst=2 amt1=70 spd1=6 r2s2=8 r2mod=1 r2dst=5 amt2=40 spd2=11 cutoff=60 rlv1=0 rlv2=0
Deep Signal | oct1=0 lv2=0 r1s1=8 r1mod=8 r1dst=1 amt1=40 spd1=20 spd2=7 cutoff=50 res=50 rlv1=0 rlv2=0
Sea of Glass | lv1=0 lv2=0 wave1=162 wave2=200 fine2=20 r1s1=8 r1mod=1 r1dst=5 amt1=30 spd1=7 cutoff=80 panst=255
Rust Choir | wbank=2 wave1=100 wave2=101 fine2=-9 oct1=0 detune=20 cutoff=54 res=30 noise=10
[FX]
Random Lamp | r1s1=8 r1mod=1 r1dst=5 amt1=100 spd1=70 lw1=4 res=80 cutoff=60 rlv1=0 rlv2=0 rel2=40
Siren Call | r1s1=8 r1mod=1 r1dst=1 amt1=60 spd1=24 lw1=2 cutoff=90 rlv1=0 rlv2=0 lv2=0 rel2=40
Zap Gun | r1s1=4 r1mod=1 r1dst=1 amt1=127 dec1=36 sus1=0 dec2=50 sus2=0 lv2=0 rlv1=0 rlv2=0 cutoff=110 rel2=30
Fall Down | r1s1=4 r1mod=1 r1dst=1 amt1=100 r2s1=4 r2mod=1 r2dst=2 amt2=100 dec1=100 sus1=0 rel2=90 cutoff=90
Bubble Lab | r1s1=8 r1mod=1 r1dst=5 amt1=90 spd1=90 lw1=4 res=112 cutoff=56 lv1=30 lv2=0 rlv1=0 rlv2=0 rel2=30
Broken Radio | noise=50 wbank=6 wave1=200 wave2=230 rfm=120 lv1=0 lv2=0 lp1=0 res=40 cutoff=80 rel2=20
Chopper | r1s1=8 r1mod=1 r1dst=8 amt1=110 spd1=80 lw1=3 noise=40 oct1=0 cutoff=60 rel2=30
Alarm Clock | r1s1=8 r1mod=1 r1dst=1 amt1=40 spd1=70 lw1=3 vw1=1 oct1=2 lv2=0 rlv1=0 rlv2=0 cutoff=110 rel2=14
Dub Siren | r1s1=8 r1mod=1 r1dst=1 amt1=90 spd1=12 lw1=1 vw1=1 pw1=64 lv2=0 rlv1=0 rlv2=0 cutoff=84 res=40 rel2=70
[PERC]
Sun Kick | oct1=0 lv2=0 rlv1=0 rlv2=0 cutoff=50 fenv=30 dec1=26 dec2=56 rel2=40 r1s1=4 r1mod=1 r1dst=1 amt1=110
Snare Dust | noise=110 pink=0 lv1=50 lv2=0 rlv1=0 rlv2=0 cutoff=90 dec1=24 dec2=42 rel2=30 r1s1=4 r1mod=1 r1dst=1 amt1=50
Hat Spark | noise=127 pink=0 lv1=0 lv2=0 rlv1=0 rlv2=0 lp1=0 lp2=0 lp3=0 lp4=0 cutoff=110 fenv=0 dec2=26 rel2=16
Open Spark | noise=127 pink=0 lv1=0 lv2=0 rlv1=0 rlv2=0 lp1=0 lp2=0 lp3=0 lp4=0 cutoff=104 fenv=0 dec2=66 rel2=50
Tom Orbit | lv2=0 rlv1=0 rlv2=0 cutoff=60 dec1=34 dec2=60 rel2=46 r1s1=4 r1mod=1 r1dst=1 amt1=70 noise=10
Click Stone | res=100 lv1=40 lv2=0 rlv1=0 rlv2=0 cutoff=80 fenv=40 dec1=12 dec2=26 rel2=14
Clap Cloud | noise=127 pink=0 lv1=0 lv2=0 rlv1=0 rlv2=0 lp1=0 lp2=0 res=50 cutoff=74 fenv=10 dec2=46 rel2=44
Metal Hit | r1s2=1 r1mod=1 r1dst=1 amt1=110 tune=11 lv2=0 rlv1=60 rlv2=60 wbank=2 wave1=30 wave2=31 cutoff=100 dec2=54 rel2=50
[PLAY]
Wheel Opens | csrc1=1 cdst1=19 camt1=60 detune=12 cutoff=50 fenv=20 rel2=40 rlv1=0 rlv2=0
Press Vibe | csrc1=128 cdst1=27 camt1=60 r1s1=8 r1mod=1 r1dst=1 amt1=0 spd1=50 cutoff=80 rel2=40 rlv1=0 rlv2=0
Touch Filter | vdst1=19 vamt1=50 vdst2=26 vamt2=30 cutoff=44 res=30 fenv=30 dec1=54 sus1=30 rel2=30 rlv1=0 rlv2=0
Touch Pluck | vdst1=24 vamt1=60 vdst2=12 vamt2=-20 cutoff=40 fenv=30 dec1=44 sus1=0 dec2=70 sus2=0 rel2=40 rlv1=40 rlv2=0
Morph Wheel | csrc1=1 cdst1=25 camt1=50 csrc2=1 cdst2=20 camt2=40 lp2=0 cutoff=54 res=20 rel2=50 rlv1=60 rlv2=0
Glide Duo | glon=1 glide=60 glm=1 detune=8 cutoff=70 fenv=30 rel2=40 rlv1=0 rlv2=0
Clean Start | restart=1 lv2=0 rlv1=0 rlv2=0 cutoff=100 fenv=0 rel2=10
Soft Reply | csrc1=128 cdst1=19 camt1=50 detune=7 cutoff=46 fenv=24 att2=24 rel2=54 rlv1=50 rlv2=0 wave1=6
Stereo Eight | panst=255 detune=10 cutoff=74 fenv=24 rel2=60 rlv1=30 rlv2=30
Init SUNSIN |
"""
out, fam = [], ""
for l in SETS.strip().splitlines():
    if l.startswith("["): fam = FAM[l[1:-1]]; continue
    n, s = (x.strip() for x in l.split("|"))
    assert len(n) <= 12, n
    d = {}
    for kv in (fam + " " + s).split(): k, v = kv.split("="); d[k] = v
    if n.startswith("Init"): d = {}
    # levels, from measuring (plugin/examples/levels.rs): basses open a little more, the loudest come down
    if fam is FAM["BASS"] and "cutoff" in d: d["cutoff"] = str(min(127, int(d["cutoff"]) + 9))
    if n in ("Acid Sol", "Paper Plane", "Two Suns", "Solo Reed", "Cry Wolf", "Rain Organ", "Reactor", "Rust Choir", "Fall Down", "Random Lamp"): d["vca"] = "96"
    # an element's destination switches it on, so it goes last
    ks = sorted(d, key=lambda k: (k.startswith("r") and k.endswith("dst"), 0))
    out.append("%s | %s" % (n, " ".join("%s=%s" % (k, d[k]) for k in ks)))
assert len({o.split("|")[0] for o in out}) == len(out)
print(len(out), "presets"); assert len(out) == 128
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); os.makedirs(R + "/presets", exist_ok=True)
open(R + "/presets/sunsin.txt", "w").write("# generated by tools/bank.py\n" + "\n".join(out) + "\n")
