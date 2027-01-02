//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::StringArrayOf: reads a JSON string array (for example a profile's `args`)
//!
//! Thin adapter over `Common::Terminal::Resolve::StringArrayOf`.

/// Reads a JSON string array (for example a profile's `args`).
pub(crate) fn Fn(Value: Option<&Value>) -> Vec<String> {
	Common::Terminal::Resolve::StringArrayOf(Value)
}

use serde_json::Value;
