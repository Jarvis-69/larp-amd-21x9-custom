# RX 6000 · 21:9 · test 2 (larp-amd 4.6.1 + #134, #911)
Version **test** de larp-amd 4.6.1 pour Radeon RX 6000 et écran 21:9 : la version stable, plus des nouveautés à essayer.

> **Version test** : la distance de détail 1.5 n'a pas encore été jouée. La version stable est [amd-4.6.1-stable.1](https://github.com/Jarvis-69/larp-amd-rx6000-21x9-custom/releases/tag/amd-4.6.1-stable.1).

### Nouveautés depuis la test 1
- **Rendu équilibré** : 0,58 de la définition (environ 2000x832) au lieu de 0,54, pour une image plus fine.
- **Ombres du soleil** aux valeurs de la console.
- **Distance de détail des objets à 1.5** (`lod_scale`) : les arbres et les objets passent en HD plus loin, donc les groupes d'arbres qui changent d'un coup se voient moins.
- **Plus de curseur caché à la manette** : ce patch est retiré du code.
- **Release automatique** : le ZIP est compilé et publié par GitHub Actions depuis le code de l'étiquette, avec la même version de Rust et le même compilateur de shaders (DXC 1.9.2602) que le build testé.

### Installation
1. Installez [larp-amd 4.6.1](https://github.com/iceboerg00/larp-amd/releases/tag/amd-4.6.1).
2. Faites d'abord une copie de vos `bin\larp.exe`, `bin\launch.ps1`, `options.ini` et `data\7952987A\settings.ini`.
3. Copiez le contenu du ZIP par-dessus le dossier, puis adaptez `resolution` et `language` dans `settings.ini`.
4. En venant de larp-amd 4.6.1 ou de la stable, tous les shaders sont recompilés au premier lancement : 20 à 40 minutes sur l'écran d'accueil. En venant de la test 1, rien n'est recompilé.

### Mesures (RX 6900 XT, 3440x1440)
Avant la distance de détail 1.5 : 29,6 FPS calculés à charge égale, 27,9 FPS médians, environ 54 FPS affichés avec XeSS 2x. Avec 1.5 : à mesurer.
