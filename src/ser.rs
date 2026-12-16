use std::fmt::Display;

use serde::Serialize;
use serde::Serializer;
use serde::ser::SerializeMap;

use crate::utils;

macro_rules! forward {
  ($($name:ident($($arg:ident: $ty:ty),*);)*) => {
    $(
      #[inline]
      fn $name(self, $($arg: $ty),*) -> Result<Self::Ok, Self::Error> {
        self.inner.$name($($arg),*)
      }
    )*
  };
}

macro_rules! forward_float {
  ($($name:ident($ty:ty);)*) => {
    $(
      #[inline]
      fn $name(self, value: $ty) -> Result<Self::Ok, Self::Error> {
        if value.is_finite() {
          self.inner.$name(value)
        } else {
          Err(utils::ser_invalid_float())
        }
      }
    )*
  };
}

macro_rules! forward_compound {
  ($($name:ident($($arg:ident: $ty:ty),*) -> $assoc:ident;)*) => {
    $(
      #[inline]
      fn $name(self, $($arg: $ty),*) -> Result<Self::$assoc, Self::Error> {
        self.inner.$name($($arg),*).map(JcsSerializer::new)
      }
    )*
  };
}

macro_rules! forward_wrapped {
  ($($name:ident($($arg:ident: $ty:ty),*);)*) => {
    $(
      #[inline]
      fn $name<T>(self, $($arg: $ty,)* value: &T) -> Result<Self::Ok, Self::Error>
      where
        T: ::serde::Serialize + ?Sized,
      {
        self.inner.$name($($arg,)* &JcsValue::new(value))
      }
    )*
  };
}

macro_rules! forward_element {
  ($($trait:ident::$method:ident($($arg:ident: $ty:ty),*);)*) => {
    $(
      impl<S> ::serde::ser::$trait for JcsSerializer<S>
      where
        S: ::serde::ser::$trait,
      {
        type Ok = S::Ok;
        type Error = S::Error;

        #[inline]
        fn $method<T>(&mut self, $($arg: $ty,)* value: &T) -> Result<(), Self::Error>
        where
          T: ::serde::Serialize + ?Sized,
        {
          self.inner.$method($($arg,)* &JcsValue::new(value))
        }

        #[inline]
        fn end(self) -> Result<Self::Ok, Self::Error> {
          self.inner.end()
        }
      }
    )*
  };
}

// -----------------------------------------------------------------------------
// JCS Serializer
// -----------------------------------------------------------------------------

pub(crate) struct JcsSerializer<S> {
  inner: S,
}

impl<S> JcsSerializer<S> {
  #[inline]
  pub(crate) const fn new(inner: S) -> Self {
    Self { inner }
  }
}

impl<S> Serializer for JcsSerializer<S>
where
  S: Serializer,
{
  type Ok = S::Ok;
  type Error = S::Error;
  type SerializeSeq = JcsSerializer<S::SerializeSeq>;
  type SerializeTuple = JcsSerializer<S::SerializeTuple>;
  type SerializeTupleStruct = JcsSerializer<S::SerializeTupleStruct>;
  type SerializeTupleVariant = JcsSerializer<S::SerializeTupleVariant>;
  type SerializeMap = JcsSerializer<S::SerializeMap>;
  type SerializeStruct = JcsSerializer<S::SerializeStruct>;
  type SerializeStructVariant = JcsSerializer<S::SerializeStructVariant>;

  forward! {
    serialize_bool(value: bool);
    serialize_bytes(value: &[u8]);
    serialize_char(value: char);
    serialize_i8(value: i8);
    serialize_i16(value: i16);
    serialize_i32(value: i32);
    serialize_i64(value: i64);
    serialize_i128(value: i128);
    serialize_none();
    serialize_str(value: &str);
    serialize_u8(value: u8);
    serialize_u16(value: u16);
    serialize_u32(value: u32);
    serialize_u64(value: u64);
    serialize_u128(value: u128);
    serialize_unit();
    serialize_unit_struct(name: &'static str);
    serialize_unit_variant(name: &'static str, index: u32, variant: &'static str);
  }

  forward_float! {
    serialize_f32(f32);
    serialize_f64(f64);
  }

  forward_compound! {
    serialize_seq(len: Option<usize>) -> SerializeSeq;
    serialize_tuple(len: usize) -> SerializeTuple;
    serialize_tuple_struct(name: &'static str, len: usize) -> SerializeTupleStruct;
    serialize_tuple_variant(
      name: &'static str,
      index: u32,
      variant: &'static str,
      len: usize
    ) -> SerializeTupleVariant;
    serialize_map(len: Option<usize>) -> SerializeMap;
    serialize_struct(name: &'static str, len: usize) -> SerializeStruct;
    serialize_struct_variant(
      name: &'static str,
      index: u32,
      variant: &'static str,
      len: usize
    ) -> SerializeStructVariant;
  }

  forward_wrapped! {
    serialize_some();
    serialize_newtype_struct(name: &'static str);
    serialize_newtype_variant(name: &'static str, index: u32, variant: &'static str);
  }

  #[inline]
  fn collect_str<T>(self, value: &T) -> Result<Self::Ok, Self::Error>
  where
    T: Display + ?Sized,
  {
    self.inner.collect_str(value)
  }

  #[inline]
  fn is_human_readable(&self) -> bool {
    self.inner.is_human_readable()
  }
}

forward_element! {
  SerializeSeq::serialize_element();
  SerializeTuple::serialize_element();
  SerializeTupleStruct::serialize_field();
  SerializeTupleVariant::serialize_field();
  SerializeStruct::serialize_field(key: &'static str);
  SerializeStructVariant::serialize_field(key: &'static str);
}

impl<S> SerializeMap for JcsSerializer<S>
where
  S: SerializeMap,
{
  type Ok = S::Ok;
  type Error = S::Error;

  #[inline]
  fn serialize_key<T>(&mut self, key: &T) -> Result<(), Self::Error>
  where
    T: Serialize + ?Sized,
  {
    self.inner.serialize_key(key)
  }

  #[inline]
  fn serialize_value<T>(&mut self, value: &T) -> Result<(), Self::Error>
  where
    T: Serialize + ?Sized,
  {
    self.inner.serialize_value(&JcsValue::new(value))
  }

  #[inline]
  fn end(self) -> Result<Self::Ok, Self::Error> {
    self.inner.end()
  }
}

// -----------------------------------------------------------------------------
// JCS Value
// -----------------------------------------------------------------------------

struct JcsValue<'a, T>
where
  T: ?Sized,
{
  inner: &'a T,
}

impl<'a, T> JcsValue<'a, T>
where
  T: ?Sized,
{
  #[inline]
  const fn new(inner: &'a T) -> Self {
    Self { inner }
  }
}

impl<T> Serialize for JcsValue<'_, T>
where
  T: Serialize + ?Sized,
{
  #[inline]
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    self.inner.serialize(JcsSerializer::new(serializer))
  }
}
