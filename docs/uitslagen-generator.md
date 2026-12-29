# App: Uitslagen-generator (510b · 510c · 510d · 520)

Bestand: `uitslagen-generator.html`

**Doel:** test-uitslagen genereren om Abacus te testen, ook de HSB- en CSB-functionaliteit die nog in ontwikkeling is.

**Invoer:**
- 110a (verkiezingsdefinitie)
- één of meer 230b (kandidatenlijsten, per kieskring)
- één of meer 110b (stembureaus, per gemeente)

**Uitvoer:**
- 510b per gemeente (GSB)
- 510c per HSB/kieskring
- 510d (CSB)
- 520 (CSB): zetelverdeling en gekozen kandidaten (sinds 26-11-2026)
- Alles optioneel ondertekend, met een Abacus-importzip per bestand.

**Getest tegen het XSD:** alle soorten (510b/c/d en 520) zijn geldig tegen het officiële XSD uit github.com/kiesraad/EML_NL. Getest met het voorbeeld en met de testbestanden van Abacus (GR, TK, PS2).

## 510b-formaat
Het formaat volgt `backend/src/eml/tests/eml510b_test.eml.xml` in kiesraad/abacus (EML_NL 1.3.1). Wat dat betekent:
- `kr:Schema`, `kr:CountingMethod` en `kr:Phase` staan in het bestand.
- Elk stembureau heeft een `kr:ReportingUnitType` en `kr:ReportingUnitInvestigations`.
- `Cast` = kiesgerechtigden (Abacus leest dit als `number_of_voters`).
- UncountedVotes: stempassen, volmachtbewijzen, kiezerspassen (niet bij GR), toegelaten kiezers, meer/minder getelde stembiljetten.

De afzender-ID's komen uit `backend/src/eml/committees.rs`: `CSB`, `HSB<n>` en de 4-cijferige gemeentecode. Bij HSB staat dat in Abacus nog uitgecommentarieerd (issue #3861).

## 520-formaat (XSD `520-result-kiesraad-strict.xsd` en de documentatie in EML_NL)
- Alleen gekozen lijsten en kandidaten, met `Elected` = yes (vast in het XSD).
- Per lijst met zetels eerst een Selection met AffiliationIdentifier, daarna de gekozen kandidaten.
- **`CandidateIdentifier Id` is de volgorde van verkiezing binnen de lijst (1 = eerste zetel), niet het nummer op de lijst.** ShortCode wordt meegenomen als de 230b die heeft.
- CandidateFullName (xnl:PersonName), Gender en QualifyingAddress worden uit de 230b overgenomen. QualifyingAddress is verplicht; ontbreekt die, dan vult de app de plaatsnaam van de verkiezing in.
- `Votes` = voorkeurstemmen (alleen als > 0, want het XSD vraagt een positiveInteger).
- `Ranking`: 1 = gekozen met voorkeurstemmen, 2 = op lijstvolgorde.
- De afzender is dezelfde als bij de 510d (standaard `CSB`). Ondertekend met de CSB-sleutel.

**Rekenregels voor de 520:**
- Zetels uit 110a `kr:NumberOfSeats`, of uit het veld in de app.
- Zetelverdeling met de wetskern `ZVW.verdeel` uit de app Controle zetelverdeling (Kieswet P 5–P 10). Kiesdelerdrempel bij TK en EP.
- Voorkeurdrempel uit 110a `kr:PreferenceThreshold`. Anders 50% bij minder dan 19 zetels en 25% in alle andere gevallen (sinds 27-12-2026 voor elk soort orgaan, zoals Abacus met `LARGE_COUNCIL_THRESHOLD`). Zo doet Abacus het ook (`get_eml_preference_threshold`).
- P 15: kandidaten met meer stemmen dan de drempel (strikt groter, zoals in Abacus) worden gekozen in volgorde van stemmen; bij gelijke stemmen telt de lijstvolgorde. Zijn er meer van zulke kandidaten dan zetels, dan beslist het lot.
- P 17: de overige zetels gaan in lijstvolgorde.
- Lotingen (restzetel, P 9, kandidaten) trekt de app met de seed. Ze worden gemeld in de controlelijst.

