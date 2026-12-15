use std::fs::File;
use std::fs::exists;
use std::io::BufRead as _;
use std::io::BufReader;
use std::io::Error;
use std::io::Result;
use std::io::Seek as _;
use std::io::SeekFrom;

use crate::utils::assert_num;

#[path = "common/utils.rs"]
mod utils;

const BLOCKS: u64 = 8;

const NUMGEN: &str = "tests/fixtures/numgen/es6testfile.txt";

const BUF_READ: usize = 1 << 20;
const BUF_LINE: usize = 1 << 5;

macro_rules! block {
  ($name:ident, $block:literal) => {
    #[test]
    #[ignore = "needs `es6testfile.txt`. generate with `cargo +nightly -Zscript tests/numgen/numgen.rs`"]
    fn $name() {
      if !exists(NUMGEN).unwrap() {
        panic!("missing `es6testfile.txt`. generate with `cargo +nightly -Zscript tests/numgen/numgen.rs`");
      }

      assert_block($block);
    }
  };
}

block!(es6_numbers_block_0, 0);
block!(es6_numbers_block_1, 1);
block!(es6_numbers_block_2, 2);
block!(es6_numbers_block_3, 3);
block!(es6_numbers_block_4, 4);
block!(es6_numbers_block_5, 5);
block!(es6_numbers_block_6, 6);
block!(es6_numbers_block_7, 7);

// -----------------------------------------------------------------------------
// Assertions
// -----------------------------------------------------------------------------

#[track_caller]
fn assert_block(index: u64) {
  let mut block: Block = Block::open(index).unwrap();

  while let Some(line) = block.line().unwrap() {
    let (hex_ieee, expect): (&str, &str) = line.split_once(',').unwrap();
    let bits: u64 = u64::from_str_radix(hex_ieee, 16).unwrap();

    assert_num(bits, expect);
  }
}

// -----------------------------------------------------------------------------
// Block
// -----------------------------------------------------------------------------

struct Block {
  reader: BufReader<File>,
  buffer: String,
  remain: u64,
}

impl Block {
  fn head(index: u64, size: u64) -> Option<u64> {
    size
      .checked_mul(index)
      .and_then(|head| head.checked_div(BLOCKS))
  }

  fn tail(index: u64, size: u64) -> Option<u64> {
    size
      .checked_mul(index.checked_add(1)?)
      .and_then(|tail| tail.checked_div(BLOCKS))
  }

  fn open(index: u64) -> Result<Self> {
    let file: File = File::open(NUMGEN)?;
    let size: u64 = file.metadata()?.len();

    let Some(head) = Self::head(index, size) else {
      return Err(Error::other("failed to calculate block head"));
    };

    let Some(tail) = Self::tail(index, size) else {
      return Err(Error::other("failed to calculate block tail"));
    };

    let mut reader: BufReader<File> = BufReader::with_capacity(BUF_READ, file);

    if let Some(seek) = head.checked_sub(1) {
      reader.seek(SeekFrom::Start(seek))?;
      reader.skip_until(b'\n')?;
    }

    let Some(remain) = tail.checked_sub(reader.stream_position()?) else {
      return Err(Error::other("failed to calculate block size"));
    };

    Ok(Self {
      reader,
      buffer: String::with_capacity(BUF_LINE),
      remain,
    })
  }

  fn line(&mut self) -> Result<Option<&str>> {
    if self.remain == 0 {
      return Ok(None);
    }

    self.buffer.clear();

    let count: usize = self.reader.read_line(&mut self.buffer)?;

    self.remain = self.remain.saturating_sub(count as u64);

    Ok(Some(self.buffer.trim_end()))
  }
}
