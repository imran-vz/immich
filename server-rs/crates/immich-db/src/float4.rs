pub fn shortest_text(value: f32) -> String {
    let shortest = format!("{value:e}");
    if !value.is_finite() || value == 0.0 {
        return shortest;
    }
    let Some((mantissa, exponent)) = shortest.split_once('e') else {
        return shortest;
    };
    let Ok(exponent) = exponent.parse::<i32>() else {
        return shortest;
    };
    let (sign, mantissa) = mantissa
        .strip_prefix('-')
        .map_or(("", mantissa), |rest| ("-", rest));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();

    let exact = format!("{:.120e}", f64::from(value).abs());
    let Some((exact_mantissa, _)) = exact.split_once('e') else {
        return shortest;
    };
    let exact_digits: String = exact_mantissa
        .chars()
        .filter(char::is_ascii_digit)
        .collect::<String>()
        .trim_end_matches('0')
        .to_owned();
    if exact_digits.len() != digits.len() + 1 || !exact_digits.ends_with('5') {
        return shortest;
    }
    let Some(even) = round_half_even(&exact_digits[..digits.len()]) else {
        return shortest;
    };
    if even == digits {
        return shortest;
    }
    let candidate = format!(
        "{sign}{}{}e{exponent}",
        &even[..1],
        if even.len() > 1 {
            format!(".{}", &even[1..])
        } else {
            String::new()
        }
    );
    match candidate.parse::<f32>() {
        Ok(parsed) if parsed == value => candidate,
        _ => shortest,
    }
}

fn round_half_even(lower: &str) -> Option<String> {
    let last = lower.bytes().last()?;
    if (last - b'0').is_multiple_of(2) {
        return Some(lower.to_owned());
    }
    let mut digits = lower.as_bytes().to_vec();
    for digit in digits.iter_mut().rev() {
        if *digit == b'9' {
            *digit = b'0';
        } else {
            *digit += 1;
            return String::from_utf8(digits).ok();
        }
    }
    None
}

pub fn to_f64(value: f32) -> f64 {
    shortest_text(value)
        .parse::<f64>()
        .unwrap_or(f64::from(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_postgres_float4_output() {
        assert_eq!(to_f64(0.400_390_63_f32), 0.400_390_62);
        assert_eq!(to_f64(0.330_078_13_f32), 0.330_078_12);
        assert_eq!(to_f64(-0.400_390_63_f32), -0.400_390_62);
        assert_eq!(to_f64(0.1_f32), 0.1);
        assert_eq!(to_f64(0.95_f32), 0.95);
        assert_eq!(to_f64(1.0_f32), 1.0);
        assert_eq!(to_f64(0.0_f32), 0.0);
        assert_eq!(to_f64(0.5_f32), 0.5);
        assert_eq!(to_f64(1.5_f32), 1.5);
        assert_eq!(to_f64(0.125_f32), 0.125);
        assert_eq!(to_f64(3.0e-5_f32), 3.0e-5);
        assert_eq!(round_half_even("123").as_deref(), Some("124"));
        assert_eq!(round_half_even("129").as_deref(), Some("130"));
        assert_eq!(round_half_even("124").as_deref(), Some("124"));
        assert_eq!(round_half_even("99"), None);
    }
}
