//! WebAssembly-schil rond `eml_nl::documents::EML::parse_eml`, dezelfde aanroep
//! als `bin/eml-validator.rs` van kiesraad/rust-eml-nl. De schil voegt niets
//! toe aan de controles: hij zet alleen de uitkomst om naar JSON, zodat de
//! pagina de meldingen in het Nederlands kan tonen.
//!
//! Copyright (c) EML-tools. Gebaseerd op kiesraad/rust-eml-nl (EUPL-1.2).

use std::cell::RefCell;
use std::error::Error as StdError;
use std::fmt::Write as _;

use eml_nl::{
    EMLError, EMLErrorKind,
    documents::EML,
    io::{EMLDocument as _, EMLParsingMode, EMLRead as _},
};

/// Valideert een EML-bestand en geeft het resultaat als JSON.
pub fn validate_bytes(input: &[u8], strict: bool) -> String {
    let mut out = String::with_capacity(1024);
    out.push('{');
    let _ = write!(out, "\"strict\":{},\"size\":{}", strict, input.len());

    let text = match std::str::from_utf8(input) {
        Ok(t) => t,
        Err(e) => {
            let pos = e.valid_up_to();
            out.push_str(",\"type\":null,\"name\":null,\"warnings\":[],\"fatal\":");
            out.push('{');
            out.push_str("\"code\":\"Utf8\",\"args\":[],");
            push_kv(&mut out, "detail", &e.to_string());
            out.push(',');
            push_kv(&mut out, "msg", &format!("UTF-8 conversion error: {e}"));
            push_pos(&mut out, input, Some((pos as u64, pos as u64 + 1)));
            out.push('}');
            out.push('}');
            return out;
        }
    };

    let mode = if strict {
        EMLParsingMode::Strict
    } else {
        EMLParsingMode::StrictFallback
    };

    let mut warnings: Vec<&EMLError> = Vec::new();
    let mut fatal: Option<&EMLError> = None;
    let result = EML::parse_eml(text, mode).ok_with_errors();
    match &result {
        Ok((doc, errs)) => {
            out.push(',');
            push_kv(&mut out, "type", doc.document_eml_id());
            out.push(',');
            push_kv(&mut out, "name", doc.document_friendly_name());
            warnings.extend(errs.iter());
        }
        Err(e) => {
            out.push_str(",\"type\":null,\"name\":null");
            flatten(e, &mut warnings, &mut fatal);
        }
    }

    out.push_str(",\"warnings\":[");
    for (i, w) in warnings.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_error(&mut out, w, input);
    }
    out.push_str("],\"fatal\":");
    match fatal {
        Some(f) => push_error(&mut out, f, input),
        None => out.push_str("null"),
    }
    out.push('}');
    out
}

/// `EMLError::Multiple` bevat eerst de niet-fatale fouten en als laatste de
/// fout waarop het inlezen stopte.
fn flatten<'a>(e: &'a EMLError, warnings: &mut Vec<&'a EMLError>, fatal: &mut Option<&'a EMLError>) {
    match e {
        EMLError::Multiple(m) => {
            let n = m.errors.len();
            for (i, sub) in m.errors.iter().enumerate() {
                if i + 1 == n {
                    flatten(sub, warnings, fatal);
                } else {
                    warnings.push(sub);
                }
            }
        }
        other => *fatal = Some(other),
    }
}

fn push_error(out: &mut String, e: &EMLError, input: &[u8]) {
    let kind = e.kind();
    out.push('{');
    push_kv(out, "code", &variant_name(kind));
    out.push_str(",\"args\":[");
    let args = args_of(kind);
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_str(out, a);
    }
    out.push(']');
    if let Some(d) = detail_of(kind) {
        out.push(',');
        push_kv(out, "detail", &d);
    }
    out.push(',');
    push_kv(out, "msg", &kind.to_string());
    push_pos(out, input, e.span().map(|s| (s.start, s.end)));
    out.push('}');
}

fn push_pos(out: &mut String, input: &[u8], span: Option<(u64, u64)>) {
    if let Some((start, end)) = span {
        let s = (start as usize).min(input.len());
        let before = &input[..s];
        let line = before.iter().filter(|b| **b == b'\n').count() + 1;
        let line_start = before.iter().rposition(|b| *b == b'\n').map(|p| p + 1).unwrap_or(0);
        // kolom in tekens, niet in bytes
        let col = String::from_utf8_lossy(&input[line_start..s]).chars().count() + 1;
        let _ = write!(out, ",\"start\":{start},\"end\":{end},\"line\":{line},\"col\":{col}");
    }
}

/// De naam van de variant van `EMLErrorKind`, bijvoorbeeld `MissingElement`.
fn variant_name(kind: &EMLErrorKind) -> String {
    let dbg = format!("{kind:?}");
    dbg.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect()
}

fn args_of(kind: &EMLErrorKind) -> Vec<String> {
    use EMLErrorKind as K;
    match kind {
        K::MissingElement(q) | K::MissingElementValue(q) | K::MissingAttribute(q) => vec![q.to_string()],
        K::TooManyElements(q, n) => vec![q.to_string(), n.to_string()],
        K::MissingChoiceElements(v) => v.iter().map(|q| q.to_string()).collect(),
        K::UnexpectedElement(a, b) => vec![a.to_string(), b.to_string()],
        K::UnknownNamespace(s)
        | K::SchemaVersionNotSupported(s)
        | K::UnknownDocumentType(s)
        | K::DuplicateShortCode(s)
        | K::UnknownShortCodeReference(s)
        | K::UnsupportedEMLVersion(s) => vec![s.clone()],
        K::InvalidDocumentType(a, b) => vec![a.to_string(), b.clone()],
        K::InvalidValue(q, _) => vec![q.to_string()],
        K::MissingBuildProperty(s) => vec![s.to_string()],
        K::UnsupportedElectionCategoryForVersion(c, v) => vec![c.to_string(), v.to_string()],
        K::UnknownCandidate(a, c) => vec![a.to_string(), c.to_string()],
        K::UnknownAffiliation(a) => vec![a.to_string()],
        K::ElementNotSupportedInVersion(q, v) => vec![q.to_string(), v.to_string()],
        _ => vec![],
    }
}

/// De onderliggende melding, zonder de Engelse omhulling.
fn detail_of(kind: &EMLErrorKind) -> Option<String> {
    use EMLErrorKind as K;
    match kind {
        K::XmlError(e) => Some(e.to_string()),
        K::IoError(e) => Some(e.to_string()),
        K::EscapeError(e) => Some(e.to_string()),
        K::AttributeError(e) => Some(e.to_string()),
        K::EncodingError(e) => Some(e.to_string()),
        K::FromUtf8Error(e) => Some(e.to_string()),
        K::InvalidValue(_, src) => Some(innermost(src.as_ref())),
        K::ValueConversionError(src) => Some(innermost(src.as_ref())),
        K::InvalidElectionTree(e) => Some(e.to_string()),
        K::InvalidMasterElectionTree(e) => Some(e.to_string()),
        K::Custom(c) => Some(c.to_string()),
        _ => None,
    }
}

fn innermost(src: &(dyn StdError + Send + Sync + 'static)) -> String {
    if let Some(e) = src.downcast_ref::<EMLError>() {
        let k = e.kind();
        if let Some(d) = detail_of(k) {
            return d;
        }
        return k.to_string();
    }
    src.to_string()
}

fn push_kv(out: &mut String, k: &str, v: &str) {
    push_str(out, k);
    out.push(':');
    push_str(out, v);
}

fn push_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---- WebAssembly-aansluiting (zonder wasm-bindgen) ----

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Reserveert `len` bytes voor de invoer.
#[unsafe(no_mangle)]
pub extern "C" fn ev_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Geeft het geheugen van `ev_alloc` weer vrij.
///
/// # Safety
/// `ptr` en `len` moeten van `ev_alloc` komen.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ev_free(ptr: *mut u8, len: usize) {
    unsafe { drop(Vec::from_raw_parts(ptr, 0, len.max(1))) }
}

/// Valideert `len` bytes vanaf `ptr`. Het resultaat (JSON, UTF-8) staat daarna
/// op `ev_out_ptr()` met lengte `ev_out_len()`.
///
/// # Safety
/// `ptr` moet naar `len` geldige bytes wijzen.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ev_validate(ptr: *const u8, len: usize, strict: u32) {
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let json = validate_bytes(input, strict != 0);
    OUT.with(|o| *o.borrow_mut() = json.into_bytes());
}

#[unsafe(no_mangle)]
pub extern "C" fn ev_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn ev_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}
