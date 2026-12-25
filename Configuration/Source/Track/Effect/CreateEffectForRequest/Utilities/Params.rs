//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params: extractors
//!
//! ## Contract
//!
//! - `Text::StrAt::Fn(&Value, usize) -> &str`, `Text::StringAt::Fn(&Value,
//!   usize) -> String` and `Text::StringAtOr::Fn(&Value, usize, &str) ->
//!   String`: positional string extractors with `""` or the supplied default
//!   fallback.
//! - `Value::ValAt::Fn(&Value, usize) -> Value` and `Value::ObjVal::Fn(&Value,
//!   &str) -> Value`: positional or object-field clone with `Null` fallback.
//! - `Number::U64At::Fn`, `Number::U64AtOr::Fn`, `Number::I64At::Fn`,
//!   `Number::I64AtOr::Fn`: positional integer extractors with `0` or the
//!   supplied default fallback.
//! - `Flag::BoolAt::Fn` / `Flag::BoolAtTrue::Fn`: positional boolean extractors
//!   with `false` / `true` fallback.
//! - `Object::ObjStr::Fn`, `Object::ObjBool::Fn`, `Object::ObjF64::Fn`:
//!   object-field extractors with `""`, `false` or `None` fallback.
//! - `Object::StrObjOrPos::Fn(&Value, &str, usize) -> &str`: reads an object
//!   key when the input is an object, otherwise the positional index.
//! - `Shape::ArrayUnwrap::Fn`, `Shape::URIFromParams::Fn`,
//!   `Shape::EnsureArray::Fn`: shape adapters for array-or-bare parameters.
//! - `Shape::StripFileURI::Fn(&str) -> PathBuf`: converts a `file://` URI (or
//!   bare path) to a native path through `URL::to_file_path`, so percent
//!   escapes and the Windows `/C:/...` drive form become a filesystem path.
//! - Refuses to fail on a missing or mistyped value: every extractor returns
//!   its documented default (mechanism: `Option`/`Or`).
//!
//! ## Limits
//!
//! - Does not distinguish a missing value from an empty string, zero, `false`
//!   or `None`.
//! - Does not coerce between shapes except where `StrObjOrPos`, `ArrayUnwrap`,
//!   `URIFromParams` and `EnsureArray` say so.
//!
//! Cohesive mechanism: the extractors form one parameter vocabulary read by
//! `CreateEffectForRequest` handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Positional string extractors.
pub mod Text;

/// Positional integer extractors.
pub mod Number;

/// Positional boolean extractors.
pub mod Flag;

/// Positional value extractor.
pub mod Value;

/// Object-field extractors.
pub mod Object;

/// Shape adapters and URI-to-path conversion.
pub mod Shape;
