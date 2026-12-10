# RX 6000 · 21:9 · test 10 (stable 3 + larp's threads for the game's lists, fewer submissions, XeSS FG on its own queue, translator PRs)
**Test** version of larp-amd 4.6.1 for Radeon RX 6000 cards and 21:9 screens: stable 3, plus everything tested locally since then. Tests 5 to 9 were not published; this version contains them all.

> **Test version**: tests 6 to 10 were each played for 15 to 30 minutes on an RX 6900 XT, without a crash. The stable version is [amd-4.6.1-stable.3](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.3).

### New since stable 3
**Picture and settings**
- **Cutscenes without the partial black bars** ([LarpCity #3108](https://github.com/larpcity/larp/pull/3108), BigChenga1). On a screen wider than 16:9, the interface's black strips over the middle 16:9 are left out; the picture keeps its own bars across the whole width.
- **The whole HUD at the screen edges** (`virtual_hud = on`, the experimental virtual HUD of [#661](https://github.com/iceboerg00/larp-amd/pull/661)): no more dark rectangle next to the minimap. If a menu or the pause map looks wrong, set `virtual_hud = off`.
- **No setting above the console's (Series X) value**: object and texture distances at 1 (were 1.5), 5 HD texture upgrades per frame (were 40), impostors at medium, the game's own anisotropic filtering, textures lowered at speed as on the console. The patches stay in the code, and F10 still changes them.
- **The supplied settings follow the ones in use**: render under FSR at quality (0.67, the console's scale) instead of balanced, FSR sharpening 0.7 instead of 0.5, motion blur on as on the console (it costs about 0.04 FPS).

**Card and processor**
- **The game's command lists are translated by threads of larp** ([LarpCity #3863](https://github.com/larpcity/larp/pull/3863), JonasGMorsch; `defer_lists = on`). The game keeps 5 recording threads, and its async compute stays off. In a dense city, the card no longer waits for the processor.
- **Fewer, steadier submissions**: oopsmishap's "Track A" bundle (LarpCity #1230, #1229, #1448, #2167, #1717, #1881), #2581 (`coalesce_sends`), #3326, #2416.
- **Barriers**: #3569, #1485, #4241, #2112. **Ray tracing**: #1444, #4230, #3765, and procedural primitives skipped in the translated ray queries.
- **Cascaded shadows**: oopsmishap's rewritten replacement shader, about 3 times faster on an RX 7900 XTX, with the same output bit for bit.
- **Streamed geometry kept whole in the card's memory** on cards of 14 GiB or more ([#5499](https://github.com/larpcity/larp/pull/5499), vezlin1): the RX 6900 XT reports a little under 16 GiB, so it fell short of the old 16 GiB threshold.
- **AMD root signatures** ([#5401](https://github.com/larpcity/larp/pull/5401), snakeed): constants first, unused stages denied.
- **XeSS frame generation on a compute queue of its own** ([#4487](https://github.com/larpcity/larp/pull/4487), JonasGMorsch; `xefg_queue = compute`): the card no longer idles while the generated frame is made.
- **Bytes going up on the graphics queue** (own patch, `copies_on_graphics = on`): the game's buffers are sent with the submission, no longer on a copy queue the card waited for.
- **A null descriptor table** in place of a table handle outside the heap (own fix, against two device removals seen during the tests).

**Shader translator**
- [#1396](https://github.com/larpcity/larp/pull/1396) (xstraok): fewer instructions around raw and constant loads.
- [#5516](https://github.com/larpcity/larp/pull/5516), [#5514](https://github.com/larpcity/larp/pull/5514), [#5518](https://github.com/larpcity/larp/pull/5518), [#5519](https://github.com/larpcity/larp/pull/5519) (vezlin1): native bitfield extracts, the console's division sequences folded into one division, a modulo moved out of the memory accesses' hot path, faster float class tests and 24-bit multiplies. The results are exact, so the picture does not change. #5519 is adapted: this fork's fast path for six class masks stays first.

Each new behaviour has a key in `options.ini` to turn it back off: `defer_lists`, `coalesce_sends`, `skip_untouched_lists`, `copies_on_graphics`, `xefg_queue`.

### Measurements (RX 6900 XT, 3440x1440)
Measured with lower settings than the supplied ones (most effects low, ray-traced shadows on, render scale 0.7 to 0.85), step by step:
- test 6: about +3%, and steadier;
- test 7: +7% in a dense city (9,000 to 10,000 objects per frame), at a slightly higher render scale;
- test 8: no visible change;
- test 9: +4 to +6% in medium and dense scenes, 53.6 FPS shown in median against 49.7;
- test 10: no measurable change. On this card, the translator PRs change few instructions.

### Known issues
- Flying over the sea, large areas of the water once showed coloured blocks. The cause is not known yet.

### Install
1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`.
3. Copy the content of the ZIP over the folder, then adapt `resolution` and `language` in `settings.ini`.
4. The shader translator changed: all shaders are rebuilt at the first launch, 20 to 40 minutes on the title screen (about 18 minutes with a Ryzen 9 5900X). Later launches are quick.
