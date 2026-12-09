# RX 6000 · 21:9 · stable 3 (larp-amd 4.6.1 + 11 LarpCity PRs, DPI aware, textures kept rising at speed)
**Stable** version of larp-amd 4.6.1 for Radeon RX 6000 cards and 21:9 screens.

> Played on an RX 6900 XT at 3440x1440: the code of test 3 and of this version, without its last patch, for two sessions without a crash. That last patch, textures kept rising at speed, is new and not played yet: it switches back live in F10 (Picture page, Textures lowered at speed: on).

### New since stable 2
- Same code. The supplied `settings.ini` sets larp's menus in English (`language = en`) instead of French. Change it to your language if you like; the game's own language does not come from this file.

### What changes compared to larp-amd 4.6.1
**larp-amd pull requests not merged into 4.6.1 yet**
- [#832](https://github.com/iceboerg00/larp-amd/pull/832), [#834](https://github.com/iceboerg00/larp-amd/pull/834), [#835](https://github.com/iceboerg00/larp-amd/pull/835) (oopsmishap): fewer waits between the card's queues, geometry sent in one block, residency priorities in the card's memory, CPU optimisations taken from LarpCity.
- [#833](https://github.com/iceboerg00/larp-amd/pull/833) (oopsmishap, TibixDev, SteamEngineAmur) and [#911](https://github.com/iceboerg00/larp-amd/pull/911) (mahhnameisjeff): faster translated shaders, above all the shadow one.
- [#661](https://github.com/iceboerg00/larp-amd/pull/661) (addi1000): native ultrawide output and HUD placement at the screen edges.
- [#720](https://github.com/iceboerg00/larp-amd/pull/720) and [#444](https://github.com/iceboerg00/larp-amd/pull/444) (TibixDev): no more blue outlines on water at night, no more stale textures after a renderer reset.
- [#873](https://github.com/iceboerg00/larp-amd/pull/873) (shadow9owo): capped ray tracing loops and guards against card hangs.
- [#134](https://github.com/iceboerg00/larp-amd/pull/134) (SleepyYui): the game's archives are read in parallel, so HD quality arrives sooner.

**[LarpCity](https://github.com/larpcity/larp) pull requests ported into larp-amd's code**
- [#3900](https://github.com/larpcity/larp/pull/3900), [#2253](https://github.com/larpcity/larp/pull/2253), [#3570](https://github.com/larpcity/larp/pull/3570): the card waits less for its data (only changed buffer parts sent again, copies before texture work, submissions coalesced).
- [#4448](https://github.com/larpcity/larp/pull/4448), [#4969](https://github.com/larpcity/larp/pull/4969), [#3092](https://github.com/larpcity/larp/pull/3092), [#4258](https://github.com/larpcity/larp/pull/4258), [#4014](https://github.com/larpcity/larp/pull/4014): faster HD textures, fewer hitches.
- [#710](https://github.com/larpcity/larp/pull/710), [#3958](https://github.com/larpcity/larp/pull/3958): no more dark squares in the sun's shadows, fixed denoising of ray-traced local light shadows.
- [#4784](https://github.com/larpcity/larp/pull/4784), [#3953](https://github.com/larpcity/larp/pull/3953): F10 switches for the depth of field, vignette, film grain and lens flares.

**Own patches**
- **Textures kept rising at speed** (new): see below.
- **DPI awareness**: see below.
- **Anisotropic filtering raised to 16x**: every anisotropic filter of the game uses at least 16 samples, against mostly 4x in larp-amd. The ground and roads stay sharper in the distance.
- **Object detail distance hold** (`lod_scale`, taken from LarpCity): the game resets this distance to 1 when it starts; the patch puts the chosen value back, here 1.5.
- **Launcher keys** in `options.ini`: `upscaler_scale` (fine render scale), `anisotropy`, `card_times` (card time per part of the frame, in the log) and `virtual_hud`.

**Settings files**: `options.ini` and `settings.ini` ready to copy. Balanced render under FSR (0.58 instead of 0.5) with sharpening, XeSS 2x frame generation, 60 FPS cap, objects and textures detailed further away, textures kept rising at speed, depth of field, motion blur, vignette and film grain off, some heavy shadows and effects lowered for FPS. Every difference from larp-amd is listed below, setting by setting.

### New since stable 1
- **Textures kept rising at speed** (`texture_speed_drop = off`): while the camera moves fast, the game stops raising textures to finer levels and lowers the ones on their way up, so things stay blurry until you slow down. This version holds the game's speed threshold far above any speed, so HD keeps arriving while driving or flying. The streaming memory budget is not touched. Not played yet; `on` in F10 puts the game's behaviour back at once.
- **Sharp window at any display scale**: larp.exe now tells Windows that it handles the display scale itself. Before, at a scale other than 100%, Windows scaled the game's window: a little softer picture, and a one-pixel bar at the right edge of a 3440x1440 screen at 125%.
- **From the test versions**: larp-amd #134 and #911, the 11 LarpCity pull requests, 16x anisotropy for the shaders' own filters, the F10 screen effect switches, the balanced render (0.58), the sun's shadows at the console's values, the object detail distance at 1.5.
- **No more hidden cursor with a gamepad**: that patch of stable 1 is gone.
- **Releases are built by GitHub Actions** from the tag's code, with the same Rust version and shader compiler (DXC 1.9.2602) as the tested build.

### Known issues
- With `hud_placement = screen edges`, a dark rectangle can show above the map: the blurred backdrop of some HUD items (the vehicle's name) stays where a 16:9 HUD would put it, while their text moves to the edge (#661).
- In cutscenes on a 21:9 screen, the interface's black bars only cover the middle 16:9 part, above the picture's own thinner bars (LarpCity #1266; fixes proposed there: #2668, #3108).
- Flying over the sea, large areas of the water once showed coloured blocks. The cause is not known yet.

### Install
1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`.
3. Copy the content of the ZIP over the folder, then adapt `resolution` and `language` in `settings.ini`.
4. Coming from larp-amd 4.6.1 or from stable 1, all shaders are rebuilt at the first launch: 20 to 40 minutes on the title screen. Coming from a test version, nothing is rebuilt.

### Measurements (RX 6900 XT, 3440x1440)
One 26-minute session with this code, before the textures-at-speed patch, 7,000 objects drawn per frame in median: 30.9 FPS rendered at equal load (7,000 objects per frame), 30.6 median FPS (lowest tenth 23.2), about 61 FPS shown with XeSS 2x. Eight short freezes over a tenth of a second, none over half a second. larp-amd 4.6.1: 25.2 FPS at equal load.
