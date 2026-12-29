# Voorbeeldbestanden

Fictieve, maar volledige en geldige EML-bestanden om de apps te proberen. Alle namen, partijen en kandidaten zijn verzonnen; de namen Juinen, Heemdamseburg, Middelgein, 's-Gravenveen en Oost-Holland zijn de fictieve gebieden uit de testbestanden van Abacus. Er staan geen echte gegevens in.

| Map | Verkiezing | Bestanden |
|---|---|---|
| `GR2026_Juinen` | Gemeenteraad Juinen 2026 (gemeentecode 0124), 23 zetels, 5 lijsten, 6 stembureaus | 110a, 230b, 230c, 110b, 510b, 510d, 520 |
| `PS2027_Oost_Holland` | Provinciale Staten Oost-Holland 2027, 43 zetels, 5 lijsten, 4 gemeenten | 110a, 230b, 230c, 110b (Juinen), 4× 510b, 510d, 520 |
| `TK2029` | Tweede Kamer 2029, 20 kieskringen | 110a |

Gemaakt met de apps zelf (Verkiezingsdefinitie-maker, Kandidatenlijsten-maker, Stembureaus-maker, Uitslagen-generator) en gecontroleerd met de EML-validator, ook in de strikte stand. De uitslagbestanden zijn niet ondertekend.

De Uitslagen-generator, het Controleprotocol, de PV-generator en de Kandidatenlijsten-maker gebruiken deze bestanden voor hun voorbeeldknop. Na een wijziging hier: `python3 voorbeelden/embed.py` en de knoppen opnieuw testen.
