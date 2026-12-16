mod sort;

#[cfg(feature = "raw_value")]
mod raw;

use std::io::Result;
use std::io::Write;

use ryu_js::Buffer as FloatBuffer;
use serde_json::ser::CharEscape;
use serde_json::ser::CompactFormatter;
use serde_json::ser::Formatter;

use crate::out::Output;
use crate::utils;

macro_rules! forward {
  ($($name:ident($($arg:ident: $ty:ty),*);)*) => {
    $(
      #[inline]
      fn $name<W>(&mut self, _writer: &mut W, $($arg: $ty),*) -> ::std::io::Result<()>
      where
        W: ::std::io::Write + ?Sized,
      {
        ::serde_json::ser::CompactFormatter.$name(self.output.buffer(), $($arg),*)
      }
    )*
  };
}

macro_rules! forward_integer {
  ($($name:ident($ty:ty);)*) => {
    $(
      #[inline]
      fn $name<W>(&mut self, _writer: &mut W, value: $ty) -> ::std::io::Result<()>
      where
        W: ::std::io::Write + ?Sized,
      {
        let magnitude: u128 = u128::from(value.abs_diff(0));

        if magnitude <= u128::from(utils::MAX_SAFE_INTEGER) || self.frames.in_key() {
          return ::serde_json::ser::CompactFormatter.$name(self.output.buffer(), value);
        }

        #[expect(clippy::cast_precision_loss, reason = "rounds to the nearest double")]
        self.write_unsafe_integer(value as f64)
      }
    )*
  };
}

// -----------------------------------------------------------------------------
// JCS Formatter
// -----------------------------------------------------------------------------

pub(crate) struct JcsFormatter<O, const STRICT: bool> {
  output: O,
  frames: Frames,
}

impl<O, const STRICT: bool> JcsFormatter<O, STRICT> {
  #[inline]
  pub(crate) const fn new(output: O) -> Self {
    Self {
      output,
      frames: Frames::new(),
    }
  }
}

impl<O, const STRICT: bool> JcsFormatter<O, STRICT>
where
  O: Output,
{
  #[inline]
  fn flush(&mut self) -> Result<()> {
    if self.frames.is_empty() {
      self.output.flush()
    } else {
      Ok(())
    }
  }

  #[inline]
  fn write_float(&mut self, value: f64) -> Result<()> {
    const ZERO: f64 = 0.0;

    #[expect(clippy::cast_possible_truncation, reason = "safe double fits 52 bits")]
    if value.fract() == ZERO && value.abs() <= utils::MAX_SAFE_DOUBLE {
      return CompactFormatter.write_i64(self.output.buffer(), value as i64);
    }

    let mut buffer: FloatBuffer = FloatBuffer::new();
    let number: &str = buffer.format_finite(value);

    self.output.buffer().extend_from_slice(number.as_bytes());

    Ok(())
  }

  fn write_unsafe_integer(&mut self, value: f64) -> Result<()> {
    if STRICT {
      Err(utils::unsafe_integer())
    } else {
      self.write_float(value)
    }
  }
}

