# App: Invoer ongeldige stemmen

Bestand: `ongeldige-stemmen.html`

**Alleen voor experimenteergemeenten** (experiment met het nieuwe stembiljet).

**Doel:** gegevens uit de bijlage bij het proces-verbaal die Abacus niet registreert, met meerdere mensen tegelijk in Excel overnemen: de redenen van ongeldigheid, stembiljetten met alleen een partij ingekleurd en (optioneel) met een te hoog kandidaatnummer. Plus de totalen per lijst voor het controleprotocol GSB.

**Invoer:** 110b (stembureaus) en 230b (lijsten), optioneel 510b. Later het ingevulde Excel-bestand en de 510b.

**Uitvoer:** een .xlsx zonder macro's; bevindingen als csv.

## Het Excel-bestand
- Eén formulier per stembureau, op een eigen tabblad met het nummer als naam (`101`, tweede invoer `101 (2)`). Redenen links, lijsten rechts. Leeg telt als 0, een paraaf betekent klaar.
- Overige tabbladen: Overzicht (zoeken, stand), Controleprotocol, Verzameld (of Verzameld 1 en 2), Verklaringen, Totalen, Verschillen (alleen bij twee keer), Vergelijking Abacus, Abacus, Export en het verborgen `_gegevens` (instellingen als JSON, `v: 4`).
- Bladen zijn beveiligd zonder wachtwoord; alleen invoercellen zijn open.
- Na de paraaf weigert de gegevensvalidatie nieuwe getallen. Wissen en plakken houdt Excel niet tegen.

## Controleprotocol
- Alle lijsten (standaard bij GR) of 3 gelote lijsten (standaard bij andere verkiezingen). De loting vul je in het Excel-bestand in.
- Lijsttotalen worden pas vergeleken als alle stembureaus zijn ingevoerd.
- De som van de invoer wordt vergeleken met `TotalVotes` uit de 510b, niet met de opgetelde stembureaus. Zo valt een optelfout van de software op.

## Controles
- Som van de redenen = totaal ongeldig.
- Alleen partij + te hoog nummer ≤ totaal van de lijst, en ≤ stemmen op kandidaat 1 in de 510b.
- Toelichting ingevuld bij "andere verklaring".
- Eerste en tweede invoer gelijk, met een andere paraaf.
- Totaal ongeldig en lijsttotalen gelijk aan de 510b.

## Techniek
- [ExcelJS](https://github.com/exceljs/exceljs) 4.4.0 van cdnjs. De kern (EML lezen, werkmap, analyse) staat los van het scherm.
- In `sheetProtection` van ExcelJS betekent `true` toegestaan.
- Bij validatie met een verwijzing naar de paraafcel moet `allowBlank` uit staan, anders laat Excel alles toe zolang die cel leeg is.
- Geen gedefinieerde namen gebruiken: ExcelJS laat de aanhalingstekens om bladnamen als `'101'` weg.

## Getest
- Testbestanden van Abacus: 110b (1.2.2 en 1.3.1), 230b en 510b.
- Formules doorgerekend in LibreOffice: één en twee keer invoeren, voor en na de loting, ontbrekend totaal, invoerfout, optelfout in de software, alle lijsten.
- 80 stembureaus × 30 lijsten met twee keer invoeren (160 formulieren).

## Open punten
- Testen in Microsoft Excel, met meerdere mensen tegelijk.
- **Model 2027:** volgens de voorgenomen wijziging van het Tijdelijk experimentenbesluit nieuwe stembiljetten telt een te hoog kandidaatnummer als stem op de eerste kandidaat. Redenen en teksten nalopen zodra het model vaststaat.
- Het controleprotocol GSB voor PS/WS27 nalopen (loting van 3 lijsten).
