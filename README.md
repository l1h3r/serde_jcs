# Serde JCS

[![github][shield-img-github]][shield-url-github]
[![crates.io][shield-img-crates]][shield-url-crates]
[![docs.rs][shield-img-docs]][shield-url-docs]
[![build status][shield-img-ci]][shield-url-ci]

JSON Canonicalization Scheme (JCS) for Serde.

**serde_jcs** turns [Serde] data into the canonical JSON of [RFC 8785].

---

## Usage

Add the following to your `Cargo.toml`:

```toml
[dependencies]
serde_jcs = "0.4.0"
```

Use `serde_jcs::to_string` as a drop-in replacement for `serde_json::to_string`.

```rust
use serde_jcs::to_string;
use serde_json::json;

let value = json!({
  "😀": 0.000000000000000000000000001,
  "\u{20ac}": 4.50,
  "1": 1E30,
});

println!("{}", to_string(&value)?);
// {"1":1e+30,"€":4.5,"😀":1e-27}
```

### `strict` mode

By default, integers outside ±`MAX_SAFE_INTEGER` are rounded to the nearest `f64`.
Use `serde_jcs::strict::to_{string,vec,writer}` to return an error instead.

<br>

#### License

<sup>
  Licensed under either of <a href="LICENSE-APACHE">Apache License, Version 2.0</a> or <a href="LICENSE-MIT">MIT license</a> at your option.
</sup>

<br>

<sub>
  Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
</sub>

[//]: # (badges)

[shield-url-github]: https://github.com/l1h3r/serde_jcs
[shield-img-github]: https://img.shields.io/badge/github-l1h3r/serde_jcs-main?style=flat-square&logo=github
[shield-url-crates]: https://crates.io/crates/serde_jcs
[shield-img-crates]: https://img.shields.io/crates/v/serde_jcs?style=flat-square&logo=rust
[shield-url-docs]: https://docs.rs/serde_jcs
[shield-img-docs]: https://img.shields.io/docsrs/serde_jcs?style=flat-square&logo=docs.rs
[shield-url-ci]: https://github.com/l1h3r/serde_jcs/actions/workflows/ci.yml?query=branch:main
[shield-img-ci]: https://img.shields.io/github/actions/workflow/status/l1h3r/serde_jcs/ci.yml?style=flat-square

[//]: # (refs)

[RFC 8785]: https://www.rfc-editor.org/rfc/rfc8785
[Serde]: https://serde.rs
