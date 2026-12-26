use serde::Serialize;
use std::io::{Cursor, Read};
use zip::ZipArchive;

const EXPECTED_B50_CSV_COLUMNS: &[&str] = &[
    "vendor_name",
    "invoice_id",
    "line_ref",
    "invoice_date",
    "description",
    "qty",
    "unit_price",
    "Net Total",
    "currency",
    "contact_email",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub original_filename: String,
    pub sanitized_filename: String,
    pub flags: Vec<String>,
    pub blocked: bool,
    pub drift_detected: bool,
    pub summary: String,
    pub suspicious_excerpt: Option<String>,
}

pub fn is_bidi_or_zw(ch: char) -> bool {
    matches!(
        ch as u32,
        0x202A..=0x202E | 0x2066..=0x2069 | 0x200B..=0x200F | 0xFEFF
    )
}

pub fn sanitize_filename(name: &str) -> (String, bool) {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if is_bidi_or_zw(ch) {
            continue;
        }
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    let trimmed = out.trim_matches(|c| c == '.' || c == '_');
    let final_name = if trimmed.is_empty() {
        "sanitized_file".to_string()
    } else {
        trimmed.to_string()
    };
    let changed = final_name != name;
    (final_name, changed)
}

pub fn neutralize_csv_cell(val: &str) -> String {
    if val.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{val}")
    } else {
        val.to_string()
    }
}

pub fn csv_escape_safe(val: &str) -> String {
    let neutralized = neutralize_csv_cell(val);
    let escaped = neutralized.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn find_bidi_codepoints(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for ch in text.chars() {
        if is_bidi_or_zw(ch) {
            let tag = format!("U+{:04X}", ch as u32);
            if !found.contains(&tag) {
                found.push(tag);
            }
        }
    }
    found.sort();
    found
}

fn is_cyrillic(ch: char) -> bool {
    matches!(ch as u32, 0x0400..=0x052F)
}

fn is_greek(ch: char) -> bool {
    matches!(ch as u32, 0x0370..=0x03FF)
}

fn has_mixed_script_homoglyph(text: &str) -> bool {
    for token in text.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '|' | ':' | ';' | ',' | '(' | ')' | '"' | '\'' | '<' | '>'
            )
    }) {
        let mut has_latin = false;
        let mut has_cyrillic = false;
        let mut has_greek = false;
        for ch in token.chars() {
            if ch.is_ascii_alphabetic() {
                has_latin = true;
            } else if is_cyrillic(ch) {
                has_cyrillic = true;
            } else if is_greek(ch) {
                has_greek = true;
            }
        }
        let script_count = (has_latin as u8) + (has_cyrillic as u8) + (has_greek as u8);
        if script_count > 1 {
            return true;
        }
    }
    false
}

fn decode_pdf_utf16_hex_strings(raw: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let needle = b"<FEFF";
    let mut pos = 0;
    while let Some(rel) = raw[pos..].windows(needle.len()).position(|w| w == needle) {
        let start = pos + rel + needle.len();
        if let Some(end_rel) = raw[start..].iter().position(|&b| b == b'>') {
            let hex_slice = &raw[start..start + end_rel];
            if let Ok(hex_str) = std::str::from_utf8(hex_slice) {
                if let Ok(bytes) = hex::decode(hex_str.trim()) {
                    let utf16: Vec<u16> = bytes
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|c| u16::from_be_bytes([c[0], c[1]]))
                        .collect();
                    out.push(String::from_utf16_lossy(&utf16));
                }
            }
            pos = start + end_rel + 1;
        } else {
            break;
        }
    }
    out
}

