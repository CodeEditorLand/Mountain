//! # LibraryMountain::Test::FeatureGates::Support::UNWIRED_ALLOWLIST: shared test helper

/// Declared features that are legitimate without a `cfg(feature = ...)` gate
/// under `Configuration/Source`.
///
/// - `ReactorBackend`: umbrella feature; it only enables the other `Reactor*`
///   features and gates no code directly. A test may still assert under
///   `#[cfg(feature = "ReactorBackend")]`, so it is exempt from the stale-entry
///   check via `UMBRELLA_ALLOWLIST` below.
/// - `ReactorBuild`: build-script-only gate; referenced by
///   `Configuration/Build.rs`, `Configuration/Build/Scripts.rs` and
///   `Configuration/Build/Transpile.rs`, which the Source scan does not read.
///
/// `ReactorCapabilities` is intentionally absent: it must be genuinely wired
/// (it is gated in `IPC/CommandRuntime/Slice.rs` behind `ReactorCommands`) and
/// must never be allowlisted to hide an unwired feature.
pub const Const: &[&str] = &["ReactorBackend", "ReactorBuild"];

/// Allowlisted features that may legitimately appear in `cfg(feature = ...)`
/// sites (for example umbrella-wide test assertions) without being removed
/// from `UNWIRED_ALLOWLIST`.
pub const UMBRELLA_ALLOWLIST: &[&str] = &["ReactorBackend"];

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMountain::Generated_Transport;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
};