impl<O, const STRICT: bool> Formatter for JcsFormatter<O, STRICT>
where
  O: Output,
{
  forward! {
    begin_array();
    begin_array_value(first: bool);
    begin_string();
    end_array();
    end_array_value();
    end_string();
    write_byte_array(value: &[u8]);
    write_i8(value: i8);
    write_i16(value: i16);
    write_i32(value: i32);
    write_null();
    write_string_fragment(value: &str);
    write_u8(value: u8);
    write_u16(value: u16);
    write_u32(value: u32);
  }

  #[inline]
  fn write_bool<W>(&mut self, _writer: &mut W, value: bool) -> Result<()>
  where
    W: Write + ?Sized,
  {
    if value {
      self.output.buffer().extend_from_slice(b"true");
    } else {
      self.output.buffer().extend_from_slice(b"false");
    }

    Ok(())
  }

  #[inline(always)]
  fn write_char_escape<W>(&mut self, _writer: &mut W, char_escape: CharEscape) -> Result<()>
  where
    W: Write + ?Sized,
  {
    static DIGITS: [u8; 16] = *b"0123456789abcdef";

    let ch: u8 = match char_escape {
      CharEscape::Quote => b'"',
      CharEscape::ReverseSolidus => b'\\',
      CharEscape::Solidus => b'/',
      CharEscape::Backspace => b'b',
      CharEscape::FormFeed => b'f',
      CharEscape::LineFeed => b'n',
      CharEscape::CarriageReturn => b'r',
      CharEscape::Tab => b't',
      CharEscape::AsciiControl(_) => b'u',
    };

    let CharEscape::AsciiControl(byte) = char_escape else {
      self.output.buffer().extend_from_slice(&[b'\\', ch]);
      return Ok(());
    };

    #[expect(clippy::indexing_slicing, reason = "each nibble is below 16")]
    let bytes: &[u8; 6] = &[
      b'\\',
      ch,
      b'0',
      b'0',
      DIGITS[(byte >> 4) as usize],
      DIGITS[(byte & 0xF) as usize],
    ];

    self.output.buffer().extend_from_slice(bytes);

    Ok(())
  }

  forward_integer! {
    write_i64(i64);
    write_i128(i128);
    write_u64(u64);
    write_u128(u128);
  }

  #[inline]
  fn write_f32<W>(&mut self, _writer: &mut W, value: f32) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.write_float(f64::from(value))
  }

  #[inline]
  fn write_f64<W>(&mut self, _writer: &mut W, value: f64) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.write_float(value)
  }

  #[inline]
  fn write_number_str<W>(&mut self, _writer: &mut W, value: &str) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.write_float(utils::parse_number(value, STRICT)?)
  }

  #[cfg(feature = "raw_value")]
  #[inline]
  fn write_raw_fragment<W>(&mut self, _writer: &mut W, fragment: &str) -> Result<()>
  where
    W: Write + ?Sized,
  {
    raw::transcode(self, fragment)
  }

  #[cfg(not(feature = "raw_value"))]
  #[inline]
  fn write_raw_fragment<W>(&mut self, _writer: &mut W, _fragment: &str) -> Result<()>
  where
    W: Write + ?Sized,
  {
    Err(utils::enable_raw_val())
  }

  #[inline]
  fn begin_object<W>(&mut self, _writer: &mut W) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.frames.begin_object(self.output.buffer());
    self.output.buffer().push(b'{');

    Ok(())
  }

  #[inline]
  fn end_object<W>(&mut self, _writer: &mut W) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.frames.end_object(self.output.buffer())?;
    self.flush()
  }

  #[inline]
  fn begin_object_key<W>(&mut self, _writer: &mut W, _first: bool) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.frames.begin_key(self.output.buffer());
    Ok(())
  }

  #[inline]
  fn end_object_key<W>(&mut self, _writer: &mut W) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.frames.end_key(self.output.buffer());
    Ok(())
  }

  #[inline]
  fn begin_object_value<W>(&mut self, _writer: &mut W) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.output.buffer().push(b':');
    Ok(())
  }

  #[inline]
  fn end_object_value<W>(&mut self, _writer: &mut W) -> Result<()>
  where
    W: Write + ?Sized,
  {
    self.output.buffer().push(b',');
    Ok(())
  }
}

// -----------------------------------------------------------------------------
// Frames
// -----------------------------------------------------------------------------

struct Frames {
  entries: Vec<Frame>,
  current: usize,
}

impl Frames {
  const RESERVE: usize = 8;

  #[inline]
  const fn new() -> Self {
    Self {
      entries: Vec::new(),
      current: 0,
    }
  }

  #[inline]
  const fn is_empty(&self) -> bool {
    self.current == 0
  }

  fn in_key(&self) -> bool {
    self
      .entries
      .get(self.current..)
      .unwrap_or_default()
      .last()
      .is_some_and(|entry| entry.in_key())
  }

  fn begin_object(&mut self, buffer: &[u8]) {
    if self.current == 0 {
      self.entries.reserve(Self::RESERVE);
    }

    self.entries.push(Frame::new(buffer.len(), self.current));
    self.current = self.entries.len();
  }

  fn end_object(&mut self, buffer: &mut Vec<u8>) -> Result<()> {
    if let Some(index) = self.current.checked_sub(1) {
      if let Some(keys @ [_, _, ..]) = self.entries.get_mut(self.current..) {
        sort::sort(buffer, keys)?;
      }

      if let Some(open) = self.entries.get(index) {
        self.current = open.next;
      }

      self.entries.truncate(index);
    }

    match buffer.last_mut() {
      Some(last @ b',') => {
        *last = b'}';
      }
      Some(_) | None => {
        buffer.push(b'}');
      }
    }

    Ok(())
  }

  #[inline]
  fn begin_key(&mut self, buffer: &[u8]) {
    self.entries.push(Frame::new(buffer.len(), buffer.len()));
  }

  #[inline]
  fn end_key(&mut self, buffer: &[u8]) {
    if let (Some(frame), [text @ .., b'"']) = (self.entries.last_mut(), buffer) {
      frame.tail = text.len();
    }
  }
}

// -----------------------------------------------------------------------------
// Frame
// -----------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Frame {
  /// The offset of the opening quote of the key.
  head: usize,
  /// The offset of the closing quote of the key.
  tail: usize,
  /// The offset of the entry written after this one.
  next: usize,
  /// The first bytes of the key, zero-padded.
  sort: u64,
}

impl Frame {
  #[inline]
  const fn new(head: usize, next: usize) -> Self {
    Self {
      head,
      tail: head,
      next,
      sort: 0,
    }
  }

  #[inline]
  const fn in_key(self) -> bool {
    self.tail == self.head
  }
}
