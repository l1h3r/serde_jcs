use std::io::Write;
use std::io::sink;

use serde::Serialize;
use serde_json::Error;
use serde_json::Serializer;

use crate::fmt::JcsFormatter;
use crate::out::Output;
use crate::out::Stream;
use crate::ser::JcsSerializer;
use crate::utils;

#[inline]
pub(crate) fn to_string<T, const STRICT: bool>(value: &T) -> Result<String, Error>
where
  T: Serialize + ?Sized,
{
  let data: Vec<u8> = to_vec::<T, STRICT>(value)?;

  // SAFETY: We only emit valid UTF-8.
  let data: String = unsafe { String::from_utf8_unchecked(data) };

  Ok(data)
}

#[inline]
pub(crate) fn to_vec<T, const STRICT: bool>(value: &T) -> Result<Vec<u8>, Error>
where
  T: Serialize + ?Sized,
{
  encode::<_, _, STRICT>(Vec::with_capacity(utils::BUF_CAPACITY), value)
}

#[inline]
pub(crate) fn to_writer<W, T, const STRICT: bool>(writer: W, value: &T) -> Result<(), Error>
where
  W: Write,
  T: Serialize + ?Sized,
{
  encode::<_, _, STRICT>(Stream::new(writer), value).map(drop)
}

#[inline]
fn encode<O, T, const STRICT: bool>(mut output: O, value: &T) -> Result<O, Error>
where
  O: Output,
  T: Serialize + ?Sized,
{
  let formatter: JcsFormatter<&mut O, STRICT> = JcsFormatter::new(&mut output);
  let mut serializer: Serializer<_, _> = Serializer::with_formatter(sink(), formatter);

  value.serialize(JcsSerializer::new(&mut serializer))?;

  output.flush().map_err(Error::io)?;

  Ok(output)
}
