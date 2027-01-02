<p align="center">
  <img src="assets/icon.svg" width="96" alt="puwpet-Symbol">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>Ein kleines 3D-Haustier, das deinem Mauszeiger unter Windows folgt.</b></p>

<p align="center">
  Vier Katzen und zwei Hunde rennen, rollen, springen und schlafen neben deinem Cursor.<br>
  Kostenlos. Der Installer ist rund 1 MB groß.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <b>Deutsch</b> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=Aktuell" alt="Aktuelle Version" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="Eine Siamkatze und ein Husky folgen dem Zeiger, rollen, springen darauf, werden schwindelig, lecken eine Pfote oder kratzen sich und schlafen ein"></p>

<p align="center"><sub>Links die Siamkatze, rechts der Husky — beide folgen derselben Maus.</sub></p>

> **Nur beim Autor herunterladen.** puwpet erscheint ausschließlich unter [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet). Kopien von anderen Seiten können verändert sein.

[Installation](#installation) · [Haustiere](#haustiere) · [Eigene Engine](#eigene-engine) · [Funktionen](#funktionen) · [Einstellungen](#einstellungen) · [Gut zu wissen](#gut-zu-wissen) · [Kompilieren](#kompilieren)

## Installation

1. Lade `puwpet-setup-v*-x64.exe` aus der [aktuellen Version](https://github.com/erikpuw/puwpet/releases/latest) herunter und öffne die Datei.
2. Wähle oben rechts deine Sprache.
3. Lege Ordner, Verknüpfungen und den Autostart fest.
4. Klicke auf **Installieren** und dann auf **Fertig**.

Benötigt wird Windows 10 oder 11 (64-Bit). Ein Update behält deine Einstellungen bei. Zum Entfernen öffne die App-Liste in den Windows-Einstellungen.

<details>
<summary>Windows zeigt eine Warnung?</summary>

Der Installer ist nicht digital signiert, daher fragt Windows eventuell vor dem Öffnen nach. Klicke bei «Windows protected your PC» auf **More info** und dann auf **Run anyway**.

</details>

## Haustiere

<p align="center"><img src="assets/readme/pets.png" width="720" alt="Die sechs Haustiere im Stehen, Laufen, Sitzen, Schlafen, Springen, Rollen und schwindelig"></p>

Jedes Tier wird in 3D gezeichnet und dreht sich zur Maus. Zur Auswahl stehen Siamkatze, schwarze, rote und Tuxedo-Katze sowie Corgi und Husky. Die Hunde strecken im Sitzen die Zunge heraus, und alle Tiere öffnen beim Miauen oder Bellen das Maul.

## Eigene Engine

puwpet nutzt puw3D-engine, unsere selbst entwickelte 3D-Engine, für jedes Haustier.

Körper, Fell, weiche Schatten und das Schwanzwedeln stammen aus dieser Engine. Sie ist direkt eingebaut, du musst nichts extra installieren. Der Quellcode ist nicht öffentlich.

## Funktionen

| Wenn du | Dein Haustier |
|---|---|
| Die Maus bewegst | Läuft oder rennt hinterher und bleibt daneben stehen |
| Scrollst | Rollt sich zusammen und kugelt in Scrollrichtung |
| Die Maus kreisen lässt oder stark schüttelst | Wird schwindelig und kippt um, mit Sternen über dem Kopf |
| Die Maus sanft schüttelst | Blinzelt fröhlich und dreht sich einmal |
| Klickst | Setzt eine Pfote auf den Punkt und kleine Striche fliegen weg |
| Links hältst und ziehst | Springt auf den Zeiger und hält ihn mit den Vorderpfoten fest |
| Tippst | Setzt sich mit einer winzigen Tastatur hin und tippt mit |
| Ctrl gedrückt hältst | Bleibt stehen, damit du es streicheln kannst |
| Ctrl hältst und es mit der Maus streichelst | Schmiegt sich an und Herzchen steigen auf; bald dreht es sich auf den Rücken |
| Die Maus ruhig lässt | Setzt sich, ruft einmal und schaut sich um. Katzen lecken die Pfote, Hunde kratzen sich und hüpfen. Dann streckt es sich und schläft ein |

Im Stehen wedelt es mit dem Schwanz. Schwanz, Ohren und Schnurrhaare schwingen leicht nach. Miau oder Wuff erscheint in einer kleinen Sprechblase in deiner Sprache. Bewegst du die Maus, folgt es dir sofort wieder.

## Einstellungen

Klicke auf das Katzensymbol neben der Uhr. Jede Änderung wirkt sofort.

<p align="center"><img src="assets/readme/settings-en.png" width="420" alt="Einstellungsfenster von puwpet"></p>

Es gibt drei Größen und 11 Sprachen: Vietnamesisch, Englisch, Vereinfachtes Chinesisch, Koreanisch, Japanisch, Thailändisch, Russisch, Spanisch, Portugiesisch, Deutsch und Französisch.

Der Zeiger wird zu einem kleinen schwarzen Punkt. Für den weißen Pfeil deaktiviere «Mauszeiger als Punkt». «Flache Schattierung» sorgt für einen schlichteren Cartoon-Stil.

Unter «Über» siehst du die Version sowie Schaltflächen für GitHub und die Website.

## Gut zu wissen

- Alles unter dem Haustier bleibt ganz normal anklickbar.
- Bei Vollbild-Spielen und -Videos versteckt es sich und der normale Zeiger kehrt zurück.
- Zum Beenden mache einen Rechtsklick auf das Katzensymbol neben der Uhr oder nutze «Beenden» in den Einstellungen.
- puwpet nutzt kein Internet.
- Beim Tippen erkennt es nur, dass eine Taste gedrückt wurde — niemals welche.

## Kompilieren

Der Code hier lässt sich nicht allein bauen, da puw3D-engine privat ist. Zum Nutzen von puwpet [lade den Installer herunter](https://github.com/erikpuw/puwpet/releases/latest).

## Lizenz

[MIT](LICENSE) für den Code in diesem Repository. puw3D-engine ist nicht enthalten. Verwendete Bibliotheken stehen in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Danksagung

Die Idee eines Haustiers am Mauszeiger und viele Bewegungen wurden von [PetCursor](https://github.com/DivXPro/PetCursor) und [cat-cursor](https://github.com/brocketdesign/cat-cursor) inspiriert. Grafiken und Code von puwpet sind eigenständig. Beide Projekte sind nicht mit puwpet verbunden.
