//! # LibraryMountain::ExtensionManagement::Gallery::Options::Query_Options: Query_Options

/// Version-selection options for gallery search, query and download.
#[derive(Clone, Debug)]
pub struct OptionsQuery_Options {
	/// Product version used to evaluate `engines.vscode` when `Compatible` is
	/// set (for example `"1.96.0"`).
	pub ProductVersion: String,

	/// Product build date (`2024-01-01T00:00:00Z`) for engine ranges carrying
	/// a `notBefore` suffix; `None` skips the date check.
	pub ProductDate: Option<String>,

	/// Whether pre-release versions may be selected. Defaults to `true` so
	/// callers that do not pass options keep the legacy latest-version
	/// behaviour.
	pub IncludePreRelease: bool,

	/// Whether `engines.vscode` must accept `ProductVersion`.
	pub Compatible: bool,

	/// Extension identifiers excluded from search results
	/// (`IQueryOptions.exclude`).
	pub Exclude: Vec<String>,

	/// Telemetry/request source of the gallery call (`IQueryOptions.source`);
	/// carried for diagnostics, not a search filter.
	pub Source: String,

	/// Whether a VSIX download verifies a registry-published signature
	/// archive. Defaults to `true`; `verifySignature: false` or
	/// `donotVerifySignature: true` in the options turns it off.
	pub VerifySignature: bool,
}

pub mod ImplDefault;

pub mod Filters_Compatibility;

pub mod Filters_PreRelease;

pub mod Active;

pub mod From_Object;

pub mod From_Args;

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};
