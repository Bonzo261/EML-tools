# Wijzigingen

Wat er per update is veranderd, nieuwste bovenaan. De precieze verschillen per bestand staan in de [commitgeschiedenis](https://github.com/Bonzo261/EML-tools/commits/main).

## 30-12-2026: Blanco lijsten die per kieskring verschillen

### Kandidatenlijsten-maker (`kandidatenlijsten.html`)
- **Blanco lijst per kieskring:** een blanco lijst (zonder aanduiding) die per kieskring of per groep kieskringen verschilt, werd een lijstengroep. Een lijstengroep vraagt dezelfde aanduiding, dus dat kan niet. Nu wordt elke versie een eigen lijst met een eigen nummer, achter de partijen (artikel I 13 en I 14 Kieswet). Het totaaloverzicht toont die nummers en zegt van welke lijst ze een andere versie zijn.
- Een partij die niet overal meedoet, houdt in elke kieskring hetzelfde nummer; daar veranderde niets aan.

### Wensenlijst
- Twee wensen geschrapt. Een gemachtigde hoort alleen bij een kandidaat die buiten Nederland woont (artikel H 10), en dat doet de maker al. Een partij heeft in alle kieskringen hetzelfde lijstnummer (artikel I 12 en I 13); alleen losse lijsten zonder aanduiding kunnen per kieskring een ander nummer hebben, en dat is hierboven opgelost.

## 29-12-2026: Werk bewaren in de browser

### Kandidatenlijsten-maker en Verkiezingsdefinitie-maker
- **Na herladen verder:** beide apps bewaren je werk in deze browser (localStorage). De Kandidatenlijsten-maker onthoudt de ingelezen definitie en alle instellingen, met het startgetal, en maakt dezelfde lijsten opnieuw; de Verkiezingsdefinitie-maker onthoudt alle antwoorden en de indeling.
- Het blijft op je eigen computer; er gaat niets naar een server. *Opnieuw beginnen* wist het bewaarde werk.

## 29-12-2026: Bonaire in de TK-definitie en loting in de PV-generator

### Verkiezingsdefinitie-maker (`verkiezingsdefinitie.html`)
- **Tweede Kamer en Europees Parlement:** met *Gemeenten opnemen in de indeling* staan nu ook Bonaire, Sint Eustatius en Saba (9001–9003) in kieskring 20 Bonaire, en het briefstembureau NBSB (9010) in kieskring 12 's-Gravenhage, zoals in de definities van TK2025 en EP2024 van de Kiesraad.

### PV-generator (`pv-generator.html`)
- **Loting bij gelijke stand:** vul onder *Uitkomst van de loting* in welke lijst een restzetel kreeg, van welke lijst de zetel afgaat bij een volstrekte meerderheid (P 9), of welke kandidaten met evenveel stemmen gekozen zijn. De zetelverdeling en het PV gaan daarvan uit. Eerder koos de app altijd de eerste.
- **Lijstuitputting (P 10) verbeterd:** bij het herverdelen van de zetels van een uitgeputte lijst telde de app niet mee dat een andere lijst daarbij zelf ook uitgeput raakte; zo kon een lijst meer zetels krijgen dan kandidaten. Gevonden met het voorbeeld PS2027 Oost-Holland; nu gelijk aan de 520.
- Een lijst zonder zetel met een kandidaat boven de voorkeurdrempel liet het opmaken vastlopen (gevonden met de echte bestanden van GR2026 Hilversum). Opgelost.
- Getoetst met de echte bestanden van PS2023 Noord-Brabant, TK2025 en GR2026 Hilversum: de zetelverdeling is gelijk aan de 520.

## 29-12-2026: Controleprotocol leest een eigen spreadsheet

### Controleprotocol (`controleprotocol.html`)
- **Eigen spreadsheet inlezen:** naast het Excel van de app leest de app nu ook een spreadsheet zoals die van de Kiesraad, met rijen per stembureau of gemeente, kolommen “Lijst 3”, “Lijst 7” enzovoort en onderaan Totaal. Na de loting neemt ze de aantallen van de gelote lijsten over, alleen in lege vakken. Verschillen met wat al is ingevuld en een Totaal dat niet klopt, worden gemeld.
- Vóór de loting neemt ze uit zo'n spreadsheet de stembureaus over, als er nog geen 110b is ingelezen. Plakken kan nog steeds.

## 29-12-2026: EML-validator controleert de samenhang

### EML-validator (`eml-validator.html`)
- **Nieuwe stap 4, Klopt het onderling?** De app legt de bestanden van één verkiezing naast elkaar: tellen de stemmen op (lijst en kandidaten, totaal en stembureaus), staan de stembureaus uit de telling in de 110b, is de totaaltelling gelijk aan de tellingen van de gemeenten of kieskringen, en zijn er in de 520 evenveel gekozenen als zetels.
- Getoetst met de echte bestanden van TK2025, EP2024 (alle 346 gemeentetellingen), PS2023 Noord-Brabant en GR2026 Hilversum: daar klopt alles. De bevindingen staan ook in het rapport.

### Uitslagen-generator (`uitslagen-generator.html`)
- **Provinciale Staten met meer kieskringen:** de 510c noemt nu de kieskring als domein, niet de provincie, zoals de bestanden van de Kiesraad. Het Uitslagenportaal vond de kieskring anders niet.
- Getoetst: uitslagen bij de echte definities en kandidatenlijsten van PS2023 Noord-Brabant, EP2024 en TK2025, met alle tellingen, komen zonder fouten door de controle voor het Uitslagenportaal en de controle van de samenhang.

## 29-12-2026: Geldige voorbeeldbestanden

### Alle apps met een voorbeeldknop
- **Eén voorbeeldset:** de Uitslagen-generator, het Controleprotocol, de PV-generator en de Kandidatenlijsten-maker gebruiken nu dezelfde fictieve bestanden: gemeenteraad Juinen 2026, Provinciale Staten Oost-Holland 2027 en een verkiezingsdefinitie voor de Tweede Kamer 2029. De oude ingebouwde voorbeelden werden door de EML-validator afgekeurd.
- **Downloaden:** de bestanden staan ook los in de map [`voorbeelden/`](voorbeelden/), om zelf in te lezen of te vergelijken. Ze zijn gemaakt met de apps zelf en geldig volgens de EML-validator, ook in de strikte stand.
- **Controleprotocol:** de knop *Testwaarden invullen* neemt de stemmen over uit de voorbeeld-510b, zodat de controle daarna klopt.
- **PV-generator:** het voorbeeld Provinciale Staten heeft nu vier gemeenten in plaats van twee.

## 29-12-2026: Verkiezingsdefinitie-maker: kiescolleges en stadsdelen

### Verkiezingsdefinitie-maker (`verkiezingsdefinitie.html`)
- **Kiescolleges:** het verkiezings-Id is nu `KC<jaar>_<eiland>` (bijv. `KC2027_Bonaire`) of `KC<jaar>_Niet_ingezetenen`, zoals e-KS het opbouwt. Het oude `KCCN2027_Bonaire` werd door de EML-validator afgekeurd.
- **Stadsdelen, bestuurs- en gebiedscommissies (BC, GC, BR):** zolang het aantal zetels leeg is, staan downloaden en kopiëren uit. Eerder kon een bestand met een lege `kr:NumberOfSeats` worden gedownload.
- **Voorkeurdrempel:** de app blijft artikel P 15 Kieswet volgen (50% bij minder dan 19 zetels). Een info-melding legt uit dat de EML-validator en Abacus bij BC/GC 25% verwachten, en de EML-validator bij een kiescollege 50%.

## 27-12-2026: Uitslagen-generator met overleden kandidaten

### Uitslagen-generator (`uitslagen-generator.html`)
- **Overleden kandidaten (P 19a):** nieuw veld bij vraag 2. Noteer `lijst:nummer` of een ShortCode; die kandidaat krijgt wel stemmen maar geen zetel, en de volgende schuift door. Werkt ook binnen een lijstengroep. Zo ging het echt bij Rijnland 2023 (50PLUS).
- Ontbreekt de voorkeurdrempel in de 110a, dan geldt bij minder dan 19 zetels 50% voor elk soort orgaan, niet alleen bij een gemeenteraad (zoals Abacus).

## 27-12-2026: Uitslagen-generator met lijstengroepen

### Uitslagen-generator (`uitslagen-generator.html`)
- **Lijstengroepen:** levert een partij per kieskring een andere lijst in, dan verdeelt de generator de zetels binnen de groep volgens de Kieswet (P 12, P 13, P 15 – P 18). Voorheen telde hij de stemmen per kandidaatnummer op, ook als op hetzelfde nummer in verschillende kieskringen een andere persoon stond.
- **Totaaltelling (510d):** de kandidaten van een lijstengroep staan per persoon, met hun ShortCode, zoals in de bestanden van de Kiesraad. Zonder ShortCode in de 230b maakt de generator er een zoals OSV2020; bij TK2025 en PS2023 Noord-Brabant zijn ze allemaal gelijk aan die van de Kiesraad.
- **Getoetst:** uitslagen gemaakt bij de echte verkiezingsdefinities en kandidatenlijsten van TK2025, PS2023 Noord-Brabant, de 21 waterschappen van 2023 en GR2026 Hilversum, en ingelezen in Zetelwacht: overal dezelfde zetels en gekozenen. Alle bestanden zijn geldig tegen het XSD.

## 23-12-2026: Invoer ongeldige stemmen

### Nieuwe app: Invoer ongeldige stemmen (`ongeldige-stemmen.html`)
**Alleen voor experimenteergemeenten** (experiment met het nieuwe stembiljet).
- Maakt uit de 110b en 230b een Excel-bestand zonder macro's, waarin meerdere mensen tegelijk de redenen van ongeldigheid uit de processen-verbaal overnemen. Ook stembiljetten met alleen een partij of een te hoog kandidaatnummer, per lijst.
- Elk stembureau heeft een eigen formulier. Op het overzicht heeft elke invoerder een eigen zoekvakje en zie je wat nog moet, bezig is, klaar is of nagelopen moet worden.
- Naar keuze één of twee keer invoeren, met de verschillen op een apart tabblad.
- Voor het controleprotocol: het totaal van alle lijsten, of van 3 gelote lijsten. De loting vul je in het Excel-bestand in.
- Vergelijkt het ingevulde bestand met de telling uit Abacus (510b).
- Doorgerekend in LibreOffice; nog niet getest in Microsoft Excel.

### Handleidingen en website
- Nieuwe handleiding **Invoer ongeldige stemmen** (`handleidingen.html#ongeldige-stemmen`) en een kaart in het overzicht.
- Startpagina: nieuwe groep "Experiment nieuw stembiljet" met de app als nummer 10.
- README, `docs/ongeldige-stemmen.md`, `docs/onderhoud.md` en `WENSEN.md` bijgewerkt.

## 03-12-2026: EML-validator past het in het Uitslagenportaal?

### EML-validator: stap 3
- Nieuw onderdeel **Past het in het Uitslagenportaal?** Lees de bestanden van één verkiezing samen in (110a, 230b, 510b/c/d, 520) en de app kijkt of ze in het [Uitslagenportaal](https://github.com/kiesraad/uitslagenportaal) van de Kiesraad aan elkaar te koppelen zijn: de gemeente op nummer én naam, de kieskring, de deeltellingen, de lijsten en de kandidaten.
- Per bevinding een niveau (fout, let op, info) en het bestand waar het om gaat; ook in het rapport.
- Een eigen controle van EML-tools op basis van de broncode van het portaal, geen onderdeel van de validator van de Kiesraad. De validator zelf is niet veranderd.

### Uitslagen-generator: alleen uitslagen die bij de verkiezing horen
- Een HSB-telling (510c) alleen bij TK, EP en PS met meer dan één kieskring. Bij GR, AB, PS met één kieskring, BC/GC en kiescolleges leveren de gemeenten direct aan het CSB; de knop voor 510c is daar uitgeschakeld, met uitleg waarom. Bij de Eerste Kamer worden geen tellingen gemaakt.
- De 510d heeft bij GR (één gemeente) geen deeltellingen, bij PS1 en AB één per gemeente, en bij een HSB één per kieskring. Nieuw ID-formaat "Gemeente in 510d (zonder HSB)".
- Met **Regels negeren** kun je toch alles maken, voor negatieve tests.
- Getest met de portaalcontrole van de EML-validator: het voorbeeld (Juinen) en de 110a/230b van GR2026 Westerwolde, PS2023 Drenthe en AB2023 Scheldestromen uit de testset van het portaal komen er zonder fouten door; de validator keurt alle gemaakte bestanden goed.
- Opgelost: koos je meerdere bestanden tegelijk met de knop, dan werd alleen het eerste ingelezen (slepen werkte wel).
- Een knop die niet bij de verkiezing hoort (zoals 510c bij GR) is nu ook niet meer aangevinkt. Zet je "Regels negeren" aan, dan komt je eigen keuze terug.

### Handleiding en docs
- Handleiding EML-validator: nieuw hoofdstuk 5 "Stap 3 · Past het in het Uitslagenportaal?". `docs/eml-validator.md`, README en startpagina bijgewerkt.

## 02-12-2026: EML-validator

### Nieuwe app: EML-validator (`eml-validator.html`)
- Kijkt EML-bestanden na met de validator van de Kiesraad uit **rust-eml-nl**. De Rust-code is ongewijzigd naar WebAssembly gecompileerd en draait in de browser.
- Werkt voor 110a, 110b, 210, 230b, 230c, 510a–d en 520, in EML_NL 1.2.2, 1.3 en 1.3.1. Je kunt meerdere bestanden en zip-bestanden tegelijk kiezen, ook zips in zips.
- Per bestand zie je of het goed is, waarschuwingen heeft of wordt afgekeurd. Bij elke melding staan een Nederlandse uitleg, de regel uit het bestand en de Engelse tekst van de validator. Je kunt kiezen tussen de standaard en de strikte stand (`--strict`).
- Met een rapport als tekstbestand en de SHA-256 per bestand.
- Getest: de uitkomst is gelijk aan die van de gewone build, op alle 72 testbestanden van rust-eml-nl.
- Bouwen en bijwerken gaat via een GitHub Action (`.github/workflows/eml-validator.yml`); de bron staat in `eml-validator/`.

### Gevonden met de validator (nog niet opgelost, zie `WENSEN.md`)
- Verkiezingsdefinitie-maker, stadsdelen (BC, GC, BR): een leeg `kr:NumberOfSeats` als je geen zetels invult, en voorkeurdrempel 50 waar de validator 25 verwacht.
- Verkiezingsdefinitie-maker, kiescolleges: de Id `KCCN2027_…` wordt afgekeurd; de Kiesraad verwacht `KC2027_…`.

### Handleidingen en website
- Nieuwe handleiding **EML-validator** (`handleidingen.html#eml-validator`) en een kaart in het overzicht.
- Startpagina: nieuwe groep "Bestanden nakijken" met de app als nummer 9; de teksten zeggen nu "negen apps".
- README, `docs/eml-validator.md`, `docs/onderhoud.md` en `WENSEN.md` bijgewerkt.

## 01-12-2026: Data-analyse CSB (HCP)

### Nieuwe app: Data-analyse CSB (`hcp.html`)
- Onderdeel A van het controleprotocol CSB: het **Hulpmiddel ControleProtocol (HCP)** van de Kiesraad, vertaald naar JavaScript zodat het in de browser draait. Installeren van Python of `uv` is niet nodig.
- Lees het zip-bestand van OSV2020-U of Abacus in, of het telbestand (510) zelf. Je krijgt de controlebestanden A (niet onderzochte telverschillen), B (opvallende uitkomsten) en C (afwijking per stembureau per lijst). Je ziet ze in de app en kunt ze downloaden als CSV of als zip.
- Met de wijkdata van het CBS die bij het origineel hoort. Je kunt ook kiezen voor geen wijkdata of een eigen CSV.
- De uitvoer is getest tegen het origineel: op 140 testbestanden, met en zonder wijkdata, waren A, B en C byte voor byte gelijk.
- Een onofficiële bewerking onder de EUPL-1.2; bron en licentie staan onderaan de app.

### Handleidingen
- Nieuwe handleiding **Data-analyse** (`handleidingen.html#data-analyse`).
- De handleiding van het Controleprotocol verwijst voor onderdeel A naar de nieuwe app.

### Website
- Startpagina: een kaart voor de nieuwe app in de groep "Uitslag controleren". De Controle zetelverdeling is nu nummer 8.
- README, `docs/hcp.md`, `docs/controleprotocol.md`, `docs/onderhoud.md` en `WENSEN.md` bijgewerkt.

## 26-11-2026 (middag, 2): nieuw webadres

- De repository heet nu **EML-tools**: <https://github.com/Bonzo261/EML-tools>. Oude links naar de repository stuurt GitHub door.
- De site staat nu op **<https://bonzo261.github.io/EML-tools/>**. Het oude adres (`bonzo261.github.io/EML-hulpmiddelen`) werkt niet meer. Pas bladwijzers en links aan.
- Alle links in de README, de startpagina, `CHANGELOG.md` en `WENSEN.md` wijzen naar de nieuwe naam.

## 26-11-2026 (middag): uitslagen met zetelverdeling (520)

### Uitslagen-generator (`uitslagen-generator.html`)
- **Nieuw: EML 520**, de uitslag van het centraal stembureau met de zetelverdeling en de gekozen kandidaten.
  - De zetels worden verdeeld met dezelfde berekening als in de Controle zetelverdeling, volgens Kieswet P 5 t/m P 10.
  - Daarna worden de kandidaten gekozen: eerst wie meer voorkeurstemmen heeft dan de voorkeurdrempel, daarna in de volgorde van de lijst.
  - Is er een loting nodig, dan trekt de app die en meldt dat.
- De 520 kan worden ondertekend met de sleutel van het centraal stembureau, net als de 510d.
- Alle bestanden (510b, 510c, 510d en 520) zijn gecontroleerd tegen het officiële XSD van EML_NL.
- Bij meerdere kieskringen (Tweede Kamer, sommige provincies) is de verdeling over de kandidaten vereenvoudigd. Overleden kandidaten worden niet ondersteund.

### Website
- De kaart van de Uitslagen-generator op de startpagina noemt nu ook de 520.
- README, `docs/uitslagen-generator.md` en `WENSEN.md` bijgewerkt.

## 26-11-2026: realistischere kandidaten

### Kandidatenlijsten-maker (`kandidatenlijsten.html`)
- **Niet-Nederlandse namen:** standaard heeft 20% van de kandidaten een naam uit een andere taal, vaak met bijzondere tekens (zoals ş, ö, ł, ç, é, ø, ễ). Er zijn 14 groepen, van Turks en Pools tot Vietnamees en Surinaams-Hindoestaans. Bij Poolse en Tsjechische namen krijgt een vrouw de vrouwelijke vorm van de achternaam (Zielińska, Dvořáková). Zo kun je testen of andere software deze tekens goed verwerkt.
- **Woonplaats buiten het gebied:** standaard woont 5% van de kandidaten buiten de gemeente, provincie of het waterschap van de verkiezing. Dat mag bij de kandidaatstelling. Alleen bij gemeenteraad, stadsdelen/gebieden, Provinciale Staten en waterschap. De app meldt hoeveel kandidaten buiten het gebied wonen.
- Beide percentages zijn instelbaar bij vraag 3. Let op: met de standaardwaarden krijg je met hetzelfde startgetal andere personen dan eerst. Zet je beide op 0%, dan zijn de bestanden precies gelijk aan de vorige versie.

### Handleidingen
- Handleiding van de Kandidatenlijsten-maker bijgewerkt voor de twee nieuwe instellingen, met een vraag over afwijkende personen bij hetzelfde startgetal.

### Website
- De kaart van de Kandidatenlijsten-maker op de startpagina noemt de niet-Nederlandse namen.
- `docs/kandidatenlijsten-maker.md` en `WENSEN.md` bijgewerkt.

## 25-11-2026: nieuwe naam EML-tools

- De site heet nu **EML-tools** (voorheen EML-hulpmiddelen): in de titel en de kop van de startpagina, in de voettekst, en in de terugknop bovenaan elke app en de handleidingen ("← Alle EML-tools").
- De repository en het webadres (`bonzo261.github.io/EML-hulpmiddelen`) hebben nog de oude naam, zodat bestaande links blijven werken.
- Verder is er niets veranderd aan de apps.

## 25-11-2026: map `huisstijl/`

- Het logo, de iconen en de lettertypen voor de PDF's van de PV-generator staan nu samen in de map `huisstijl/` in plaats van los in de hoofdmap. Alle pagina's verwijzen naar de nieuwe plek. Voor gebruikers verandert er niets.
- Wie de site lokaal gebruikt: laat de map `huisstijl/` naast de HTML-bestanden staan.

## 25-11-2026: inleveringsbestanden (210)

### Kandidatenlijsten-maker (`kandidatenlijsten.html`)
- **Nieuw: EML 210**, het bestand waarmee een partij een kandidatenlijst inlevert, zoals [e-KS](https://github.com/kiesraad/e-ks) dat gebruikt. Bedoeld om het inleveren in e-KS te testen met losse kandidatenlijsten.
  - Eén bestand per ingeleverde lijst, in de map `210_inlevering/` van de zip. Een partij met overal dezelfde lijst levert één bestand in; bij regionale stellen of een lijstengroep zijn het er meer.
  - Per kandidaat staat er een (verzonnen) adres en een fictief BSN in. De BSN's halen de elfproef en komen uit een reeks die niet aan echte personen wordt uitgegeven. Elke persoon houdt in alle bestanden hetzelfde BSN.
  - De inleveraar en een of twee plaatsvervangers staan erin, met naam en adres.
- Bij vraag 4 zet je de 210 aan (standaard uit). Je kunt kiezen of het BSN erin komt en hoeveel plaatsvervangers er zijn.
- In de weergave kun je elk 210-bestand bekijken.
- De 230b- en 230c-bestanden zijn niet veranderd. Met hetzelfde startgetal krijg je dezelfde personen.
- De opbouw is vergeleken met de e-KS-voorbeelden voor waterschap Fryslân, Provinciale Staten Groningen en Limburg en de Eerste Kamer.

### Handleidingen
- Handleiding van de Kandidatenlijsten-maker bijgewerkt voor de 210.

### Website
- De kaart van de Kandidatenlijsten-maker op de startpagina noemt nu ook 210.
- `docs/kandidatenlijsten-maker.md`, de README en `WENSEN.md` bijgewerkt.

## 23-11-2026 (avond): totaallijsten met adressen (230c)

### Kandidatenlijsten-maker (`kandidatenlijsten.html`)
- **Nieuw: EML 230c**, de totaallijsten met adressen, zoals [e-KS](https://github.com/kiesraad/e-ks) die maakt. Alle kieskringen staan in één bestand, `Totaallijsten_<verkiezing>.eml.xml`. Dit is het totaalbestand voor het centraal stembureau.
  - Een kandidaat die in Nederland woont, krijgt een (verzonnen) correspondentieadres met postcode.
  - Een kandidaat in het buitenland krijgt een gemachtigde.
  - Elke persoon krijgt een korte code. Staat dezelfde persoon in een volgende kieskring op de lijst, dan verwijst het bestand alleen naar die code.
- Bij vraag 4 kies je welke bestanden je wilt: de 230c (standaard aan), een 230b per kieskring (standaard aan) en eventueel nog de oude 230b met alle kieskringen. De 230b per kieskring blijft nodig voor Abacus, want Abacus leest geen 230c.
- Bij één kieskring kun je in de weergave kiezen tussen de 230b en de 230c.
- De 230b-bestanden zelf zijn niet veranderd. Met hetzelfde startgetal krijg je dezelfde personen als eerst.
- De opbouw is vergeleken met de e-KS-voorbeelden voor waterschap Fryslân, Provinciale Staten Limburg en de Eerste Kamer.

### Handleidingen
- Handleiding van de Kandidatenlijsten-maker bijgewerkt, met een nieuwe paragraaf "De 230c".

### Website
- De kaart van de Kandidatenlijsten-maker op de startpagina noemt nu ook 230c.
- `docs/kandidatenlijsten-maker.md`, de README en `WENSEN.md` bijgewerkt.

## 23-11-2026 (ochtend, 2): logo en nieuwe startpagina

- **Logo:** de site heeft een eigen logo: twee haken met een rood potlood. Het logo staat in de kop van de startpagina en is ook het icoon in het browsertabblad en op het beginscherm van je telefoon, op alle pagina's.
- **Nieuwe startpagina:** een korte uitleg voor wie de apps gebruikt, een duidelijkere disclaimer ("Niet verbonden aan de Kiesraad"), genummerde app-kaarten met het EML-bestand dat ze maken of lezen, en nieuwe teksten bij de Verkiezingsdefinitie-maker en de Kandidatenlijsten-maker.
- De voettekst noemt de broncode op GitHub, de licentie en de bronnen (Abacus en e-KS).

## 23-11-2026 (ochtend): aansluiten op e-KS

De Verkiezingsdefinitie-maker en de Kandidatenlijsten-maker maken hun bestanden nu zoals [e-KS](https://github.com/kiesraad/e-ks), het nieuwe kandidaatstellingssysteem van de Kiesraad. De indeling van Nederland komt uit de `MasterElectionTree.xml` van e-KS. De bestanden zijn vergeleken met de e-KS-voorbeelden voor Provinciale Staten Groningen en Limburg, waterschap Fryslân en de Eerste Kamer, en zijn daaraan gelijk.

### Verkiezingsdefinitie-maker (`verkiezingsdefinitie.html`)
- **Waterschappen:** de 21 echte waterschappen staan in de keuzelijst, met hun nummer en gemeenten. Het aantal zetels wordt automatisch ingevuld: alleen de gekozen zetels, zonder de 4 geborgde zetels (bijvoorbeeld Fryslân 21 in plaats van 25). Een waarschuwing volgt als je het totaal inclusief geborgde zetels invult.
- **Provinciale Staten:** kieskringen en gemeenten volgens e-KS, met de nummering van e-KS (Noord-Holland nu 1 Amsterdam, 2 Den Helder, 3 Haarlem). De naam wordt "Verkiezing van de provinciale staten van …".
- **Eerste Kamer:** de indeling is nu gelijk aan het e-KS-voorbeeld (12 provincies, de 3 eilanden en het buitenland, met de Kiesraad als centraal stembureau). Drie fouten opgelost: de voorkeurdrempel is 100% (niet 50%), de kandidaatstelling is op de 34e dag vóór de stemming (niet de 44e), en de kandidaatstelling geldt voor "alle" kieskringen.
- **Kiescolleges:** nu vier aparte kiescolleges (Bonaire, Sint Eustatius, Saba en niet-ingezetenen) in plaats van één, met het aantal leden vanaf 2027.
- **Stadsdelen en gebieden:** de stadsdelen van Amsterdam en de gebieden van Rotterdam kunnen als DEELGEMEENTE in de indeling, zoals e-KS. Deze optie staat standaard uit.
- **Fries toegestaan** staat nu ook bij Provinciale Staten Fryslân en bij de 18 Friese gemeenten.

### Kandidatenlijsten-maker (`kandidatenlijsten.html`)
- Kandidaten krijgen een **geboortedatum** (18 t/m 80 jaar op de dag van stemming). Deze optie staat standaard aan.
- **Geslacht onbekend** is mogelijk, met een instelbaar percentage.
- In `kr:ListData` kun je instellen of het geslacht gepubliceerd wordt en in welke taal de lijst gepubliceerd wordt: Nederlands, of Fries als de verkiezing dat toestaat.
- Kandidaten in het buitenland kunnen nu bij alle soorten verkiezingen.
- Bij Limburg is de kieskring nu "1" zoals in e-KS. Met een schakelaar kies je Romeinse cijfers ("I"), zoals Abacus verwacht.
- Met hetzelfde startgetal krijg je nog steeds dezelfde namen en woonplaatsen als in eerdere versies.
- De woonplaatsen bij Provinciale Staten in Gelderland, Noord-Holland en Noord-Brabant passen weer bij de juiste kieskring.

### Handleidingen
- De handleidingen van de Verkiezingsdefinitie-maker en de Kandidatenlijsten-maker zijn herschreven, met nieuwe paragrafen over Provinciale Staten, waterschappen, de Eerste Kamer, kiescolleges, stadsdelen en Fries.

### Website
- Nieuw: [`WENSEN.md`](WENSEN.md), met wat er nog op de to-do-lijst staat.
- `docs/verkiezingsdefinitie-maker.md`, `docs/kandidatenlijsten-maker.md` en de README bijgewerkt.

## 23-11-2026: controle zetelverdeling rekent volgens de wettekst

### Controle zetelverdeling (`zetelverdeling.html`)
- Nieuwe hoofdberekening, rechtstreeks uit de tekst van Kieswet P 5 t/m P 10, met bij elke stap de zin uit de wet. Zo is de controle onafhankelijk van de uitslagsoftware. Eerst rekende de app met een overgenomen versie van de Abacus-berekening, en daarmee zouden fouten van Abacus ook in de controle terechtkomen.
- De Abacus-berekening blijft als toetsing. Nieuw onderdeel 6 "Toetsing van deze berekening" in stap 2 meldt of beide op dezelfde zetels uitkomen, met de verschillen per lijst.
- Punten waar de wet ruimte voor uitleg laat, worden gemeld: doen lijsten onder 75% mee bij P 8 lid 3 (in te stellen), wat als er daarna nog zetels over zijn, en bijzondere gevallen bij P 9.
- P 10 werkt nu als "voortgezette toepassing": een lijst zonder kandidaten meer doet niet meer mee.
- Bij een loting voor P 9 kies je de lijst waarvan de zetel vervalt. Nieuwe knop "Vorige loting ongedaan maken".
- Nieuw voorbeeld "Loting en lijstuitputting": hier vraagt Abacus om een loting die volgens de wettekst niet nodig is. De zetels komen in beide gevallen hetzelfde uit.
- Het verslag noemt ook de uitlegkeuzes en de uitkomst van de toetsing.

### Handleidingen
- Handleiding van de Controle zetelverdeling bijgewerkt voor de nieuwe werking, met uitleg over de toetsing en de uitlegpunten.

### Website
- `docs/zetelverdeling-controle.md` en de README bijgewerkt.

## 22-11-2026 (nacht): link naar de website
- De site staat online op <https://bonzo261.github.io/EML-tools/>. De README verwijst daar nu naar, in plaats van uit te leggen hoe GitHub Pages aangezet moet worden.

## 22-11-2026 (laat): controle zetelverdeling en controleprotocol GR26

### Nieuw: Controle zetelverdeling (`zetelverdeling.html`)
- Het CSB rekent de zetelverdeling zelf na volgens Kieswet P 5 t/m P 10: kiesdeler, volle zetels, restzetels (grootste gemiddelden bij 19 of meer zetels, grootste overschotten met 75%-drempel daaronder), P 9 (volstrekte meerderheid) en P 10 (te weinig kandidaten).
- Rekent met exacte breuken. De rekenkern is overgenomen uit de zetelverdeling van Abacus en is getest met alle 46 eind-tot-eindtests daarvan.
- Extra ten opzichte van Abacus: de kiesdelerdrempel voor restzetels bij de Tweede Kamer en het Europees Parlement.
- Loting bij gelijke stand: de app vraagt de uitkomst van de loting van het CSB en bewaart die.
- Invoer uit 510b/c/d, 110a, 230b en 520, of plakken uit Excel (ook uit de spreadsheet van de Kiesraad).
- Vergelijking met de uitkomst van de uitslagsoftware (520 of overtikken van het PV) en een verslag voor onderdeel B van het controleprotocol CSB.

### Controleprotocol (`controleprotocol.html`): herschreven voor GR26
- Volgt nu alleen de controleprotocollen GR26 van de Kiesraad (november 2025).
- GSB: keuze voor stemopneming DSO of CSO. Schermen, Excel en verslag noemen daarna de juiste processen-verbaal en rubrieken.
- CSB, en HSB met één gemeente: altijd alle lijsten, zonder loting. Het CSB werkt alleen met hoofdstembureaus als er meer dan één kieskring is.
- De loting krijgt een controlecode.
- Nieuw: offline invoer in Excel. De app maakt een beveiligd invulbestand met de gelote lijsten en leest het ingevulde bestand weer in, met controle op de code, de koppen en de getallen. Hiervoor is geen externe bibliotheek meer nodig.
- Kenmerken van de uitslag: de app rekent de hashcode uit en controleert de eerste 8 tekens tegen de voettekst van het PV. Elke ingelezen uitslag komt in een uitslaggeschiedenis.
- Bij een verschil toont de app de stappen 5 en 6 van het GR26-protocol. De knop "Alle lijsten controleren" is weggehaald.
- Verslag per niveau: voor het GSB een tekst voor rubriek 2.5 van het PV, voor het CSB onderdeel B (lijsttotalen).

### Handleidingen (`handleidingen.html`)
- Handleiding van het Controleprotocol herschreven voor GR26, met uitleg over de offline invoer in Excel.
- Nieuwe handleiding voor de Controle zetelverdeling.

### Website
- Startpagina: zeven apps in drie groepen (basisbestanden maken, uitslagen testen, uitslag controleren).
- Nieuwe notitie `docs/zetelverdeling-controle.md`; `docs/controleprotocol.md`, `docs/onderhoud.md` en de README bijgewerkt.
- Dit wijzigingenlogboek toegevoegd.

## 22-11-2026 (avond): PV-generator betrouwbaarder

### PV-generator (`pv-generator.html`)
- De PDF bleef op de echte site soms eindeloos draaien. De app haalt de onderdelen voor de PDF (pdfmake en JSZip) nu bij jsDelivr op, met unpkg en cdnjs als reserve.
- Lukt het laden niet of duurt het opmaken langer dan 90 seconden, dan stopt de app met een foutmelding.

### Handleidingen
- Uitleg dat de PV-generator internet nodig heeft, en twee nieuwe vragen over deze foutmeldingen.

## 22-11-2026: eerste versie
- Zes apps: Verkiezingsdefinitie-maker (110a), Stembureaus-maker (110b), Kandidatenlijsten-maker (230b), Uitslagen-generator (510b/c/d), PV-generator en Controleprotocol.
- Handleidingen, startpagina, README en technische notities in `docs/`.
- Licentie EUPL-1.2, dezelfde als Abacus.