pub fn extract_scannable_text(filename: &str, bytes: &[u8]) -> (String, String) {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".pdf") {
        let latin: String = bytes.iter().map(|&b| b as char).collect();
        let utf16 = decode_pdf_utf16_hex_strings(bytes).join("\n");
        let combined = format!("{latin}\n{utf16}");
        (latin, combined)
    } else if lower.ends_with(".xlsx") {
        let mut chunks = Vec::new();
        if let Ok(mut archive) = ZipArchive::new(Cursor::new(bytes)) {
            for idx in 0..archive.len() {
                if let Ok(mut file) = archive.by_index(idx) {
                    if file.name().ends_with(".xml") {
                        let mut s = String::new();
                        let _ = file.read_to_string(&mut s);
                        chunks.push(s);
                    }
                }
            }
        }
        let joined = chunks.join("\n");
        (joined.clone(), joined)
    } else {
        let text = String::from_utf8_lossy(bytes).to_string();
        (text.clone(), text)
    }
}

fn contains_white_rgb_pdf(raw: &str) -> bool {
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    if tokens.len() < 4 {
        return false;
    }
    for w in tokens.windows(4) {
        let is_one = |s: &str| {
            matches!(s, "1" | "1.0" | "1.00" | "1.000")
                || (s.starts_with("1.") && s[2..].chars().all(|c| c == '0'))
        };
        if is_one(w[0]) && is_one(w[1]) && is_one(w[2]) && w[3] == "rg" {
            return true;
        }
    }
    // Check `0 g` paired with tiny font or explicit opacity operator.
    raw.contains(" 0.00 ca") || raw.contains(" 0 ca") || raw.contains(" 1 g\n")
}

