larp-amd RX 6000 · 21:9 · custom - version {VERSION}
https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom

Personal build of larp-amd 4.6.1, tuned for Radeon RX 6000 cards and 21:9 screens.
This is not an official larp-amd release.

PORTWATCH LAB BUILD: stable 5's code with the settings of the PortWatch Lab's test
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
   on the title screen. Later launches are quick. Coming from stable 4
   or 5, they are not rebuilt.

CONTENT
- bin\larp.exe: larp-amd 4.6.1 + PRs #832, #833, #834, #835, #661, #720, #873, #444, #134,
  #911, #997 and #1022 (copy buffers kept in a pool, against hitches), + LarpCity PRs
  (submissions to the card, texture streaming, shadows, screen effect switches, the
  game's command lists translated by larp's threads, barriers, ray tracing, XeSS frame
  generation on its own queue, shader translator, compressed textures kept, table
  constants through root views, flickering windows, FSR frame generation fixes),
  + a floor for the anisotropic filtering (anisotropy key), the object detail distance
  hold (lod_scale), DPI awareness (sharp window at any display scale), an F10 switch
  for textures at speed (texture_speed_drop) and uploads on the graphics queue.
- bin\shader-replace\: the replacement shaders built with this version.
- bin\launch.ps1: the launcher, with the upscaler_scale, anisotropy, card_times, virtual_hud,
  defer_lists, coalesce_sends, skip_untouched_lists, copies_on_graphics, xefg_queue,
  keep_compression, scoped_twin_barriers, direct_constants, rt_fast_trace,
  window_cull_order and exp_copy_pool keys.
- options.ini: no frame generation (the PortWatch Lab's method), pipeline_wait 8,
  game_taa keep, defer_lists on.
- data\7952987A\settings.ini: the game's graphics settings in use on the author's PC,
  none above the console's (Series X) value, with the PortWatch Lab's output
  (3840x2160), FSR Quality and no frame generation. Their differences from larp-amd are listed in the repository's
  README (Visual settings section).

CAUTION
- Do not change the upscaler mode in F10 during a session: change it,
  then restart the game.
- Keep fg_proxy = off: frame generation through AMD's swap chain crashed an RX 6900 XT.

Source code: tag {VERSION} of the repository above. License: GPL-3.0-or-later.
