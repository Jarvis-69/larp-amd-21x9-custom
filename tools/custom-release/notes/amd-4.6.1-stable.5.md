# RX 6000 · 21:9 · stable 5 (copy buffers pooled against hitches, FSR frame generation fixes, settings in use)
**Stable** version of larp-amd 4.6.1 for Radeon RX 6000 cards and 21:9 screens: stable 4, plus the local tests 15 and 16, which were not published as tests.

> Played on an RX 6900 XT at 3440x1440: this code, test 16's, for 18 minutes with the supplied files, without a crash and without an error in the log.

### New since stable 4
**Hitches**
- **The buffers of larp's copies kept in a pool** ([larp-amd #1022](https://github.com/iceboerg00/larp-amd/pull/1022), TheDragonClaw-dev; `exp_copy_pool = on`): the buffers larp makes to copy the game's data to the card are kept and used again, instead of being made and freed for each copy. This is against the hitches when objects leave and re-enter the view, as when zooming with a scope. In the 18-minute session, 99.6% of the copies took their buffer from the pool, and at most 256 MB stay unused in the PC's memory and as much on the card.

**FSR frame generation** (only when it is chosen in F10 with `xess_fg = off`; the supplied files keep XeSS 2x)
- **An even rhythm** ([larp-amd #997](https://github.com/iceboerg00/larp-amd/pull/997), PregantHIppo): when the game's frame times vary, larp's pacing no longer shows the pictures back to back, then a gap.
- **Fixes for the screen edges, the player's car and its shadow** ([LarpCity #3968](https://github.com/larpcity/larp/pull/3968), [#3969](https://github.com/larpcity/larp/pull/3969), [#4130](https://github.com/larpcity/larp/pull/4130), c0ldpiston and P2xe1): AMD's passes are swapped for ones built from FidelityFX SDK v2.4.0 at build time.
- Tried in test 15: its rhythm measured as steady as XeSS's, but its pictures looked choppier at about 29 rendered FPS. XeSS 2x stays the choice on this card.

**Settings in use** (`settings.ini`): the supplied file is now the one the measurements are made with.
- Now at the console's values: FSR sharpening off (the console applies none), local light shadows, tessellation, decals, shadows of transparent surfaces and their tinted shadows, particle shadows, hair memory.
- Now lower than the console, for FPS: water, subsurface scattering, relief on flat surfaces (POM), trees, the day and night cycle, and small objects far away (`small_cull_threshold = 4`), on top of the effects stable 4 already lowered.
- The vignette stays off: it darkens the bottom and the edges of the picture.

Each new behaviour has a key in `options.ini` to turn it back off: `exp_copy_pool`. The FSR frame generation fixes can be turned off with the environment variables `LARP_FG_EDGE_FIX=0`, `LARP_FG_CAR_FIX=0` and `LARP_FG_CAR_SHADOW=0`.

### Measurements (RX 6900 XT, 3440x1440, the supplied files)
- Test 16, this code: 29.9 FPS rendered in median over 18 minutes (7,000 objects per frame in median), 29.6 at equal load, 60.0 FPS shown with XeSS 2x. Apart from the loading, only two short hitches in the whole session.

### Known issues
- Changing the upscaler mode in F10 during a session gives memory errors in the log and freezes of 1 to 3 seconds ([larp-amd #717](https://github.com/iceboerg00/larp-amd/issues/717)): change it, then restart the game.
- Flying over the sea, large areas of the water once showed coloured blocks. The cause is not known yet.

### Install
1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`.
3. Copy the content of the ZIP over the folder, then adapt `resolution` and `language` in `settings.ini`.
4. Coming from stable 4, the shaders are not rebuilt: the translator did not change. Coming from an older version, all shaders are rebuilt at the first launch, 20 to 40 minutes on the title screen (about 18 minutes with a Ryzen 9 5900X).
