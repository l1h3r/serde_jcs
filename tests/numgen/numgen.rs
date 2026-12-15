---
[package]
edition = "2024"

[dependencies]
base16ct = { version = "1.0.0", default-features = false, features = ["alloc"] }
flate2 = { version = "1.1.11", default-features = false, features = ["zlib-rs"] }
ryu-js = { version = "1.0.4", default-features = false, features = [] }
sha2 = { version = "0.11.3", default-features = false, features = ["alloc"] }

[profile.dev]
opt-level = 3
---
//  Copyright 2006-2021 WebPKI.org (http://webpki.org).
//
//  Licensed under the Apache License, Version 2.0 (the "License");
//  you may not use this file except in compliance with the License.
//  You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
//  Unless required by applicable law or agreed to in writing, software
//  distributed under the License is distributed on an "AS IS" BASIS,
//  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//  See the License for the specific language governing permissions and
//  limitations under the License.

// This cargo script generates "es6testfile.txt".
//
// Run the program with:
//  cargo +nightly -Zscript tests/numgen/numgen.rs

use std::fs;
use std::fs::File;
use std::io::BufWriter;
use std::io::Result;
use std::io::Write;
use std::path::Path;

use base16ct::lower::encode_string;
use flate2::Compression;
use flate2::write::GzEncoder;
use ryu_js::Buffer;
use sha2::Digest as _;
use sha2::Sha256;

