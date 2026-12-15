use crate::utils::INVALID_FLOAT;
use crate::utils::assert_hex;
use crate::utils::assert_json;
use crate::utils::assert_json_err;
use crate::utils::assert_num;
use crate::utils::value;

#[path = "common/utils.rs"]
mod utils;

macro_rules! fixture {
  ($path:literal) => {
    include_str!(concat!("fixtures/", $path))
  };
}

#[test]
fn section_3_2_2_1_bool() {
  assert_json(true, "true");
  assert_json(false, "false");
}

#[test]
fn section_3_2_2_1_null() {
  assert_json((), "null");
  assert_json(None::<()>, "null");
}

#[test]
fn section_3_2_2_2() {
  assert_json("\u{0008}", r#""\b""#);
  assert_json("\u{0009}", r#""\t""#);
  assert_json("\u{000A}", r#""\n""#);
  assert_json("\u{000C}", r#""\f""#);
  assert_json("\u{000D}", r#""\r""#);
  assert_json("\u{005C}", r#""\\""#);
  assert_json("\u{0022}", r#""\"""#);
}

#[test]
fn section_3_2_2_3_safe_min_max_unsigned() {
  assert_json(u8::MAX, "255");
  assert_json(u8::MIN, "0");
  assert_json(u16::MAX, "65535");
  assert_json(u16::MIN, "0");
  assert_json(u32::MAX, "4294967295");
  assert_json(u32::MIN, "0");
}

#[test]
fn section_3_2_2_3_safe_min_max_signed() {
  assert_json(i8::MAX, "127");
  assert_json(i8::MIN, "-128");
  assert_json(i16::MAX, "32767");
  assert_json(i16::MIN, "-32768");
  assert_json(i32::MAX, "2147483647");
  assert_json(i32::MIN, "-2147483648");
}

#[test]
fn section_3_2_2_3_finite_f32() {
  assert_json(0.0_f32, "0");
  assert_json(1.5_f32, "1.5");
  assert_json(f32::MAX, "3.4028234663852886e+38");
  assert_json(f32::MIN, "-3.4028234663852886e+38");
}

#[test]
fn section_3_2_2_3_finite_f64() {
  assert_json(0.0_f64, "0");
  assert_json(1.5_f64, "1.5");
  assert_json(f64::MAX, "1.7976931348623157e+308");
  assert_json(f64::MIN, "-1.7976931348623157e+308");
}

#[test]
fn section_3_2_2_3_non_finite_f32() {
  assert_json_err(f32::NAN, INVALID_FLOAT);
  assert_json_err(f32::INFINITY, INVALID_FLOAT);
  assert_json_err(f32::NEG_INFINITY, INVALID_FLOAT);
}

#[test]
fn section_3_2_2_3_non_finite_f64() {
  assert_json_err(f64::NAN, INVALID_FLOAT);
  assert_json_err(f64::INFINITY, INVALID_FLOAT);
  assert_json_err(f64::NEG_INFINITY, INVALID_FLOAT);
}

#[test]
fn section_3_2_3_prefixes() {
  let source: &str = fixture!("rfc8785/input/prefixes.json");
  let expect: &str = fixture!("rfc8785/output/prefixes.json");

  assert_json(value(source), expect);
}

#[test]
fn section_3_2_3_sorting() {
  let source: &str = fixture!("rfc8785/input/sorting.json");
  let expect: &str = fixture!("rfc8785/output/sorting.json");

  assert_json(value(source), expect);
}

#[test]
fn section_3_2_3_values() {
  let source: &str = fixture!("rfc8785/input/values.json");
  let expect: &str = fixture!("rfc8785/output/values.json");

  assert_json(value(source), expect);
}

#[test]
fn section_3_2_4() {
  let source: &str = fixture!("rfc8785/input/values.json");
  let expect: &str = fixture!("rfc8785/outhex/values.txt");

  assert_hex(value(source), expect);
}

#[test]
fn appendix_b() {
  assert_num(0x0000_0000_0000_0000, "0"); // Zero
  assert_num(0x8000_0000_0000_0000, "0"); // Minus zero
  assert_num(0x0000_0000_0000_0001, "5e-324"); // Min pos number
  assert_num(0x8000_0000_0000_0001, "-5e-324"); // Min neg number
  assert_num(0x7fef_ffff_ffff_ffff, "1.7976931348623157e+308"); // Max pos number
  assert_num(0xffef_ffff_ffff_ffff, "-1.7976931348623157e+308"); // Max neg number
  assert_num(0x4340_0000_0000_0000, "9007199254740992"); // Max pos int
  assert_num(0xc340_0000_0000_0000, "-9007199254740992"); // Max neg int
  assert_num(0x4430_0000_0000_0000, "295147905179352830000"); // ~2**68

  assert_json_err(f64::from_bits(0x7fff_ffff_ffff_ffff), INVALID_FLOAT); // NaN
  assert_json_err(f64::from_bits(0x7ff0_0000_0000_0000), INVALID_FLOAT); // Infinity

  assert_num(0x44b5_2d02_c7e1_4af5, "9.999999999999997e+22");
  assert_num(0x44b5_2d02_c7e1_4af6, "1e+23");
  assert_num(0x44b5_2d02_c7e1_4af7, "1.0000000000000001e+23");
  assert_num(0x444b_1ae4_d6e2_ef4e, "999999999999999700000");
  assert_num(0x444b_1ae4_d6e2_ef4f, "999999999999999900000");
  assert_num(0x444b_1ae4_d6e2_ef50, "1e+21");
  assert_num(0x3eb0_c6f7_a0b5_ed8c, "9.999999999999997e-7");
  assert_num(0x3eb0_c6f7_a0b5_ed8d, "0.000001");
  assert_num(0x41b3_de43_5555_5553, "333333333.3333332");
  assert_num(0x41b3_de43_5555_5554, "333333333.33333325");
  assert_num(0x41b3_de43_5555_5555, "333333333.3333333");
  assert_num(0x41b3_de43_5555_5556, "333333333.3333334");
  assert_num(0x41b3_de43_5555_5557, "333333333.33333343");
  assert_num(0xbecb_f647_612f_3696, "-0.0000033333333333333333");
  assert_num(0x4314_3ff3_c1cb_0959, "1424953923781206.2"); // Round to even
}

#[test]
fn appendix_c() {
  let source: &str = fixture!("rfc8785/input/address.json");
  let expect: &str = fixture!("rfc8785/output/address.json");

  assert_json(value(source), expect);
}

#[test]
fn appendix_e() {
  let source: &str = fixture!("rfc8785/input/subtypes.json");
  let expect: &str = fixture!("rfc8785/output/subtypes.json");

  assert_json(value(source), expect);
}

#[test]
fn appendix_i_cyberphone_arrays() {
  let source: &str = fixture!("cyberphone/input/arrays.json");
  let expect: &str = fixture!("cyberphone/output/arrays.json");

  assert_json(value(source), expect);
  assert_hex(value(source), fixture!("cyberphone/outhex/arrays.txt"));
}

#[test]
fn appendix_i_cyberphone_french() {
  let source: &str = fixture!("cyberphone/input/french.json");
  let expect: &str = fixture!("cyberphone/output/french.json");

  assert_json(value(source), expect);
  assert_hex(value(source), fixture!("cyberphone/outhex/french.txt"));
}

#[test]
fn appendix_i_cyberphone_structures() {
  let source: &str = fixture!("cyberphone/input/structures.json");
  let expect: &str = fixture!("cyberphone/output/structures.json");

  assert_json(value(source), expect);
  assert_hex(value(source), fixture!("cyberphone/outhex/structures.txt"));
}

#[test]
fn appendix_i_cyberphone_unicode() {
  let source: &str = fixture!("cyberphone/input/unicode.json");
  let expect: &str = fixture!("cyberphone/output/unicode.json");

  assert_json(value(source), expect);
  assert_hex(value(source), fixture!("cyberphone/outhex/unicode.txt"));
}

#[test]
fn appendix_i_cyberphone_values() {
  let source: &str = fixture!("cyberphone/input/values.json");
  let expect: &str = fixture!("cyberphone/output/values.json");

  assert_json(value(source), expect);
  assert_hex(value(source), fixture!("cyberphone/outhex/values.txt"));
}

#[test]
fn appendix_i_cyberphone_weird() {
  let source: &str = fixture!("cyberphone/input/weird.json");
  let expect: &str = fixture!("cyberphone/output/weird.json");

  assert_json(value(source), expect);
  assert_hex(value(source), fixture!("cyberphone/outhex/weird.txt"));
}
