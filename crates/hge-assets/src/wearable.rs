// Original copyright notices of the code this file ports or follows, from the
// Second Life viewer and Firestorm sources (indra/):
//   llappearance/llavatarappearancedefines.h, llappearance/llwearable.cpp,
//   llappearance/llwearable.h, llcommon/lluuid.cpp
//     Copyright (C) 2010, Linden Research, Inc.
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the HyperGrid Explorer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! LLWearable::importStream / exportStream (Firestorm indra/llappearance,
//! originally LGPL 2.1). Keep permission, sale, texture and future sections
//! byte-for-byte when editing the visual parameters of an existing asset.

use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Wearable {
    pub kind: u8,
    pub params: BTreeMap<i32, f32>,
    pub textures: BTreeMap<u32, uuid::Uuid>,
    original_textures: BTreeMap<u32, uuid::Uuid>,
    prefix: String,
    suffix: String,
    tail: String,
}

impl Wearable {
    /// LLWearable::importStream: the lines it reads through
    /// getNextPopulatedLine skip empty lines, and `sscanf` reads each one,
    /// taking what it can from the start and ignoring the rest (`scan_int`,
    /// `scan_float`, `scan_word`): "33 0.5 extra" and "+0.5" read as
    /// Firestorm reads them. A parameter or a texture given twice keeps its
    /// last value, as `mSavedVisualParamMap[param_id]` and `mTEMap[te]` are
    /// overwritten; `encode` writes the one line it won. The permissions and
    /// sale info Firestorm reads with LLPermissions and LLSaleInfo are not
    /// parsed: `type` and `parameters` are looked for after the description,
    /// and everything up to the parameters is kept as it is.
    pub fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() > 64 * 1024 {
            return Err("wearable too large");
        }
        let text = std::str::from_utf8(bytes).map_err(|_| "invalid wearable text")?;
        // (start, end, the line without its '\n'): a '\r' left at its end
        // is white space to `sscanf`, and makes a line populated, as there
        let mut lines = Vec::new();
        let mut at = 0;
        for piece in text.split_inclusive('\n') {
            lines.push((at, at + piece.len(), piece.strip_suffix('\n').unwrap_or(piece)));
            at += piece.len();
        }
        let populated = |from: usize| (from..lines.len()).find(|&k| !lines[k].2.is_empty());
        let first = populated(0).ok_or("invalid wearable header")?;
        // "LLWearable version %d"; a newer definition than avatar_lad.xml's
        // (22) fails, but for the 24 some 2.0 testers saved
        let version = lines[first]
            .2
            .strip_prefix("LLWearable")
            .map(|rest| rest.trim_start_matches(c_space))
            .and_then(|rest| rest.strip_prefix("version"))
            .and_then(scan_int)
            .ok_or("invalid wearable header")?
            .0;
        if version > 22 && version != 24 {
            return Err("unsupported wearable version");
        }
        // the name and the description, which may be empty, then the rest
        let metadata = first + 3;
        if metadata >= lines.len() {
            return Err("invalid wearable header");
        }
        let section = (metadata..lines.len())
            .find(|&k| lines[k].2.trim().starts_with("parameters"))
            .ok_or("missing wearable parameters")?;
        let kind = lines[metadata..section]
            .iter()
            .find_map(|l| l.2.trim().strip_prefix("type"))
            .and_then(scan_int)
            .and_then(|(kind, _)| u8::try_from(kind).ok())
            .filter(|k| *k < 17)
            .ok_or("invalid wearable type")?;
        // A negative count reads no line, as the loop there.
        let count = lines[section]
            .2
            .trim()
            .strip_prefix("parameters")
            .and_then(scan_int)
            .map(|(n, _)| usize::try_from(n).unwrap_or(0))
            .filter(|n| *n <= 2048)
            .ok_or("invalid parameter count")?;
        let mut last = section;
        let mut params = BTreeMap::new();
        for _ in 0..count {
            last = populated(last + 1).ok_or("truncated wearable")?;
            // "%d %f"
            let (id, rest) = scan_int(lines[last].2).ok_or("invalid parameter id")?;
            let (value, _) = scan_float(rest).ok_or("invalid parameter value")?;
            // HGE refuses a weight that is not a finite number, which
            // Firestorm would keep and draw.
            if !value.is_finite() {
                return Err("invalid parameter value");
            }
            params.insert(id, value);
        }
        let params_end = lines[last].1;
        let listed = populated(last + 1).ok_or("invalid texture count")?;
        let textures = lines[listed]
            .2
            .trim()
            .strip_prefix("textures")
            .and_then(scan_int)
            .map(|(n, _)| usize::try_from(n).unwrap_or(0))
            .filter(|n| *n <= 256)
            .ok_or("invalid texture count")?;
        let mut last = listed;
        let mut texture_map = BTreeMap::new();
        for _ in 0..textures {
            last = populated(last + 1).ok_or("invalid texture count")?;
            // "%d %36s", then LLUUID::validate
            let (slot, rest) = scan_int(lines[last].2).ok_or("invalid wearable texture slot")?;
            // TEX_NUM_INDICES (llavatarappearancedefines.h); a negative
            // index, which nothing there checks, is refused too
            let slot = u32::try_from(slot)
                .ok()
                .filter(|slot| *slot < 46)
                .ok_or("invalid wearable texture slot")?;
            let texture = scan_word(rest, 36).and_then(legacy_uuid).ok_or("invalid wearable texture UUID")?;
            texture_map.insert(slot, texture);
        }
        Ok(Self {
            kind,
            params,
            original_textures: texture_map.clone(),
            textures: texture_map,
            // Offsets keep the original line endings and every other
            // section; what went before the header is not kept.
            prefix: text[lines[first].0..lines[section].0].into(),
            suffix: text[params_end..].into(),
            tail: text[lines[last].1..].into(),
        })
    }

    pub fn encode(&self, name: &str) -> Result<Vec<u8>, &'static str> {
        if name.trim().is_empty()
            || name.contains(['\r', '\n', '\0'])
            || name.len() > 255
            || self.params.len() > 2048
            || self.textures.len() > 256
            || self.params.values().any(|v| !v.is_finite())
        {
            return Err("invalid wearable contents");
        }
        let mut lines = self.prefix.splitn(3, '\n');
        let version = lines.next().ok_or("invalid wearable header")?;
        let _old_name = lines.next().ok_or("invalid wearable header")?;
        let metadata = lines.next().ok_or("invalid wearable metadata")?;
        let mut text = format!("{version}\n{name}\n{metadata}parameters {}\n", self.params.len());
        for (id, value) in &self.params {
            text.push_str(&format!("{id} {value}\n"));
        }
        if self.textures == self.original_textures {
            text.push_str(&self.suffix);
        } else {
            text.push_str(&format!("textures {}\n", self.textures.len()));
            for (slot, texture) in &self.textures {
                text.push_str(&format!("{slot} {texture}\n"));
            }
            text.push_str(&self.tail);
        }
        if text.len() > 64 * 1024 {
            return Err("wearable too large");
        }
        Ok(text.into_bytes())
    }
}

