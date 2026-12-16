use serde_jcs as jcs;
use serde_json::Error;
use serde_json::Value;
use serde_json::error::Category;

#[cfg(feature = "raw_value")]
use serde_json::value::RawValue;

use crate::types::Entries;
use crate::types::FailWriter;
use crate::types::Object;
use crate::types::Shape;
use crate::utils::DUPLICATE_KEY;
use crate::utils::INVALID_FLOAT;
use crate::utils::assert_error;
use crate::utils::assert_json;
use crate::utils::assert_json_err;
use crate::utils::assert_json_lossy;
use crate::utils::assert_writer;
use crate::utils::value;

#[cfg(feature = "raw_value")]
use crate::utils::raw;

#[path = "common/types.rs"]
mod types;
#[path = "common/utils.rs"]
mod utils;

// -----------------------------------------------------------------------------
// Primitives
// -----------------------------------------------------------------------------

#[test]
fn integers_safe() {
  let upper: i64 = (1 << 53) - 1;
  let lower: i64 = -upper;
  let source: &str = "[9007199254740991,-9007199254740991]";

  assert_json(jcs::MAX_SAFE_INTEGER, "9007199254740991");
  assert_json(upper, "9007199254740991");
  assert_json(lower, "-9007199254740991");
  assert_json(i128::from(upper), "9007199254740991");
  assert_json(i128::from(lower), "-9007199254740991");
  assert_json(u128::from(jcs::MAX_SAFE_INTEGER), "9007199254740991");
  assert_json(value(source), source);
}

#[test]
fn integers_unsafe() {
  let upper: u64 = jcs::MAX_SAFE_INTEGER;
  let lower: i64 = -((1 << 53) - 1);

  assert_json_lossy(upper + 1, "9007199254740992");
  assert_json_lossy(upper + 2, "9007199254740992");
  assert_json_lossy(lower - 1, "-9007199254740992");
  assert_json_lossy(i64::MIN, "-9223372036854776000");
  assert_json_lossy(i64::MAX, "9223372036854776000");
  assert_json_lossy(u64::MAX, "18446744073709552000");
}

#[test]
fn integers_wide_unsafe() {
  let upper: u128 = u128::from(jcs::MAX_SAFE_INTEGER) + 2;
  let lower: i128 = -((1 << 53) + 1);

  assert_json_lossy(upper, "9007199254740992");
  assert_json_lossy(lower, "-9007199254740992");
  assert_json_lossy(-lower, "9007199254740992");
  assert_json_lossy(1_u128 << 68, "295147905179352830000");
  assert_json_lossy(-(1_i128 << 68), "-295147905179352830000");
  assert_json_lossy(10_u128.pow(21), "1e+21");
  assert_json_lossy(i128::MIN, "-1.7014118346046923e+38");
  assert_json_lossy(i128::MAX, "1.7014118346046923e+38");
  assert_json_lossy(u128::MAX, "3.402823669209385e+38");
}

#[test]
fn integers_parsed_unsafe() {
  let expect: &str = "[1,18446744073709552000]";

  assert_json_lossy(value("9007199254740993"), "9007199254740992");
  assert_json_lossy(value("-9007199254740993"), "-9007199254740992");
  assert_json_lossy(value("[1,18446744073709551615]"), expect);
}

#[test]
fn floats_f32() {
  assert_json(1.1_f32, "1.100000023841858");
  assert_json(f32::MIN_POSITIVE, "1.1754943508222875e-38");
}

#[test]
fn floats_integral() {
  assert_json(1.0_f64, "1");
  assert_json(-1.0_f64, "-1");
  assert_json(16_777_216.0_f32, "16777216");
  assert_json(9_007_199_254_740_991.0_f64, "9007199254740991");
  assert_json(-9_007_199_254_740_991.0_f64, "-9007199254740991");
}

// -----------------------------------------------------------------------------
// Keys
// -----------------------------------------------------------------------------

