//! A stand-in for type checks only: single values keep their value, everything else is Null.
use std::collections::BTreeMap;
#[derive(Debug, Clone, PartialEq)] pub enum Value { Null, Bool(bool), Number(f64), String(String), Array(Vec<Value>), Object(Map<String, Value>) }
#[derive(Debug, Clone, PartialEq, Default)] pub struct Map<K: Ord, V>(pub BTreeMap<K, V>);
impl Map<String, Value> { pub fn new() -> Self { Self(BTreeMap::new()) } pub fn insert(&mut self, k: String, v: Value) -> Option<Value> { self.0.insert(k, v) } pub fn get(&self, k: &str) -> Option<&Value> { self.0.get(k) } pub fn iter(&self) -> std::collections::btree_map::Iter<'_, String, Value> { self.0.iter() } }
impl Value { pub fn as_str(&self) -> Option<&str> { if let Self::String(s) = self { Some(s) } else { None } } pub fn as_f64(&self) -> Option<f64> { if let Self::Number(s) = self { Some(*s) } else { None } } pub fn as_array(&self) -> Option<&Vec<Value>> { if let Self::Array(s) = self { Some(s) } else { None } } }
macro_rules! num { ($($t:ty),*) => { $(impl From<$t> for Value { fn from(v: $t) -> Self { Self::Number(v as f64) } })* } } num!(f32, f64, i32, u32, usize, u8, i64, u64);
impl From<bool> for Value { fn from(v: bool) -> Self { Self::Bool(v) } } impl From<&str> for Value { fn from(v: &str) -> Self { Self::String(v.into()) } } impl From<String> for Value { fn from(v: String) -> Self { Self::String(v) } } impl From<&String> for Value { fn from(v: &String) -> Self { Self::String(v.clone()) } }
impl<T: Into<Value> + Copy, const N: usize> From<[T; N]> for Value { fn from(v: [T; N]) -> Self { Self::Array(v.iter().map(|x| (*x).into()).collect()) } }
impl From<Map<String, Value>> for Value { fn from(v: Map<String, Value>) -> Self { Self::Object(v) } }
impl std::ops::Index<&str> for Value { type Output = Value; fn index(&self, _: &str) -> &Value { &Value::Null } }
impl<T: Into<Value> + Copy, const N: usize> From<&[T; N]> for Value { fn from(v: &[T; N]) -> Self { Self::from(*v) } }
impl Value { pub fn as_object_mut(&mut self) -> Option<&mut Map<String, Value>> { if let Self::Object(m) = self { Some(m) } else { None } } pub fn as_object(&self) -> Option<&Map<String, Value>> { if let Self::Object(m) = self { Some(m) } else { None } } }
impl Extend<(String, Value)> for Map<String, Value> { fn extend<I: IntoIterator<Item = (String, Value)>>(&mut self, i: I) { self.0.extend(i) } }
impl IntoIterator for Map<String, Value> { type Item = (String, Value); type IntoIter = std::collections::btree_map::IntoIter<String, Value>; fn into_iter(self) -> Self::IntoIter { self.0.into_iter() } }
#[macro_export] macro_rules! json { ({ $($t:tt)* }) => { $crate::Value::Null }; ([ $($t:tt)* ]) => { $crate::Value::Null }; ($e:expr) => { $crate::Value::from($e) }; }
impl<'a> IntoIterator for &'a Map<String, Value> { type Item = (&'a String, &'a Value); type IntoIter = std::collections::btree_map::Iter<'a, String, Value>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } }
