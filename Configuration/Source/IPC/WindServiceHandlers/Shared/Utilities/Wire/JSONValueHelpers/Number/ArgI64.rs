//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Number::ArgI64: coercer
//!

use serde_json::Value;

/// Returns the signed integer at `n`, or `0`.
pub fn Fn(args:&[Value], n:usize) -> i64 { M!(Int(args, n, 0)) }
