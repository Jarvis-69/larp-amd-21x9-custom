# RX 6000 · 21:9 · stable 4 (test 10 + compressed textures kept, constants through root views, flickering windows fix)
**Stable** version of larp-amd 4.6.1 for Radeon RX 6000 cards and 21:9 screens: test 10, plus the local tests 11 to 14, which were not published as tests.

> Played on an RX 6900 XT at 3440x1440: tests 10 to 14 in one or two sessions each, of 6 to 22 minutes, without a crash. This code, test 14's, was played for 18 minutes.

### New since stable 3
**From [test 10](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-test.10)** (its notes give the details): cutscenes without the partial black bars ([LarpCity #3108](https://github.com/larpcity/larp/pull/3108)), the whole HUD at the screen edges (`virtual_hud = on`), no setting above the console's (Series X) value, render under FSR at quality (0.67, the console's scale), the game's command lists translated by threads of larp ([#3863](https://github.com/larpcity/larp/pull/3863)), fewer and steadier submissions (oopsmishap's "Track A" bundle, #2581, #3326 and others), XeSS frame generation on a compute queue of its own ([#4487](https://github.com/larpcity/larp/pull/4487)), bytes going up on the graphics queue, and the translator PRs #1396 and #5514 to #5519.

**Card**
- **Compressed textures kept** ([LarpCity #5502](https://github.com/larpcity/larp/pull/5502), vezlin1; `keep_compression = on`): render targets and depth buffers that the shaders then read keep their compression, so the card no longer decompresses them at each such use.
- **Barriers on the depth twins alone** ([#5501](https://github.com/larpcity/larp/pull/5501), vezlin1; `scoped_twin_barriers = on`), instead of global barriers that drain the whole card.
- **Ray tracing structures of the static world built for faster rays** ([#5498](https://github.com/larpcity/larp/pull/5498), vezlin1; `rt_fast_trace = on`). The same objects are hit; the build takes a little longer.
- [#5497](https://github.com/larpcity/larp/pull/5497) (vezlin1): two of larp's read-only root views marked static, so the driver can cache their loads. [#5576](https://github.com/larpcity/larp/pull/5576) (al-elessar): a depth twin's copy clamped to its texture's mips and slices, where it copied nothing before.
- **Against the lights of closed interiors flickering at night** ([#5243](https://github.com/larpcity/larp/pull/5243), FixItFoundry; `window_cull_order = on`): a barrier after the game's cull of distant lit windows, so later work reads the list it wrote ([LarpCity #3622](https://github.com/larpcity/larp/issues/3622)).
- **larp's own shaders compiled at the highest optimization level** (own patch): the indirect argument clamp, the ray tracing structure helpers, the card compare and fetch, the planes, the sharpening.

**Processor**
- [#5573](https://github.com/larpcity/larp/pull/5573) (brutalizer69): command allocators go back to the thread that used them. [#5646](https://github.com/larpcity/larp/pull/5646) (modeape): no lock and no allocation in a submission where no copy in the card's memory changed.

**Shader translator**
- [#3458](https://github.com/larpcity/larp/pull/3458) (egemego; `direct_constants = on`): table constant views read at fixed places go through root views of their own, in one step instead of a chain of several. With the fix AritoUser posted in its review: past a view's end, they read zeros as the old way did, not the next draw's constants.
- Part of [#5294](https://github.com/larpcity/larp/pull/5294) (xstraok): fewer address and bound instructions around raw and constant loads, on waves of 64.

Each new behaviour has a key in `options.ini` to turn it back off: `keep_compression`, `scoped_twin_barriers`, `direct_constants` (a change rebuilds the shaders), `rt_fast_trace`, `window_cull_order`.

### Measurements (RX 6900 XT, 3440x1440)
Measured with other settings than the supplied ones: most effects low, ray-traced shadows on, and from test 12 the console's quality render scale (0.67) with the console's sun, local and soft shadows. Step by step:
- test 11: no measurable change in FPS, but far fewer hitches;
- test 12: no measurable change;
- test 13: 31.5 FPS rendered in median over 16 minutes (32.4 at equal load, 7,000 objects per frame), 62.7 FPS shown with XeSS 2x;
- test 14, this code: 29.7 FPS rendered in median over 18 minutes, in denser places (9,000 objects per frame), 31.2 at equal load, 59.5 FPS shown.

### Known issues
- Changing the upscaler mode in F10 during a session gives memory errors in the log and freezes of 1 to 3 seconds ([larp-amd #717](https://github.com/iceboerg00/larp-amd/issues/717)): change it, then restart the game.
- In one test 13 session, after such a change in F10, reflections in glasses and car number plates looked wrong. The cause is not known. If they look wrong after a restart, `direct_constants = off` is the way back for #3458 (the shaders are then rebuilt at the next start).
- Flying over the sea, large areas of the water once showed coloured blocks. The cause is not known yet.

### Install
1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`.
3. Copy the content of the ZIP over the folder, then adapt `resolution` and `language` in `settings.ini`.
4. The shader translator changed, coming from stable 3 as from test 10: all shaders are rebuilt at the first launch, 20 to 40 minutes on the title screen (about 18 minutes with a Ryzen 9 5900X). Later launches are quick.
