#![no_main]

use libfuzzer_sys::fuzz_target;
use serde_jcs as jcs;
use serde_json as json;
use serde_json::Value;
use serde_json::value::RawValue;

fuzz_target!(|data: &[u8]| {
  if let Ok(ref json) = parse_val(data) {
    assert!(str::from_utf8(json).is_ok());
  }

  if let Ok(ref json) = parse_raw(data) {
    assert!(str::from_utf8(json).is_ok());
  }
});

fn parse_val(data: &[u8]) -> json::Result<Vec<u8>> {
  json::from_slice::<Value>(data).and_then(|item| jcs::to_vec(&item))
}

fn parse_raw(data: &[u8]) -> json::Result<Vec<u8>> {
  json::from_slice::<&RawValue>(data).and_then(jcs::to_vec)
}
