# DraveNotitie

Een plakbriefje voor je bureaublad, met een lijstje om af te vinken. Rechtsboven in de hoek, groot en duidelijk, en het bewaart alles zelf.

![DraveNotitie](docs/scherm.jpg)

*Categorie: Tools en kantoor · versie 1.1.1*

## ▶️ Uitlegvideo

[![Bekijk de uitlegvideo](docs/video.jpg)](https://dravenlock.nl/video/DraveNotitie.mp4)

*Klik op het plaatje voor de uitlegvideo (Nederlands, 56 seconden).*

## ⬇️ Downloaden (Windows, niets installeren)

### [👉 Download DraveNotitie 1.1.1](https://github.com/mbrv4ever/DraveNotitie/releases/latest)

1. Klik op de link en download het **.zip**-bestand.
2. Pak het uit: rechtsklik → **Alles uitpakken...**
3. Dubbelklik op **DraveNotitie.exe**.

> Zie je een blauw scherm "Windows heeft uw pc beschermd"? Klik op **Meer informatie** → **Toch uitvoeren**.

## Wat kan het?

- **Toevoegen:** typ onderin een punt en druk op **Enter**.
- **Afvinken:** klik op een regel; er komt een groen vinkje en de regel wordt doorgestreept.
- **Aanpassen:** dubbelklik op een regel. **Weghalen:** klik op de **x** rechts van een regel.
- **Wis klaar:** alle afgevinkte punten in één keer weg.
- **Systeemvak:** met **_** gaat het briefje naar het systeemvak bij de klok; klik daar op het icoontje om het terug te halen.
- **Start met Windows** (aan/uit), en je kunt de titel veranderen.
- Verslepen aan de gele kop; het briefje onthoudt waar je het neerzet.
- **Draagbaar:** niets in AppData. Alles staat in `cache\notities.json` naast het programma.
- Nederlands of Engels, vanzelf volgens je Windows. Snelgids in beide talen in `docs/`.

## English

A sticky note for your desktop with a to-do list you can tick off. Add with Enter, click to tick, double-click to edit, "Clear done" removes ticked items. Hide it to the system tray by the clock and click the icon to bring it back. Optional start with Windows. Portable: everything is stored in `cache\notities.json` next to the program. Dutch or English, following your Windows language. See `docs/DraveNotitie-QuickGuide.pdf`.

## Vanaf de broncode

Geschreven in **Rust** (eframe/egui, tray-icon). Bouwen voor Windows:

```
cargo build --release
```

(Vanaf Linux: `cargo build --release --target x86_64-pc-windows-gnu` met mingw-w64.)

## Licentie

Vrije software onder de **GNU GPL v3.0** (zie [LICENSE](LICENSE)). Gemaakt door **Dravenlock** (Roger & Claudio). Donaties welkom, nooit verplicht: [paypal.me/roger076](https://paypal.me/roger076) · service@dravenlock.nl
