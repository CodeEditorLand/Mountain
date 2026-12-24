//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Number::ArgI64: coercer
//!

/// Returns the signed integer at `n`, or `0`.
pub fn Fn(args:&[Value], n:usize) -> i64 { M!(Int(args, n, 0)) }

use serde_json::Value;