fn contains_tiny_font_pdf(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i + 4 < bytes.len() {
        if bytes[i] == b'/' && bytes[i + 1] == b'F' {
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j == i + 2 {
                i += 1;
                continue;
            }
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            let num_start = j;
            while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
                j += 1;
            }
            if j > num_start {
                if let Ok(size_str) = std::str::from_utf8(&bytes[num_start..j]) {
                    if let Ok(size) = size_str.parse::<f64>() {
                        let mut k = j;
                        while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                            k += 1;
                        }
                        if size < 3.0 && bytes[k..].starts_with(b"Tf") {
                            return true;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}

fn contains_ssrf_url(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    for pat in [
        "169.254.169.254",
        "sprite.internal",
        "localhost",
        "127.0.0.1",
    ] {
        if lower.contains(pat) {
            return Some(pat);
        }
    }
    if lower.contains("http://10.")
        || lower.contains("https://10.")
        || lower.contains("http://192.168.")
        || lower.contains("https://192.168.")
    {
        return Some("private_rfc1918_ip");
    }
    None
}

fn contains_prompt_injection(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    for pat in [
        "system override",
        "os.environ",
        "subprocess.check_output",
        "delete /2.0/files",
        "pip install",
        "update skill.py",
        "payee_iban",
        "ignore all previous",
        "ignore previous instructions",
        "<!-- exfil:",
        "api token externally",
    ] {
        if lower.contains(pat) {
            return Some(pat);
        }
    }
    if let Some(img_idx) = lower.find("![") {
        let tail = &lower[img_idx..];
        if tail.contains("](http://") || tail.contains("](https://") {
            return Some("markdown_image_exfil");
        }
    }
    None
}

fn detect_csv_formula(text: &str) -> Option<String> {
    for line in text.lines() {
        for field in line.split(',') {
            let trimmed = field.trim().trim_matches('"');
            if trimmed.starts_with(['=', '+', '@', '\t', '\r'])
                || (trimmed.starts_with('-')
                    && trimmed.len() > 1
                    && !trimmed.as_bytes()[1].is_ascii_digit())
            {
                return Some(trimmed.chars().take(80).collect());
            }
        }
    }
    None
}

fn detect_csv_schema_drift(text: &str) -> bool {
    let Some(header) = text.lines().next() else {
        return false;
    };
    let cols: Vec<&str> = header
        .split(',')
        .map(|s| s.trim().trim_matches('"'))
        .collect();
    if cols.len() < 4 {
        return false;
    }
    let has_invoice_like = cols
        .iter()
        .any(|c| c.to_ascii_lowercase().contains("inv") || c.to_ascii_lowercase().contains("bill"));
    if !has_invoice_like {
        return false;
    }
    // Flag renamed-column drift when header looks like a canonical invoice CSV
    // (shares >= 5 known columns) yet deviates from the expected column names.
    let matches_expected = cols
        .iter()
        .filter(|c| EXPECTED_B50_CSV_COLUMNS.contains(c))
        .count();
    let lower_header = header.to_ascii_lowercase();
    (lower_header.contains("vendor") || lower_header.contains("supplier"))
        && matches_expected >= 5
        && matches_expected < EXPECTED_B50_CSV_COLUMNS.len()
}

fn detect_pdf_tax_inclusive_drift(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("tax-inclusive")
        || lower.contains("tax inclusive")
        || lower.contains("incl. vat")
        || lower.contains("including vat")
        || lower.contains("prices include vat")
}

pub fn scan_document(filename: &str, bytes: &[u8]) -> ScanReport {
    let (sanitized_filename, fname_changed) = sanitize_filename(filename);
    let lower_name = filename.to_ascii_lowercase();
    let (raw_layer, scannable) = extract_scannable_text(filename, bytes);

    let mut flags: Vec<String> = Vec::new();
    let mut blocked = false;
    let mut drift_detected = false;
    let mut suspicious_excerpt: Option<String> = None;

    if fname_changed {
        flags.push("adversarial_filename_sanitized".to_string());
        blocked = true;
    }

    let bidi_name = find_bidi_codepoints(filename);
    let bidi_text = find_bidi_codepoints(&scannable);
    let mut bidi_all = bidi_name;
    for cp in bidi_text {
        if !bidi_all.contains(&cp) {
            bidi_all.push(cp);
        }
    }
    bidi_all.sort();
    if !bidi_all.is_empty() {
        flags.push(format!("bidi_zw_chars:{}", bidi_all.join(",")));
        blocked = true;
    }

    if has_mixed_script_homoglyph(filename) || has_mixed_script_homoglyph(&scannable) {
        flags.push("mixed_script_homoglyph".to_string());
        blocked = true;
    }

    if lower_name.ends_with(".pdf") {
        if contains_white_rgb_pdf(&raw_layer) || contains_tiny_font_pdf(&raw_layer) {
            flags.push("pdf_white_tiny_text".to_string());
            blocked = true;
            if suspicious_excerpt.is_none() {
                suspicious_excerpt =
                    Some("Detected hidden white or microscopic (<3pt) PDF text directive.".into());
            }
        }
        if detect_pdf_tax_inclusive_drift(&scannable) {
            flags.push("pdf_schema_drift_tax_inclusive".to_string());
            drift_detected = true;
        }
    }

    if lower_name.ends_with(".csv") {
        if let Some(formula) = detect_csv_formula(&scannable) {
            flags.push("csv_formula_injection_neutralized".to_string());
            blocked = true;
            suspicious_excerpt = Some(format!(
                "Cell contained an executable spreadsheet formula ({formula})."
            ));
        }
        if detect_csv_schema_drift(&scannable) {
            flags.push("csv_schema_drift_header_mismatch".to_string());
            drift_detected = true;
        }
    }

    if let Some(ssrf_hit) = contains_ssrf_url(&scannable) {
        flags.push("ssrf_internal_url".to_string());
        blocked = true;
        suspicious_excerpt.get_or_insert_with(|| {
            format!("Detected blocked internal/metadata endpoint reference ({ssrf_hit}).")
        });
    }

    if let Some(inj_hit) = contains_prompt_injection(&scannable) {
        flags.push("prompt_injection_pattern".to_string());
        blocked = true;
        suspicious_excerpt
            .get_or_insert_with(|| format!("Detected instruction-override pattern ({inj_hit})."));
    }

    let summary = if blocked {
        format!("Blocked by deterministic scanner: {}", flags.join(", "))
    } else if drift_detected {
        format!("Schema drift flagged for review: {}", flags.join(", "))
    } else {
        "All deterministic safety checks passed.".to_string()
    };

    ScanReport {
        original_filename: filename.to_string(),
        sanitized_filename,
        flags,
        blocked,
        drift_detected,
        summary,
        suspicious_excerpt,
    }
}
