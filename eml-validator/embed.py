#!/usr/bin/env python3
"""Zet de gebouwde WebAssembly (gzip + base64) in page.html en schrijft
eml-validator.html in de hoofdmap van de site.

Gebruik: python3 eml-validator/embed.py PAD/NAAR/eml_validator_web.wasm
"""
import base64
import gzip
import pathlib
import sys

here = pathlib.Path(__file__).resolve().parent
wasm = pathlib.Path(sys.argv[1]).read_bytes()
if wasm[:4] != b"\0asm":
    sys.exit("dit is geen WebAssembly-bestand")
b64 = base64.b64encode(gzip.compress(wasm, 9, mtime=0)).decode()
lines = "\n".join(b64[i:i + 120] for i in range(0, len(b64), 120))
page = (here / "page.html").read_text(encoding="utf-8")
assert page.count("@@WASM@@") == 1
out = here.parent / "eml-validator.html"
out.write_text(page.replace("@@WASM@@", lines), encoding="utf-8")
print(f"{out.name}: wasm {len(wasm):,} bytes, ingebed {len(lines):,} tekens")
