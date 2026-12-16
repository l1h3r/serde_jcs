//! JSON Canonicalization Scheme ([RFC 8785]) for [Serde].
//!
//! ```
//! use serde_jcs::to_string;
//! use serde_json::json;
//!
//! let value = json!({
//!   "😀": 0.000000000000000000000000001,
//!   "\u{20ac}": 4.50,
//!   "1": 1E30,
//! });
//!
//! assert_eq!(to_string(&value)?, r#"{"1":1e+30,"€":4.5,"😀":1e-27}"#);
//! # Ok::<(), serde_json::Error>(())
//! ```
//!
//! [RFC 8785]: https://www.rfc-editor.org/rfc/rfc8785
//! [Serde]: ::serde

mod api;
mod fmt;
mod out;
mod ser;
mod utils;

use std::io::Write;

use serde::Serialize;
use serde_json::Error;

/// The largest safe integer, ECMAScript's `Number.MAX_SAFE_INTEGER`.
pub const MAX_SAFE_INTEGER: u64 = utils::MAX_SAFE_INTEGER;

/// Serializes `value` as a canonical JSON string.
///
/// # Errors
///
/// Returns an error if:
///
/// - `T`'s implementation of `Serialize` fails.
/// - `value` contains a non-finite float.
/// - `value` contains a map with duplicate keys.
#[inline]
pub fn to_string<T>(value: &T) -> Result<String, Error>
where
  T: Serialize + ?Sized,
{
  api::to_string::<T, false>(value)
}

/// Serializes `value` as a canonical JSON byte vector.
///
/// # Errors
///
/// Returns an error if:
///
/// - `T`'s implementation of `Serialize` fails.
/// - `value` contains a non-finite float.
/// - `value` contains a map with duplicate keys.
#[inline]
pub fn to_vec<T>(value: &T) -> Result<Vec<u8>, Error>
where
  T: Serialize + ?Sized,
{
  api::to_vec::<T, false>(value)
}

/// Serializes `value` as canonical JSON into `writer`.
///
/// # Errors
///
/// Returns an error if:
///
/// - `T`'s implementation of `Serialize` fails.
/// - `value` contains a non-finite float.
/// - `value` contains a map with duplicate keys.
#[inline]
pub fn to_writer<W, T>(writer: W, value: &T) -> Result<(), Error>
where
  W: Write,
  T: Serialize + ?Sized,
{
  api::to_writer::<W, T, false>(writer, value)
}

pub mod strict {
  //! Serialization that rejects integers greater than [`MAX_SAFE_INTEGER`].
  //!
  //! [`MAX_SAFE_INTEGER`]: crate::MAX_SAFE_INTEGER

  use std::io::Write;

  use serde::Serialize;
  use serde_json::Error;

  use crate::api;

  /// Serializes `value` as a canonical JSON string.
  ///
  /// # Errors
  ///
  /// Returns an error if:
  ///
  /// - `T`'s implementation of `Serialize` fails.
  /// - `value` contains a non-finite float.
  /// - `value` contains a map with duplicate keys.
  /// - `value` contains an integer above [`MAX_SAFE_INTEGER`].
  ///
  /// [`MAX_SAFE_INTEGER`]: crate::MAX_SAFE_INTEGER
  #[inline]
  pub fn to_string<T>(value: &T) -> Result<String, Error>
  where
    T: Serialize + ?Sized,
  {
    api::to_string::<T, true>(value)
  }

  /// Serializes `value` as a canonical JSON byte vector.
  ///
  /// # Errors
  ///
  /// Returns an error if:
  ///
  /// - `T`'s implementation of `Serialize` fails.
  /// - `value` contains a non-finite float.
  /// - `value` contains a map with duplicate keys.
  /// - `value` contains an integer above [`MAX_SAFE_INTEGER`].
  ///
  /// [`MAX_SAFE_INTEGER`]: crate::MAX_SAFE_INTEGER
  #[inline]
  pub fn to_vec<T>(value: &T) -> Result<Vec<u8>, Error>
  where
    T: Serialize + ?Sized,
  {
    api::to_vec::<T, true>(value)
  }

  /// Serializes `value` as canonical JSON into `writer`.
  ///
  /// # Errors
  ///
  /// Returns an error if:
  ///
  /// - `T`'s implementation of `Serialize` fails.
  /// - `value` contains a non-finite float.
  /// - `value` contains a map with duplicate keys.
  /// - `value` contains an integer above [`MAX_SAFE_INTEGER`].
  ///
  /// [`MAX_SAFE_INTEGER`]: crate::MAX_SAFE_INTEGER
  #[inline]
  pub fn to_writer<W, T>(writer: W, value: &T) -> Result<(), Error>
  where
    W: Write,
    T: Serialize + ?Sized,
  {
    api::to_writer::<W, T, true>(writer, value)
  }
}
