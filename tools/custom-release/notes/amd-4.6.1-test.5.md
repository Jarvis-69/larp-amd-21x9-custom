# RX 6000 · 21:9 · test 5 (stable 3 + cutscene bars fix, whole HUD at the screen edges, settings capped at the console's)
**Test** version of larp-amd 4.6.1 for Radeon RX 6000 cards and 21:9 screens: stable 3, plus two fixes to try, and no setting above the console's value any more.

> **Test version**: not played yet. The stable version is [amd-4.6.1-stable.3](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.3). Everything else is as in stable 3: see its notes.

### New since stable 3
- **Cutscenes without the partial black bars** ([LarpCity #3108](https://github.com/larpcity/larp/pull/3108), BigChenga1). On a screen wider than 16:9, the interface drew black strips over the middle 16:9 part only, deeper than the picture's own bars ([LarpCity #1266](https://github.com/larpcity/larp/issues/1266)). These strips are now left out, and the picture keeps its own bars across the whole width.
- **The whole HUD at the screen edges** (`virtual_hud = on` in `options.ini`). The game itself now lays out its HUD for the screen's width. This is the virtual HUD of [#661](https://github.com/iceboerg00/larp-amd/pull/661), still experimental. Before, only the minimap moved to the edge. The blurred backdrop and the icons of the items above it (the vehicle's name) stayed where a 16:9 HUD puts them, which showed as a dark rectangle next to the map. With `hud_placement = screen edges` at 100% HUD scale, the HUD the game starts with, there is no renderer reset. If a menu or the pause map looks wrong, set `virtual_hud = off`.
- **No setting above the console's (Series X) value.** The supplied files now stop at the game's own values:
  - object detail distance 1.5 → 1 (`lod_scale = default`);
  - texture distance 1.5 → 1 (`tex_lod_scale_global = default`);
  - textures upgraded to HD per frame 40 → 5 (`max_tex_upgrades_per_frame = default`);
  - impostors high → medium (`imposter_quality = default`);
  - anisotropic filtering at least 16x → the game's own, mostly 4x (`anisotropy = default` in `options.ini`);
  - textures at speed: lowered while the camera moves fast, as on the console (`texture_speed_drop = on`).

  The patches behind these settings stay in the code, and F10 still changes them.
- The comments of the own keys in `options.ini` are now in English.

None of this changes the shader translator.

### Known issues
- Flying over the sea, large areas of the water once showed coloured blocks. The cause is not known yet.

### Install
1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`.
3. Copy the content of the ZIP over the folder, then adapt `resolution` and `language` in `settings.ini`.
4. Coming from larp-amd 4.6.1 or from stable 1, all shaders are rebuilt at the first launch: 20 to 40 minutes on the title screen. Coming from stable 2, stable 3 or a test version, nothing is rebuilt.
