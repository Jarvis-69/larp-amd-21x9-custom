# larp-amd · RX 6000 · 21:9 · custom

> larp-amd tuned for a Radeon RX 6000 and a 21:9 ultrawide screen: pull requests ahead of upstream, a few patches of its own, and settings files ready to copy.

This repository is a personal fork of [larp-amd](https://github.com/iceboerg00/larp-amd), the AMD variant of the [larp](https://github.com/larpcity/larp) compatibility layer. It starts from larp-amd 4.6.1 and adds pull requests that are not merged yet, plus a few patches of its own. It also holds the settings files in use, at the same paths as in the game folder.

It comes in two versions: the **stable** one, already played, in the [`stable`](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/tree/stable) branch, and the **test** one, with new things to try, in the `main` branch described here. See [Versions](#versions).

Everything is tuned and measured on a single machine:

| Part | Model |
|---|---|
| Graphics card | Radeon RX 6900 XT (RDNA 2, 16 GB), Adrenalin 26.11.2 driver |
| Processor | Ryzen 9 5900X, 32 GB of memory |
| Screen | 3440x1440 (21:9) |

This is not an official release. If you report a problem to larp-amd or LarpCity, say that you use this version.

**This repository contains no file, code or asset of the game.** You provide your own, as with larp-amd.

## What it gives

The measurements come from the `logs\play.log` files of real sessions. The settings changed a little from one row to the next. To compare different scenes, the FPS are normalised to the same load of 7,000 objects drawn per frame. These are the FPS the card renders, before frame generation.

| Version | FPS at equal load | Median FPS of the session |
|---|---|---|
| larp-amd 4.6.1 | 25.2 | 25.2 |
| + PRs #832 to #835, #661, #720, #873 and #444 | 29.3 to 29.8 | 28.4 to 29.6 |
| + render scale 0.54 | 31.4 to 31.9 | 31.7 to 33.5 |
| Test 1: + #134, #911, effects and sun shadows at the console's values, balanced render (0.58) | 29.6 | 27.9 |
| Test 2: + object detail distance 1.5 | not measured on its own | not measured on its own |
| Test 3: + LarpCity's submission, streaming and shadow fixes, depth of field, vignette and film grain off | 26.5 | 24.6 |
| Stable 2: + larp.exe DPI aware (measured before the textures-at-speed patch) | 30.9 | 30.6 |

The test 3 session was spent in a very dense city (11,000 objects drawn per frame in median), the stable 2 one in more varied places (7,000 in median): the gap between them is not only the DPI fix. Since test 2, the object detail distance of 1.5 draws more detailed objects further away, and its cost is not separated from the rest.

With XeSS 2x frame generation, this gives about 63 FPS shown (median) with the 0.54 render scale, about 54 with the balanced render, about 48 in the dense city of the test 3 session and about 61 in the stable 2 session, against about 50 with larp-amd 4.6.1.

In a very dense city (11,000 to 12,600 objects per frame), the base drops to about 20 to 22 FPS: that is the card's limit.

## What changes in the engine

larp-amd pull requests included, not yet merged into 4.6.1:

| PR | What it brings | Author |
|---|---|---|
| [#832](https://github.com/iceboerg00/larp-amd/pull/832) | Fewer waits between the card's queues, geometry sent in one block | oopsmishap |
| [#833](https://github.com/iceboerg00/larp-amd/pull/833) | Faster translated shaders (includes [#731](https://github.com/iceboerg00/larp-amd/pull/731) by TibixDev) | oopsmishap, TibixDev, SteamEngineAmur |
| [#834](https://github.com/iceboerg00/larp-amd/pull/834) | Residency priorities in the card's memory | oopsmishap |
| [#835](https://github.com/iceboerg00/larp-amd/pull/835) | CPU optimisations taken from LarpCity | oopsmishap |
| [#661](https://github.com/iceboerg00/larp-amd/pull/661) | Native ultrawide output and HUD placement | addi1000 |
| [#720](https://github.com/iceboerg00/larp-amd/pull/720) | No more blue outlines on water at night | TibixDev |
| [#873](https://github.com/iceboerg00/larp-amd/pull/873) | Capped ray tracing loops and guards against card hangs | shadow9owo |
| [#444](https://github.com/iceboerg00/larp-amd/pull/444) | No more stale textures after a renderer reset | TibixDev |
| [#134](https://github.com/iceboerg00/larp-amd/pull/134) | The game's archives are read in parallel, so HD quality arrives sooner | SleepyYui |
| [#911](https://github.com/iceboerg00/larp-amd/pull/911) | Loops of the translated shaders exit cleanly at their limit: fewer wasted registers on AMD, so faster shaders, above all the shadow one (gain measured on an RX 6700 XT) | mahhnameisjeff |

[LarpCity](https://github.com/larpcity/larp) pull requests ported into larp-amd's code. None of them changes the shader translator, so nothing is rebuilt:

| PR | What it brings | Author |
|---|---|---|
| [#3900](https://github.com/larpcity/larp/pull/3900) | Only the changed parts of buffers are sent to the card again: far fewer copies | molodayamama |
| [#2253](https://github.com/larpcity/larp/pull/2253) | Copies to the card start before texture work, and readbacks after it | Kisanae |
| [#3570](https://github.com/larpcity/larp/pull/3570) | Consecutive submissions to the card are coalesced: fewer submissions per frame | topangag |
| [#4448](https://github.com/larpcity/larp/pull/4448), [#4969](https://github.com/larpcity/larp/pull/4969) | Texture mip levels are read outside the lock, and faster: fewer hitches when textures arrive | owsware |
| [#3092](https://github.com/larpcity/larp/pull/3092) | The textures of mip levels are made ahead, on a thread of their own | muffincobra |
| [#4258](https://github.com/larpcity/larp/pull/4258) | Textures are detiled in the background on 1 to 4 threads: HD quality arrives sooner | RodriMora |
| [#4014](https://github.com/larpcity/larp/pull/4014) | Urgent DirectStorage reads keep their priority | vanya890 |
| [#710](https://github.com/larpcity/larp/pull/710) | No more dark squares in the sun's shadows | XG2020 |
| [#3958](https://github.com/larpcity/larp/pull/3958) | Fixed denoising of ray-traced local light shadows (useful from `rt_local_shadows = medium` up) | Hoernchen |
| [#4784](https://github.com/larpcity/larp/pull/4784) | F10 switch for the depth of field | OrangeCrane1738 |
| [#3953](https://github.com/larpcity/larp/pull/3953) | F10 switches for the vignette, film grain and lens flares | DrinkYourKoolAid, gamingwithhomie |
| [#3108](https://github.com/larpcity/larp/pull/3108) | Cutscenes on a screen wider than 16:9: the interface's black strips are left out, so the picture keeps its own bars across the whole width, without a second, deeper pair in the middle 16:9 (since test 5) | BigChenga1 |

Own patch, in the code: **raised anisotropic filtering** (`LARP_ANISOTROPY`). Every anisotropic filter of the game uses at least the chosen number of samples, here 16, the maximum. This covers the filters of its descriptor tables and, since test 3, the ones declared in the code of its shaders: about 1,000 of 65,000 filters, mostly 4x. Other filters do not change. The idea of extending it to the shaders' filters comes from LarpCity (Jordan, `LARP_ANISO_16`).

Own patch, since stable 2: **DPI awareness**. larp.exe has no DPI manifest, so at a display scale other than 100% Windows scaled its window: the picture went through a scaled composition, a little softer, with a one-pixel bar at the right edge of a 3440x1440 screen at 125%. larp.exe now declares itself DPI aware when it starts, and the "Override high DPI scaling" compatibility option is no longer needed.

Own patch, since stable 2: **textures kept rising at speed** (`texture_speed_drop`, F10 Picture page). While the camera moves faster than a threshold, the game's texture streaming stops raising textures to finer levels and lowers the ones on their way up, so HD arrives only once you slow down. With `texture_speed_drop = off` the threshold is held far above any speed, so textures keep rising while driving or flying; `on` puts the game's value back, live. The streaming memory budget is not touched. The log gives the game's threshold and, every five minutes, how much of the time was spent over it.

Patch taken from LarpCity: **object detail distance hold** (`lod_scale`). The game resets this distance to 1 when it starts; the patch puts the chosen value back. It does nothing when `lod_scale = default`. Here it holds 1.5.

Own keys added to the `bin/launch.ps1` launcher, set in `options.ini`:

| Key | Values | Effect |
|---|---|---|
| `upscaler_scale` | `default`, or 0.33 to 1 | Fine render scale, between the F10 menu's steps |
| `anisotropy` | `default`, 2, 4, 8 or 16 | Least number of samples used by the game's anisotropic filters: 16 puts them all at the maximum |
| `card_times` | `off` or `on` | Measures the card's time per part of the frame, in the log |
| `virtual_hud` | `off` or `on` | Virtual HUD of #661, experimental: the game itself lays out the whole HUD for the screen's width. `on` since test 5. No renderer reset at `screen edges` 100%; another placement or scale in F10 resets it about 30 s after the start |

## The settings files

They are laid out as in the game folder:

| In this repository | Role |
|---|---|
| [`bin/launch.ps1`](bin/launch.ps1) | larp-amd 4.6.1's launcher, with the own keys |
| [`options.ini`](options.ini) | Launch options: 60 FPS at most, XeSS 2x frame generation, 16x anisotropy, `pipeline_wait = 8`, `game_taa = keep` |
| [`data/7952987A/settings.ini`](data/7952987A/settings.ini) | The game's graphics settings, which the F10 menu also changes |

Adapt `resolution = 3440x1440` to your screen. `language = en` sets larp's menus in English; change it to your language if you like (`fr`, `de`, `pl`, `tr`, `zh-CN`, `zh-TW`). The game's own language does not come from these files.

## Visual settings: differences from larp-amd

<!-- reglages:debut -->
larp-amd 4.6.1 ships no `settings.ini`: the game keeps its console (Series X) values and larp its own defaults. Here, setting by setting, is everything this fork changes in the picture. The rest is identical to larp-amd.

**Sharper or more detailed than larp-amd**

| Setting | larp-amd | This fork | Effect |
|---|---|---|---|
| Render size under FSR (`upscaler_mode`) | performance: 0.5, about 1720x720 | balanced: 0.58, about 2000x832 | Finer picture |
| FSR sharpening (`upscaler_sharpening`) | off | 0.5 | Sharper picture |
| Object detail distance (`lod_scale`) | 1 | 1.5 | Objects and trees detailed further away. The game resets this distance to 1 when it starts: a patch of the fork holds it |
| Texture distance (`tex_lod_scale_global`) | 1 | 1.5 | HD textures further away |
| Textures upgraded to HD per frame (`max_tex_upgrades_per_frame`) | 5 | 40 | HD arrives sooner |
| Distant objects as impostors (`imposter_quality`) | medium | high | Finer distance |
| Anisotropic filtering (`anisotropy`, in `options.ini`) | the game's, mostly 4x | at least 16x | Ground and roads sharper in the distance |
| Motion blur (`motion_blur`) | on | off | Sharp picture in motion |
| Depth of field (`depth_of_field`) | on | off | The whole picture stays sharp, with no blur in the foreground or far away |
| Film grain (`film_grain`) | on | off | Picture without grain (experimental setting) |
| Textures at speed (`texture_speed_drop`) | lowered while the camera moves fast | kept rising | HD textures also while driving or flying (new in stable 2) |

**Less sharp or less detailed than larp-amd, for FPS**

| Setting | larp-amd | This fork |
|---|---|---|
| Game anti-aliasing under FSR (`game_taa`, in `options.ini`) | off: sharper picture | kept: less shimmering, slightly softer picture |
| Local light shadows (`local_shadow_quality`) | high | low |
| Ray-traced dynamic shadows (`rt_dynamic_shadows`) | on | off |
| Shadows of transparent surfaces (`shadow_alpha_shadow_quality`) | medium | low |
| Tinted shadows of transparent surfaces (`shadow_alpha_tinted_shadows`) | on | off |
| Grass shadows (`shadow_grass_shadows`) | medium | low |
| Particle shadows (`shadow_particle_shadows`) | on | off |
| Mirror reflections (`mirror_quality`) | high | low |
| Particles (`particle_quality`) | medium | low |
| Tessellation (`tessellation`) | high | low |
| Volumetrics: fog, light shafts (`volumetrics_quality`) | custom, a console-only level | low |
| Volumetric lighting (`volumetrics_lighting_quality`) | medium | low |
| Decals: impacts, marks (`decal_quality`) | high | low |
| Deforming snow, mud and sand (`deepsurface_quality`) | high | low |
| Fur (`fur_display_quality`) | medium | low |
| Hair, card memory (`hair_gpu_memory_budget`) | high | low |
| Hair, simulation (`hair_simulation_quality`) | high | low |
| Grass distance (`grass_lod`) | 1 | 0.25 |

**Other differences**

| Setting | larp-amd | This fork |
|---|---|---|
| Frame generation (`xess_fg`, in `options.ini`) | none, except from the F10 menu | XeSS 2x: one generated frame for each game frame |
| Frame cap (`frame_rate`, in `options.ini`) | 30 FPS, the game's value, adjustable in F10 | 60 FPS |
| Pipeline wait (`pipeline_wait`, in `options.ini`) | full | 8 milliseconds at most: fewer stutters, but an object whose pipeline is not ready may miss a frame |
| Output resolution (`resolution`) | 3840x2160, the console's | 3440x1440, the screen's |
| HUD placement (`hud_placement`) | centred in 16:9 | at the screen edges |
| Virtual HUD (`virtual_hud`, in `options.ini`) | off: at the screen edges, only the minimap moves | on: the game itself lays out the whole HUD at the screen edges, blurred backdrops and icons included |
| Window (`borderless`) | as it is | borderless fullscreen |
| Vignette (`vignette`) | darkened corners and edges of the picture | off: normal brightness up to the edges |

Three settings are written at the console's value, so they make no difference: sun screen-space shadows (0), long shadows (off) and terrain shadows (0). All the others stay at `default`, as in larp-amd: sun shadows, reflections, lens flares (`lens_flares`), water, global illumination, tree quality, and so on.
<!-- reglages:fin -->

## Install

1. Install [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1) by following its instructions.
2. Get this version, either:
   - **the simplest way**: download the ZIP of the latest version from the [Releases](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases). It holds `bin\larp.exe`, the replacement shaders and the three settings files;
   - **or** build it (see below). `target\release\larp.exe` goes into `bin\`, the content of `target\shader-replace\` into `bin\shader-replace\`, and the three settings files of this repository to their places.
3. First back up your `bin\larp.exe`, `bin\launch.ps1`, `options.ini` and `data\7952987A\settings.ini`. Then copy the new files over the larp-amd 4.6.1 folder. Adapt `resolution` and `language` in `settings.ini`.
4. At the first launch, all shaders are rebuilt, because the translator changed (#833, #911). Allow 20 to 40 minutes on the title screen. Later launches are quick. Coming from a test version, nothing is rebuilt.

## Build

You need Rust (the version is pinned by `rust-toolchain.toml`) and the Windows SDK's dxc compiler, for the replacement shaders.

```powershell
cargo build --release -p larp
```

## Caution

- Do not change the upscaler mode in F10 during a session. Change it, then restart the game. Otherwise the rendering degrades until the next start (see [#717](https://github.com/iceboerg00/larp-amd/issues/717)).
- Keep `fg_proxy = off`. FSR frame generation through AMD's swap chain crashed the RX 6900 XT twice. FSR with larp's pacing was less smooth. XeSS remains the best choice on this card.
- Download larp and larp-amd only from their official GitHub pages.
- Never run a command found in an issue comment, such as `iex (irm ...)`. Trapped comments of this kind circulate under LarpCity's issues.

## Versions

| Version | Type | Date | Content |
|---|---|---|---|
| [amd-4.6.1-stable.1](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.1) | stable | 2026-12-09 | larp-amd 4.6.1 + PRs #832 to #835, #661, #720, #873 and #444, cursor hidden with a gamepad |
| [amd-4.6.1-custom.1](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-custom.1) | test | 2026-12-09 | The stable + #134, #911, 16x anisotropy and per-pixel effects at the console's values |
| [amd-4.6.1-test.2](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-test.2) | test | 2026-12-09 | Test 1 without the hidden cursor, with the balanced render (0.58), the console's sun shadows and the object detail distance at 1.5 |
| [amd-4.6.1-test.3](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-test.3) | test | 2026-12-09 | Test 2 + 11 LarpCity PRs (submissions to the card, texture streaming, shadows), 16x anisotropy for the shaders' filters too, depth of field, vignette and film grain off (F10 switches) |
| [amd-4.6.1-stable.2](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.2) | stable | 2026-12-09 | Test 3 + larp.exe DPI aware (sharp window at any display scale, no more one-pixel bar) and textures kept rising at speed |
| [amd-4.6.1-stable.3](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.3) | stable | 2026-12-09 | Stable 2 with larp's menus in English in the supplied `settings.ini` (`language = en`). Code in the [`stable`](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/tree/stable) branch |
| [amd-4.6.1-test.5](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-test.5) | test | 2026-12-09 | Stable 3 + LarpCity #3108 (no more partial black bars in cutscenes) and the virtual HUD on (the whole HUD at the screen edges, without the dark rectangle above the map) |

A new feature first goes through a test version. It joins the stable one once played without trouble.

Releases are automatic. A tag `amd-4.6.1-test.N` (on `main`) or `amd-4.6.1-stable.N` (on `stable`) pushed to GitHub starts the [Release](.github/workflows/release.yml) workflow. It builds the tag's code on a GitHub Windows server, with the Rust version of `rust-toolchain.toml` and the DXC 1.9.2602 shader compiler, the same as for the tested build. It then makes the ZIP and publishes the release. The notes come from `tools/custom-release/notes/<tag>.md`, followed by the [Visual settings](#visual-settings-differences-from-larp-amd) section of this README. A test is published as a pre-release, a stable as the latest release.

To publish, once the version's notes are committed, from a clean repository on the right branch:

```powershell
powershell -ExecutionPolicy Bypass -File tools\custom-release\publier.ps1 -Canal test
```

The script takes the next number, sets the tag, pushes the branch and the tag, then waits for the release and gives its address.

## Credits and license

All the groundwork belongs to the [larp](https://github.com/larpcity/larp) and [larp-amd](https://github.com/iceboerg00/larp-amd) teams, and to the authors of the pull requests listed above. This repository is only an assembly and a tuning.

Fork maintained by [Jarvis-69](https://github.com/Jarvis-69), with [Claude](https://www.anthropic.com/claude) (Anthropic) for the pull request integration, the own patches, the measurements and this documentation. larp-amd's original README is [on its repository](https://github.com/iceboerg00/larp-amd#readme), and its documentation is in [`docs/`](docs/).

The license is larp's: [GPL-3.0-or-later](LICENSE).
