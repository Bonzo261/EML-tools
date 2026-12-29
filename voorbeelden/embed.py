"""Zet de voorbeeldbestanden uit deze map in de apps.

Elke app krijgt tussen <!-- voorbeeld:begin --> en <!-- voorbeeld:einde --> een blok met:
- per voorbeeldset een <script type="text/plain" id="vb-<set>"> met de bestanden als JSON, gzip en base64;
- de functie voorbeeldSet(set), die de bestanden teruggeeft als {bestandsnaam: tekst}.

Gebruik: python3 voorbeelden/embed.py   (vanuit de hoofdmap van de repo)
Daarna in elke app de voorbeeldknop testen. Pas de bestanden alleen aan met de apps zelf en controleer
ze met de EML-validator (ook in de strikte stand) voordat je dit script draait.
"""
import base64
import gzip
import json
import os
import re

HIER = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HIER)

# app -> [(set, [bestanden])]; leeg = alle bestanden van de set
APPS = {
    "uitslagen-generator.html": [("GR2026_Juinen", ["Verkiezingsdefinitie_GR2026_Juinen.eml.xml",
                                                    "Kandidatenlijsten_GR2026_Juinen.eml.xml",
                                                    "Stembureaus_GR2026_Juinen.eml.xml"])],
    "controleprotocol.html": [("GR2026_Juinen", ["Stembureaus_GR2026_Juinen.eml.xml",
                                                 "Kandidatenlijsten_GR2026_Juinen.eml.xml",
                                                 "Telling_GR2026_Juinen.eml.xml"])],
    "pv-generator.html": [("GR2026_Juinen", ["Verkiezingsdefinitie_GR2026_Juinen.eml.xml",
                                             "Kandidatenlijsten_GR2026_Juinen.eml.xml",
                                             "Stembureaus_GR2026_Juinen.eml.xml",
                                             "Telling_GR2026_Juinen.eml.xml",
                                             "Totaaltelling_GR2026_Juinen.eml.xml",
                                             "Resultaat_GR2026_Juinen.eml.xml"]),
                          ("PS2027_Oost_Holland", [f for f in sorted(os.listdir(os.path.join(HIER, "PS2027_Oost_Holland")))
                                                   if f.endswith(".eml.xml") and not f.startswith("Totaallijsten")])],
    "kandidatenlijsten.html": [("GR2026_Juinen", ["Verkiezingsdefinitie_GR2026_Juinen.eml.xml"]),
                               ("TK2029", ["Verkiezingsdefinitie_TK2029.eml.xml"])],
}

HELPER = """<script>
/* Voorbeeldbestanden (map voorbeelden/ in de repo): geldig volgens de EML-validator, gemaakt met de apps zelf. */
async function voorbeeldSet(set) {
  const el = document.getElementById("vb-" + set);
  const bytes = Uint8Array.from(atob(el.textContent.trim()), c => c.charCodeAt(0));
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
  return JSON.parse(await new Response(stream).text());
}
</script>"""


def blok(sets):
    delen = ["<!-- voorbeeld:begin -->"]
    for naam, bestanden in sets:
        map_ = os.path.join(HIER, naam)
        namen = bestanden or sorted(f for f in os.listdir(map_) if f.endswith(".eml.xml"))
        data = {n: open(os.path.join(map_, n), encoding="utf-8").read() for n in namen}
        b64 = base64.b64encode(gzip.compress(json.dumps(data, ensure_ascii=False).encode("utf-8"), mtime=0)).decode()
        delen.append(f'<script type="text/plain" id="vb-{naam}">{b64}</script>')
    delen += [HELPER, "<!-- voorbeeld:einde -->"]
    return "\n".join(delen)


def main():
    for app, sets in APPS.items():
        pad = os.path.join(ROOT, app)
        s = open(pad, encoding="utf-8").read()
        nieuw = blok(sets)
        if "<!-- voorbeeld:begin -->" in s:
            s = re.sub(r"<!-- voorbeeld:begin -->.*?<!-- voorbeeld:einde -->", lambda m: nieuw, s, flags=re.S)
        else:  # eerste keer: vóór het eerste eigen <script> zonder src
            i = s.index("\n<script>")
            s = s[:i] + "\n" + nieuw + s[i:]
        open(pad, "w", encoding="utf-8").write(s)
        print(f"{app}: {len(nieuw) // 1024} kB")


if __name__ == "__main__":
    main()
