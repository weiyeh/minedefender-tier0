//! Canonical JSON for signing (BRIEF "Cryptography").
//!
//! The bytes an ML-DSA-65 signature covers must be identical on both sides of
//! an interface, so every signed object is rendered as canonical JSON:
//! object members sorted by key (byte order), no whitespace, UTF-8, string
//! escapes exactly as `serde_json` writes them. The implementation sorts
//! explicitly rather than relying on `serde_json`'s map type, so a stray
//! `preserve_order` feature elsewhere in the dependency graph cannot change
//! what gets signed (a unit test guards that too).

use serde_json::Value;
use std::collections::BTreeMap;

/// Canonical JSON bytes of `value`: sorted keys, no whitespace, UTF-8.
pub fn canonical_bytes(value: &Value) -> Vec<u8> {
    canonical_string(value).into_bytes()
}

/// Canonical JSON text of `value` (see [`canonical_bytes`]).
pub fn canonical_string(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value);
    out
}

fn write_value(out: &mut String, value: &Value) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::String(s) => write_string(out, s),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(out, item);
            }
            out.push(']');
        }
        Value::Object(map) => {
            // Re-sort regardless of the map's own ordering.
            let sorted: BTreeMap<&str, &Value> = map.iter().map(|(k, v)| (k.as_str(), v)).collect();
            out.push('{');
            for (i, (k, v)) in sorted.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(out, k);
                out.push(':');
                write_value(out, v);
            }
            out.push('}');
        }
    }
}

/// Escape a string the way `serde_json` does: `"`, `\`, and control
/// characters only; everything else (including non-ASCII and `/`) verbatim.
fn write_string(out: &mut String, s: &str) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let b = c as u32;
                out.push_str("\\u00");
                out.push(HEX[((b >> 4) & 0xf) as usize] as char);
                out.push(HEX[(b & 0xf) as usize] as char);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn differently_ordered_objects_canonicalise_equally() {
        let a: Value = serde_json::from_str(r#"{"z": 1, "a": {"y": [1, 2, {"q": null, "b": true}], "x": "s"}}"#)
            .expect("json");
        let b: Value = serde_json::from_str(r#"{"a": {"x": "s", "y": [1, 2, {"b": true, "q": null}]}, "z": 1}"#)
            .expect("json");
        assert_eq!(canonical_bytes(&a), canonical_bytes(&b));
        assert_eq!(
            canonical_string(&a),
            r#"{"a":{"x":"s","y":[1,2,{"b":true,"q":null}]},"z":1}"#
        );
    }

    #[test]
    fn no_whitespace_and_sorted_keys_at_every_level() {
        let v = json!({"b": {"d": 1, "c": 2}, "a": [ {"f": 1, "e": 2} ]});
        assert_eq!(canonical_string(&v), r#"{"a":[{"e":2,"f":1}],"b":{"c":2,"d":1}}"#);
    }

    #[test]
    fn string_escapes_match_serde_json() {
        let v = json!({"s": "quote\" back\\ nl\n tab\t ctl\u{1} uni\u{e9} slash/"});
        let ours = canonical_string(&v);
        let theirs = serde_json::to_string(&v).expect("serde");
        assert_eq!(ours, theirs);
        assert_eq!(ours, r#"{"s":"quote\" back\\ nl\n tab\t ctl\u0001 uniÃ© slash/"}"#.replace("Ã©", "é"));
    }

    #[test]
    fn numbers_render_as_serde_json_does() {
        let v = json!({"i": 42, "n": -7, "f": 1.5, "big": 18446744073709551615u64});
        assert_eq!(canonical_string(&v), r#"{"big":18446744073709551615,"f":1.5,"i":42,"n":-7}"#);
    }

    /// BRIEF "Cryptography": `serde_json` must NOT have `preserve_order`
    /// enabled anywhere in the workspace; if a crate turns it on, feature
    /// unification would make `serde_json::to_vec` emit insertion order and
    /// disagree with the canonical form other parties sign.
    #[test]
    fn serde_json_preserve_order_is_off() {
        let v: Value = serde_json::from_str(r#"{"b":1,"a":2}"#).expect("json");
        assert_eq!(
            serde_json::to_string(&v).expect("serde"),
            r#"{"a":2,"b":1}"#,
            "serde_json `preserve_order` is enabled somewhere in the workspace; remove it"
        );
        assert_eq!(serde_json::to_vec(&v).expect("serde"), canonical_bytes(&v));
    }
}
