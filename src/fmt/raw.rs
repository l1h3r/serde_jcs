use std::io::Result;
use std::io::Write;
use std::io::sink;
use std::mem::needs_drop;
use std::str;

use serde_json::Deserializer;
use serde_json::Number;
use serde_json::Serializer;
use serde_json::ser::CharEscape;
use serde_json::ser::Formatter;

use crate::fmt::Frames;
use crate::fmt::JcsFormatter;
use crate::out::Output;
use crate::utils;

// `Number` stores a string when `serde_json/arbitrary_precision` is enabled.
const ARBITRARY_PRECISION: bool = needs_drop::<Number>();

const MAX_SAFE_INTEGER_STR: &[u8] = b"9007199254740991";

const NUMBER_PREFIX: &[u8] = b"\"$serde_json::private::Number\":\"";
const NUMBER_SUFFIX: &[u8] = b"\",";

macro_rules! forward {
  ($($name:ident($($arg:ident: $ty:ty),*);)*) => {
    $(
      #[inline]
      fn $name<W>(&mut self, writer: &mut W, $($arg: $ty),*) -> ::std::io::Result<()>
      where
        W: ::std::io::Write + ?Sized,
      {
        self.inner.$name(writer, $($arg),*)
      }
    )*
  };
}

#[inline]
pub(crate) fn transcode<O, const STRICT: bool>(
  formatter: &mut JcsFormatter<O, STRICT>,
  fragment: &str,
) -> Result<()>
where
  O: Output,
{
  if STRICT && has_unsafe_integer(fragment.as_bytes()) {
    return Err(utils::unsafe_integer());
  }

  let formatter: RawFormatter<'_, O, STRICT> = RawFormatter::new(formatter);
  let mut serializer: Serializer<_, _> = Serializer::with_formatter(sink(), formatter);
  let mut deserializer: Deserializer<_> = Deserializer::from_str(fragment);

  serde_transcode::transcode(&mut deserializer, &mut serializer)?;

  deserializer.end().map_err(Into::into)
}

// -----------------------------------------------------------------------------
// Raw Formatter
// -----------------------------------------------------------------------------

struct RawFormatter<'a, O, const STRICT: bool> {
  inner: &'a mut JcsFormatter<O, STRICT>,
}

impl<'a, O, const STRICT: bool> RawFormatter<'a, O, STRICT> {
  #[inline]
  const fn new(inner: &'a mut JcsFormatter<O, STRICT>) -> Self {
    Self { inner }
  }
}

impl<O, const STRICT: bool> RawFormatter<'_, O, STRICT>
where
  O: Output,
{
  #[inline]
  fn take_number(&mut self) -> Result<Option<f64>> {
    if !ARBITRARY_PRECISION {
      return Ok(None);
    }

    let frames: &mut Frames = &mut self.inner.frames;
    let buffer: &mut Vec<u8> = self.inner.output.buffer();

    take_entry(frames, buffer, Self::read_number).transpose()
  }

  #[inline]
  fn read_number(text: &[u8]) -> Option<Result<f64>> {
    let text: &[u8] = text.strip_prefix(NUMBER_PREFIX)?;
    let text: &[u8] = text.strip_suffix(NUMBER_SUFFIX)?;
    let text: &str = str::from_utf8(text).ok()?;

    Some(utils::parse_number(text, false))
  }
}

impl<O, const STRICT: bool> Formatter for RawFormatter<'_, O, STRICT>
where
  O: Output,
{
  forward! {
    begin_array();
    begin_array_value(first: bool);
    begin_object();
    begin_object_key(first: bool);
    begin_object_value();
    begin_string();
    end_array();
    end_array_value();
    end_object_key();
    end_object_value();
    end_string();
    write_bool(value: bool);
    write_byte_array(value: &[u8]);
    write_char_escape(escape: CharEscape);
    write_f32(value: f32);
    write_f64(value: f64);
    write_i128(value: i128);
    write_i8(value: i8);
    write_i16(value: i16);
    write_i32(value: i32);
    write_i64(value: i64);
    write_null();
    write_number_str(value: &str);
    write_raw_fragment(fragment: &str);
    write_string_fragment(fragment: &str);
    write_u128(value: u128);
    write_u8(value: u8);
    write_u16(value: u16);
    write_u32(value: u32);
    write_u64(value: u64);
  }

  #[inline]
  fn end_object<W>(&mut self, writer: &mut W) -> Result<()>
  where
    W: Write + ?Sized,
  {
    let Some(number) = self.take_number()? else {
      return self.inner.end_object(writer);
    };

    self.inner.write_f64(writer, number)
  }
}

// -----------------------------------------------------------------------------
// Unsafe Integers
// -----------------------------------------------------------------------------

#[inline]
fn has_unsafe_integer(mut input: &[u8]) -> bool {
  while let [byte, tail @ ..] = input {
    match byte {
      b'"' => {
        input = skip_string(tail);
      }
      b'0'..=b'9' => {
        let (number, rest): (&[u8], &[u8]) = split_number(input);

        if is_unsafe_integer(number) {
          return true;
        }

        input = rest;
      }
      _ => {
        input = tail;
      }
    }
  }

  false
}

#[inline]
fn is_unsafe_integer(number: &[u8]) -> bool {
  if !utils::is_integer(number) {
    return false;
  }

  if number.len() == MAX_SAFE_INTEGER_STR.len() {
    number > MAX_SAFE_INTEGER_STR
  } else {
    number.len() > MAX_SAFE_INTEGER_STR.len()
  }
}

#[inline]
const fn skip_string(mut input: &[u8]) -> &[u8] {
  while let [byte, tail @ ..] = input {
    match (byte, tail) {
      (b'"', _) => return tail,
      (b'\\', [_, tail @ ..]) | (_, tail) => input = tail,
    }
  }

  input
}

#[inline]
fn split_number(input: &[u8]) -> (&[u8], &[u8]) {
  let size: usize = input
    .iter()
    .position(|byte| !is_number_byte(*byte))
    .unwrap_or(input.len());

  input.split_at(size)
}

#[inline]
const fn is_number_byte(byte: u8) -> bool {
  matches!(byte, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
}

// -----------------------------------------------------------------------------
// Misc.
// -----------------------------------------------------------------------------

#[inline]
fn take_entry<F, T>(frames: &mut Frames, buffer: &mut Vec<u8>, read: F) -> Option<T>
where
  F: FnOnce(&[u8]) -> Option<T>,
{
  let index: usize = frames.current.checked_sub(1)?;

  let [open, entry] = frames.entries.get(index..)? else {
    return None;
  };

  let value: T = read(buffer.get(entry.head..)?)?;

  buffer.truncate(open.head);

  frames.current = open.next;
  frames.entries.truncate(index);

  Some(value)
}
