# RX 6000 · PortWatch Lab 1 (stable 5 with the Lab's test settings)
**Pre-release** for the PortWatch Lab's test method: the code of [stable 5](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.5), unchanged, with the settings the Lab asks for. For everyday play on a 21:9 screen, take stable 5.

### Settings for the Lab
- **Output 3840x2160** (`resolution` in `settings.ini`). On a smaller screen, first turn on Virtual Super Resolution in AMD Software and set Windows to 3840x2160, as the Lab's method asks.
- **FSR in Quality mode**: 2560x1440 rendered, the console's render size.
- **No frame generation** (`frame_generation = off` in `settings.ini`, `xess_fg = off` in `options.ini`): every frame counted is one the card renders.
- Everything else is stable 5's: the game's effects at or below the console's (Series X) values, as listed below, the 60 FPS cap, `pipeline_wait = 8`, and the game's anti-aliasing kept under FSR.

### Measurements
Not measured yet with these settings. For reference, on the same PC (RX 6900 XT, Ryzen 9 5900X):
- larp-amd 4.6.1 with its own defaults, under the same method: 22.6 FPS on average and 10.3 FPS for the 1% lows, over 11.8 minutes in the world;
- stable 5 at 3440x1440 (2288x960 rendered): 29.9 FPS rendered in median over 18 minutes.

### Known issues
- Changing the upscaler mode in F10 during a session gives memory errors in the log and freezes of 1 to 3 seconds ([larp-amd #717](https://github.com/iceboerg00/larp-amd/issues/717)): change it, then restart the game.
- Flying over the sea, large areas of the water once showed coloured blocks. The cause is not known yet.

### Install
1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`.
3. Copy the content of the ZIP over the folder. Keep `resolution = 3840x2160` for the Lab's method; `language` in `settings.ini` sets larp's menus.
4. Coming from stable 4 or 5, the shaders are not rebuilt: the translator is stable 5's. Coming from an older version, all shaders are rebuilt at the first launch, 20 to 40 minutes on the title screen (about 18 minutes with a Ryzen 9 5900X).
