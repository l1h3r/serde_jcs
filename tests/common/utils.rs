#![allow(dead_code, reason = "not used in all tests")]

use serde::Serialize;
use serde_jcs as jcs;
use serde_json as json;
use serde_json::Error;
use serde_json::value::RawValue;

pub(crate) const DUPLICATE_KEY: &str = "duplicate object key";
pub(crate) const INVALID_FLOAT: &str = "invalid float value";
pub(crate) const UNSAFE_INTEGER: &str = "integer outside safe range";

// -----------------------------------------------------------------------------
// Constructors
// -----------------------------------------------------------------------------

pub(crate) fn hex(input: &str) -> Vec<u8> {
  input
    .split_whitespace()
    .map(|byte| u8::from_str_radix(byte, 16).unwrap())
    .collect()
}

pub(crate) fn value(input: &str) -> json::Value {
  json::from_str(input).unwrap()
}

pub(crate) fn raw(input: &str) -> Box<RawValue> {
  json::from_str(input).unwrap()
}

// -----------------------------------------------------------------------------
// Assertions
// -----------------------------------------------------------------------------

#[track_caller]
pub(crate) fn assert_json<T>(input: T, expect: &str)
where
  T: Serialize,
{
  let loose: String = jcs::to_string(&input).unwrap();
  let exact: String = jcs::strict::to_string(&input).unwrap();

  assert_eq!(loose, expect);
  assert_eq!(exact, expect);
}

#[track_caller]
pub(crate) fn assert_json_lossy<T>(input: T, expect: &str)
where
  T: Serialize,
{
  let loose: String = jcs::to_string(&input).unwrap();
  let exact: Error = jcs::strict::to_string(&input).unwrap_err();

  assert_eq!(loose, expect);
  assert_error(&exact, UNSAFE_INTEGER);
}

#[track_caller]
pub(crate) fn assert_json_err<T>(input: T, expect: &str)
where
  T: Serialize,
{
  let loose: Error = jcs::to_string(&input).unwrap_err();
  let exact: Error = jcs::strict::to_string(&input).unwrap_err();

  assert_error(&loose, expect);
  assert_error(&exact, expect);
}

#[track_caller]
pub(crate) fn assert_error(error: &Error, message: &str) {
  assert!(error.to_string().contains(message), "{error}");
}

#[track_caller]
pub(crate) fn assert_num(input: u64, expect: &str) {
  assert_json(f64::from_bits(input), expect);
}

#[track_caller]
pub(crate) fn assert_hex<T>(input: T, expect: &str)
where
  T: Serialize,
{
  let loose: Vec<u8> = jcs::to_vec(&input).unwrap();
  let exact: Vec<u8> = jcs::strict::to_vec(&input).unwrap();
  let expect: Vec<u8> = hex(expect);

  assert_eq!(loose, expect);
  assert_eq!(exact, expect);
}

#[track_caller]
pub(crate) fn assert_writer<T>(input: T, expect: &str)
where
  T: Serialize,
{
  let mut loose: Vec<u8> = Vec::new();
  let mut exact: Vec<u8> = Vec::new();

  jcs::to_writer(&mut loose, &input).unwrap();
  jcs::strict::to_writer(&mut exact, &input).unwrap();

  assert_eq!(loose, expect.as_bytes());
  assert_eq!(exact, expect.as_bytes());
}
