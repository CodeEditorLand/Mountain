//! # LibraryMountain::ProcessManagement::Sidecar::Kind: shared sidecar kind metadata
//!
//! ## Contract
//!
//! - `Kind::Cocoon` and `Kind::Grove` carry the supervisor `Name`, log tag, display
//!   label, image label and health poll interval.
//!
//! ## Limits
//!
//! - Product-neutral metadata only; no launch descriptors or operational state.

/// One supervised sidecar family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// Cocoon extension host (Node sidecar).
	Cocoon,

	/// Grove WASM extension host.
	Grove,
}

impl Kind {
	/// Stable supervisor name used by `Hosted::Platform::Process::Supervisor`.
	pub const fn Name(&self) -> &'static str {
		match self { Kind::Cocoon => "cocoon", Kind::Grove => "grove" }
	}

	/// Log tag passed to `dev_log!`.
	pub const fn Tag(&self) -> &'static str {
		match self { Kind::Cocoon => "cocoon", Kind::Grove => "grove" }
	}

	/// Display label used in historical health/shutdown/sweep log lines.
	pub const fn Label(&self) -> &'static str {
		match self { Kind::Cocoon => "Cocoon", Kind::Grove => "Grove" }
	}

	/// Image subject used in historical sweep warnings.
	pub const fn Image_Label(&self) -> &'static str {
		match self {
			Kind::Cocoon => "Node",

			Kind::Grove => "Grove",
		}
	}

	/// Health poll interval in seconds for this sidecar family.
	pub const fn Health_Interval_Seconds(&self) -> u64 {
		match self {
			Kind::Cocoon => 5,

			Kind::Grove => 10,
		}
	}
}
