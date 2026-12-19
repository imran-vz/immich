use std::cmp::Ordering;

pub fn parse_int(value: &str) -> Option<i64> {
    let trimmed = value.trim_start();
    let (negative, rest) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, &trimmed[1..]),
        Some(b'+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let (radix, digits) = if rest.len() >= 2 && (rest.starts_with("0x") || rest.starts_with("0X")) {
        (16, &rest[2..])
    } else {
        (10, rest)
    };
    let end = digits
        .char_indices()
        .find(|(_, c)| !c.is_digit(radix))
        .map_or(digits.len(), |(index, _)| index);
    if end == 0 {
        return None;
    }
    let magnitude = i64::from_str_radix(&digits[..end], radix).ok()?;
    Some(if negative { -magnitude } else { magnitude })
}

pub fn parse_float(value: &str) -> Option<f64> {
    let trimmed = value.trim_start();
    let bytes = trimmed.as_bytes();
    let mut end = 0;
    if matches!(bytes.first(), Some(b'+' | b'-')) {
        end = 1;
    }
    if trimmed[end..].starts_with("Infinity") {
        return Some(if bytes.first() == Some(&b'-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        });
    }
    let mut digits = 0;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
        digits += 1;
    }
    if end < bytes.len() && bytes[end] == b'.' {
        end += 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return None;
    }
    if end < bytes.len() && matches!(bytes[end], b'e' | b'E') {
        let mut exponent_end = end + 1;
        if exponent_end < bytes.len() && matches!(bytes[exponent_end], b'+' | b'-') {
            exponent_end += 1;
        }
        let exponent_digits_start = exponent_end;
        while exponent_end < bytes.len() && bytes[exponent_end].is_ascii_digit() {
            exponent_end += 1;
        }
        if exponent_end > exponent_digits_start {
            end = exponent_end;
        }
    }
    let text = trimmed[..end].trim_end_matches('.');
    text.parse::<f64>()
        .ok()
        .or_else(|| trimmed[..end].parse::<f64>().ok())
}

pub fn number(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    if value.fract() == 0.0 && value.abs() < 1e21 {
        return format!("{value:.0}");
    }
    let abs = value.abs();
    if (1e-6..1e21).contains(&abs) {
        return format!("{value}");
    }
    let formatted = format!("{value:e}");
    match formatted.split_once('e') {
        Some((mantissa, exponent)) if !exponent.starts_with('-') => {
            format!("{mantissa}e+{exponent}")
        }
        _ => formatted,
    }
}

pub fn locale_compare(a: &str, b: &str) -> Ordering {
    let primary = a.to_lowercase().cmp(&b.to_lowercase());
    if primary != Ordering::Equal {
        return primary;
    }
    for (left, right) in a.chars().zip(b.chars()) {
        if left != right {
            return if left.is_lowercase() {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
    }
    a.len().cmp(&b.len())
}

fn words(value: &str) -> Vec<String> {
    #[derive(PartialEq, Clone, Copy)]
    enum Kind {
        Letter,
        Digit,
    }
    let has_unicode_word = value
        .chars()
        .any(|c| !c.is_ascii_alphanumeric() && c != ' ')
        || value.as_bytes().windows(2).any(|pair| {
            let (a, b) = (pair[0], pair[1]);
            (a.is_ascii_digit() && b.is_ascii_alphabetic())
                || (a.is_ascii_alphabetic() && b.is_ascii_digit())
        });
    let mut result = Vec::new();
    let mut current = String::new();
    let mut last: Option<Kind> = None;
    for c in value.chars() {
        let kind = if c.is_ascii_digit() {
            Some(Kind::Digit)
        } else if c.is_alphabetic() {
            Some(Kind::Letter)
        } else {
            None
        };
        match kind {
            None => {
                if !current.is_empty() {
                    result.push(std::mem::take(&mut current));
                }
                last = None;
            }
            Some(kind) => {
                if has_unicode_word
                    && last.is_some_and(|previous| previous != kind)
                    && !current.is_empty()
                {
                    result.push(std::mem::take(&mut current));
                }
                current.push(c);
                last = Some(kind);
            }
        }
    }
    if !current.is_empty() {
        result.push(current);
    }
    result
}

pub fn pascal_case(value: &str) -> String {
    words(&value.to_lowercase())
        .into_iter()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect()
}

pub fn round(value: f64) -> f64 {
    (value + 0.5).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_int_matches_js() {
        assert_eq!(parse_int("720"), Some(720));
        assert_eq!(parse_int("10M"), Some(10));
        assert_eq!(parse_int(" -5k"), Some(-5));
        assert_eq!(parse_int("original"), None);
        assert_eq!(parse_int("0x10"), Some(16));
        assert_eq!(parse_int(""), None);
        assert_eq!(parse_int("4.5"), Some(4));
    }

    #[test]
    fn number_matches_js() {
        assert_eq!(number(3.5), "3.5");
        assert_eq!(number(3.0), "3");
        assert_eq!(number(-0.0), "0");
        assert_eq!(number(1.987_322_222_222_222_2), "1.9873222222222222");
        assert_eq!(number(1e21), "1e+21");
    }

    #[test]
    fn pascal_case_matches_lodash() {
        assert_eq!(pascal_case("bt470bg"), "Bt470Bg");
        assert_eq!(pascal_case("arib-std-b67"), "AribStdB67");
        assert_eq!(pascal_case("Main 10"), "Main10");
        assert_eq!(pascal_case("High 4:4:4 Predictive"), "High444Predictive");
        assert_eq!(pascal_case("HE-AACv2"), "HeAacv2");
        assert_eq!(pascal_case("LC"), "Lc");
        assert_eq!(pascal_case("iec61966-2-1"), "Iec6196621");
        assert_eq!(pascal_case("chroma-derived-nc"), "ChromaDerivedNc");
        assert_eq!(pascal_case("bt2020nc"), "Bt2020Nc");
        assert_eq!(pascal_case("smpte170m"), "Smpte170M");
        assert_eq!(pascal_case("Constrained Baseline"), "ConstrainedBaseline");
    }

    #[test]
    fn locale_compare_orders_devices() {
        assert_eq!(locale_compare("renderD128", "renderD129"), Ordering::Less);
        assert_eq!(locale_compare("card0", "renderD128"), Ordering::Less);
    }
}
