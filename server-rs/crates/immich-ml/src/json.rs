use std::fmt::Write;

pub fn float(value: f32) -> String {
    if value.is_finite() {
        zmij::Buffer::new().format(value).to_owned()
    } else {
        "null".to_owned()
    }
}

pub fn floats(values: &[f32]) -> String {
    let mut buffer = zmij::Buffer::new();
    let mut out = String::with_capacity(values.len() * 12 + 2);
    out.push('[');
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        if value.is_finite() {
            out.push_str(buffer.format(*value));
        } else {
            out.push_str("null");
        }
    }
    out.push(']');
    out
}

pub fn string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

pub fn strings(values: &[String]) -> String {
    let mut out = String::from("[");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&string(value));
    }
    out.push(']');
    out
}

pub fn nested(rows: &[Vec<f32>]) -> String {
    let mut out = String::from("[");
    for (index, row) in rows.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&floats(row));
    }
    out.push(']');
    out
}

pub fn object(fields: &[(&str, String)]) -> String {
    let mut out = String::from("{");
    for (index, (key, value)) in fields.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}:{}", string(key), value);
    }
    out.push('}');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_floats_like_orjson() {
        let values = [
            1e-5_f32,
            1.0,
            123456789.0,
            1e20,
            -0.0,
            0.1,
            1e-7,
            1e15,
            0.8676442,
            271.0,
            f32::NAN,
        ];
        assert_eq!(
            floats(&values),
            "[0.00001,1.0,123456790.0,1e+20,-0.0,0.1,1e-7,1e+15,0.8676442,271.0,null]"
        );
    }

    #[test]
    fn builds_objects_in_order() {
        assert_eq!(
            object(&[("b", "1".to_owned()), ("a", string("x\"y"))]),
            r#"{"b":1,"a":"x\"y"}"#
        );
    }
}
