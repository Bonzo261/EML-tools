//! Testprogramma: valideert bestanden met dezelfde code als de wasm-versie en
//! drukt per bestand één regel JSON af. Gebruik: eml-validator-native [--strict] BESTAND...

fn main() {
    let mut strict = false;
    for a in std::env::args().skip(1) {
        if a == "--strict" {
            strict = true;
            continue;
        }
        let data = std::fs::read(&a).expect("bestand lezen");
        println!("{}\t{}", a, eml_validator_web::validate_bytes(&data, strict));
    }
}