**Stellen en lijstengroepen (sinds 27-12-2026):**
- Dezelfde persoon wordt herkend aan de ShortCode uit de 230b, of anders aan voorletters, tussenvoegsel en achternaam. Zonder ShortCode maakt de app er een zoals OSV2020: de achternaam zonder tussenvoegsel en leestekens, ingekort tot 14 tekens min de voorletters, plus de voorletters zonder punten (bijvoorbeeld `GooijerMedemJK`); bij een dubbele een cijfer erachter. Getest: alle 1.166 ShortCodes van TK2025 en de 759 van PS2023 Noord-Brabant zijn gelijk aan die van de Kiesraad.
- Heeft een partij in alle kieskringen dezelfde lijst, dan is het een stel: stemmen per kandidaatnummer opgeteld, zoals voorheen.
- Heeft ze per kieskring verschillende lijsten, dan is het een **lijstengroep**. De zetels van de groep worden verdeeld volgens P 12 (groepskiesdeler, restzetels naar de grootste overschotten), P 13, P 15 en P 16 (voorkeurstemmen op de gezamenlijke lijsten), P 17 (lijstvolgorde) en P 18 (wie op meer lijsten gekozen zou zijn, telt op de lijst met de meeste stemmen). Dezelfde regels als in Zetelwacht, waar ze zijn vergeleken met het proces-verbaal P 22 van PS2023 Noord-Brabant en TK2025.
- **510d:** de kandidaten van een lijstengroep staan in het totaal per persoon, met alleen de ShortCode (zoals OSV2020 en de Kiesraad het doen); per hoofdstembureau met nummer en ShortCode. Andere lijsten per kandidaatnummer.
- **520:** de gekozenen van een groep in de volgorde van verkiezing: eerst met voorkeurstemmen (op aantal stemmen), dan op lijstvolgorde (op nummer, dan kieskring), elk met ShortCode.
- **Getoetst (27-12-2026):** met de echte 110a en 230b's van TK2025 (lijstengroep ChristenUnie, 17 lijsten), PS2023 Noord-Brabant (zes lijstengroepen), alle 21 waterschappen 2023 en GR2026 Hilversum uitslagen gemaakt en die in Zetelwacht ingelezen: bij alle 24 verkiezingen rekent Zetelwacht dezelfde zetels en gekozenen. De 510b/c/d en 520 zijn geldig tegen het XSD.
- Genereren voor TK2025 (346 gemeenten, 1.038 stembureaus) duurt in de browser ongeveer 4 seconden en geeft samen ruim 370 MB aan bestanden.

**Overleden kandidaten (P 19a, sinds 27-12-2026):** in het veld *Overleden kandidaten* noteer je `lijst:nummer` (bijvoorbeeld `6:1`) of een ShortCode. Zo iemand krijgt wel stemmen (die tellen mee voor de lijst), maar blijft buiten beschouwing bij de toewijzing van zetels, ook binnen een lijstengroep; de volgende kandidaat schuift door. Zo ging het bij Rijnland 2023: de overleden lijsttrekker van 50PLUS kreeg 16.408 stemmen, de zetel ging naar nummer 2. Zetelwacht meldt zo'n verschil tussen de 520 en zijn eigen berekening.

**Beperking:** gelijke overschotten (P 12) of gelijke stemmen op de grens (P 15) binnen een lijstengroep worden gemeld; de app beslist dan op kieskring of lijstvolgorde in plaats van door loting.

## Ondertekening (Abacus `backend/eml_signature`, compatibel met OSV2020-U)
**Sleutel en certificaat:**
- Per orgaan (GSB, HSB, CSB) een RSA-4096-sleutel.
- Zelfondertekend X.509v3-certificaat met sha256WithRSA en een serienummer van 160 bit, zonder extensies.
- Subject: C=NL, L, O=<ElectionIdentifier Id>, OU, CN, UID.
- Geldig tot 3 maanden na de verkiezing.