const STATIC_U64S: [u64; 168] = [
  0x0000_0000_0000_0000, 0x8000_0000_0000_0000, 0x0000_0000_0000_0001, 0x8000_0000_0000_0001,
  0xc466_9669_5dbd_1cc3, 0xc432_11ed_e497_4a35, 0xc3fc_e97c_a0f2_1056, 0xc3c7_2130_80c1_a6ac,
  0xc392_80f3_9a34_8556, 0xc35d_9b1f_5d20_d557, 0xc327_af4c_4a80_aaac, 0xc2f2_f2a3_6ecd_5556,
  0xc2be_5105_7e15_5558, 0xc288_40d1_31aa_aaac, 0xc253_670d_c155_5557, 0xc21f_0b49_3555_5557,
  0xc1e8_d5d4_2aaa_aaac, 0xc1b3_de43_5555_5556, 0xc17f_ca05_5555_5556, 0xc149_6e6a_aaaa_aaab,
  0xc114_5855_5555_5555, 0xc0e0_46aa_aaaa_aaab, 0xc0aa_0aaa_aaaa_aaaa, 0xc074_d555_5555_5555,
  0xc040_aaaa_aaaa_aaab, 0xc00a_aaaa_aaaa_aaab, 0xbfd5_5555_5555_5555, 0xbfa1_1111_1111_1111,
  0xbf6b_4e81_b4e8_1b4f, 0xbf35_d867_c3ec_e2a5, 0xbf01_79ec_9cbd_821e, 0xbecb_f647_612f_3696,
  0xbe96_5e9f_80f2_9212, 0xbe61_e54c_6728_74db, 0xbe2c_a213_d840_baf8, 0xbdf6_e80f_e033_c8c6,
  0xbdc2_533f_e68f_d3d2, 0xbd8d_51ff_d74c_861c, 0xbd57_74cc_ac3d_3817, 0xbd22_c3d6_f030_f9ac,
  0xbcee_0624_b381_8f79, 0xbcb8_04ea_2934_72c7, 0xbc83_3721_ba90_5bd3, 0xbc4e_be9c_5db3_c61e,
  0xbc18_987d_17c3_04e5, 0xbbe3_ad30_dfcf_371d, 0xbbaf_7b81_6618_582f, 0xbb79_2f9a_b813_79bf,
  0xbb44_2615_600f_9499, 0xbb10_1e77_800c_76e1, 0xbad9_ca58_cce0_be35, 0xbaa4_a1e0_a3e6_fe90,
  0xba70_8180_831f_320d, 0xba3a_68cd_9e98_5016, 0x4466_9669_5dbd_1cc3, 0x4432_11ed_e497_4a35,
  0x43fc_e97c_a0f2_1056, 0x43c7_2130_80c1_a6ac, 0x4392_80f3_9a34_8556, 0x435d_9b1f_5d20_d557,
  0x4327_af4c_4a80_aaac, 0x42f2_f2a3_6ecd_5556, 0x42be_5105_7e15_5558, 0x4288_40d1_31aa_aaac,
  0x4253_670d_c155_5557, 0x421f_0b49_3555_5557, 0x41e8_d5d4_2aaa_aaac, 0x41b3_de43_5555_5556,
  0x417f_ca05_5555_5556, 0x4149_6e6a_aaaa_aaab, 0x4114_5855_5555_5555, 0x40e0_46aa_aaaa_aaab,
  0x40aa_0aaa_aaaa_aaaa, 0x4074_d555_5555_5555, 0x4040_aaaa_aaaa_aaab, 0x400a_aaaa_aaaa_aaab,
  0x3fd5_5555_5555_5555, 0x3fa1_1111_1111_1111, 0x3f6b_4e81_b4e8_1b4f, 0x3f35_d867_c3ec_e2a5,
  0x3f01_79ec_9cbd_821e, 0x3ecb_f647_612f_3696, 0x3e96_5e9f_80f2_9212, 0x3e61_e54c_6728_74db,
  0x3e2c_a213_d840_baf8, 0x3df6_e80f_e033_c8c6, 0x3dc2_533f_e68f_d3d2, 0x3d8d_51ff_d74c_861c,
  0x3d57_74cc_ac3d_3817, 0x3d22_c3d6_f030_f9ac, 0x3cee_0624_b381_8f79, 0x3cb8_04ea_2934_72c7,
  0x3c83_3721_ba90_5bd3, 0x3c4e_be9c_5db3_c61e, 0x3c18_987d_17c3_04e5, 0x3be3_ad30_dfcf_371d,
  0x3baf_7b81_6618_582f, 0x3b79_2f9a_b813_79bf, 0x3b44_2615_600f_9499, 0x3b10_1e77_800c_76e1,
  0x3ad9_ca58_cce0_be35, 0x3aa4_a1e0_a3e6_fe90, 0x3a70_8180_831f_320d, 0x3a3a_68cd_9e98_5016,
  0x4024_0000_0000_0000, 0x4014_0000_0000_0000, 0x3fe0_0000_0000_0000, 0x3fa9_9999_9999_999a,
  0x3f74_7ae1_47ae_147b, 0x3f40_624d_d2f1_a9fc, 0x3f0a_36e2_eb1c_432d, 0x3ed4_f8b5_88e3_68f1,
  0x3ea0_c6f7_a0b5_ed8d, 0x3e6a_d7f2_9abc_af48, 0x3e35_798e_e230_8c3a, 0x3ed5_3922_3589_fa95,
  0x3ed4_ff26_cd5a_7781, 0x3ed4_f95a_7622_83ff, 0x3ed4_f8c6_0703_520c, 0x3ed4_f8b7_2f19_cd0d,
  0x3ed4_f8b5_b31c_0c8d, 0x3ed4_f8b5_8d1c_461a, 0x3ed4_f8b5_894f_7f0e, 0x3ed4_f8b5_88ee_37f3,
  0x3ed4_f8b5_88e4_7da4, 0x3ed4_f8b5_88e3_849c, 0x3ed4_f8b5_88e3_6bb5, 0x3ed4_f8b5_88e3_6937,
  0x3ed4_f8b5_88e3_68f8, 0x3ed4_f8b5_88e3_68f1, 0x3ff0_0000_0000_0000, 0xbff0_0000_0000_0000,
  0xbfef_ffff_ffff_fffa, 0xbfef_ffff_ffff_fffb, 0x3fef_ffff_ffff_fffa, 0x3fef_ffff_ffff_fffb,
  0x3fef_ffff_ffff_fffc, 0x3fef_ffff_ffff_fffe, 0xbfef_ffff_ffff_ffff, 0xbfef_ffff_ffff_ffff,
  0x3fef_ffff_ffff_ffff, 0x3fef_ffff_ffff_ffff, 0x3fd3_3333_3333_3332, 0x3fd3_3333_3333_3333,
  0x3fd3_3333_3333_3334, 0x0010_0000_0000_0000, 0x000f_ffff_ffff_fffd, 0x000f_ffff_ffff_ffff,
  0x7fef_ffff_ffff_ffff, 0xffef_ffff_ffff_ffff, 0x4340_0000_0000_0000, 0xc340_0000_0000_0000,
  0x4430_0000_0000_0000, 0x44b5_2d02_c7e1_4af5, 0x44b5_2d02_c7e1_4af6, 0x44b5_2d02_c7e1_4af7,
  0x444b_1ae4_d6e2_ef4e, 0x444b_1ae4_d6e2_ef4f, 0x444b_1ae4_d6e2_ef50, 0x3eb0_c6f7_a0b5_ed8c,
  0x3eb0_c6f7_a0b5_ed8d, 0x41b3_de43_5555_5553, 0x41b3_de43_5555_5554, 0x41b3_de43_5555_5555,
  0x41b3_de43_5555_5556, 0x41b3_de43_5555_5557, 0xbecb_f647_612f_3696, 0x4314_3ff3_c1cb_0959,
];

const SERIAL_U64S: [u64; 2000] = {
  let mut value: [u64; 2000] = [0; 2000];
  let mut index: usize = 0;

  while index < value.len() {
    value[index] = 0x0010_0000_0000_0000 + index as u64;
    index += 1;
  }

  value
};

#[allow(dead_code)]
#[repr(u64)]
enum Size {
  L1000 = 1_000,
  L10000 = 10_000,
  L100000 = 100_000,
  L1000000 = 1_000_000,
  L10000000 = 10_000_000,
  L100000000 = 100_000_000,
}

impl Size {
  const fn hash(self) -> &'static str {
    match self {
      Self::L1000 => "be18b62b6f69cdab33a7e0dae0d9cfa869fda80ddc712221570f9f40a5878687",
      Self::L10000 => "b9f7a8e75ef22a835685a52ccba7f7d6bdc99e34b010992cbc5864cd12be6892",
      Self::L100000 => "22776e6d4b49fa294a0d0f349268e5c28808fe7e0cb2bcbe28f63894e494d4c7",
      Self::L1000000 => "49415fee2c56c77864931bd3624faad425c3c577d6d74e89a83bc725506dad16",
      Self::L10000000 => "b9f8a44a91d46813b21b9602e72f112613c91408db0b8341fb94603d9db135e0",
      Self::L100000000 => "0f7dda6b0837dde083c5d6b896f7d62340c8a2415b0c7121d83145e08a755272",
    }
  }
}

struct State {
  index: usize,
  block: [u8; 32],
  taken: usize,
}

impl State {
  fn new() -> Self {
    Self {
      index: 0,
      block: [0; 32],
      taken: 0,
    }
  }

  fn next(&mut self) -> f64 {
    let mut next: f64 = 0.0;

    if self.index < STATIC_U64S.len() {
      next = f64::from_bits(STATIC_U64S[self.index]);
    } else if self.index < STATIC_U64S.len() + SERIAL_U64S.len() {
      next = f64::from_bits(SERIAL_U64S[self.index - STATIC_U64S.len()]);
    } else {
      while next == 0.0 || !next.is_finite() {
        let (words, _): (&[[u8; 8]], &[u8]) = self.block.as_chunks();

        if self.taken == words.len() {
          self.block = Sha256::digest(self.block).into();
          self.taken = 0;
          continue;
        }

        next = f64::from_bits(u64::from_le_bytes(words[self.taken]));
        self.taken += 1;
      }
    }

    self.index += 1;
    next
  }
}

const GZIP: bool = false;
const SIZE: Size = Size::L100000000;

const FILE: &str = if GZIP {
  "tests/fixtures/numgen/es6testfile.txt.gz"
} else {
  "tests/fixtures/numgen/es6testfile.txt"
};

const BATCH: usize = 1 << 20;

fn generate<W>(file: &mut W) -> Result<Sha256>
where
  W: Write,
{
  let mut hash: Sha256 = Sha256::new();
  let mut state: State = State::new();
  let mut buffer: Buffer = Buffer::new();
  let mut batch: Vec<u8> = Vec::with_capacity(BATCH);

  for _ in 0..SIZE as u64 {
    let data: f64 = state.next();
    let bits: u64 = data.to_bits();
    let text: &str = buffer.format(data);

    writeln!(batch, "{bits:x},{text}")?;

    if batch.len() >= BATCH {
      file.write_all(&batch)?;
      hash.update(&batch);
      batch.clear();
    }
  }

  file.write_all(&batch)?;
  hash.update(&batch);

  Ok(hash)
}

fn main() -> Result<()> {
  let Some(parent) = Path::new(FILE).parent() else {
    return Ok(());
  };

  fs::create_dir_all(parent)?;

  let mut sink: BufWriter<File> = BufWriter::new(File::create(FILE)?);

  let hash: Sha256 = if GZIP {
    let level: Compression = Compression::best();
    let mut gzip: GzEncoder<&mut BufWriter<File>> = GzEncoder::new(&mut sink, level);
    let hash: Sha256 = generate(&mut gzip)?;

    gzip.finish()?;
    hash
  } else {
    generate(&mut sink)?
  };

  sink.flush()?;

  assert_eq!(
    SIZE.hash(),
    encode_string(&hash.finalize()),
    "numgen.rs failed checksum validation",
  );

  Ok(())
}
