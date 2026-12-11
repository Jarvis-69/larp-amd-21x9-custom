larp-amd RX 6000 · 21:9 · custom - version {VERSION}
https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom

Personal build of larp-amd 4.6.1, tuned for Radeon RX 6000 cards and 21:9 screens.
This is not an official larp-amd release.

PORTWATCH LAB BUILD: stable 6's code with the settings of the PortWatch Lab's test
method: a 3840x2160 output, FSR in Quality mode (2560x1440 rendered) and no frame
generation. For everyday play, take the stable version.

INSTALL
1. Install larp-amd 4.6.1: https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1
2. First back up your files: bin\larp.exe, bin\launch.ps1, options.ini
   and data\7952987A\settings.ini.
3. Copy the content of this ZIP over the larp-amd 4.6.1 folder.
4. In data\7952987A\settings.ini, resolution is 3840x2160, the PortWatch Lab's output:
   on a smaller screen, first turn on Virtual Super Resolution in AMD Software and set
   Windows to 3840x2160. language (en here) sets larp's menus; change it to your
   language if you like.
5. At the first launch, all shaders are rebuilt: allow 20 to 40 minutes
   on the title screen. Later launches are quick. Coming from stable 6,
   they are not rebuilt.

CONTENT
- bin\larp.exe: larp-amd 4.6.1 + PRs #832, #833, #834, #835, #661, #720, #873, #444, #134,
  #911, #997 and #1022 (copy buffers kept in a pool, against hitches), + LarpCity PRs
  (submissions to the card, texture streaming, shadows, screen effect switches, the
  game's command lists translated by larp's threads, barriers, ray tracing, XeSS frame
  generation on its own queue, shader translator, compressed textures kept, table
  constants through root views, flickering windows, FSR frame generation fixes,
  rectangles in the sky, mirror makeup, water reflection tiles, cut-out edges, waves
  of 32 on AMD), + Edynu's translator passes (fewer registers on AMD) and the fast
  multiply with vodka's guard (fast_legacy_mul),
  + a floor for the anisotropic filtering (anisotropy key), the object detail distance
  hold (lod_scale), DPI awareness (sharp window at any display scale), an F10 switch
  for textures at speed (texture_speed_drop) and uploads on the graphics queue.
- bin\shader-replace\: the replacement shaders built with this version.
- bin\launch.ps1: the launcher, with the upscaler_scale, anisotropy, card_times, virtual_hud,
  defer_lists, coalesce_sends, skip_untouched_lists, copies_on_graphics, xefg_queue,
  keep_compression, scoped_twin_barriers, direct_constants, rt_fast_trace,
  window_cull_order, exp_copy_pool, fast_legacy_mul, amd_wave32_cs, kills_go_on,
  hdr and hdr_paper_white keys.
- options.ini: no frame generation (the PortWatch Lab's method), pipeline_wait 8,
  game_taa keep, defer_lists on, fast_legacy_mul on.
- data\7952987A\settings.ini: the game's graphics settings in use on the author's PC,
  none above the console's (Series X) value, with the PortWatch Lab's output
  (3840x2160), FSR Quality and no frame generation. Their differences from larp-amd are listed in the repository's
  README (Visual settings section).

CAUTION
- Do not change the upscaler mode in F10 during a session: change it,
  then restart the game.
- Keep fg_proxy = off: frame generation through AMD's swap chain crashed an RX 6900 XT.
- Keep hdr = off: HDR10 output does not work with this game yet.
- If black blocks appear, set fast_legacy_mul = off (the shaders are then
  translated again once).

Source code: tag {VERSION} of the repository above. License: GPL-3.0-or-later.
