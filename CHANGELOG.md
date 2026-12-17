# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- next-header -->

## [Unreleased] - ReleaseDate

## [1.0.0] - 2026-12-17

### Added

- [`strict`] serialization functions, which reject integers outside ±[`MAX_SAFE_INTEGER`].

### Changed

- Integers outside ±[`MAX_SAFE_INTEGER`] serialize as the nearest [`f64`].
- [`RawValue`] serialization requires the `raw_value` feature.

## [0.4.0] - 2026-11-22

### Changed

- Duplicate object keys return an error. Previously the last value was kept.
- Integers outside ±[`MAX_SAFE_INTEGER`] serialize when they print the same as an [`f64`].
- Require [`serde`] 1.0.166 and [`serde_json`] 1.0.105.

### Fixed

- Non-finite floats in arrays, maps and options return an error. Previously `null`.
- Integer map keys outside ±[`MAX_SAFE_INTEGER`] serialize as strings. Previously an error.

## [0.3.0] - 2026-11-19

### Added

- [`MAX_SAFE_INTEGER`].

### Changed

- Integers outside ±[`MAX_SAFE_INTEGER`] return an error.

### Fixed

- [`i128`] and [`u128`] within ±[`MAX_SAFE_INTEGER`] serialize. Previously an error.

## [0.2.0] - 2026-03-25

### Changed

- Integers serialize as IEEE 754 doubles.
- Non-finite floats return an error. Previously `null`.
- [`i128`] and [`u128`] return an error.
- Require Rust 1.85.

### Fixed

- Panic on numbers with [`serde_json`]'s `arbitrary_precision` feature.

## [0.1.0] - 2020-11-13

### Added

- [`to_string`], [`to_vec`] and [`to_writer`].

<!-- next-url -->
[Unreleased]: https://github.com/l1h3r/serde_jcs/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/l1h3r/serde_jcs/compare/v0.4.0...v1.0.0
[0.4.0]: https://github.com/l1h3r/serde_jcs/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/l1h3r/serde_jcs/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/l1h3r/serde_jcs/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/l1h3r/serde_jcs/releases/tag/v0.1.0

[`f64`]: https://doc.rust-lang.org/stable/std/primitive.f64.html
[`i128`]: https://doc.rust-lang.org/stable/std/primitive.i128.html
[`u128`]: https://doc.rust-lang.org/stable/std/primitive.u128.html

[`serde`]: https://crates.io/crates/serde
[`serde_json`]: https://crates.io/crates/serde_json
[`RawValue`]: https://docs.rs/serde_json/latest/serde_json/value/struct.RawValue.html

[`MAX_SAFE_INTEGER`]: https://docs.rs/serde_jcs/latest/serde_jcs/constant.MAX_SAFE_INTEGER.html

[`strict`]: https://docs.rs/serde_jcs/latest/serde_jcs/strict/index.html

[`to_string`]: https://docs.rs/serde_jcs/latest/serde_jcs/fn.to_string.html
[`to_vec`]: https://docs.rs/serde_jcs/latest/serde_jcs/fn.to_vec.html
[`to_writer`]: https://docs.rs/serde_jcs/latest/serde_jcs/fn.to_writer.html
