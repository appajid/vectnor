//! Decimal-digit normalization for numeric fields, independent of the interface language.
use std::borrow::Cow;

// Zero code points from Unicode 16.0.0 UnicodeData.txt (General_Category=Nd,
// Decimal_Digit_Value=0). Every decimal set has ten consecutive ascending digits.
// https://www.unicode.org/Public/16.0.0/ucd/UnicodeData.txt
const ZEROES: &[u32] = &[
    0x30, 0x660, 0x6F0, 0x7C0, 0x966, 0x9E6, 0xA66, 0xAE6, 0xB66, 0xBE6, 0xC66, 0xCE6, 0xD66, 0xDE6, 0xE50, 0xED0, 0xF20, 0x1040, 0x1090, 0x17E0,
    0x1810, 0x1946, 0x19D0, 0x1A80, 0x1A90, 0x1B50, 0x1BB0, 0x1C40, 0x1C50, 0xA620, 0xA8D0, 0xA900, 0xA9D0, 0xA9F0, 0xAA50, 0xABF0, 0xFF10, 0x104A0,
    0x10D30, 0x10D40, 0x11066, 0x110F0, 0x11136, 0x111D0, 0x112F0, 0x11450, 0x114D0, 0x11650, 0x116C0, 0x116D0, 0x116DA, 0x11730, 0x118E0, 0x11950,
    0x11BF0, 0x11C50, 0x11D50, 0x11DA0, 0x11F50, 0x16130, 0x16A60, 0x16AC0, 0x16B50, 0x16D70, 0x1CCF0, 0x1D7CE, 0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6,
    0x1E140, 0x1E2F0, 0x1E4F0, 0x1E5F1, 0x1E950, 0x1FBF0,
];

/// Normalize Unicode decimal digits in an expression. A numeric token may use one digit set;
/// separate operands may use different sets. This does not validate the expression's grammar.
pub fn ascii_digits(s: &str) -> Option<Cow<'_, str>> {
    normalize(s, false)
}

/// Normalize one numeric value, retaining the digit-set check across exponents and suffixes.
pub fn ascii_digits_one_number(s: &str) -> Option<Cow<'_, str>> {
    normalize(s, true)
}

fn normalize(s: &str, one_number: bool) -> Option<Cow<'_, str>> {
    // Check before allocating, including for ASCII input.
    if s.len() > 4096 {
        return None;
    }
    if s.is_ascii() {
        return Some(Cow::Borrowed(s));
    }
    let mut out = String::with_capacity(s.len());
    let mut set = None;
    for c in s.chars() {
        let cp = c as u32;
        let end = ZEROES.partition_point(|zero| *zero <= cp);
        let digit = end.checked_sub(1).and_then(|i| ZEROES.get(i)).copied().filter(|zero| cp - zero < 10);
        if let Some(zero) = digit {
            if set.is_some_and(|previous| previous != zero) {
                return None;
            }
            set = Some(zero);
            // cp - zero is in 0..10.
            out.push(char::from(b'0' + (cp - zero) as u8));
        } else {
            if !one_number && !matches!(c, '.' | ',') {
                set = None;
            }
            out.push(c);
        }
    }
    Some(Cow::Owned(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_decimal_sets_normalize_and_reject_mixed_tokens() {
        for zero in ZEROES {
            let digits: String = (0..10).map(|n| char::from_u32(zero + n).unwrap()).collect();
            assert_eq!(ascii_digits(&digits).as_deref(), Some("0123456789"));
            if *zero != 0x30 {
                assert_eq!(ascii_digits(&format!("{digits}0")), None);
                assert_eq!(ascii_digits(&format!("0.{digits}")), None);
                assert_eq!(ascii_digits_one_number(&format!("{digits}e2")), None);
                assert_eq!(ascii_digits(&format!("{digits}+2")).as_deref(), Some("0123456789+2"));
            }
        }
        assert!(matches!(ascii_digits("12 mm"), Some(Cow::Borrowed(_))));
        assert_eq!(ascii_digits(&"१".repeat(1366)), None);
        assert_eq!(ascii_digits(&"1".repeat(4097)), None);
    }
}
