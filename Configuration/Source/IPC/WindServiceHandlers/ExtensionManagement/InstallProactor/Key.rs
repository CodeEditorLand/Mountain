//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Key: logical single-flight key
//!
//! ## Contract
//!
//! - `FlightKey` is the logical identity used for single-flight and for the
//!   queue/active indexes: `Kind` plus normalized `Identifier`, `Version`,
//!   `TargetPlatform` and an `Options` fingerprint.
//! - `FlightKey::Gallery` lowercases the identifier and target platform and
//!   trims every segment; an empty version means "latest" and an empty target
//!   platform means "host" (matching the gallery download contract).
//! - `FlightKey::Local` keys a local `.vsix` install by its path text with
//!   `Kind::Install` and `Options = "local"`; it can never collide with a
//!   gallery identifier, which must contain a dot and no path separator.
//! - `Options_Fingerprint` folds every version-selection option that can change
//!   which VSIX is resolved, so two requests with different
//!   compatibility/pre-release constraints never coalesce onto one flight.
//!
//! ## Limits
//!
//! - Keys are in-process only. Two different spellings of the same local path
//!   (case or relative segments on Windows) are different keys; gallery
//!   identifiers and versions are compared case-insensitively for the
//!   identifier and exactly for the version text.
//! - A download flight and an install flight for the same gallery identifier
//!   are separate keys (`Kind` is part of the key): the install's prepare stage
//!   downloads the VSIX itself, so duplicates of each kind coalesce
//!   independently.

use std::fmt;

use crate::ExtensionManagement::Gallery::Options::Query_Options;

/// Which operation a flight performs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
	/// Resolve, download, digest-verify and cache one gallery VSIX.
	Download,

	/// Resolve, download/verify, install and commit one extension.
	Install,
}

impl Kind {
	/// Stable lowercase label for snapshots and ledgers.
	pub fn as_str(&self) -> &'static str {
		match self {
			Self::Download => "download",

			Self::Install => "install",
		}
	}
}

/// Logical single-flight key of one install or download flight.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FlightKey {
	/// Operation kind.
	pub kind: Kind,

	/// Lowercased `publisher.name` for gallery flights, or the local VSIX path
	/// text for `Kind::Install` local flights.
	pub identifier: String,

	/// Requested version text (`""` = latest).
	pub version: String,

	/// Lowercased target platform (`""` = host).
	pub target_platform: String,

	/// Version-selection option fingerprint, or `"local"`.
	pub options: String,
}

impl FlightKey {
	/// Build a normalized gallery key.
	pub fn Gallery(
		kind: Kind,

		identifier: &str,

		version: &str,

		target_platform: &str,

		options: &str,
	) -> Self {
		Self {
			kind,

			identifier: identifier.trim().to_ascii_lowercase(),

			version: version.trim().to_string(),

			target_platform: target_platform.trim().to_ascii_lowercase(),

			options: options.to_string(),
		}
	}

	/// Build the key of a local `.vsix` install.
	pub fn Local(vsix_path: &str) -> Self {
		Self {
			kind: Kind::Install,

			identifier: vsix_path.to_string(),

			version: String::new(),

			target_platform: String::new(),

			options: String::from("local"),
		}
	}

	/// Whether this key addresses a local `.vsix` install.
	pub fn Is_Local(&self) -> bool {
		self.kind == Kind::Install && self.options == "local"
	}
}

impl fmt::Display for FlightKey {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(
			formatter,
			"{}:{}@{}",
			self.kind.as_str(),
			self.identifier,
			match self.version.is_empty() {
				true => "latest",

				false => self.version.as_str(),
			}
		)
	}
}

/// Fold every version-selection option that can change the resolved VSIX.
pub fn Options_Fingerprint(
	options: &Query_Options::OptionsQuery_Options,
) -> String {
	format!(
		"pv={};pd={};pre={};compat={}",
		options.ProductVersion,
		options.ProductDate.as_deref().unwrap_or(""),
		options.IncludePreRelease,
		options.Compatible
	)
}
