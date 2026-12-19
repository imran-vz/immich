pub fn is_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{9}' | '\u{A}' | '\u{B}' | '\u{C}' | '\u{D}' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

pub fn trim(value: &str) -> &str {
    value.trim_matches(is_whitespace)
}

pub fn trim_start(value: &str) -> &str {
    value.trim_start_matches(is_whitespace)
}

pub fn blank(value: &str) -> bool {
    trim(value).is_empty()
}

pub fn number_to_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "Infinity" } else { "-Infinity" }.to_owned();
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let formatted = format!("{:e}", value.abs());
    let (mantissa, exponent) = formatted
        .split_once('e')
        .unwrap_or((formatted.as_str(), "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i64 = exponent.parse().unwrap_or(0);
    let k = i64::try_from(digits.len()).unwrap_or(1);
    let n = exponent + 1;
    let body = if k <= n && n <= 21 {
        let zeros = usize::try_from(n - k).unwrap_or(0);
        format!("{digits}{}", "0".repeat(zeros))
    } else if 0 < n && n <= 21 {
        let split = usize::try_from(n).unwrap_or(0);
        format!("{}.{}", &digits[..split], &digits[split..])
    } else if -6 < n && n <= 0 {
        let zeros = usize::try_from(-n).unwrap_or(0);
        format!("0.{}{digits}", "0".repeat(zeros))
    } else {
        let exponent_sign = if n - 1 < 0 { "-" } else { "+" };
        let exponent_abs = (n - 1).abs();
        if k == 1 {
            format!("{digits}e{exponent_sign}{exponent_abs}")
        } else {
            format!(
                "{}.{}e{exponent_sign}{exponent_abs}",
                &digits[..1],
                &digits[1..]
            )
        }
    };
    format!("{sign}{body}")
}

fn decimal_prefix_len(bytes: &[u8]) -> usize {
    let mut end = 0;
    let mut digits = 0;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
        digits += 1;
    }
    if end < bytes.len() && bytes[end] == b'.' {
        let mut fraction_end = end + 1;
        let mut fraction_digits = 0;
        while fraction_end < bytes.len() && bytes[fraction_end].is_ascii_digit() {
            fraction_end += 1;
            fraction_digits += 1;
        }
        if digits > 0 || fraction_digits > 0 {
            end = fraction_end;
            digits += fraction_digits;
        }
    }
    if digits == 0 {
        return 0;
    }
    if end < bytes.len() && matches!(bytes[end], b'e' | b'E') {
        let mut exponent_end = end + 1;
        if exponent_end < bytes.len() && matches!(bytes[exponent_end], b'+' | b'-') {
            exponent_end += 1;
        }
        let exponent_start = exponent_end;
        while exponent_end < bytes.len() && bytes[exponent_end].is_ascii_digit() {
            exponent_end += 1;
        }
        if exponent_end > exponent_start {
            end = exponent_end;
        }
    }
    end
}

fn parse_decimal(text: &str) -> f64 {
    let normalized = if text.ends_with('.') {
        format!("{text}0")
    } else if text.starts_with('.') {
        format!("0{text}")
    } else {
        text.replace(".e", ".0e").replace(".E", ".0E")
    };
    normalized.parse::<f64>().unwrap_or(f64::NAN)
}

pub fn parse_float(value: &str) -> f64 {
    let trimmed = trim_start(value);
    let (negative, rest) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, &trimmed[1..]),
        Some(b'+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let magnitude = if rest.starts_with("Infinity") {
        f64::INFINITY
    } else {
        let len = decimal_prefix_len(rest.as_bytes());
        if len == 0 {
            return f64::NAN;
        }
        parse_decimal(&rest[..len])
    };
    if negative { -magnitude } else { magnitude }
}

pub fn parse_int(value: &str) -> f64 {
    let trimmed = trim_start(value);
    let (negative, rest) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, &trimmed[1..]),
        Some(b'+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let (radix, digits) = if rest.len() >= 2 && (rest.starts_with("0x") || rest.starts_with("0X")) {
        (16u32, &rest[2..])
    } else {
        (10u32, rest)
    };
    let mut result = 0.0f64;
    let mut count = 0;
    for c in digits.chars() {
        let Some(digit) = c.to_digit(radix) else {
            break;
        };
        result = result * f64::from(radix) + f64::from(digit);
        count += 1;
    }
    if count == 0 {
        return f64::NAN;
    }
    if negative { -result } else { result }
}

pub fn string_to_number(value: &str) -> f64 {
    let trimmed = trim(value);
    if trimmed.is_empty() {
        return 0.0;
    }
    let lower_prefix = trimmed.get(..2).map(str::to_ascii_lowercase);
    let radix = match lower_prefix.as_deref() {
        Some("0x") => Some(16),
        Some("0o") => Some(8),
        Some("0b") => Some(2),
        _ => None,
    };
    if let Some(radix) = radix {
        let digits = &trimmed[2..];
        if digits.is_empty() {
            return f64::NAN;
        }
        let mut result = 0.0f64;
        for c in digits.chars() {
            let Some(digit) = c.to_digit(radix) else {
                return f64::NAN;
            };
            result = result * f64::from(radix) + f64::from(digit);
        }
        return result;
    }
    let (negative, rest) = match trimmed.as_bytes().first() {
        Some(b'-') => (true, &trimmed[1..]),
        Some(b'+') => (false, &trimmed[1..]),
        _ => (false, trimmed),
    };
    let magnitude = if rest == "Infinity" {
        f64::INFINITY
    } else {
        let len = decimal_prefix_len(rest.as_bytes());
        if len == 0 || len != rest.len() {
            return f64::NAN;
        }
        parse_decimal(rest)
    };
    if negative { -magnitude } else { magnitude }
}

pub fn round(value: f64) -> f64 {
    if !value.is_finite() || value.fract() == 0.0 {
        return value;
    }
    let floor = value.floor();
    if value - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

pub fn is_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0
}

pub fn round_to_decimal_places(value: f64, precision: i32) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    let multiplier = 10f64.powi(precision);
    if value.abs() < f64::EPSILON {
        0.0
    } else {
        round(value * multiplier) / multiplier
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_like_javascript() {
        assert_eq!(number_to_string(1.0), "1");
        assert_eq!(number_to_string(-1.5), "-1.5");
        assert_eq!(number_to_string(0.000001), "0.000001");
        assert_eq!(number_to_string(0.0000001), "1e-7");
        assert_eq!(number_to_string(1e21), "1e+21");
        assert_eq!(
            number_to_string(123456789012345680000.0),
            "123456789012345680000"
        );
        assert_eq!(number_to_string(4.745), "4.745");
        assert_eq!(number_to_string(1.5e-10), "1.5e-10");
        assert_eq!(number_to_string(0.1 + 0.2), "0.30000000000000004");
    }

    #[test]
    fn parses_like_javascript() {
        assert_eq!(parse_float(" 12 12 12"), 12.0);
        assert_eq!(parse_float("1.5e3x"), 1500.0);
        assert_eq!(parse_float(".5"), 0.5);
        assert_eq!(parse_float("5."), 5.0);
        assert!(parse_float("abc").is_nan());
        assert_eq!(parse_int("0x1A"), 26.0);
        assert_eq!(parse_int("12px"), 12.0);
        assert!(parse_int("px").is_nan());
        assert_eq!(string_to_number(" 42 "), 42.0);
        assert_eq!(string_to_number(""), 0.0);
        assert!(string_to_number("42px").is_nan());
        assert_eq!(string_to_number("1e3"), 1000.0);
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round_to_decimal_places(36.0199999, 6), 36.02);
    }
}
