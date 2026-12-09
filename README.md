# larp-amd · RX 6000 · 21:9 · custom

> larp-amd réglé sur mesure pour une Radeon RX 6000 et un écran ultrawide 21:9 : pull requests en avance, patchs maison et fichiers de réglages prêts à copier.

*English: a personal build of [larp-amd](https://github.com/iceboerg00/larp-amd) 4.6.1 tuned for RDNA 2 Radeon cards (RX 6000) and 21:9 screens, with unmerged pull requests, a few patches of its own and its settings files at their game-folder paths. Not an official release. The notes below are in French.*

Ce dépôt est un fork personnel de [larp-amd](https://github.com/iceboerg00/larp-amd), la variante AMD de la couche de compatibilité [larp](https://github.com/larpcity/larp). Il part de larp-amd 4.6.1 et y ajoute des pull requests pas encore fusionnées et quelques patchs maison. Il contient aussi les fichiers de réglages utilisés, rangés aux mêmes emplacements que dans le dossier du jeu.

Il existe en deux versions : la **stable**, déjà jouée, dans la branche [`stable`](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/tree/stable), et la **test**, avec les nouveautés à essayer, dans la branche `main` décrite ici. Voir [Versions](#versions).

Tout est réglé et mesuré sur une seule machine :

| Pièce | Modèle |
|---|---|
| Carte graphique | Radeon RX 6900 XT (RDNA 2, 16 Go), pilote Adrenalin 26.11.2 |
| Processeur | Ryzen 9 5900X, 32 Go de mémoire |
| Écran | 3440x1440 (21:9) |

Ce n'est pas une version officielle. Si vous signalez un problème à larp-amd ou à LarpCity, précisez que vous utilisez cette version.

**Ce dépôt ne contient aucun fichier, code ou élément du jeu.** Vous fournissez les vôtres, comme avec larp-amd.

## Ce que ça donne

Les mesures viennent des journaux `logs\play.log` de vraies parties. Les réglages ont un peu changé d'une ligne à l'autre. Pour comparer des scènes différentes, le temps par image est ramené à 7 000 objets dessinés par image (environ 0,78 ms par millier d'objets).

| Version | Temps par image, à charge égale | Images calculées par seconde (médiane) |
|---|---|---|
| larp-amd 4.6.1 | 39,7 ms | 25,2 |
| + PR #832 à #835, #661, #720, #873 et #444 | 33,6 à 34,1 ms | 28,4 à 29,6 |
| + rendu à 0,54 | 31,3 à 31,8 ms | 31,7 à 33,5 |
| + #134, #911, anisotropie 16x, effets aux valeurs de la console | à mesurer | à mesurer |

Avec la génération d'images XeSS 2x, cela donne environ 63 images affichées par seconde (médiane), contre environ 50 avec larp-amd 4.6.1.

En ville très dense (11 000 à 12 600 objets par image), la base descend vers 22 images par seconde : c'est la limite de la carte.

## Ce qui change dans le moteur

Pull requests de larp-amd intégrées, pas encore fusionnées dans la 4.6.1 :

| PR | Ce qu'elle apporte | Auteur |
|---|---|---|
| [#832](https://github.com/iceboerg00/larp-amd/pull/832) | Moins d'attentes entre les files de la carte, géométrie envoyée d'un bloc | oopsmishap |
| [#833](https://github.com/iceboerg00/larp-amd/pull/833) | Shaders traduits plus rapides (comprend [#731](https://github.com/iceboerg00/larp-amd/pull/731) de TibixDev) | oopsmishap, TibixDev, SteamEngineAmur |
| [#834](https://github.com/iceboerg00/larp-amd/pull/834) | Priorités de résidence en mémoire de la carte | oopsmishap |
| [#835](https://github.com/iceboerg00/larp-amd/pull/835) | Optimisations processeur reprises de LarpCity | oopsmishap |
| [#661](https://github.com/iceboerg00/larp-amd/pull/661) | Sortie ultrawide native et placement du HUD | addi1000 |
| [#720](https://github.com/iceboerg00/larp-amd/pull/720) | Plus de contours bleus sur l'eau la nuit | TibixDev |
| [#873](https://github.com/iceboerg00/larp-amd/pull/873) | Boucles de ray tracing plafonnées et gardes contre les blocages de la carte | shadow9owo |
| [#444](https://github.com/iceboerg00/larp-amd/pull/444) | Plus de textures périmées après une réinitialisation du rendu | TibixDev |
| [#134](https://github.com/iceboerg00/larp-amd/pull/134) | Les archives du jeu sont lues en parallèle, pour que la qualité HD arrive plus vite | SleepyYui |
| [#911](https://github.com/iceboerg00/larp-amd/pull/911) | Les boucles des shaders traduits sortent proprement à leur limite : moins de registres gaspillés sur AMD, environ 1,3 ms de moins par image sur une RX 6700 XT, surtout sur le shader des ombres | mahhnameisjeff |

Patchs maison, dans le code :

- **Maintien de la distance de détail** : le jeu remet `lod_scale` à 1 au démarrage, et ce patch garde la valeur choisie. Il est repris de [larpcity/larp#1937](https://github.com/larpcity/larp/pull/1937).
- **Curseur caché** sur l'image pendant le jeu à la manette.
- **Filtrage anisotrope minimal** (`LARP_ANISOTROPY`) : il rend plus nettes au loin les textures du sol et des routes. Seuls les filtres que le jeu a déjà faits anisotropes sont relevés.

Clés maison ajoutées au lanceur `bin/launch.ps1`, à régler dans `options.ini` :

| Clé | Valeurs | Effet |
|---|---|---|
| `upscaler_scale` | `default`, ou de 0.33 à 1 | Échelle de rendu fine, entre les paliers du menu F10 |
| `anisotropy` | `default`, 2, 4, 8 ou 16 | Filtrage anisotrope minimal |
| `card_times` | `off` ou `on` | Mesure du temps de la carte par partie de l'image, dans le journal |
| `virtual_hud` | `off` ou `on` | HUD virtuel expérimental de #661 (il réinitialise le rendu vers 30 s) |

## Les fichiers de réglages

Ils sont rangés comme dans le dossier du jeu :

| Dans ce dépôt | Rôle |
|---|---|
| [`bin/launch.ps1`](bin/launch.ps1) | Le lanceur de larp-amd 4.6.1, avec les clés maison |
| [`options.ini`](options.ini) | Les options de lancement : 60 images par seconde au plus, génération d'images XeSS 2x, rendu à 0,54, anisotropie 16x, `pipeline_wait = 8`, `game_taa = keep` |
| [`data/7952987A/settings.ini`](data/7952987A/settings.ini) | Les réglages graphiques du jeu, que le menu F10 modifie aussi |

Les réglages du jeu en bref :

- **Image** : agrandisseur FSR en mode équilibré, mais rendu forcé à 0,54 de la définition (environ 1856x784) par `upscaler_scale`, netteté 0,5. La génération d'images XeSS 2x (`xess_fg = 2`) remplace celle du menu.
- **Relevés pour la qualité** : ombres du soleil en ultra, textures HD chargées plus vite (`max_tex_upgrades_per_frame = 40` au lieu de 5, `tex_lod_scale_global = 1.5`), objets lointains (imposteurs) en high.
- **Aux valeurs de la console** : diffusion sous la peau, relief des surfaces (POM), transmission de la lumière, voitures en haute définition, distance de détail.
- **Baissés pour la fluidité** : ombres locales, particules, volumétrie, tessellation, décalques, miroirs, fourrure, cheveux et herbe. Les ombres dynamiques en ray tracing sont coupées, car elles coûtent très cher.
- **Écran** : plein écran sans bordure, HUD aux bords de l'écran. `resolution = 3440x1440` et `language = fr` sont à adapter à votre écran et à votre langue.

## Installer

1. Installez [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1) en suivant ses instructions.
2. Récupérez cette version, au choix :
   - **le plus simple** : téléchargez le ZIP de la dernière version dans les [Releases](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases). Il contient `bin\larp.exe`, les shaders de remplacement et les trois fichiers de réglages ;
   - **ou** compilez-la (voir plus bas). `target\release\larp.exe` va dans `bin\`, le contenu de `target\shader-replace\` dans `bin\shader-replace\`, et les trois fichiers de réglages de ce dépôt à leur place.
3. Faites d'abord une copie de vos `bin\larp.exe`, `bin\launch.ps1`, `options.ini` et `data\7952987A\settings.ini`. Copiez ensuite les nouveaux fichiers par-dessus le dossier de larp-amd 4.6.1. Adaptez `resolution` et `language` dans `settings.ini`.
4. Au premier lancement, tous les shaders sont recompilés, car le traducteur a changé (#833, #911). Comptez 20 à 40 minutes sur l'écran d'accueil. Les lancements suivants sont rapides.

## Compiler

Il faut Rust (la version est fixée par `rust-toolchain.toml`) et le compilateur dxc du Windows SDK, pour les shaders de remplacement.

```powershell
cargo build --release -p larp
```

## Prudence

- Ne changez pas le mode de l'agrandisseur dans F10 pendant une partie. Changez-le, puis relancez le jeu. Sinon le rendu se dégrade jusqu'au redémarrage (voir [#717](https://github.com/iceboerg00/larp-amd/issues/717)).
- Gardez `fg_proxy = off`. La génération d'images FSR par la swap chain AMD a fait planter la RX 6900 XT deux fois. La FSR avec le rythme de larp était moins fluide. XeSS reste le meilleur choix sur cette carte.
- Téléchargez larp et larp-amd uniquement depuis leurs pages GitHub officielles.
- N'exécutez jamais une commande trouvée dans un commentaire de ticket, du genre `iex (irm ...)`. Des commentaires piégés de ce type circulent sous les tickets de LarpCity.

## Versions

| Version | Type | Date | Contenu |
|---|---|---|---|
| [amd-4.6.1-stable.1](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.1) | stable | 2026-12-09 | larp-amd 4.6.1 + PR #832 à #835, #661, #720, #873 et #444, maintien du LOD et curseur caché. Code dans la branche [`stable`](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/tree/stable) |
| [amd-4.6.1-custom.1](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-custom.1) | test | 2026-12-09 | La stable + #134, #911, anisotropie 16x et effets par pixel aux valeurs de la console |

Une nouveauté passe d'abord par une version test. Elle rejoint la stable une fois jouée sans souci.

Pour préparer une version, compilez avec son nom, depuis `main` pour une test ou depuis `stable` pour une stable, puis faites le ZIP. Il arrive dans `target\custom-release\` :

```powershell
$env:LARP_RELEASE_VERSION = 'amd-4.6.1-test.2'
cargo build --release -p larp
powershell -ExecutionPolicy Bypass -File tools\custom-release\make-zip.ps1 -Version amd-4.6.1-test.2
```

## Crédits et licence

Tout le travail de fond revient aux équipes de [larp](https://github.com/larpcity/larp) et de [larp-amd](https://github.com/iceboerg00/larp-amd), ainsi qu'aux auteurs des pull requests citées plus haut. Ce dépôt n'est qu'un assemblage et un réglage.

Fork tenu par [Jarvis-69](https://github.com/Jarvis-69), avec [Claude](https://www.anthropic.com/claude) (Anthropic) pour l'intégration des pull requests, les patchs maison, les mesures et cette documentation. Le README d'origine de larp-amd, en anglais, est [sur son dépôt](https://github.com/iceboerg00/larp-amd#readme), et sa documentation est dans [`docs/`](docs/).

La licence est celle de larp : [GPL-3.0-or-later](LICENSE).
