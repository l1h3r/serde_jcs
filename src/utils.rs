use std::io::Error;
use std::io::ErrorKind;
use std::io::Result;

use serde::ser::Error as SerError;

const DUPLICATE_KEY: &str = "duplicate object key";

const INVALID_FLOAT: &str = "invalid float value";

const INVALID_KEY: &str = "invalid object key";

const UNSAFE_INTEGER: &str = "integer outside safe range";

#[cfg(not(feature = "raw_value"))]
const ENABLE_RAW_VAL: &str = "enable the `raw_value` feature to serialize `RawValue`";

pub(crate) const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

#[expect(clippy::cast_precision_loss, reason = "safe integer fits 52 bits")]
pub(crate) const MAX_SAFE_DOUBLE: f64 = MAX_SAFE_INTEGER as f64;

pub(crate) const BUF_CAPACITY: usize = 128;

// -----------------------------------------------------------------------------
// Errors
// -----------------------------------------------------------------------------

#[cold]
#[inline(never)]
pub(crate) fn ser_invalid_float<E>() -> E
where
  E: SerError,
{
  E::custom(INVALID_FLOAT)
}

#[cold]
pub(crate) fn duplicate_key() -> Error {
  invalid(DUPLICATE_KEY)
}

#[cold]
pub(crate) fn invalid_float() -> Error {
  invalid(INVALID_FLOAT)
}

#[cold]
pub(crate) fn invalid_key() -> Error {
  invalid(INVALID_KEY)
}

#[cold]
pub(crate) fn unsafe_integer() -> Error {
  invalid(UNSAFE_INTEGER)
}

#[cfg(not(feature = "raw_value"))]
#[cold]
pub(crate) fn enable_raw_val() -> Error {
  invalid(ENABLE_RAW_VAL)
}

#[cold]
fn invalid(message: &'static str) -> Error {
  Error::new(ErrorKind::InvalidData, message)
}

// -----------------------------------------------------------------------------
// Numbers
// -----------------------------------------------------------------------------

#[inline]
pub(crate) const fn is_integer(mut text: &[u8]) -> bool {
  while let [byte, tail @ ..] = text {
    if matches!(*byte, b'.' | b'e' | b'E') {
      return false;
    }

    text = tail;
  }

  true
}

pub(crate) fn parse_number(text: &str, strict: bool) -> Result<f64> {
  let double: f64 = text.parse().map_err(|_error| invalid_float())?;

  if !double.is_finite() {
    return Err(invalid_float());
  }

  if strict && double.abs() > MAX_SAFE_DOUBLE && is_integer(text.as_bytes()) {
    return Err(unsafe_integer());
  }

  Ok(double)
}
