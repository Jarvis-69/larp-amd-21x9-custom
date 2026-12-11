# RX 6000 · 21:9 · stable 6 (fast multiply, leaner translated shaders, water and makeup fixes)
**Stable** version of larp-amd 4.6.1 for Radeon RX 6000 cards and 21:9 screens: stable 5, plus the local tests 17 to 19, which were not published as tests.

> Played on an RX 6900 XT at 3440x1440: this code, test 19's, for 17 minutes with the supplied files, without a crash and without an error in the log; test 17's code for 44 minutes before it.

### New since stable 5
**FPS**
- **The fast multiply** (`fast_legacy_mul = on`; the idea of [LarpCity #5136](https://github.com/larpcity/larp/pull/5136), with the guard of [skuza-oss's vodka](https://github.com/skuza-oss/vodka)): the console's multiply, where 0 times anything is 0, is translated to a plain multiply wherever neither factor may be infinite or NaN, instead of a guard of about five instructions. Without the guard, on stable 5's code, it gave 34.0 FPS at equal load against 29.6. The guard keeps the exact product where an infinity or a NaN may enter, against black blocks.
- **Leaner translated shaders** (two exact clean-up passes from [Edynu/larp-amd-rdna](https://github.com/Edynu/larp-amd-rdna)): blocks that only jump on are left out of compute shaders, and the blocks a loop's branch enters from the side are copied into each predecessor, so AMD's compiler needs fewer registers. By Edynu's measurements on the same card, a screen-probe shader goes from 256 registers with spills to 192 without, and the intro cutscene from 31.8 to 33.4 FPS.
- **Waves of 32 on AMD** ([LarpCity #5508](https://github.com/larpcity/larp/pull/5508), vezlin1; `amd_wave32_cs = on`): compute shaders whose lanes are independent declare waves of 32, instead of leaving the wave size to the driver.

**Picture**
- **Water reflection tiles** ([LarpCity #3785](https://github.com/larpcity/larp/pull/3785), 1vxw): a replacement shader for the water tile generator, with explicit barriers, so reflection tiles are no longer dropped under waves of 64 on AMD. The coloured blocks once seen on the water, flying over the sea, did not come back in the first session; to be confirmed.
- **No more rectangles in the sky** when the camera turns ([LarpCity #2998](https://github.com/larpcity/larp/pull/2998), geektechniquestudios): the fog's tile worklists are bounded to the visible grid.
- **Mirror makeup** ([LarpCity #3260](https://github.com/larpcity/larp/pull/3260) and [#3261](https://github.com/larpcity/larp/pull/3261), iPixzl): the face no longer turns brown and glossy.
- **Cut-out edges** ([LarpCity #3535](https://github.com/larpcity/larp/pull/3535), bobjoe400; `kills_go_on = on`): the five pixel shaders that larp-amd translates with lanes leaving at the kill keep their quad partners, against stepped outlines on edges such as foliage.

**Settings in use** (`settings.ini`): water quality and trees now at the console's values.

Each new behaviour has a key in `options.ini` to turn it back off: `fast_legacy_mul`, `amd_wave32_cs` and `kills_go_on`. The new `hdr` key (HDR10 output) stays `off`: it does not work with this game yet.

### Measurements (RX 6900 XT, 3440x1440, the supplied files)
- Test 19, this code: 33.4 FPS rendered in median over 17 minutes (6,700 objects per frame in median), 32.9 at equal load (7,000 objects), 66.6 FPS shown with XeSS 2x. No pause over 100 ms after the first two minutes.
- Test 17: 31.6 FPS rendered in median over 44 minutes (7,200 objects per frame), 31.7 at equal load, 62.0 shown.
- Stable 5, for comparison: 29.9 in median, 29.6 at equal load, 60.0 shown. The scenes and a few settings differ from one session to the next.

### Known issues
- Changing the upscaler mode in F10 during a session gives memory errors in the log and freezes of 1 to 3 seconds ([larp-amd #717](https://github.com/iceboerg00/larp-amd/issues/717)): change it, then restart the game.
- Shadows can still look a little smeared.
- HDR10 output (`hdr = on`) does not work with this game yet: in HDR, the game hands over its two planes in the other order, so the picture looks washed out and the logos and loading screens go black.

### Install
1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`.
3. Copy the content of the ZIP over the folder, then adapt `resolution` and `language` in `settings.ini`.
4. All shaders are rebuilt at the first launch, coming from any version, stable 5 included: the translator changed. Allow 20 to 40 minutes on the title screen (15 to 18 minutes with a Ryzen 9 5900X).
