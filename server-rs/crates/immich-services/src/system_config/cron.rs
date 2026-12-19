const UNITS: [(&str, i64, i64, &str); 6] = [
    ("second", 0, 59, "0"),
    ("minute", 0, 59, "*"),
    ("hour", 0, 23, "*"),
    ("dayOfMonth", 1, 31, "*"),
    ("month", 1, 12, "*"),
    ("dayOfWeek", 0, 7, "*"),
];

const ALIASES: &[(&str, i64)] = &[
    ("jan", 1),
    ("feb", 2),
    ("mar", 3),
    ("apr", 4),
    ("may", 5),
    ("jun", 6),
    ("jul", 7),
    ("aug", 8),
    ("sep", 9),
    ("oct", 10),
    ("nov", 11),
    ("dec", 12),
    ("sun", 0),
    ("mon", 1),
    ("tue", 2),
    ("wed", 3),
    ("thu", 4),
    ("fri", 5),
    ("sat", 6),
];

const PRESETS: &[(&str, &str)] = &[
    ("@yearly", "0 0 0 1 1 *"),
    ("@monthly", "0 0 0 1 * *"),
    ("@weekly", "0 0 0 * * 0"),
    ("@daily", "0 0 0 * * *"),
    ("@hourly", "0 0 * * * *"),
    ("@minutely", "0 * * * * *"),
    ("@secondly", "* * * * * *"),
    ("@weekdays", "0 0 0 * * 1-5"),
    ("@weekends", "0 0 0 * * 0,6"),
];

fn replace_aliases(source: &str) -> Result<String, String> {
    let mut out = String::with_capacity(source.len());
    let chars: Vec<char> = source.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index].is_ascii_alphabetic() {
            let mut end = index;
            while end < chars.len() && end - index < 3 && chars[end].is_ascii_alphabetic() {
                end += 1;
            }
            let alias: String = chars[index..end].iter().collect();
            let lower = alias.to_ascii_lowercase();
            match ALIASES.iter().find(|(name, _)| *name == lower) {
                Some((_, value)) => out.push_str(&value.to_string()),
                None => return Err(format!("Unknown alias: {alias}")),
            }
            index = end;
        } else {
            out.push(chars[index]);
            index += 1;
        }
    }
    Ok(out)
}

fn parse_number(text: &str) -> Option<i64> {
    if text.is_empty() || !text.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(text.parse::<i64>().unwrap_or(i64::MAX))
}

fn parse_range(range: &str) -> Option<(i64, Option<i64>, Option<i64>)> {
    let (body, step) = match range.split_once('/') {
        Some((body, step)) => (body, Some(parse_number(step)?)),
        None => (range, None),
    };
    let (lower, upper) = match body.split_once('-') {
        Some((lower, upper)) => (parse_number(lower)?, Some(parse_number(upper)?)),
        None => (parse_number(body)?, None),
    };
    Some((lower, upper, step))
}

fn parse_field(value: &str, unit: &str, low: i64, high: i64) -> Result<(), String> {
    for field in value.split(',') {
        if let Some(index) = field.find('*')
            && index != 0
        {
            return Err(format!(
                "Field ({field}) has an invalid wildcard expression"
            ));
        }
    }
    let value = value.replace('*', &format!("{low}-{high}"));
    for range in value.split(',') {
        let Some((lower, upper, step)) = parse_range(range) else {
            return Err(format!("Field ({unit}) cannot be parsed"));
        };
        if step == Some(0) {
            return Err(format!("Field ({unit}) has a step of zero"));
        }
        if let Some(upper) = upper
            && lower > upper
        {
            return Err(format!("Field ({unit}) has an invalid range"));
        }
        let out_of_range = lower < low
            || upper.is_some_and(|upper| upper > high)
            || (upper.is_none() && lower > high);
        if out_of_range {
            return Err(format!("Field value ({value}) is out of range"));
        }
    }
    Ok(())
}

pub fn validate_cron_expression(expression: &str) -> Result<(), String> {
    let mut source = expression.to_lowercase();
    if let Some((_, preset)) = PRESETS.iter().find(|(name, _)| *name == source) {
        source = (*preset).to_owned();
    }
    let source = replace_aliases(&source)?;
    let units: Vec<&str> = source.split_whitespace().collect();
    if units.len() < UNITS.len() - 1 {
        return Err("Too few fields".to_owned());
    }
    if units.len() > UNITS.len() {
        return Err("Too many fields".to_owned());
    }
    let offset = UNITS.len() - units.len();
    for (index, (unit, low, high, default)) in UNITS.iter().enumerate() {
        let value = index
            .checked_sub(offset)
            .and_then(|position| units.get(position))
            .copied()
            .unwrap_or(default);
        parse_field(value, unit, *low, *high)?;
    }
    Ok(())
}

pub fn cron_issue_message(expression: &str) -> Option<String> {
    validate_cron_expression(expression)
        .err()
        .map(|error| format!("Invalid cron expression. {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_expressions() {
        for expression in [
            "0 2 * * *",
            "0 0 */3 * *",
            "0 0 0 * * *",
            "@daily",
            "0 0 * * mon-fri",
            "*/5 * * * * *",
            "0 0 1 jan *",
            "0 0 * * 7",
        ] {
            assert_eq!(validate_cron_expression(expression), Ok(()), "{expression}");
        }
    }

    #[test]
    fn rejects_invalid_expressions() {
        assert_eq!(
            cron_issue_message("foo").as_deref(),
            Some("Invalid cron expression. Unknown alias: foo")
        );
        assert_eq!(
            validate_cron_expression("* *"),
            Err("Too few fields".to_owned())
        );
        assert_eq!(
            validate_cron_expression("* * * * * * *"),
            Err("Too many fields".to_owned())
        );
        assert_eq!(
            validate_cron_expression("61 * * * *"),
            Err("Field value (61) is out of range".to_owned())
        );
        assert_eq!(
            validate_cron_expression("5-1 * * * *"),
            Err("Field (minute) has an invalid range".to_owned())
        );
        assert_eq!(
            validate_cron_expression("*/0 * * * *"),
            Err("Field (minute) has a step of zero".to_owned())
        );
        assert_eq!(
            validate_cron_expression("1* * * * *"),
            Err("Field (1*) has an invalid wildcard expression".to_owned())
        );
        assert_eq!(
            validate_cron_expression("1,,2 * * * *"),
            Err("Field (minute) cannot be parsed".to_owned())
        );
    }
}
