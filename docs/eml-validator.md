# EML-validator (`eml-validator.html`)

De validator van de Kiesraad uit [kiesraad/rust-eml-nl](https://github.com/kiesraad/rust-eml-nl), gecompileerd naar WebAssembly zodat hij in de browser draait. Bedoeld om de bestanden uit de andere EML-tools te testen.

- **Bron:** rust-eml-nl, commit `6299681fc0a7a6030b2a4b8244ca791d1c640522` (24-11-2026), crate `eml-nl` 0.8.1. Copyright © Kiesraad, EUPL-1.2.
- **Licentie van de bewerking:** EUPL-1.2, net als de rest van de repository.
- **Artifact:** https://claude.ai/artifact/VuNq776hpk9CoRLs3TbNFp (zonder terugknop en iconen; capability `downloads`).

## Opbouw

| Bestand | Inhoud |
|---|---|
| `eml-validator/Cargo.toml` | Crate `eml-validator-web`, met `eml-nl` als git-afhankelijkheid op een vaste commit |
| `eml-validator/src/lib.rs` | De schil: roept `EML::parse_eml` aan (dezelfde aanroep als `bin/eml-validator.rs` van de Kiesraad) en zet de uitkomst om naar JSON |
| `eml-validator/src/main.rs` | Dezelfde schil als gewoon programma, voor de vergelijkingstest |
| `eml-validator/check.mjs` | Draait de wasm in Node met dezelfde uitvoer als het gewone programma |
| `eml-validator/page.html` | De pagina, met `@@WASM@@` als plek voor de wasm |
| `eml-validator/embed.py` | Zet de wasm (gzip + base64) in `page.html` en schrijft `eml-validator.html` |
| `.github/workflows/eml-validator.yml` | Bouwt, test en zet de wasm in de pagina |
| `eml-validator.html` | Het resultaat: één bestand van ongeveer 0,5 MB |

De wasm heeft geen imports en wordt zonder wasm-bindgen aangesproken:

- `ev_alloc(len)` en `ev_free(ptr, len)` voor de invoer;
- `ev_validate(ptr, len, strict)`;
- daarna staat de JSON op `ev_out_ptr()` met lengte `ev_out_len()`.

De JSON bevat `type`, `name`, `size`, `strict`, `warnings` en `fatal`. Elke melding heeft:

- `code`: de naam van de variant van `EMLErrorKind`;
- `args`: de elementnamen en waarden;
- `detail`: de onderliggende melding;
- `msg`: de Engelse tekst van de validator;
- `start`, `end`, `line` en `col`.

Bij `EMLError::Multiple` worden de eerdere fouten waarschuwingen en is de laatste de fatale fout. Na een crash (panic = abort) maakt de pagina een nieuwe instantie.

## Standen
- **Standaard** = `EMLParsingMode::StrictFallback`. Zo werkt de CLI zonder opties.
- **Strikt** = `EMLParsingMode::Strict` (`--strict`).

## Vertaling
De pagina vertaalt elke `code` naar een Nederlandse melding met uitleg. Ook de `detail`-teksten worden vertaald, zoals de meldingen van chrono en van `ParseIntError` en die van de waardetypen in `src/utils`.

- Een onbekende code toont de Engelse tekst. Een nieuwe versie van de Kiesraad werkt dus altijd, maar is misschien niet helemaal vertaald.
- `NominationDateNotBeforeElectionDate`: de Engelse tekst zegt dat de kandidaatstelling niet vóór de verkiezing mag liggen. De code controleert het omgekeerde (`election_date.validate_is_after(nomination_date)`). De Nederlandse melding volgt de code.

## Bijwerken naar een nieuwe versie van rust-eml-nl
1. Ga op GitHub naar Actions → "EML-validator bouwen" → Run workflow, en vul de volledige commit-hash in.
2. De workflow past `Cargo.toml` en het commitnummer in `page.html` aan.
3. Hij bouwt de wasm en de gewone versie, draait beide op alle `test-files` van die commit (standaard en strikt) en stopt als de uitkomst verschilt.
4. Daarna schrijft hij `eml-validator.html` en legt de wijziging vast.
5. Loop zelf `src/error.rs` na op nieuwe varianten en vul de vertaling in `page.html` aan. Werk ook de datum in deze notitie en de lijst met documenten en versies in de pagina bij.

Bij elke push naar `main` die iets in `eml-validator/` verandert, bouwt dezelfde workflow de pagina opnieuw. Er is geen `Cargo.lock`: de afhankelijkheden van `eml-nl` worden bij elke build opnieuw opgezocht.

## Getest (02-12-2026)
- De eerste wasm is lokaal gebouwd met `-Zbuild-std`, met dezelfde broncode als in de workflow. Hij gaf dezelfde JSON als de gewone build op de 72 testbestanden van rust-eml-nl, in beide standen. In headless Chrome gaf de pagina ook dezelfde uitkomst.
- Bestanden uit de EML-tools zelf, ook binnen zip-bestanden en zips in zips:
  - 110a: alle soorten verkiezingen, in 1.3.1, 1.3 en 1.2.2;
  - 230b en 230c: de voorbeelden voor de gemeenteraad en de Tweede Kamer;
  - 110b: het voorbeeld;
  - 510b, c, d en 520: het voorbeeld, CSO en DSO;
  - alles samen 70 bestanden.
- Meldingen in die test:
  - **110a BC, GC en BR** (stadsdelen): `kr:NumberOfSeats` is leeg als je geen zetels invult. Daarnaast verwacht de validator voorkeurdrempel 25, terwijl de app 50 invult.
  - **110a KC:** de Id `KCCN2027_Bonaire` wordt afgekeurd. De Kiesraad verwacht dat de Id begint met `KC` en direct daarna het jaar (`^(EP|EK|TK|GR|BC|GC|ER|PS|AB|NR|PR|LR|IR|KC)2\d\d\d…`). Opgelost op 29-12-2026: de Verkiezingsdefinitie-maker schrijft nu `KC2027_Bonaire`.
  - **110a KC in 1.2.2:** de validator meldt dat KC pas vanaf 1.3 bestaat. De app waarschuwt daar zelf ook al voor.
  - Alle andere bestanden waren goed, ook in de strikte stand.
- Op een smal scherm (390 px) loopt de pagina niet buiten beeld.

- De eerste run van de workflow (02-12-2026, rustc 1.100.1) gaf 72 van de 72 gelijk, in beide standen. Die wasm staat nu in de pagina en gaf in headless Chrome dezelfde uitkomst op alle bestanden hierboven.

## Controle voor het Uitslagenportaal (03-12-2026)
Stap 3 op de pagina, eigen JavaScript in `page.html` (zoek op `// ---------- Uitslagenportaal`). Geen onderdeel van rust-eml-nl. Volgt de importers in `backend/file_import/utils/` van [kiesraad/uitslagenportaal](https://github.com/kiesraad/uitslagenportaal), branch `dev`, stand 03-12-2026.

- Leest elk bestand met `DOMParser`, los van de wasm. Bestanden met dezelfde SHA-256 (los en in een Abacus-importzip) tellen één keer.
- Groepeert op de code vóór `_` in `ElectionIdentifier Id`, zoals het portaal de `ElectionConfig` zoekt.
- Controleert wat het portaal doet:
  - 510b: `AuthorityIdentifier` → regio met `RegionNumber` = `int(Id)` als tekst én exacte naam (`0654` → `654`);
  - 510c: één `kr:ElectionDomain` → KIESKRING op nummer en naam, of alleen naam (PS, zonder Id); zonder ElectionDomain `AuthorityIdentifier Id` = `HSB<n>`; deeltellingen: naam zonder "gemeente" (hoofdletterongevoelig) = gemeente onder die kieskring;
  - 510d en 520: precies één regio van de soort CSB (TK/EP STAAT, PS PROVINCIE, AB WATERSCHAP, GR GEMEENTE); 510d-deeltellingen: GEMEENTE als het CSB één directe onderliggende regio heeft, anders KIESKRING;
  - contest: EP één contest; `alle` met een deeltelling → contest met die naam uit de 230b; anders het Id uit de 110a of 230b;
  - lijsten: `AffiliationIdentifier Id` in een 230b; kandidaten: nummer bij die lijst in de 230b van de contest; 510b vereist een nummer, 510c/d mogen `ShortCode` als die in een deeltelling bij een nummer staat;
  - 230b: precies één `Contest`, elke lijst een Id; lijst zonder naam → "Blanco Lijst N";
  - stembureaus: "(postcode: …)" in de tekst, dubbele Id's; `kr:CreationDateTime` bij 510/520; 110b, 510a, 210, 230c worden niet ingelezen.
- Niveaus: fout (portaal weigert of import breekt af), let op, info. Ook in het rapport. Test-hook: `__ev.portalCheck()`.
- Bijwerken: als het portaal zijn importers wijzigt, deze lijst en de code nalopen.

**Getest (03-12-2026)** in headless Chrome:
- de testbestanden van het portaal (GR2026 Westerwolde, PS2023 Drenthe, AB2023 Scheldestromen): geen fouten, alleen info (geen postcodes in GR, "Blanco Lijst 12", gemeentenummer 0654);
- bewust kapotte varianten: andere gemeentenaam, lijst 99, onbekende kandidaat, verkeerde deeltellingnaam, dubbel stembureau, buitenlandse postcode, geen CreationDateTime, ontbrekende 110a, kapotte XML: alle gemeld;
- het voorbeeld van de Uitslagen-generator (GR2026 Juinen): de oude versie maakte bij GR een 510c en een deeltelling in de 510d, die het portaal weigert. Opgelost in de Uitslagen-generator van 03-12-2026 (artifact `1796296993-ae83`); daarna kwamen het voorbeeld en de 110a/230b van GR2026 Westerwolde, PS2023 Drenthe en AB2023 Scheldestromen zonder fouten door de controle.

## Onderlinge samenhang (29-12-2026)
Stap 4 op de pagina, eigen JavaScript in `page.html` (zoek op `// ---------- samenhang`). Geen onderdeel van rust-eml-nl. Groepeert op dezelfde code als stap 3 en slaat over wat ontbreekt.

- Optellingen in 510b/c/d, per totaal en per stembureau of deeltelling: lijst = som kandidaten, `TotalCounted` = som lijsten, totaal = som deeltellingen (ook `RejectedVotes` per ReasonCode). Fout.
- 510b tegen de 110b met hetzelfde gemeentenummer: `PollingStation Id` tegen het nummer na `SB` in `ReportingUnitIdentifier Id`. Let op, beide richtingen.
- Deeltellingen in 510c/510d tegen de 510b (gemeentenummer, ook `HSB3::0106`) of 510c (`HSB<n>`) van dat gebied; bij GR de 510d zonder deeltellingen tegen de enige 510b. Fout.
- 520: aantal kandidaten met `Elected` yes = `NumberOfSeats` uit de 110a; gekozenen staan in een 230b. Fout.
- Test-hook: `__ev.samenCheck()`.

**Getest (29-12-2026)** in headless Chrome: TK2025 (110a, 18 × 230b, 20 kieskringtellingen, 510d, 520; 43 controles), PS2023 Noord-Brabant, GR2026 Hilversum en de voorbeeldsets in `voorbeelden/`: alles klopt. Bewust kapotte varianten (kandidaat +3 in een stembureau, ander stembureaunummer in de 110b, een gekozene minder, kieskringtotaal +10): alle gemeld. De ingekorte testbestanden van het Uitslagenportaal geven terecht fouten in de optellingen.

## Open punten
- Nagaan of het artifact WebAssembly mag starten. De site doet dat wel.
