# RX 6000 · 21:9 · test 3 (larp-amd 4.6.1 + 11 LarpCity PRs)
**Test** version of larp-amd 4.6.1 for Radeon RX 6000 cards and 21:9 screens: the stable version, plus new things to try.

> **Test version**: played for one session so far, which felt more stable than test 2. The stable version is [amd-4.6.1-stable.1](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.1).

### What changes compared to larp-amd 4.6.1
**larp-amd pull requests not merged into 4.6.1 yet**
- [#832](https://github.com/iceboerg00/larp-amd/pull/832), [#834](https://github.com/iceboerg00/larp-amd/pull/834), [#835](https://github.com/iceboerg00/larp-amd/pull/835) (oopsmishap): fewer waits between the card's queues, geometry sent in one block, residency priorities in the card's memory, CPU optimisations taken from LarpCity.
- [#833](https://github.com/iceboerg00/larp-amd/pull/833) (oopsmishap, TibixDev, SteamEngineAmur) and [#911](https://github.com/iceboerg00/larp-amd/pull/911) (mahhnameisjeff): faster translated shaders, above all the shadow one.
- [#661](https://github.com/iceboerg00/larp-amd/pull/661) (addi1000): native ultrawide output and HUD placement at the screen edges.
- [#720](https://github.com/iceboerg00/larp-amd/pull/720) and [#444](https://github.com/iceboerg00/larp-amd/pull/444) (TibixDev): no more blue outlines on water at night, no more stale textures after a renderer reset.
- [#873](https://github.com/iceboerg00/larp-amd/pull/873) (shadow9owo): capped ray tracing loops and guards against card hangs.
- [#134](https://github.com/iceboerg00/larp-amd/pull/134) (SleepyYui): the game's archives are read in parallel, so HD quality arrives sooner.

**[LarpCity](https://github.com/larpcity/larp) pull requests ported into larp-amd's code**: #3900, #2253, #3570, #4448, #4969, #3092, #4258, #4014, #710, #3958, #4784 and #3953, detailed below.

**Own patches**
- **Anisotropic filtering raised to 16x**: every anisotropic filter of the game uses at least 16 samples, against mostly 4x in larp-amd. The ground and roads stay sharper in the distance.
- **Object detail distance hold** (`lod_scale`, taken from LarpCity): the game resets this distance to 1 when it starts; the patch puts the chosen value back, here 1.5.
- **Launcher keys** in `options.ini`: `upscaler_scale` (fine render scale), `anisotropy`, `card_times` (card time per part of the frame, in the log) and `virtual_hud`.

**Settings files**: `options.ini` and `settings.ini` ready to copy. Balanced render under FSR (0.58 instead of 0.5) with sharpening, XeSS 2x frame generation, 60 FPS cap, objects and textures detailed further away, depth of field, motion blur, vignette and film grain off, some heavy shadows and effects lowered for FPS. Every difference from larp-amd is listed below, setting by setting.

### New since test 2
- **The card waits less for its data**: only the changed parts of buffers are sent again (#3900), copies start before texture work (#2253), and consecutive submissions are coalesced (#3570).
- **Faster HD textures, fewer hitches**: mip levels are read outside the lock, and faster (#4448, #4969), their textures are made ahead (#3092), detiling runs on 1 to 4 threads (#4258), and urgent reads keep their priority (#4014).
- **Shadows**: no more dark squares in the sun's shadows (#710). The denoising of ray-traced local light shadows is fixed (#3958), which matters from `rt_local_shadows = medium` up.
- **16x anisotropic filtering for the whole game**: the filters declared in the code of the shaders (about 1,000, mostly 4x) are now raised too.
- **New F10 switches**: depth of field (#4784), vignette, film grain and lens flares (#3953). The supplied `settings.ini` turns the first three off for a sharper picture. Each can be turned back on live in F10. Film grain and lens flares are experimental.

None of these LarpCity PRs changes the shader translator.

### Install
1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`.
3. Copy the content of the ZIP over the folder, then adapt `resolution` and `language` in `settings.ini`.
4. Coming from larp-amd 4.6.1 or from the stable version, all shaders are rebuilt at the first launch: 20 to 40 minutes on the title screen. Coming from test 1 or test 2, nothing is rebuilt. The first launch can still take a little longer: the driver rebuilds once the pipelines whose anisotropy changes.

### Measurements (RX 6900 XT, 3440x1440)
One session in a very dense city, 11,000 objects drawn per frame in median: 26.5 FPS rendered at equal load (7,000 objects per frame), 24.6 median FPS, about 48 FPS shown with XeSS 2x. larp-amd 4.6.1: 25.2 FPS at equal load. Test 1: 29.6. The drop since test 1 buys more detail: objects detailed further away (`lod_scale` 1.5, first measured here) and 16x filtering for the shaders' filters; one session cannot separate the two.
