use ron::{de::*, ser::*};

#[test]
fn test_i32_min() {
    assert_eq!(i32::MIN, from_str(&to_string(&i32::MIN).unwrap()).unwrap());
}

#[test]
fn test_i32_max() {
    assert_eq!(i32::MAX, from_str(&to_string(&i32::MAX).unwrap()).unwrap());
}

#[test]
fn test_i64_min() {
    assert_eq!(i64::MIN, from_str(&to_string(&i64::MIN).unwrap()).unwrap());
}

#[test]
fn test_i64_max() {
    assert_eq!(i64::MAX, from_str(&to_string(&i64::MAX).unwrap()).unwrap());
}

#[cfg(feature = "integer128")]
#[test]
fn test_i128_min() {
    assert_eq!(
        i128::MIN,
        from_str(&to_string(&i128::MIN).unwrap()).unwrap()
    );
}

#[cfg(feature = "integer128")]
#[test]
fn test_i128_max() {
    assert_eq!(
        i128::MAX,
        from_str(&to_string(&i128::MAX).unwrap()).unwrap()
    );
}

#[cfg(feature = "integer128")]
#[test]
fn test_u128_min() {
    assert_eq!(
        u128::MIN,
        from_str(&to_string(&u128::MIN).unwrap()).unwrap()
    );
}

#[cfg(feature = "integer128")]
#[test]
fn test_u128_max() {
    assert_eq!(
        u128::MAX,
        from_str(&to_string(&u128::MAX).unwrap()).unwrap()
    );
}
