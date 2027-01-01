//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetEnvironment: process environment map
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: snapshots `std::env::vars()` as a JSON
//!   object mapping variable names to values.
//! - `MUST` include variables merged into `std::env` by
//!   `EnhanceShellEnvironment` during boot.
//!
//! ## Limits
//!
//! - Reflects only this process's environment at call time.
//! - Does not add shell initialization variables itself.
//! - Never returns `Err`.

/// Returns the Mountain process environment as a JSON object.
pub async fn Fn() -> Result<Value, String> {

	let Environment:BBTreeMap<String, String> =
		Hosted::Environment::Read::Vars().into_iter().collect();

	Ok(json!(Environment))
}


use serde_json::{Value, json};

use bbtree::unsync::BBTreeMap;
