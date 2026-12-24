//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry: BreakpointEntry

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;

/// A single breakpoint stored in Mountain's debug state. Mirrors the
/// shape VS Code's `debug:addBreakpoints` IPC argument carries.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Opaque identifier assigned by VS Code (a UUID string).
	pub id:String,

	/// Breakpoint kind: `"source"`, `"function"`, `"data"`, etc.
	#[serde(default)]
	pub kind:String,

	/// Source URI string (present for source breakpoints).
	#[serde(default)]
	pub uri:String,

	/// 1-based line number (present for source breakpoints).
	#[serde(default)]
	pub line:u64,

	/// 1-based column (optional, source breakpoints).
	#[serde(default)]
	pub column:Option<u64>,

	/// Whether the breakpoint is currently enabled.
	#[serde(default = "super::DefaultTrue::Fn")]
	pub enabled:bool,

	/// Raw JSON value of the full breakpoint payload, preserved so
	/// `debug:getBreakpoints` can round-trip the original shape.
	#[serde(skip)]
	pub raw:serde_json::Value,
}