#[test]
fn keys_integer() {
  let mixed: Entries<i8, u8> = Entries::new([(10, 0), (9, 1), (-1, 2)]);
  let lower: &str = r#"{"-9223372036854775808":0}"#;
  let upper: &str = r#"{"18446744073709551615":0}"#;

  assert_json(mixed, r#"{"-1":2,"10":0,"9":1}"#);
  assert_json(Entries::new([(i64::MIN, 0)]), lower);
  assert_json(Entries::new([(u64::MAX, 0)]), upper);
}

#[test]
fn keys_integer_wide() {
  let lower: &str = r#"{"-170141183460469231731687303715884105728":0}"#;
  let upper: &str = r#"{"340282366920938463463374607431768211455":0}"#;

  assert_json(Entries::new([(i128::MIN, 0)]), lower);
  assert_json(Entries::new([(u128::MAX, 0)]), upper);
}

#[test]
fn keys_integer_value_unsafe() {
  let large: u64 = jcs::MAX_SAFE_INTEGER + 2;
  let inner: Entries<u64, u64> = Entries::new([(large, large)]);
  let plain: &str = r#"{"9007199254740993":9007199254740992}"#;
  let child: &str = r#"{"9007199254740993":{"9007199254740993":9007199254740992}}"#;
  let lists: &str = r#"{"1":[],"9007199254740993":[9007199254740992]}"#;

  assert_json_lossy(Entries::new([(large, large)]), plain);
  assert_json_lossy(Entries::new([(large, inner)]), child);
  assert_json_lossy(Entries::new([(large, vec![large]), (1, vec![])]), lists);
}

#[test]
fn keys_float() {
  assert_json(Entries::new([(1.0_f64, 0)]), r#"{"1":0}"#);
  assert_json(Entries::new([(1e21_f64, 0)]), r#"{"1e+21":0}"#);
}

// RFC 8785, 3.2.3: keys sort in their raw form, not as they are escaped.
#[test]
fn keys_escaped() {
  let ascii: Object = Object::new(["]", "\\", "[", "\"", "A", "!"]);
  let slash: Object = Object::new(["\\n", "\\\\", "n", "\n", "\\\"", "\\"]);
  let hexes: Object = Object::new(["\\u0001", "\u{0001}", "u0001"]);

  assert_json(ascii, r#"{"!":5,"\"":3,"A":4,"[":2,"\\":1,"]":0}"#);
  assert_json(slash, r#"{"\n":3,"\\":5,"\\\"":4,"\\\\":1,"\\n":0,"n":2}"#);
  assert_json(hexes, r#"{"\u0001":1,"\\u0001":0,"u0001":2}"#);
}

#[test]
fn keys_control() {
  let short: Object = Object::new(["\r", "\u{000C}", "\n", "\t", "\u{0008}"]);
  let mixed: Object = Object::new([" ", "\u{001F}", "\n", "\u{000B}", "\u{0001}"]);

  assert_json(short, r#"{"\b":4,"\t":3,"\n":2,"\f":1,"\r":0}"#);
  assert_json(mixed, r#"{"\u0001":4,"\n":2,"\u000b":3,"\u001f":1," ":0}"#);
}

// RFC 8785, 3.2.3: U+E000 to U+FFFF sort after the surrogate pairs.
#[test]
fn keys_utf16() {
  let upper: Object = Object::new(["\u{FFFD}", "\u{10FFFD}", "\u{10000}"]);
  let lower: Object = Object::new(["\u{E000}", "\u{10000}", "\u{D7FF}"]);
  let equal: Object = Object::new(["\u{FFFD}", "\u{F000}", "\u{E001}", "\u{E000}"]);
  let affix: Object = Object::new(["a\u{FFFD}", "a\u{10000}", "a"]);
  let expect: &str = "{\"\u{E000}\":3,\"\u{E001}\":2,\"\u{F000}\":1,\"\u{FFFD}\":0}";

  assert_json(upper, "{\"\u{10000}\":2,\"\u{10FFFD}\":1,\"\u{FFFD}\":0}");
  assert_json(lower, "{\"\u{D7FF}\":2,\"\u{10000}\":1,\"\u{E000}\":0}");
  assert_json(equal, expect);
  assert_json(affix, "{\"a\":2,\"a\u{10000}\":1,\"a\u{FFFD}\":0}");
}

#[test]
fn keys_long() {
  let block: Object = Object::new(["abcdefghj", "abcdefgi", "abcdefghi", "abcdefgh"]);
  let stems: Object = Object::new(["0123456789abcdefa", "0123456789abcdef"]);
  let split: Object = Object::new(["abcdefg\\", "abcdefg\n"]);
  let utf16: Object = Object::new(["abcdefg\u{FFFD}", "abcdefg\u{10000}"]);
  let expect: &str = r#"{"abcdefgh":3,"abcdefghi":2,"abcdefghj":0,"abcdefgi":1}"#;

  assert_json(block, expect);
  assert_json(stems, r#"{"0123456789abcdef":1,"0123456789abcdefa":0}"#);
  assert_json(split, r#"{"abcdefg\n":1,"abcdefg\\":0}"#);
  assert_json(utf16, "{\"abcdefg\u{10000}\":1,\"abcdefg\u{FFFD}\":0}");
}

#[test]
fn keys_duplicate() {
  assert_json_err(Object::new(["a", "a"]), DUPLICATE_KEY);
  assert_json_err(Object::new(["b", "a", "b"]), DUPLICATE_KEY);
  assert_json_err(Object::new(["\n", "\n"]), DUPLICATE_KEY);
  assert_json_err(Object::new(["\u{FFFD}", "\u{FFFD}"]), DUPLICATE_KEY);
}

// -----------------------------------------------------------------------------
// Compounds
// -----------------------------------------------------------------------------

#[test]
fn nested_non_finite() {
  assert_json_err(Some(f64::NAN), INVALID_FLOAT);
  assert_json_err((1_u8, f64::NAN), INVALID_FLOAT);
  assert_json_err(vec![f32::INFINITY], INVALID_FLOAT);
  assert_json_err(Entries::new([("a", f64::NAN)]), INVALID_FLOAT);
  assert_json_err(Entries::new([("a", vec![Some(f32::NAN)])]), INVALID_FLOAT);
}

#[test]
fn structs() {
  let fields: Shape<f64> = Shape::Struct(vec![("b", 1.0), ("a", 1.5)]);

  assert_json(Shape::<u8>::UnitStruct, "null");
  assert_json(Shape::NewtypeStruct(7), "7");
  assert_json(Shape::TupleStruct(vec![2.5, 1.0]), "[2.5,1]");
  assert_json(fields, r#"{"a":1.5,"b":1}"#);
}

#[test]
fn structs_non_finite() {
  assert_json_err(Shape::NewtypeStruct(f64::NAN), INVALID_FLOAT);
  assert_json_err(Shape::TupleStruct(vec![1.0, f64::NAN]), INVALID_FLOAT);
  assert_json_err(Shape::Struct(vec![("x", f64::NEG_INFINITY)]), INVALID_FLOAT);
}

#[test]
fn enums() {
  let fields: Shape<f64> = Shape::StructVariant(vec![("b", 1.0), ("a", 1.5)]);

  assert_json(Shape::<u8>::UnitVariant, r#""Unit""#);
  assert_json(Shape::NewtypeVariant(1.5), r#"{"Newtype":1.5}"#);
  assert_json(Shape::TupleVariant(vec![1.0, 1.5]), r#"{"Tuple":[1,1.5]}"#);
  assert_json(fields, r#"{"Struct":{"a":1.5,"b":1}}"#);
}

#[test]
fn enums_non_finite() {
  let fields: Shape<f64> = Shape::StructVariant(vec![("b", 1.0), ("a", f64::NAN)]);

  assert_json_err(Shape::NewtypeVariant(f64::NAN), INVALID_FLOAT);
  assert_json_err(Shape::TupleVariant(vec![1.0, f64::NAN]), INVALID_FLOAT);
  assert_json_err(fields, INVALID_FLOAT);
}

#[test]
fn objects_empty() {
  let pairs: [(&str, Object); 2] = [("b", Object::new([])), ("a", Object::new([]))];

  assert_json(Object::new([]), "{}");
  assert_json([Object::new([]), Object::new([])], "[{},{}]");
  assert_json(Entries::new(pairs), r#"{"a":{},"b":{}}"#);
}

#[test]
fn objects_nested() {
  let large: Object = Object::new(["c", "b", "a"]);
  let small: Object = Object::new(["e", "d"]);
  let empty: Object = Object::new([]);
  let outer: Entries<&str, Object> = Entries::new([("z", large), ("", empty), ("y", small)]);
  let expect: &str = r#"{"":{},"y":{"d":1,"e":0},"z":{"a":2,"b":1,"c":0}}"#;

  assert_json(outer, expect);
}

#[test]
fn objects_values() {
  let texts: Entries<&str, &str> = Entries::new([("c", ""), ("b", "},{"), ("a", ",")]);

  assert_json(texts, r#"{"a":",","b":"},{","c":""}"#);
}

// -----------------------------------------------------------------------------
// Raw
// -----------------------------------------------------------------------------

#[cfg(feature = "raw_value")]
#[test]
fn raw_numbers_overflow() {
  let loose: Error = jcs::to_string(&raw("[1e400]")).unwrap_err();
  let exact: Error = jcs::strict::to_string(&raw("[-1e400]")).unwrap_err();

  assert_eq!(loose.classify(), Category::Io);
  assert_eq!(exact.classify(), Category::Io);
}

#[cfg(feature = "raw_value")]
#[test]
fn raw_integers_unsafe() {
  let exact: &str = "[9007199254740992,-9007199254740994,1152921504606847000]";
  let child: &str = r#"{"n":[-9007199254740993]}"#;

  assert_json_lossy(raw(exact), exact);
  assert_json_lossy(raw(child), r#"{"n":[-9007199254740992]}"#);
  assert_json_lossy(raw("9007199254740993"), "9007199254740992");
  assert_json_lossy(raw("18446744073709551615"), "18446744073709552000");
}

#[cfg(feature = "raw_value")]
#[test]
fn raw_integers_wide() {
  assert_json_lossy(raw("18446744073709551616"), "18446744073709552000");
  assert_json_lossy(raw("-9223372036854775809"), "-9223372036854776000");
  assert_json_lossy(raw("295147905179352830000"), "295147905179352830000");
  assert_json_lossy(raw("1000000000000000000000"), "1e+21");
}

#[cfg(feature = "raw_value")]
#[test]
fn raw_keys_duplicate() {
  assert_json_err(raw(r#"{"a":1,"a":2}"#), DUPLICATE_KEY);
  assert_json_err(raw(r#"{"a":1,"\u0061":2}"#), DUPLICATE_KEY);
}

#[cfg(feature = "raw_value")]
#[test]
fn raw_number_token() {
  let source: &str = r#"{"$serde_json::private::Number":"1.50"}"#;
  let expect: String = jcs::to_string(&value(source)).unwrap();
  let number: &str = r#"{"$serde_json::private::Number":1}"#;
  let double: &str = r#"{"a":"1","$serde_json::private::Number":"1"}"#;
  let sorted: &str = r#"{"$serde_json::private::Number":"1","a":"1"}"#;

  assert_json(raw(source), &expect);
  assert_json(raw(number), number);
  assert_json(raw(double), sorted);
}

#[cfg(feature = "raw_value")]
#[test]
fn raw_objects() {
  let source: &str = r#"{"b":[2.50,1e3],"a":"€"}"#;
  let nested: &str = r#"[{"b":[1,{"z":1,"a":[1e21,1.0,-0]}]}]"#;
  let expect: &str = r#"[{"b":[1,{"a":[1e+21,1,0],"z":1}]}]"#;

  assert_json(raw(source), r#"{"a":"€","b":[2.5,1000]}"#);
  assert_json(raw(nested), expect);
  assert_json(value(nested), expect);
}

#[cfg(feature = "raw_value")]
#[test]
fn raw_fields() {
  let inner: Box<RawValue> = raw(r#"{"y":1e3,"x":2.50}"#);
  let field: Shape<Box<RawValue>> = Shape::Struct(vec![("b", inner), ("a", raw("1"))]);

  assert_json(field, r#"{"a":1,"b":{"x":2.5,"y":1000}}"#);
}

// -----------------------------------------------------------------------------
// Output
// -----------------------------------------------------------------------------

const ARRAY: &str = r#"[{"b":1,"a":[true,{}]},[],"é",2.5]"#;
const OBJECT: &str = r#"{"b":[1,2.5,{"z":null,"y":"é"}],"a":true}"#;

#[test]
fn writer_object() {
  let expect: &str = r#"{"a":true,"b":[1,2.5,{"y":"é","z":null}]}"#;

  assert_writer(value(OBJECT), expect);
}

#[test]
fn writer_array() {
  let items: [Object; 2] = [Object::new(["b", "a"]), Object::new(["d", "c"])];

  assert_writer(value(ARRAY), r#"[{"a":[true,{}],"b":1},[],"é",2.5]"#);
  assert_writer(items, r#"[{"a":1,"b":0},{"c":1,"d":0}]"#);
}

#[test]
fn writer_failed() {
  for source in [OBJECT, ARRAY] {
    let input: Value = value(source);
    let size: usize = jcs::to_vec(&input).unwrap().len();

    for limit in 0..size {
      let fails: FailWriter = FailWriter::new(limit);
      let error: Error = jcs::to_writer(fails, &input).unwrap_err();

      assert_error(&error, FailWriter::ERROR);
      assert_eq!(error.classify(), Category::Io);
    }

    jcs::to_writer(FailWriter::new(size), &input).unwrap();
  }
}

#[cfg(feature = "raw_value")]
#[test]
fn writer_raw() {
  assert_writer(raw(ARRAY), r#"[{"a":[true,{}],"b":1},[],"é",2.5]"#);
  assert_writer(raw(OBJECT), r#"{"a":true,"b":[1,2.5,{"y":"é","z":null}]}"#);
}
