# SUNSIN

**Sunbox, Zerosize Audio's emulation of the JoMoX SunSyn, running on Gen 2 MPCs.**

> **This is Zerosize Audio's instrument.** The emulation, the sound and the whole look are theirs: <https://github.com/zerosize-audio/sunbox>.
> L'Cronx made the MPC OS port. If you like it, thank them first.

> **Pre-release, untested on hardware.** 0.1.0 has only run in an ARM emulator. It is out for testers, and we are waiting to hear back from them. Expect faults.

![HOME](docs/img/01_HOME.png)

| | |
|---|---|
| **Version** | 0.1.0 pre-release, a port of Sunbox 0.1.7 |
| **Kind** | Instrument, VST2, 8 voices |
| **Runs on** | Gen 2 MPCs only (64-bit). Not the Akai Force or first-generation MPCs |
| **Tested** | **Untested on a real device**, waiting for testers. Checked in an ARM emulator only |
| **Licence** | MIT or Apache-2.0, the same as Sunbox |

## You need the synth's OS

SUNSIN runs the SunSyn's real operating system. It belongs to JoMoX and is not included. **Without it there is no sound.**

1. Get `SUNOS_202.MID`, `Sun20FactPresets.mid` and `SunSyn20FactWaves.zip` from the SunSyn page on JoMoX's website.
2. Copy them to an SD card, USB drive or the internal drive. Names ending in `.rtx` are fine.
3. In SUNSIN, open the **SETUP** page and press:
   - **CHOOSE OS FILE** and pick `SUNOS_202.MID`
   - **IMPORT PRESETS** and pick `Sun20FactPresets.mid`
   - **LOAD WAVESET** and pick `SunSyn20FactWaves.zip`

You do this once. The **[user guide](docs/USER_GUIDE.md)** goes through every step, including saving your own presets, importing other people's, and using your own WAVs.

## For testers

Please open an [issue](https://github.com/sunskiefer/SUNSIN/issues) with your MPC model and MPC OS version, and tell us:

1. Does the page show, and are all 16 page tabs there?
2. Do the OS, presets and waves load?
3. Do eight held notes play without crackling? What does SPEED on the SETUP page say?
4. Do the Q-Links, touch and the data wheel work on every page?
5. Does a saved project come back the same?

## The pages

| | |
|---|---|
| ![VCO](docs/img/02_VCO.png) | ![RCO](docs/img/04_RCO.png) |
| ![FILTER](docs/img/06_FILTER.png) | ![ENV](docs/img/08_ENV.png) |
| ![ROUTING](docs/img/10_ROUTING.png) | ![PATCHES](docs/img/13_PATCHES.png) |

All 16 are in [docs/img](docs/img).

## Presets

- **128 built in**, made for this port.
- **JoMoX's 256 singles and 128 multis**, from your own file.
- **Your own, without a limit.** STORE adds to MY PRESETS. Banks are plain SunSyn `.syx` dumps.

## Install

On **MPC OS 3.10.1 and later**, no script is needed:

1. On the MPC, turn on Preferences, Enhancements, **External Plugin Support**.
2. Unzip `SUNSIN-0.1.0-mpc-sdk.zip` and copy the folder `L'Cronx - VST - SUNSIN` into `VST2 Plugins` at the top of a drive. Create `VST2 Plugins` if it isn't there.
3. Restart the MPC and add SUNSIN to a plugin track.

For older 3.x versions and the scripted install:

- **`SUNSIN-0.1.0-mpc-aarch64.zip`** has `install.sh` and `uninstall.sh`. Its `INSTALL.md` has the steps, by script and by hand.

The installer keeps `data/user` (your OS, waves and presets). When you update by hand, copy the new folder over the old one; don't delete the old one first.

## What the port changes

- The original's one window is spread over 16 pages, in the original's order, with touch, Q-Links and the data wheel.
- The voices are calculated on two cores. In a test on eight presets, the result was sample for sample the same as on one.
- Added: the built-in bank, MY PRESETS, a folder browser and import by dropping files in a folder.
- The page is painted into MPC's own picture, so it also shows on late MPC OS versions.

The changed files are listed in [THIRD-PARTY.txt](THIRD-PARTY.txt).

## Build it

Rust 1.97 or later, Python 3 with Pillow, and `aarch64-linux-gnu-gcc` with glibc 2.39 or older: `./build.sh`, then `./release.sh`. Control positions are in `layout/layout.txt`.

## Credits

- **Zerosize Audio:** Sunbox, cb-spmp, exco, and the design
- **L'Cronx:** the MPC OS port and the built-in presets
- **open-mpc / sd88me and contributors:** the MPC plugin wrapper and release tools
- **Vercel and basement.studio:** the Geist typefaces

JoMoX, SunSyn, Akai and MPC are trademarks of their owners. This project is not affiliated with or endorsed by them.
