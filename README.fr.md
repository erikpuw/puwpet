<p align="center">
  <img src="assets/icon.svg" width="96" alt="Icône puwpet">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>Un petit animal 3D qui suit votre souris sur Windows.</b></p>

<p align="center">
  Quatre chats et deux chiens courent, roulent, bondissent et somnolent près du curseur.<br>
  Gratuit. L'installateur pèse environ 1 Mo.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <b>Français</b> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=Dernière" alt="Dernière version" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="Un chat siamois et un husky suivent le pointeur, roulent, bondissent dessus, ont le vertige, se lèchent la patte ou se grattent puis s'endorment"></p>

<p align="center"><sub>Le siamois à gauche et le husky à droite suivent la même souris.</sub></p>

> **Téléchargez uniquement depuis l'auteur.** puwpet est publié seulement sur [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet). Les copies venant d'autres sites peuvent avoir été modifiées.

[Installation](#installation) · [Animaux](#animaux) · [Moteur maison](#moteur-maison) · [Ce qu'il fait](#ce-quil-fait) · [Paramètres](#paramètres) · [Bon à savoir](#bon-à-savoir) · [Compilation](#compilation)

## Installation

1. Téléchargez `puwpet-setup-v*-x64.exe` depuis la [dernière version](https://github.com/erikpuw/puwpet/releases/latest) et ouvrez-le.
2. Choisissez votre langue en haut à droite.
3. Sélectionnez le dossier, les raccourcis et le démarrage avec Windows.
4. Cliquez sur **Installer**, puis sur **Terminer**.

Il faut Windows 10 ou 11 en 64 bits. Une nouvelle version conserve vos réglages. Pour désinstaller puwpet, ouvrez la liste des applications dans les Paramètres Windows.

<details>
<summary>Windows affiche un avertissement ?</summary>

L'installateur n'est pas signé numériquement, Windows peut donc demander confirmation. Si « Windows protected your PC » apparaît, cliquez sur **More info**, puis **Run anyway**.

</details>

## Animaux

<p align="center"><img src="assets/readme/pets.png" width="720" alt="Les six animaux debout, courant, assis, endormis, bondissant, roulant et étourdis"></p>

Chaque animal est dessiné en 3D et se tourne vers votre souris. Choisissez un chat siamois, noir, roux ou tuxedo, un corgi ou un husky. Les chiens tirent la langue quand ils sont assis et tous ouvrent la bouche pour miauler ou aboyer.

## Moteur maison

puwpet utilise puw3D-engine, notre propre moteur 3D, pour animer chaque animal.

Le corps, le pelage, les ombres douces et le mouvement de la queue viennent de ce moteur. Il est intégré dans puwpet : rien d'autre à installer. Son code source est privé.

## Ce qu'il fait

| Quand vous | Votre animal |
|---|---|
| Déplacez la souris | Marche ou court derrière et s'arrête à côté |
| Faites défiler la molette | Se met en boule et roule dans le sens du défilement |
| Tournez la souris en rond ou secouez fort | A le vertige et tombe avec des étoiles autour de la tête |
| Secouez doucement la souris | Cligne joyeusement des yeux et fait un tour |
| Cliquez | Pose une patte sur le point avec de petits traits |
| Maintenez le clic gauche et glissez | Bondit sur le pointeur et le retient avec ses pattes avant |
| Tapez au clavier | S'assoit avec un mini clavier et tape avec vous |
| Maintenez Ctrl | Reste en place pour se faire caresser |
| Maintenez Ctrl et le caressez | Se blottit et des cœurs montent, puis se met sur le dos |
| Laissez la souris immobile | S'assoit, appelle une fois et regarde autour. Le chat lèche sa patte, le chien se gratte et tourne en rond. Ensuite il s'étire et s'endort |

À l'arrêt, il remue la queue. La queue, les oreilles et les moustaches suivent chaque geste. Le miaulement ou l'aboiement s'affiche dans une bulle dans votre langue. Dès que vous bougez la souris, il repart.

## Paramètres

Cliquez sur l'icône du chat près de l'horloge. Tout change instantanément.

<p align="center"><img src="assets/readme/settings-fr.png" width="560" alt="Fenêtre des paramètres de puwpet"></p>

Il y a trois tailles et 11 langues : vietnamien, anglais, chinois simplifié, coréen, japonais, thaï, russe, espagnol, portugais, allemand et français.

Le pointeur devient un petit point noir. Pour garder la flèche blanche, désactivez « Curseur en point ». « Rendu plat » donne un style plus dessin animé.

L'onglet « À propos » affiche la version avec des boutons pour ouvrir GitHub et le site web.

## Bon à savoir

- Vous pouvez toujours cliquer sur tout ce qui se trouve sous l'animal.
- Pendant les jeux et vidéos en plein écran, il se cache et le curseur normal revient.
- Pour quitter, faites un clic droit sur l'icône du chat près de l'horloge ou cliquez sur « Quitter » dans les paramètres.
- puwpet n'utilise pas internet.
- Quand vous tapez, il sait seulement qu'une touche a été pressée, jamais laquelle.

## Compilation

Le code de ce dépôt ne peut pas être compilé seul car puw3D-engine est privé. Pour utiliser puwpet, [téléchargez l'installateur](https://github.com/erikpuw/puwpet/releases/latest).

## Licence

[MIT](LICENSE) pour le code de ce dépôt. puw3D-engine n'est pas inclus. Les bibliothèques utilisées figurent dans [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Remerciements

L'idée d'un animal qui suit le curseur et plusieurs gestes viennent de [PetCursor](https://github.com/DivXPro/PetCursor) et [cat-cursor](https://github.com/brocketdesign/cat-cursor). puwpet possède ses propres dessins et son propre code. Aucun de ces projets n'est affilié à puwpet.
