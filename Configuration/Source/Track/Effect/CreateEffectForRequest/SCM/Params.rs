//! # CreateEffectForRequest::SCM::Params: SCM parameter readers
//!
//! ## Contract
//!
//! - `HandleParamOf::Fn(&Value, &str, usize) -> u32`: reads a numeric handle
//!   from an object field or a positional slot.
//! - `StringParamOf::Fn(&Value, &str, usize) -> String`: reads a string value
//!   from an object field or a positional slot.
//! - `OptionalHandleParamOf::Fn(&Value, &str, usize) -> Option<u32>`: reads an
//!   optional numeric handle (`null`/absent clears the selection).
//! - `BoolParamOf::Fn(&Value, &str, usize) -> bool`: reads a boolean flag from
//!   an object field or a positional slot.
//!
//! ## Limits
//!
//! - Named object fields take precedence over positional slots.

/// Numeric handle reader.
pub mod HandleParamOf;

/// String value reader.
pub mod StringParamOf;

/// Optional numeric handle reader.
pub mod OptionalHandleParamOf;

/// Boolean flag reader.
pub mod BoolParamOf;
