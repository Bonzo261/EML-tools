// Draait de wasm-build op dezelfde bestanden als eml-validator-native, met dezelfde uitvoer.
// Gebruik: node eml-validator/check.mjs WASM [--strict] BESTAND...
import fs from 'fs';
const bytes=fs.readFileSync(process.argv[2]);
const {instance}=await WebAssembly.instantiate(bytes,{});
const x=instance.exports;
if (WebAssembly.Module.imports(new WebAssembly.Module(bytes)).length) throw new Error('de wasm mag niets importeren');
const strict=process.argv[3]==='--strict'; const files=process.argv.slice(strict?4:3);
for(const f of files){
  const d=fs.readFileSync(f); const p=x.ev_alloc(d.length);
  new Uint8Array(x.memory.buffer,p,d.length).set(d);
  x.ev_validate(p,d.length,strict?1:0); x.ev_free(p,d.length);
  const out=new TextDecoder().decode(new Uint8Array(x.memory.buffer,x.ev_out_ptr(),x.ev_out_len()));
  console.log(f+'\t'+out);
}
