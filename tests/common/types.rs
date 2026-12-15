#![allow(dead_code, reason = "not used in all tests")]
#![allow(clippy::let_with_type_underscore, reason = "tests")]

use std::io::Error;
use std::io::Result as IoResult;
use std::io::Write;
use std::mem;

use serde::Serialize;
use serde::Serializer;
use serde::ser::SerializeMap as _;
use serde::ser::SerializeStruct as _;
use serde::ser::SerializeStructVariant as _;
use serde::ser::SerializeTupleStruct as _;
use serde::ser::SerializeTupleVariant as _;

type Field<T> = (&'static str, T);

// -----------------------------------------------------------------------------
// Entries
// -----------------------------------------------------------------------------

pub(crate) struct Entries<K, V> {
  inner: Vec<(K, V)>,
}

impl<K, V> Entries<K, V> {
  pub(crate) fn new<I>(entries: I) -> Self
  where
    I: IntoIterator<Item = (K, V)>,
  {
    Self {
      inner: entries.into_iter().collect(),
    }
  }
}

impl<K, V> Serialize for Entries<K, V>
where
  K: Serialize,
  V: Serialize,
{
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    let mut state: S::SerializeMap = serializer.serialize_map(None)?;

    for (key, value) in &self.inner {
      state.serialize_entry(key, value)?;
    }

    state.end()
  }
}

// -----------------------------------------------------------------------------
// Object
// -----------------------------------------------------------------------------

pub(crate) struct Object {
  inner: Entries<&'static str, u8>,
}

impl Object {
  pub(crate) fn new<const N: usize>(keys: [&'static str; N]) -> Self {
    Self {
      inner: Entries::new(keys.into_iter().zip(0..)),
    }
  }
}

impl Serialize for Object {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    self.inner.serialize(serializer)
  }
}

// -----------------------------------------------------------------------------
// Shape
// -----------------------------------------------------------------------------

pub(crate) enum Shape<T> {
  UnitStruct,
  NewtypeStruct(T),
  TupleStruct(Vec<T>),
  Struct(Vec<Field<T>>),
  UnitVariant,
  NewtypeVariant(T),
  TupleVariant(Vec<T>),
  StructVariant(Vec<Field<T>>),
}

impl<T> Shape<T>
where
  T: Serialize,
{
  fn unit_struct<S>(serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_unit_struct("Shape")
  }

  fn newtype_struct<S>(serializer: S, value: &T) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_newtype_struct("Shape", value)
  }

  fn tuple_struct<S>(serializer: S, values: &[T]) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    let mut state: _ = serializer.serialize_tuple_struct("Shape", values.len())?;

    for value in values {
      state.serialize_field(value)?;
    }

    state.end()
  }

  fn struct_fields<S>(serializer: S, fields: &[Field<T>]) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    let mut state: _ = serializer.serialize_struct("Shape", fields.len())?;

    for (key, value) in fields {
      state.serialize_field(key, value)?;
    }

    state.end()
  }

  fn unit_variant<S>(serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_unit_variant("Shape", 0, "Unit")
  }

  fn newtype_variant<S>(serializer: S, value: &T) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_newtype_variant("Shape", 1, "Newtype", value)
  }

  fn tuple_variant<S>(serializer: S, values: &[T]) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    let mut state: _ = serializer.serialize_tuple_variant("Shape", 2, "Tuple", values.len())?;

    for value in values {
      state.serialize_field(value)?;
    }

    state.end()
  }

  fn struct_variant<S>(serializer: S, fields: &[Field<T>]) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    let mut state: _ = serializer.serialize_struct_variant("Shape", 3, "Struct", fields.len())?;

    for (key, value) in fields {
      state.serialize_field(key, value)?;
    }

    state.end()
  }
}

impl<T> Serialize for Shape<T>
where
  T: Serialize,
{
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    match self {
      Self::UnitStruct => Self::unit_struct(serializer),
      Self::NewtypeStruct(value) => Self::newtype_struct(serializer, value),
      Self::TupleStruct(values) => Self::tuple_struct(serializer, values),
      Self::Struct(fields) => Self::struct_fields(serializer, fields),
      Self::UnitVariant => Self::unit_variant(serializer),
      Self::NewtypeVariant(value) => Self::newtype_variant(serializer, value),
      Self::TupleVariant(values) => Self::tuple_variant(serializer, values),
      Self::StructVariant(fields) => Self::struct_variant(serializer, fields),
    }
  }
}

// -----------------------------------------------------------------------------
// Fail Writer
// -----------------------------------------------------------------------------

// Fails once `inner` bytes are written.
pub(crate) struct FailWriter {
  inner: usize,
}

impl FailWriter {
  pub(crate) const ERROR: &str = "write failed";

  pub(crate) const fn new(inner: usize) -> Self {
    Self { inner }
  }
}

impl Write for FailWriter {
  fn write(&mut self, buf: &[u8]) -> IoResult<usize> {
    if self.inner == 0 {
      return Err(Error::other(Self::ERROR));
    }

    let Some(rest) = self.inner.checked_sub(buf.len()) else {
      return Ok(mem::take(&mut self.inner));
    };

    self.inner = rest;

    Ok(buf.len())
  }

  fn flush(&mut self) -> IoResult<()> {
    Ok(())
  }
}
