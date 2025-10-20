use encoding_rs::{Encoding, GB18030, UTF_16BE, UTF_16LE, UTF_8};

pub fn decode_to_string(bytes: &[u8]) -> (String, String) {
    // BOM handling
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let (cow, _, _) = UTF_8.decode(&bytes[3..]);
        return (cow.into_owned(), "utf-8-bom".to_string());
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let (cow, _, _) = UTF_16LE.decode(&bytes[2..]);
        return (cow.into_owned(), "utf-16le-bom".to_string());
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let (cow, _, _) = UTF_16BE.decode(&bytes[2..]);
        return (cow.into_owned(), "utf-16be-bom".to_string());
    }

    // Try UTF-8 fast path
    if let Ok(s) = String::from_utf8(bytes.to_vec()) {
        return (s, "utf-8".to_string());
    }

    // Use chardetng to guess
    let mut detector = chardetng::EncodingDetector::new();
    detector.feed(bytes, true);
    let enc = detector.guess(None, true);
    let (mut text, mut label) = decode_with_encoding(enc, bytes);

    // If decoding had many replacements, try GB18030 as robust fallback
    if looks_broken(&text) {
        let (cow, _, _) = GB18030.decode(bytes);
        text = cow.into_owned();
        label = "gb18030".to_string();
    }
    (text, label)
}

fn decode_with_encoding(enc: &'static Encoding, bytes: &[u8]) -> (String, String) {
    let (cow, _, _had_errors) = enc.decode(bytes);
    (cow.into_owned(), enc.name().to_ascii_lowercase())
}

fn looks_broken(s: &str) -> bool {
    // Heuristic: too many replacement characters or control chars
    let total = s.len().max(1);
    let bad = s.chars().filter(|&c| c == '\u{FFFD}' || (c.is_control() && !matches!(c, '\n' | '\r' | '\t'))).count();
    bad * 100 / total > 2 // >2% suspicious
}
