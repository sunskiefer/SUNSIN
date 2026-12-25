# SUNSIN user guide

SUNSIN is Sunbox, Zerosize Audio's emulation of the JoMoX SunSyn, on Gen 2 MPCs. Port by L'Cronx.

**Start here:** SUNSIN makes no sound until you give it the synth's own operating system (the "ROM"). That is one file, loaded once. Part 1 shows how.

1. [Load the OS (ROM)](#1-load-the-os-rom)
2. [Load the factory presets](#2-load-the-factory-presets)
3. [Load the factory waves](#3-load-the-factory-waves)
4. [The quick way: drop all files in one folder](#4-the-quick-way-drop-all-files-in-one-folder)
5. [Save your own presets](#5-save-your-own-presets)
6. [Bring in presets from other people](#6-bring-in-presets-from-other-people)
7. [Your own WAVs as waves](#7-your-own-wavs-as-waves)
8. [Back up and share](#8-back-up-and-share)
9. [The pages](#9-the-pages)
10. [If something goes wrong](#10-if-something-goes-wrong)

## What you need

| File | What it is | Needed? |
|---|---|---|
| `SUNOS_202.MID` | The SunSyn's operating system 2.02, the "ROM" | **Yes.** No sound without it |
| `Sun20FactPresets.mid` | JoMoX's 256 single sounds and 128 multis | No, but you want them |
| `SunSyn20FactWaves.zip` (or the `.mid` inside it) | JoMoX's wavetables | No. Without it SUNSIN uses free built-in waves, and factory sounds that use the wavetables sound different |

These files belong to JoMoX, so they are **not** in SUNSIN. Get them from the SunSyn page on JoMoX's website.

**File names don't matter.** SUNSIN looks inside the file. If your download ends in `.rtx` (`SUNOS_202.MID.rtx`), use it as it is. The waves can stay zipped.

Copy the files to an SD card, a USB drive, or the MPC's internal drive.

## 1. Load the OS (ROM)

1. Put SUNSIN on a track and open it.
2. Go to the **SETUP** page (the last tab).
3. Press **CHOOSE OS FILE**.
4. Pick the drive, then the folder. Press a row to open it, or turn the **data wheel** to move and press **OPEN**. **UP** goes back.
5. Choose `SUNOS_202.MID`.
6. Wait a second or two. OPERATING SYSTEM on the SETUP page changes to **RUNNING**.

SUNSIN keeps its own copy, so you can take the card or drive out. You never have to do this again, not for new tracks or new projects either.

## 2. Load the factory presets

1. On **SETUP**, press **IMPORT PRESETS** (or **IMPORT** on the PATCHES page).
2. Choose `Sun20FactPresets.mid`.
3. SETUP now counts 256 more singles and 128 multis.

To play them:

1. Go to **PATCHES**.
2. Press the arrows on the **bank** box at the top right until it shows `Sun20FactPresets`.
3. Press **SINGLE** or **MULTI** at the top.
4. Move through the list with the data wheel, or press a name.
5. Press **LOAD**.

## 3. Load the factory waves

1. On **SETUP**, press **LOAD WAVESET** (it is on the ROM page too).
2. Choose `SunSyn20FactWaves.zip`, or the `.mid` from inside it.
3. WAVES on the SETUP page changes to **YOUR OWN**.

To go back to the built-in free waves, press **USE FREE WAVES** on the ROM page. That removes the waveset, so load it again if you want it back.

## 4. The quick way: drop all files in one folder

If you copy files to the MPC from a computer, you can skip the buttons.

1. Find SUNSIN's folder. It is where the plugin was installed:
   - MPC OS 3.10.1 and later: `VST2 Plugins/L'Cronx - VST - SUNSIN/data/user/`
   - Before that: `Synths/L'Cronx - VST - SUNSIN/data/user/`
2. Put the OS, the presets and the waves in that `user` folder, all together.
3. Start the MPC, or load the project again.

SUNSIN finds each file, works out what it is, and imports it once.

What the `user` folder holds afterwards:

| Name | What it is |
|---|---|
| `os.mid` | Your OS |
| `waves.bin` | Your waves |
| `banks/` | Every preset bank, one `.syx` file each |
| `export/` | What you exported |
| `imported.txt` | The list of dropped files already taken in |

## 5. Save your own presets

1. Make a sound.
2. On **PATCHES**, press **NAME**, type a name (up to 12 characters) and press **DONE**.
3. Press **STORE**.
4. Choose:
   - **ADD TO MY PRESETS**: keeps it as a new preset.
   - **REPLACE ... IN ...**: writes over the preset that is loaded. This is only offered for banks you can change, not for SUNSIN's built-in bank.

There is no limit. When MY PRESETS holds 256 sounds, SUNSIN starts **MY PRESETS 2** by itself.

- **REVERT** goes back to the sound as it was stored.
- **INIT** starts from a plain sound.
- Multis can be loaded and played, but not stored. To store a sound, load a single first.
- Your MPC project also keeps the sound as you left it, stored or not.

## 6. Bring in presets from other people

SUNSIN reads SunSyn preset dumps as `.syx`, `.mid` or `.zip`: single sounds or whole banks.

- **With the buttons:** PATCHES or SETUP, **IMPORT**, choose the file. It becomes its own bank, named after the file.
- **By hand:** put the file in `data/user/` and start the MPC or reload the project.

To remove a bank, select it on PATCHES, press **EXPORT**, then **DELETE BANK**. It asks once more, and the deletion is for good. The built-in SUNSIN bank can't be deleted.

## 7. Your own WAVs as waves

1. Go to the **ROM** page.
2. Choose the wave bank (**B1** to **B8**) and the **WAVE** number to write over.
3. Set **WAV IMPORT**: **SINGLE CYCLE** makes one wave, **MULTI-PAGE** spreads a longer WAV over several waves in a row.
4. Set **PART OF THE WAV**: the **WHOLE FILE**, or **LOOP ONLY** if the WAV has loop points.
5. Press **WAV IN** and choose the WAV.
6. Press **PLAY ON RCO 1** to hear it in the current sound.

This writes over the waves at that place, and every preset that uses them changes. Press **EXPORT** first to keep a copy.

## 8. Back up and share

- **One sound:** PATCHES, **EXPORT**, **SAVE THIS SOUND AS .SYX**. It goes to `data/user/export/`.
- **A bank:** copy its file from `data/user/banks/`.
- **The waves:** ROM page, **EXPORT**. The file is `data/user/export/SUNSIN waves.bin`. Load it again with LOAD WAVESET.
- **Everything:** copy the whole `data/user` folder. The installer keeps this folder when you update SUNSIN.

Please don't share JoMoX's OS, presets or waves.

## 9. The pages

They follow the original's order. A page that didn't fit on the MPC's screen continues on the next tab.

| Page | What is on it |
|---|---|
| HOME | Preset, name, RANDOM and UNDO, the signal path, eight main knobs, PANIC |
| VCO | The two analog oscillators: waves, octave, pulse width, sync, glide |
| MIX | Levels of all sources, noise, key mode, output |
| RCO, WAVE | The two wavetable oscillators, their waves and loops |
| FILTER, POLES | The morphing 4-pole filter, and each pole on its own |
| ENV, LFO | Both envelopes, both LFOs, clock |
| ROUTING | Four modulation cards: pick R1 to R4, then sources, modifier and destination |
| CTRL, VELO | What MIDI controllers and velocity do |
| PATCHES | All presets |
| ROM | All waves |
| ANALYZER | Spectrum, scope, level |
| SETUP | OS, waves, presets, MIDI channel, credits |

**Boxes with arrows:** press the left or right side to step. After you press one, the data wheel turns it.
**Q-Links:** they turn the knobs of the page you are on.
**RANDOM** (HOME): SCOPE sets which part changes, AMOUNT how far. UNDO takes it back.

## 10. If something goes wrong

| What you see or hear | What to do |
|---|---|
| SUNSIN NEEDS THE SYNTH'S OS | Load `SUNOS_202.MID` (part 1) |
| THIS OS DOESN'T START | The file is damaged or another version. Download `SUNOS_202.MID` again |
| NOTHING FOR SUNSIN IN THIS FILE | Not a SunSyn file |
| A WAV GOES INTO A WAVE: USE THE ROM PAGE | WAVs are loaded on the ROM page, not with IMPORT |
| A dropped file isn't imported | It must be directly in `data/user/`, not in a folder inside it. A file already listed in `imported.txt` isn't read again: delete its line there |
| No sound, and SETUP says RUNNING | Check MIDI CH on SETUP (OMNI hears all), then VOL on HOME |
| Factory sounds seem wrong | Load the factory waves (part 3) |
| Notes hang | PANIC on HOME |
| Crackling | Play fewer notes, or use fewer SUNSIN tracks. One track can use two of the fast cores |
