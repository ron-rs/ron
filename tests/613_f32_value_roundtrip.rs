use ron::value::{Number, Value};

fn roundtrip(v: Value) -> Value {
    let ron = ron::to_string(&v).unwrap();
    ron::from_str(&ron).unwrap()
}

#[test]
fn f32_value_roundtrip() {
    // The shortest decimal of an f32 is not always the same number when it is
    // read back as an f64, e.g. `0.1f32` prints as `0.1`, which is `0.1f64`
    // and does not narrow back to the original f32.
    for f in [
        0.1_f32,
        -0.1,
        1.1,
        -0.0,
        924_444_480.0, // shortest decimal is 924444500.0
        f32::MAX,
        f32::MIN_POSITIVE / 3.0, // subnormal
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        let v = Value::Number(Number::F32(f.into()));
        assert_eq!(roundtrip(v.clone()), v, "f32 {f:?} did not round-trip");
    }
}

#[test]
fn f32_value_does_not_drift() {
    // https://github.com/ron-rs/ron/issues/613
    let v: Value = ron::from_str("924444480.0").unwrap();
    assert_eq!(v, Value::Number(Number::F32(924_444_480.0f32.into())));

    let ron = ron::to_string(&v).unwrap();
    let back: Value = ron::from_str(&ron).unwrap();
    assert_eq!(v, back, "value drifted to {back:?}");
}

#[test]
fn f64_value_roundtrip() {
    for f in [0.1_f64, -4.19, core::f64::consts::PI, 1e300, f64::MAX] {
        let v = Value::Number(Number::F64(f.into()));
        assert_eq!(roundtrip(v.clone()), v, "f64 {f:?} did not round-trip");
    }
}