/// C's `isspace`, which `sscanf` skips before a number or a word and for a
/// space of its format (`char::is_ascii_whitespace` leaves out '\x0b').
fn c_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r')
}

/// `sscanf`'s `%d`: white space, a sign, then the digits; what follows is
/// left for the next directive. A value past `i32` is refused (C leaves it
/// undefined).
fn scan_int(s: &str) -> Option<(i32, &str)> {
    let s = s.trim_start_matches(c_space);
    let (negative, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let end = digits.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(digits.len());
    if end == 0 {
        return None;
    }
    let mut value: i64 = 0;
    for b in digits[..end].bytes() {
        value = value * 10 + i64::from(b - b'0');
        if value > 1 << 31 {
            return None;
        }
    }
    let value = i32::try_from(if negative { -value } else { value }).ok()?;
    Some((value, &digits[end..]))
}

/// `sscanf`'s `%f` (strtod's grammar): white space, a sign, then the
/// longest beginning of the rest that is a number, decimal ("0.5", ".5",
/// "5.", "1e-3") or hexadecimal ("0x1.8p1"); "0.5x" reads 0.5. An
/// exponent with no digit ("1e", "1e+") is left out and the number read
/// without it, as strtod reads it; a strict C library may refuse such a
/// field, the lenient reading loses nothing. "inf" and "nan", which
/// `sscanf` reads too, are not numbers here: the caller refuses them.
fn scan_float(s: &str) -> Option<(f32, &str)> {
    let s = s.trim_start_matches(c_space);
    let (negative, body) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let (value, rest) = scan_hex_float(body).or_else(|| scan_decimal(body))?;
    Some((if negative { -value } else { value }, rest))
}

/// Digits matching `digit` at the start of `s`: how many bytes.
fn run(s: &[u8], digit: fn(&u8) -> bool) -> usize {
    s.iter().position(|b| !digit(b)).unwrap_or(s.len())
}

/// The length of an exponent at the start of `s` ("e-3", "p+4"), 0 when
/// there is none or it has no digit.
fn exponent(s: &[u8], marks: [u8; 2]) -> usize {
    if !s.first().is_some_and(|b| marks.contains(b)) {
        return 0;
    }
    let sign = usize::from(matches!(s.get(1), Some(b'+' | b'-')));
    let digits = run(&s[1 + sign..], u8::is_ascii_digit);
    if digits == 0 { 0 } else { 1 + sign + digits }
}

/// An unsigned decimal number at the start of `s`.
fn scan_decimal(s: &str) -> Option<(f32, &str)> {
    let b = s.as_bytes();
    let whole = run(b, u8::is_ascii_digit);
    let mut end = whole;
    let mut fraction = 0;
    if b.get(end) == Some(&b'.') {
        fraction = run(&b[end + 1..], u8::is_ascii_digit);
        if whole + fraction > 0 {
            end += 1 + fraction;
        }
    }
    if whole + fraction == 0 {
        return None;
    }
    end += exponent(&b[end..], [b'e', b'E']);
    // Rust reads every such text, with the same rounding as strtof.
    let value = s[..end].parse::<f32>().ok()?;
    Some((value, &s[end..]))
}

/// An unsigned hexadecimal number at the start of `s` ("0x" and at least
/// one digit); None leaves "0x" alone to be read as the decimal "0".
fn scan_hex_float(s: &str) -> Option<(f32, &str)> {
    let b = s.as_bytes();
    if !(b.starts_with(b"0x") || b.starts_with(b"0X")) {
        return None;
    }
    let whole = run(&b[2..], u8::is_ascii_hexdigit);
    let mut end = 2 + whole;
    let mut fraction = 0;
    if b.get(end) == Some(&b'.') {
        fraction = run(&b[end + 1..], u8::is_ascii_hexdigit);
        if whole + fraction > 0 {
            end += 1 + fraction;
        }
    }
    if whole + fraction == 0 {
        return None;
    }
    let mut mantissa = 0.0_f64;
    for &digit in b[2..end].iter().filter(|b| **b != b'.') {
        mantissa = mantissa * 16.0 + f64::from(char::from(digit).to_digit(16).unwrap_or(0));
    }
    // each fraction digit is 4 bits below the point
    let mut scale = i32::try_from(fraction).unwrap_or(i32::MAX).saturating_mul(-4);
    let exp = exponent(&b[end..], [b'p', b'P']);
    if exp > 0 {
        let power = s[end + 1..end + exp]
            .parse::<i32>()
            .unwrap_or(if b[end + 1] == b'-' { i32::MIN } else { i32::MAX });
        scale = scale.saturating_add(power);
        end += exp;
    }
    // (an overflow gives infinity, which the caller refuses)
    Some(((mantissa * 2f64.powi(scale)) as f32, &s[end..]))
}

/// `sscanf`'s `%Ns`: white space, then up to `max` bytes that are not.
fn scan_word(s: &str, max: usize) -> Option<&str> {
    let s = s.trim_start_matches(c_space);
    let end = s.char_indices().find(|&(i, c)| i >= max || c_space(c)).map_or(s.len(), |(i, _)| i);
    if end == 0 { None } else { Some(&s[..end]) }
}

/// LLUUID::validate and LLUUID::set (indra/llcommon/lluuid.cpp, originally
/// LGPL 2.1): 36 characters, or 35 in the first implementation's format,
/// which lacked the fourth dash; the dashes' places are skipped, not read.
fn legacy_uuid(text: &str) -> Option<uuid::Uuid> {
    let text = text.as_bytes();
    let broken = match text.len() {
        36 => false,
        35 => true,
        _ => return None,
    };
    let mut bytes = [0u8; 16];
    let mut at = 0;
    for (i, byte) in bytes.iter_mut().enumerate() {
        if matches!(i, 4 | 6 | 8) || (i == 10 && !broken) {
            at += 1;
        }
        let high = char::from(*text.get(at)?).to_digit(16)?;
        let low = char::from(*text.get(at + 1)?).to_digit(16)?;
        *byte = u8::try_from(high * 16 + low).ok()?;
        at += 2;
    }
    Some(uuid::Uuid::from_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    const ASSET: &str = "LLWearable version 22\nOriginal\nDescription\npermissions 0\n{\nowner_mask 00004000\n}\nsale_info 0\n{\nsale_type not\n}\ntype 0\nparameters 3\n33 0.5\n80 1\n9999 -2\ntextures 1\n0 00000000-0000-0000-0000-000000000001\nfuture section\n";
    #[test]
    fn texture_edits_preserve_metadata_unknown_slots_and_future_sections() {
        let mut wearable = Wearable::parse(ASSET.as_bytes()).expect("asset");
        let replacement = uuid::Uuid::from_u128(42);
        wearable.textures.insert(0, replacement);
        wearable.textures.insert(39, uuid::Uuid::nil());
        let data = wearable.encode("Edited texture").expect("encoded");
        let copy = Wearable::parse(&data).expect("parsed");
        assert_eq!(copy.textures, wearable.textures);
        assert_eq!(copy.params, wearable.params);
        assert_eq!(copy.tail, "future section\n");
        assert!(String::from_utf8(data).expect("text").contains("owner_mask 00004000"));
        // a slot given twice keeps its last texture, as mTEMap[te] there
        let twice = ASSET.replace("textures 1", "textures 2\n0 00000000-0000-0000-0000-000000000002");
        let twice = Wearable::parse(twice.as_bytes()).expect("slot given twice");
        assert_eq!(twice.textures.len(), 1);
        assert_eq!(twice.textures[&0], uuid::Uuid::from_u128(1));
    }
    #[test]
    fn edits_preserve_permissions_textures_unknown_parameters_and_future_sections() {
        let mut asset = Wearable::parse(ASSET.as_bytes()).expect("wearable");
        asset.params.insert(33, 1.75);
        let bytes = asset.encode("Edited").expect("encoded");
        let copy = Wearable::parse(&bytes).expect("round trip");
        assert_eq!(copy.params[&9999], -2.0);
        assert_eq!(copy.params[&33], 1.75);
        assert_eq!(copy.suffix, asset.suffix);
        assert!(String::from_utf8(bytes).expect("UTF-8").contains("owner_mask 00004000"));
        // The name and description are text, even when they resemble keys.
        for name in ["parameters 50", "type 4"] {
            let bytes = asset.encode(name).expect("name");
            let copy = Wearable::parse(&bytes).expect("named shape");
            assert_eq!(copy.kind, 0);
            assert_eq!(copy.params, asset.params);
        }
    }
    #[test]
    fn rejects_broken_lines_nonfinite_values_and_header_injection() {
        for text in [
            ASSET.replace("33 0.5", "33 NaN"),
            ASSET.replace("33 0.5", "33 inf"),
            ASSET.replace("33 0.5", "33 1e99"),
            ASSET.replace("33 0.5", "33"),
            ASSET.replace("33 0.5", "x 0.5"),
            ASSET.replace("33 0.5", "33 abc"),
            ASSET.replace("33 0.5", "33 ."),
            ASSET.replace("33 0.5", "99999999999 0.5"),
            ASSET.replace("parameters 3", "parameters 999999"),
            ASSET.replace("parameters 3", "parameters 4"),
            ASSET.replace("0 00000000-0000-0000-0000-000000000001", "46 00000000-0000-0000-0000-000000000001"),
            ASSET.replace("0 00000000-0000-0000-0000-000000000001", "-1 00000000-0000-0000-0000-000000000001"),
            ASSET.replace("0 00000000-0000-0000-0000-000000000001", "0 00000000-0000-0000-0000-00000000000g"),
            ASSET.replace("0 00000000-0000-0000-0000-000000000001", "0 1234"),
            ASSET.replace("LLWearable version 22", "LLWearable version 23"),
            ASSET.replace("LLWearable version 22", "LLWearable version x"),
            ASSET.replace("type 0", "type 17"),
        ] {
            assert!(Wearable::parse(text.as_bytes()).is_err(), "{text}");
        }
        let asset = Wearable::parse(ASSET.as_bytes()).expect("wearable");
        assert!(asset.encode("Shape\npermissions 0").is_err());
        assert!(Wearable::parse(b"LLWearable version 22\nMissing").is_err());
    }

    #[test]
    fn a_parameter_given_twice_keeps_its_last_value_and_one_line() {
        let text = ASSET.replace("80 1", "33 0.75");
        let asset = Wearable::parse(text.as_bytes()).expect("parameter given twice");
        assert_eq!(asset.params.len(), 2);
        assert_eq!(asset.params[&33], 0.75);
        let bytes = asset.encode("Edited").expect("encoded");
        let saved = String::from_utf8(bytes.clone()).expect("UTF-8");
        assert!(saved.contains("parameters 2\n33 0.75\n9999 -2\ntextures 1\n"), "{saved}");
        assert_eq!(Wearable::parse(&bytes).expect("round trip").params, asset.params);
    }

    #[test]
    fn parameter_lines_read_as_sscanf_reads_them() {
        for (line, value) in [
            ("33 0.5 extra words", 0.5),
            ("33 0.5x", 0.5),
            ("33 +0.5", 0.5),
            ("33\t-0.25", -0.25),
            ("33 .5", 0.5),
            ("33 5.", 5.0),
            ("33 1e", 1.0),
            ("33 2e-1", 0.2),
            ("33 0x1p-1", 0.5),
            ("33 0x", 0.0),
            ("  33   0.5\r", 0.5),
            ("+33 0.5", 0.5),
        ] {
            let text = ASSET.replace("33 0.5", line);
            let asset = Wearable::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{line:?}: {e}"));
            assert_eq!(asset.params[&33], value, "{line:?}");
        }
        // an id that is negative is kept, as the map there keeps it
        let asset = Wearable::parse(ASSET.replace("80 1", "-7 1").as_bytes()).expect("negative id");
        assert_eq!(asset.params[&-7], 1.0);
    }

    #[test]
    fn empty_lines_between_entries_are_skipped_and_kept_on_save() {
        let text = ASSET
            .replace("parameters 3\n", "parameters 3\n\n")
            .replace("80 1\n", "80 1\n\n")
            .replace("textures 1\n", "\ntextures 1\n\n");
        let asset = Wearable::parse(text.as_bytes()).expect("empty lines");
        assert_eq!(asset.params.len(), 3);
        assert_eq!(asset.textures[&0], uuid::Uuid::from_u128(1));
        assert_eq!(asset.tail, "future section\n");
        let copy = Wearable::parse(&asset.encode("Edited").expect("encoded")).expect("round trip");
        assert_eq!((copy.params, copy.textures), (asset.params, asset.textures));
        // a line of white space is no empty line: sscanf finds no number
        assert!(Wearable::parse(ASSET.replace("80 1\n", "80 1\n \n").as_bytes()).is_err());
    }

    #[test]
    fn texture_lines_read_as_sscanf_and_lluuid_read_them() {
        let id = uuid::Uuid::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);
        for line in [
            "5 01234567-89ab-cdef-0123-456789abcdef trailing",
            "5 01234567-89AB-CDEF-0123-456789ABCDEFtrailing",
            "5\t01234567-89ab-cdef-0123456789abcdef",
        ] {
            let text = ASSET.replace("0 00000000-0000-0000-0000-000000000001", line);
            let asset = Wearable::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{line:?}: {e}"));
            assert_eq!(asset.textures[&5], id, "{line:?}");
        }
        // the header: leading empty lines, then any version up to 22, or 24
        for header in ["\nLLWearable version 22", "LLWearable version 24", "LLWearable version 18 extra"] {
            let asset = Wearable::parse(ASSET.replacen("LLWearable version 22", header, 1).as_bytes())
                .unwrap_or_else(|e| panic!("{header:?}: {e}"));
            assert_eq!(asset.kind, 0);
            let saved = asset.encode("Edited").expect("encoded");
            assert!(saved.starts_with(header.trim_start().as_bytes()));
        }
    }

    #[test]
    fn scanners_follow_sscanf() {
        assert_eq!(scan_int(" -12x"), Some((-12, "x")));
        assert_eq!(scan_int("2147483647"), Some((i32::MAX, "")));
        assert_eq!(scan_int("-2147483648"), Some((i32::MIN, "")));
        assert_eq!(scan_int("2147483648"), None);
        assert_eq!(scan_int("+"), None);
        assert_eq!(scan_float("\x0b1.5e+2rest"), Some((150.0, "rest")));
        assert_eq!(scan_float("-0x1.8p1"), Some((-3.0, "")));
        assert_eq!(scan_float("1e+"), Some((1.0, "e+")));
        assert_eq!(scan_float("-"), None);
        assert_eq!(scan_float("nan"), None);
        assert_eq!(scan_word("  abcdef", 3), Some("abc"));
        assert_eq!(scan_word("ab cd", 36), Some("ab"));
        assert_eq!(scan_word(" \t", 36), None);
        assert_eq!(legacy_uuid("00000000-0000-0000-0000-00000000000"), None);
    }
}
