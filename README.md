# EML-tools

*Voorheen EML-hulpmiddelen. Het oude webadres `bonzo261.github.io/EML-hulpmiddelen` werkt niet meer; gebruik <https://bonzo261.github.io/EML-tools/>.*

Hulpmiddelen om testbestanden te maken en te controleren volgens de **EML_NL-standaard** van de Kiesraad: van verkiezingsdefinitie tot proces-verbaal. **Direct gebruiken: <https://bonzo261.github.io/EML-tools/>**

Elke app is één HTML-bestand dat helemaal in de browser draait. Er gaat niets naar een server.

> **Niet verbonden aan de Kiesraad.** Dit is een onafhankelijk hobbyproject. Het is niet gemaakt, gecontroleerd of goedgekeurd door de Kiesraad. Gebruik het alleen voor test en oefening, met fictieve gegevens. Controleer bestanden altijd tegen de officiële XSD's en modellen.

## Apps

| App | Bestand | EML |
|---|---|---|
| Verkiezingsdefinitie-maker | [`verkiezingsdefinitie.html`](verkiezingsdefinitie.html) | 110a |
| Stembureaus-maker | [`stembureaus.html`](stembureaus.html) | 110b (1.2.2 en 1.3.1) |
| Kandidatenlijsten-maker | [`kandidatenlijsten.html`](kandidatenlijsten.html) | 230b, 230c (totaallijsten met adressen), 210 (inlevering per lijst) |
| Uitslagen-generator | [`uitslagen-generator.html`](uitslagen-generator.html) | 510b, 510c, 510d, 520 (optioneel ondertekend) |
| PV-generator | [`pv-generator.html`](pv-generator.html) | leest 110a/b, 230b, 510b/c/d/r, 520; maakt PDF |
| Controleprotocol (GR26) | [`controleprotocol.html`](controleprotocol.html) | leest 110a/b, 230b, 510b/c/d; offline invoer via Excel |
| Data-analyse CSB (HCP) | [`hcp.html`](hcp.html) | leest 510a/b/c/d/q/r/s of het zip-bestand van OSV2020-U/Abacus; maakt a.csv, b.csv, c.csv |
| Controle zetelverdeling | [`zetelverdeling.html`](zetelverdeling.html) | leest 110a, 230b, 510b/c/d, 520 |
| EML-validator | [`eml-validator.html`](eml-validator.html) | kijkt 110a/b, 210, 230b/c, 510a–d en 520 na met de validator van de Kiesraad (ook in zip-bestanden), of de bestanden samen in het Uitslagenportaal passen, en of ze onderling kloppen |
| Invoer ongeldige stemmen (**alleen experimenteergemeenten**) | [`ongeldige-stemmen.html`](ongeldige-stemmen.html) | leest 110b, 230b, 510b; maakt een Excel-bestand om met meerdere mensen in te voeren |

Wat er per versie is veranderd, staat in [`CHANGELOG.md`](CHANGELOG.md). Wat er nog op de to-do-lijst staat, staat in [`WENSEN.md`](WENSEN.md).

De startpagina is [`index.html`](index.html), de gebruikershandleidingen staan in [`handleidingen.html`](handleidingen.html). Technische notities en bekende beperkingen per app staan in [`docs/`](docs/).

De volgorde waarin je de apps meestal gebruikt: **110a → 110b → 230b → 510 → PV / controleprotocol / data-analyse → controle zetelverdeling.** De EML-validator kun je na elke stap gebruiken. Invoer ongeldige stemmen staat los van deze volgorde en is alleen voor gemeenten in het experiment met het nieuwe stembiljet.

## Gebruiken

- **Online:** <https://bonzo261.github.io/EML-tools/>
- **Lokaal:** download de repository en open `index.html` in de browser. Laat de map `huisstijl/` naast de HTML-bestanden staan: daarin zitten het logo, de iconen en de lettertypen voor de PDF's van de PV-generator.

Externe afhankelijkheden, geladen vanaf een CDN (daarvoor is internet nodig):
- Google Fonts (IBM Plex)
- [SheetJS](https://sheetjs.com/) (xlsx) voor de Stembureaus-maker
- [ExcelJS](https://github.com/exceljs/exceljs) voor de Invoer ongeldige stemmen (van cdnjs)
- [pdfmake](http://pdfmake.org/) en [JSZip](https://stuk.github.io/jszip/) voor de PV-generator (van jsDelivr, met unpkg en cdnjs als reserve)

Sommige apps bewaren hun werk in `localStorage` van je browser. De Uitslagen-generator bewaart daar ook de testsleutels voor ondertekening. Die sleutels verlaten je browser alleen als je ze zelf exporteert. **Zet geëxporteerde sleutelbestanden (.json) nooit in deze repository.**

## Wensen

De belangrijkste punten op de to-do-lijst:
- kandidatenlijsten voor de Eerste Kamer per provincie;
- referenda en de TK-kieskring Bonaire;
- de nieuwe bestanden proef inlezen in Abacus, OSV en e-KS.

De volledige lijst staat in [`WENSEN.md`](WENSEN.md). Ideeën en fouten zijn welkom als [issue](https://github.com/Bonzo261/EML-tools/issues).

## Bronnen en dank

- De opbouw, teksten en opmaak van de processen-verbaal komen uit de Typst-sjablonen van [kiesraad/abacus](https://github.com/kiesraad/abacus) (`backend/templates`, EUPL-1.2).
- Het formaat van de 510-bestanden en de ondertekening volgen de testbestanden en de code van Abacus.
- De Controle zetelverdeling rekent volgens de tekst van de Kieswet en toetst de uitkomst aan een port van de zetelverdeling in Abacus (`backend/apportionment`), getest met alle eind-tot-eindtests daarvan.
- Het Controleprotocol volgt de controleprotocollen GR26 van de Kiesraad (november 2025).
- De Data-analyse CSB is een JavaScript-bewerking van het [Hulpmiddel ControleProtocol](https://github.com/kiesraad/HCP) van de Kiesraad (Copyright © 2024 Kiesraad, EUPL-1.2), commit `45cb5e5` van 11-02-2026, met de wijkdata (CBS) die daarbij hoort. De uitvoer is getest tegen het origineel en is byte voor byte gelijk.
- De EML-validator is de validator uit [kiesraad/rust-eml-nl](https://github.com/kiesraad/rust-eml-nl) (Copyright © Kiesraad, EUPL-1.2), commit `6299681`, ongewijzigd gecompileerd naar WebAssembly. De Rust-schil en de bouwstappen staan in [`eml-validator/`](eml-validator/), zie [`docs/eml-validator.md`](docs/eml-validator.md).
- De indeling van Nederland (kieskringen, waterschappen, deelgemeenten, kiescolleges) en de opbouw van de 110a-, 210-, 230b- en 230c-bestanden volgen [e-KS](https://github.com/kiesraad/e-ks), het kandidaatstellingssysteem van de Kiesraad (EUPL-1.2), stand 23-11-2026.
- PDF-lettertypen in `huisstijl/pv-fonts.js`: DM Sans (aangepast door de Kiesraad) en Geist Mono, beide onder de SIL Open Font License 1.1, uit `kiesraad/abacus`.

## Licentie

[EUPL-1.2](LICENSE), dezelfde licentie als Abacus.
