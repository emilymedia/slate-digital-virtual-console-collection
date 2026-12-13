<h1 align="center">Slate Digital Virtual Console Collection - analog console saturation plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Slate Digital Virtual Console Collection - console emulation, preamp saturation, mixer modules, VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Slate Digital Virtual Console Collection on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://emilymedia.github.io/slate-digital-virtual-console-collection/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Slate Digital Virtual Console Collection

Slate Digital Virtual Console Collection is a plugin bundle from Slate Digital that emulates analog console preamp coloration. Two console modules, FG-401 and FG-116, run inside your DAW on Windows to add harmonic saturation and drive to tracked and mixed material.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB |
| GPU | Not required | Not required |
| Storage | 500 MB free for plugin files | 1 GB free on SSD |
| Host | VST3 or AAX-compatible DAW | Latest VST3 host build |

## Recipes

### Recipe 1: Insert a console module on a mix bus

Add console coloration to a summed bus without touching individual channels.

1. Open your DAW and select the mix bus track.
2. Open the plugin browser and load FG-401 or FG-116 from the Slate Digital folder.
3. Set the drive control to a low value and compare bypassed versus engaged.
4. Trim the output knob so the bus level matches the bypassed level.

**Gotcha:** Comparing loudness instead of tone will make the driven version seem better when it is only louder.

### Recipe 2: Print console saturation onto a stem

Freeze the console character into audio for a committed mix.

1. Insert the console module on the source track and dial in the drive amount.
2. Route the track output to a new stereo audio track rather than the master.
3. Arm the destination track, start playback, and record the full pass.
4. Mute the source plugin chain and A/B the printed stem against the original.

**Gotcha:** Printing at a different sample rate than the session resamples the stem and shifts the harmonic content.

### Recipe 3: Balance FG-401 against FG-116 on the same source
​
Pick the module that suits the material by direct comparison.

1. Duplicate the source track and insert FG-401 on one, FG-116 on the other.
2. Match both drive and output settings as closely as the controls allow.
3. Solo each track in turn and note which harmonic profile fits the source.
4. Delete the losing track and keep the chosen module.

**Gotcha:** Each module reacts differently to input level, so feed both the same gain before judging.

### Recipe 4: Dial drive without clipping the host

Push saturation while keeping the plugin output inside headroom.

1. Lower the track fader by 3 to 6 dB before the plugin.
2. Open the console module and raise the drive control to taste.
3. Watch the output meter in your DAW while the loudest section plays.
4. Pull back the plugin output trim until peaks sit below 0 dBFS.

**Gotcha:** Some hosts meter pre-fader, so a clean meter reading does not guarantee a clean post-fader signal.

### Recipe 5: Save a console preset as your starting point

Store a repeatable module setting for future sessions.

1. Load the console module and set drive, output, and any tone controls.
2. Open the plugin preset menu in the top bar of the interface.
3. Choose Save As, name the preset, and confirm the Slate Digital preset folder.
4. Reload the preset in a fresh session to verify it recalls correctly.

**Gotcha:** Presets saved under one module do not load into the other, so keep FG-401 and FG-116 settings separate.

### Recipe 6: Reduce latency while tracking through the console

Track with console coloration engaged without a distracting delay.

1. Open your DAW audio device settings and lower the buffer size to 128 samples or less.
2. Confirm the console module appears in the low-latency or tracking-compatible plugin list.
3. Arm a track and monitor through the plugin with headphones.
4. Raise the buffer back to 512 or 1024 samples for mixing once tracking ends.

**Gotcha:** Lowering the buffer shifts CPU load upward, so disable other heavy plugins while tracking.

## FAQ

### Does the Virtual Console Collection install as VST3 or only AAX?

The bundle installs the formats your Slate Digital installer offers for the Windows build, typically VST3 alongside AAX for Pro Tools. Check the plugin folder after install to confirm which formats landed.

### Can I run FG-401 and FG-116 on the same track at once?

Yes. Chain them in either order, but keep total drive modest because two stages of saturation compound quickly and can smear transients.

### Where does the Slate Digital installer place plugin files on Windows?

The standard VST3 location is the Common Files VST3 folder on your system drive. If your DAW scans a custom folder, point it there or copy the plugin after install.

### Does the console emulation change my session's sample rate?

No. The plugin runs at the host session rate and does not resample on its own. Mismatched rates only appear when you print or export at a different rate than you mixed at.

## Notes

Slate Digital and Virtual Console Collection are trademarks of Slate Digital. Windows is a trademark of Microsoft. Plugin formats, install paths, and module behavior follow the vendor's current release and may change between versions.

<!-- m:9c3c407b51 -->

