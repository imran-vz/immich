use immich_openapi::js::{number_to_string, string_to_number};
use immich_openapi::zod::compile_js_regex;

#[test]
fn numbers_print_like_javascript() {
    let cases = [
        (1e21, "1e+21"),
        (0.000001, "0.000001"),
        (1e-7, "1e-7"),
        (123.456, "123.456"),
        (-0.0, "0"),
        (9_007_199_254_740_992.0, "9007199254740992"),
        (1.5e-7, "1.5e-7"),
        (123e20, "1.23e+22"),
        (0.1 + 0.2, "0.30000000000000004"),
        (-1234.5, "-1234.5"),
    ];
    for (value, expected) in cases {
        assert_eq!(number_to_string(value), expected);
    }
}

#[test]
fn strings_coerce_like_number() {
    let cases = [
        ("0x1F", 31.0),
        (" 12 ", 12.0),
        ("1e3", 1000.0),
        (".5", 0.5),
        ("5.", 5.0),
        ("+5", 5.0),
        ("", 0.0),
        ("0b101", 5.0),
        ("\u{a0}12", 12.0),
    ];
    for (input, expected) in cases {
        assert_eq!(string_to_number(input), expected, "{input:?}");
    }
    for input in ["1_000", "-0x5", "abc", "1e", "- 5"] {
        assert!(string_to_number(input).is_nan(), "{input:?}");
    }
    assert_eq!(string_to_number("Infinity"), f64::INFINITY);
}

#[test]
fn integral_floats_serialize_without_fraction() {
    #[derive(serde::Serialize)]
    struct Probe {
        #[serde(serialize_with = "immich_openapi::js::number")]
        value: f64,
        #[serde(serialize_with = "immich_openapi::js::number")]
        list: Vec<f64>,
        #[serde(serialize_with = "immich_openapi::js::number")]
        nested: Option<Option<f64>>,
    }
    let probe = Probe {
        value: 3.0,
        list: vec![1.0, 2.5],
        nested: Some(Some(-7.0)),
    };
    assert_eq!(
        serde_json::to_string(&probe).expect("serializes"),
        r#"{"value":3,"list":[1,2.5],"nested":-7}"#
    );
}

#[test]
fn js_regex_classes_are_ascii() {
    let digits = compile_js_regex(r"^\d{6}$").expect("compiles");
    assert!(digits.is_match("123456"));
    assert!(!digits.is_match("١٢٣٤٥٦"));
    let word = compile_js_regex(r"^([\dA-Za-z][\w-]*)?$").expect("compiles");
    assert!(word.is_match("kids_2"));
    assert!(!word.is_match("kïds"));
}

#[test]
fn raw_or_js_date_keeps_postgres_text() {
    use immich_openapi::{JsDate, RawOrJsDate};
    let raw = RawOrJsDate::Raw("2026-12-18T21:46:18.78553+00:00".to_owned());
    assert_eq!(
        serde_json::to_string(&raw).expect("serialize"),
        "\"2026-12-18T21:46:18.78553+00:00\""
    );
    let date = RawOrJsDate::from(JsDate::parse("2026-12-18T21:46:18.785Z").expect("date"));
    assert_eq!(
        serde_json::to_string(&date).expect("serialize"),
        "\"2026-12-18T21:46:18.785Z\""
    );
    let parsed: RawOrJsDate =
        serde_json::from_str("\"2026-12-18T21:46:18.78553+00:00\"").expect("deserialize");
    assert_eq!(parsed, raw);
    let parsed: RawOrJsDate =
        serde_json::from_str("\"2026-12-18T21:46:18.785Z\"").expect("deserialize");
    assert_eq!(parsed, date);
}

#[test]
fn json_output_matches_json_stringify() {
    use immich_openapi::js::to_json_string;
    let values = serde_json::json!([
        1e-6,
        1e-7,
        1e21,
        1e20,
        -0.0,
        5.0,
        123e-20,
        0.30000000000000004,
        1.7976931348623157e308,
        5e-324,
        -1.5e-7,
        100,
        0.5,
        18446744073709551615u64,
        -9223372036854775808i64,
        9007199254740993u64,
        9007199254740991u64
    ]);
    assert_eq!(
        to_json_string(&values).expect("serializes"),
        "[0.000001,1e-7,1e+21,100000000000000000000,0,5,1.23e-18,0.30000000000000004,1.7976931348623157e+308,5e-324,-1.5e-7,100,0.5,18446744073709552000,-9223372036854776000,9007199254740992,9007199254740991]"
    );
}

#[test]
fn json_output_handles_non_finite_and_wide_integers() {
    use immich_openapi::js::to_json_string;
    #[derive(serde::Serialize)]
    struct Probe {
        nan: f64,
        infinity: f64,
        negative_infinity: f64,
        wide: u128,
        negative_wide: i128,
        small: i128,
    }
    let probe = Probe {
        nan: f64::NAN,
        infinity: f64::INFINITY,
        negative_infinity: f64::NEG_INFINITY,
        wide: 36_893_488_147_419_103_232,
        negative_wide: -36_893_488_147_419_103_232,
        small: -42,
    };
    assert_eq!(
        to_json_string(&probe).expect("serializes"),
        r#"{"nan":null,"infinity":null,"negative_infinity":null,"wide":36893488147419103000,"negative_wide":-36893488147419103000,"small":-42}"#
    );
}

#[test]
fn json_output_prints_postgres_real_values_like_node_pg() {
    use immich_openapi::js::to_json_string;
    assert_eq!(
        to_json_string(&[0.1_f32, 1e-6_f32, 3.0_f32, -0.0_f32]).expect("serializes"),
        "[0.1,0.000001,3,0]"
    );
}

#[test]
fn json_output_keeps_plugin_manifest_precision() {
    use immich_openapi::js::to_json_string;
    let manifest: serde_json::Value =
        serde_json::from_str(r#"{"precision":1e-6,"step":0.0000001,"max":1e300,"n":-0.0}"#)
            .expect("parses");
    assert_eq!(
        to_json_string(&manifest).expect("serializes"),
        r#"{"precision":0.000001,"step":1e-7,"max":1e+300,"n":0}"#
    );
}
