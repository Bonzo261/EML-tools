# App: Data-analyse CSB (HCP, onderdeel A)

Bestand: `hcp.html`

Een JavaScript-bewerking van het [Hulpmiddel ControleProtocol (HCP)](https://github.com/kiesraad/HCP) van de Kiesraad, voor onderdeel A van het controleprotocol CSB (GR26). Gebouwd en getest op 01-12-2026, op basis van commit `45cb5e5` (11-02-2026).

## Licentie
- HCP: Copyright © 2024 Kiesraad, EUPL-1.2 "or later". De bewerking valt ook onder de EUPL-1.2, net als deze repository.
- De voettekst van de app noemt de bron, het commit, de licentie, de wijzigingen, "geen officieel hulpmiddel / geen garantie" en de herkomst van de wijkdata.
- In de kop staat "Onofficiële bewerking van kiesraad/HCP". Gebruik de naam of het merk van de Kiesraad niet alsof dit een officieel hulpmiddel is.

## Werking
- **Invoer:** het zip-bestand van OSV2020-U of Abacus, of een `.eml.xml` (510a/b/c/d/q/r/s).
  - Net als `cli.py` neemt de app de eerste binnenste `.zip` en daarin het eerste `.eml.xml`.
  - **Afwijking:** een zip met direct een `.eml.xml` erin wordt ook geaccepteerd.
  - Meerdere bestanden tegelijk mag.
- **Wijkdata:**
  - meegeleverd (`zip_to_neighbourhood_2024.parquet`, de standaard van de CLI);
  - geen;
  - een eigen CSV met precies `zip_code,neighbourhood_code,ambiguous`.
- **Uitvoer:**
  - tellers en tabbladen voor A, B en C;
  - downloads van `a.csv`, `b.csv`, `c.csv` en een zip met alle drie;
  - de SHA-256 van het telbestand en van het zip-bestand.
- **Instellingen:** vast, zoals in `eml.py`. Protocolversie `GR2026`.

## Getrouwheid
- Elke functie is een-op-een vertaald: `xml_parser`, `eml`, `protocol_checks`, `neighbourhood`, `csv_write` en `eml_types`.
- Afronding zoals Python (half naar even, op de exacte binaire waarde), inclusief `-0.0%` en het int-0-geval (`0%`).
- CSV-quoting zoals de `csv`-module van Python.
- Een eigen XML-parser die zich gedraagt als ElementTree en entiteitsdeclaraties weigert, zoals defusedxml.
- **Getest tegen het origineel:** 120 synthetische 510-bestanden met echte postcodes en randgevallen, de test-EML's uit de HCP-repo en 10 extra randgevallen, steeds met en zonder wijkdata. Alle 274 uitvoeren waren byte voor byte gelijk, en in dezelfde gevallen gaven beide een fout.

## Wijkdata in de pagina
- De parquet (zstd) is omgezet naar een compact formaat: gzip en base64 in `<script type="text/plain" id="nbhdata">`.
  - Opbouw: uint32 lengte van de codes, uint32 lengte van de body, de wijkcodes gescheiden door `\n`, varint-delta's van `pc4*676 + letter1*26 + letter2`, en runs (lengte, code-index).
- Alleen postcodes met precies één rij krijgen een wijk.
- Omvang: 465.606 postcodes en 3.386 wijken, ongeveer 150 KB.

## Bekende beperkingen
- Nog niet getest met een echt zip-bestand uit OSV2020-U of Abacus.
- Bij een nieuwe versie van HCP moet de app worden bijgewerkt.
- Het gebruik van de naam HCP is niet afgestemd met de Kiesraad.