**UID per orgaan (instelbaar in de app):**
- GSB: `PSB<code>`. Dit is officieel en wordt door Abacus nu ondersteund.
- HSB: `HSB<n>`. Aanname: zo staat het in de Abacus-test `rejects_unsupported_uid_prefix`, en het komt overeen met de afzender-ID.
- CSB: `CSB`. Aanname.
- CN is "Gemeente X", "Hoofdstembureau X" of "Centraal stembureau X". Dit veld is alleen voor weergave.

**Handtekening (`.signature`):**
- CMS signedData in DER, versie 1, digest SHA-256.
- id-data met een lege OCTET STRING, plus het certificaat.
- SignerInfo zonder signed attributes, met rsaEncryption over de exacte bytes van het EML-bestand.

**Import in Abacus:**
- Een zip met precies één `X.eml.xml` en `X.eml.xml.signature`.
- Abacus controleert de handtekening tegen een eerder ingelezen `.crt`.
- Daarna vraagt Abacus om een deel van de SHA-256, in 16 groepen van 4 hex-tekens.

**Getest:** OpenSSL keurt alle handtekeningen (GSB, HSB, CSB) goed. De ASN.1-structuur is gelijk aan de fixture van Abacus. Nog niet getest in een draaiende Abacus.

**Sleutels:**
- Bewaard in localStorage, per verkiezing + UID.
- Export en import als .json.
- Alle .crt-bestanden zijn als zip te downloaden.

## Getoetst met de portaalcontrole en de samenhang (29-12-2026)
Gegenereerd bij de echte 110a en 230b van PS2023 Noord-Brabant (PS2, 2 kieskringen, lijstengroepen), EP2024 en TK2025 (20 kieskringen, lijstengroep van 17 lijsten), met alle bestanden (510b per gemeente, 510c per kieskring, 510d, 520). In de EML-validator: stap 3 (Uitslagenportaal) en stap 4 (samenhang) zonder fouten.

- Gevonden en opgelost: bij PS met meer kieskringen noemde de 510c de provincie als `kr:ElectionDomain`; nu de kieskring, zonder Id, zoals de bestanden van de Kiesraad (PS2023 Noord-Brabant). Het portaal vond de kieskring anders niet.
- rust-eml-nl keurt de 510d met lijstengroepen af (`CandidateIdentifier` met alleen `ShortCode`), net als de echte 510d van TK2025 en PS2023 Noord-Brabant. De generator volgt de Kiesraad.

## Open punten
- Het certificaatformaat voor HSB en CSB nalopen zodra Abacus het vastlegt.
- ReportingUnit-ID's voor 510c/510d (`HSB{n}::{gemeente}`, `HSB{n}`) en CSB-contest `alle` zijn nog niet tegen een echt bestand gecontroleerd.
- 510d telt kandidaatstemmen op per lijst-Id + kandidaat-Id.
- 510d en 520 tellen kandidaatstemmen op per lijst-Id + kandidaat-Id.
- De 520 testen tegen een echte 520 van OSV of de Kiesraad, en met de app Controle zetelverdeling.

## Welke uitslagen bij welke verkiezing (03-12-2026)
- HSB (510c) alleen bij TK, EP en PS met meer dan één kieskring (zonder 110a: PS2 wel, PS1 niet). Bij GR, AB, PS met één kieskring, BC/GC en KC leveren de gemeenten direct aan het CSB. EK: geen tellingen.
- 510d zonder HSB: GR (één gemeente) zonder `ReportingUnitVotes`; PS1 en AB één eenheid per gemeente (ID-formaat "Gemeente in 510d (zonder HSB)", standaard `{gemeente}`). Zo doen de echte Kiesraad-bestanden het ook (testset van het Uitslagenportaal).
- **Regels negeren** maakt toch alles, voor negatieve tests.
- Een uitgeschakelde knop staat ook uit (`lock()`); de keuze van de gebruiker wordt in `data-want` bewaard en komt terug als de knop weer kan.
- Getest met de portaalcontrole van de EML-validator (zie `docs/eml-validator.md`): het voorbeeld en GR2026 Westerwolde, PS2023 Drenthe, AB2023 Scheldestromen zonder fouten.
- Opgelost (03-12-2026): meerdere bestanden tegelijk kiezen las alleen het eerste in; de FileList wordt nu eerst gekopieerd.
