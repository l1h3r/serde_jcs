use std::io::Result;
use std::io::Write;

use crate::utils;

// -----------------------------------------------------------------------------
// Output
// -----------------------------------------------------------------------------

pub(crate) trait Output {
  fn buffer(&mut self) -> &mut Vec<u8>;
  fn flush(&mut self) -> Result<()>;
}

impl<O> Output for &mut O
where
  O: Output,
{
  #[inline]
  fn buffer(&mut self) -> &mut Vec<u8> {
    (**self).buffer()
  }

  #[inline]
  fn flush(&mut self) -> Result<()> {
    (**self).flush()
  }
}

impl Output for Vec<u8> {
  #[inline]
  fn buffer(&mut self) -> &mut Vec<u8> {
    self
  }

  #[inline]
  fn flush(&mut self) -> Result<()> {
    Ok(())
  }
}

// -----------------------------------------------------------------------------
// Stream
// -----------------------------------------------------------------------------

pub(crate) struct Stream<W> {
  writer: W,
  buffer: Vec<u8>,
}

impl<W> Stream<W> {
  #[inline]
  pub(crate) fn new(writer: W) -> Self {
    Self {
      writer,
      buffer: Vec::with_capacity(utils::BUF_CAPACITY),
    }
  }
}

impl<W> Output for Stream<W>
where
  W: Write,
{
  #[inline]
  fn buffer(&mut self) -> &mut Vec<u8> {
    &mut self.buffer
  }

  fn flush(&mut self) -> Result<()> {
    if self.buffer.is_empty() {
      return Ok(());
    }

    self.writer.write_all(&self.buffer)?;
    self.buffer.clear();

    Ok(())
  }
}
