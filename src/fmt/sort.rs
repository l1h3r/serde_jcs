use std::cmp::Ordering;
use std::io::Result;
use std::iter;
use std::mem;

use crate::fmt::Frame;
use crate::utils;

const BLOCK: usize = mem::size_of::<u64>();
const ESCAPE: u8 = b'\\';
const LEAD_E000: u8 = 0xEE;
const LEAD_F000: u8 = 0xEF;

// -----------------------------------------------------------------------------
// Sort
// -----------------------------------------------------------------------------

#[inline(never)]
pub(crate) fn sort(buffer: &mut Vec<u8>, frames: &mut [Frame]) -> Result<()> {
  for frame in frames.iter_mut() {
    let Some(key) = Key::new(buffer, *frame) else {
      return Err(utils::invalid_key());
    };

    frame.sort = key.prefix();
  }

  if is_ascending(buffer, frames) {
    return Ok(());
  }

  let end: usize = buffer.len();
  let mut start: usize = end;

  for frame in frames.iter_mut().rev() {
    frame.next = start;
    start = frame.head;
  }

  frames.sort_unstable_by_key(|frame| frame.sort);

  if !is_ascending(buffer, frames) {
    sort_ties(buffer, frames)?;
  }

  for frame in frames.iter() {
    buffer.extend_from_within(frame.head..frame.next);
  }

  buffer.copy_within(end.., start);
  buffer.truncate(end);

  Ok(())
}

#[inline]
fn is_ascending(buffer: &[u8], frames: &[Frame]) -> bool {
  frames.is_sorted_by(|lhs, rhs| compare(buffer, *lhs, *rhs) == Ordering::Less)
}

fn compare(buffer: &[u8], lhs: Frame, rhs: Frame) -> Ordering {
  Ord::cmp(&lhs.sort, &rhs.sort).then_with(|| {
    let (Some(lhs), Some(rhs)) = (Key::new(buffer, lhs), Key::new(buffer, rhs)) else {
      return Ordering::Equal;
    };

    lhs.compare(rhs)
  })
}

#[cold]
fn sort_ties(buffer: &[u8], frames: &mut [Frame]) -> Result<()> {
  frames.sort_unstable_by(|lhs, rhs| compare(buffer, *lhs, *rhs));

  if is_ascending(buffer, frames) {
    Ok(())
  } else {
    Err(utils::duplicate_key())
  }
}

// -----------------------------------------------------------------------------
// Key
// -----------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Key<'a> {
  text: &'a [u8],
  tail: &'a [u8],
}

impl<'a> Key<'a> {
  #[inline]
  fn new(buffer: &'a [u8], frame: Frame) -> Option<Self> {
    let (_, text): (&u8, &[u8]) = buffer.get(frame.head..frame.tail)?.split_first()?;
    let (_, tail): (&u8, &[u8]) = buffer.get(frame.head..)?.split_first()?;

    Some(Self { text, tail })
  }

  #[inline]
  fn prefix(self) -> u64 {
    match self.text_prefix() {
      Some(prefix) if is_bytewise(prefix) => prefix,
      Some(_) | None => self.raw_prefix(),
    }
  }

  #[inline]
  fn text_prefix(self) -> Option<u64> {
    let block: u64 = u64::from_be_bytes(*self.tail.first_chunk::<BLOCK>()?);
    let spare: usize = BLOCK.saturating_sub(self.text.len());
    let bits: u32 = u32::try_from(spare).ok()?.checked_mul(u8::BITS)?;

    block.checked_shr(bits)?.checked_shl(bits)
  }

  #[cold]
  fn raw_prefix(self) -> u64 {
    let mut block: [u8; BLOCK] = [0; BLOCK];

    for (slot, byte) in iter::zip(&mut block, raw_bytes(self.text)) {
      *slot = byte;
    }

    u64::from_be_bytes(block)
  }

  #[cold]
  fn compare(self, other: Self) -> Ordering {
    let mut lhs: &[u8] = self.text;
    let mut rhs: &[u8] = other.text;
    let mut last: &[u8] = &[];

    while let Some((block, lhs_tail)) = lhs.split_first_chunk::<BLOCK>() {
      let Some(rhs_tail) = rhs.strip_prefix(block) else {
        break;
      };

      last = block;
      lhs = lhs_tail;
      rhs = rhs_tail;
    }

    if last.contains(&ESCAPE) {
      return Iterator::cmp(raw_bytes(self.text), raw_bytes(other.text));
    }

    Iterator::cmp(raw_bytes(lhs), raw_bytes(rhs))
  }
}

// -----------------------------------------------------------------------------
// Misc.
// -----------------------------------------------------------------------------

fn raw_bytes(mut text: &[u8]) -> impl Iterator<Item = u8> {
  iter::from_fn(move || {
    let (byte, tail): (u8, &[u8]) = split_raw_byte(text)?;

    text = tail;

    Some(byte)
  })
}

fn split_raw_byte(text: &[u8]) -> Option<(u8, &[u8])> {
  match text {
    [] => None,
    [ESCAPE, b'u', _, _, hi, lo, tail @ ..] => {
      let hi: u32 = char::from(*hi).to_digit(16)?;
      let lo: u32 = char::from(*lo).to_digit(16)?;

      Some((u8::try_from(hi << 4 | lo).ok()?, tail))
    }
    [ESCAPE, b'b', tail @ ..] => Some((0x08, tail)),
    [ESCAPE, b't', tail @ ..] => Some((0x09, tail)),
    [ESCAPE, b'n', tail @ ..] => Some((0x0A, tail)),
    [ESCAPE, b'f', tail @ ..] => Some((0x0C, tail)),
    [ESCAPE, b'r', tail @ ..] => Some((0x0D, tail)),
    [LEAD_E000, tail @ ..] => Some((0xFE, tail)),
    [LEAD_F000, tail @ ..] => Some((0xFF, tail)),
    [ESCAPE, byte, tail @ ..] | [byte, tail @ ..] => Some((*byte, tail)),
  }
}

#[inline]
const fn is_bytewise(prefix: u64) -> bool {
  const ONES: u64 = u64::from_ne_bytes([0x01; BLOCK]);
  const HIGH: u64 = u64::from_ne_bytes([0x80; BLOCK]);
  const SLASH: u64 = u64::from_ne_bytes([ESCAPE; BLOCK]);
  const UPPER: u64 = u64::from_ne_bytes([0x80 - (LEAD_E000 & 0x7F); BLOCK]);

  let unescaped: u64 = prefix ^ SLASH;
  let escape: u64 = unescaped.wrapping_sub(ONES) & !unescaped & HIGH;
  let upper: u64 = (prefix & !HIGH).wrapping_add(UPPER) & prefix & HIGH;

  escape | upper == 0
}
