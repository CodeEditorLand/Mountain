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
#[path = "Params/HandleParamOf.rs"]
pub mod HandleParamOf;

/// String value reader.
#[path = "Params/StringParamOf.rs"]
pub mod StringParamOf;

/// Optional numeric handle reader.
#[path = "Params/OptionalHandleParamOf.rs"]
pub mod OptionalHandleParamOf;

/// Boolean flag reader.
#[path = "Params/BoolParamOf.rs"]
pub mod BoolParamOf;
