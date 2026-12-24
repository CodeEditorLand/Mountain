//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::Number::ArgF64: coercer
//!

/// Returns the float at `n`, or `0.0`.
pub fn Fn(args:&[Value], n:usize) -> f64 { M!(Float(args, n, 0.0)) }

use serde_json::Value;
