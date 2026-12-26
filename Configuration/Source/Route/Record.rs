//! # LibraryMountain::Route::Record: a resolved route record

/// A resolved route record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {

	/// Preset name (e.g. `Sidecar`, `Server`, `Static`, `IPC`).
	pub Route:String,

	/// Shell dimension.
	pub Shell:Shell::Enum::Enum,

	/// Workbench dimension.
	pub Workbench:Workbench::Enum::Enum,

	/// Extension-host dimension.
	pub ExtensionHost:ExtensionHost::Enum::Enum,

	/// Renderer transport dimension.
	pub Transport:Transport::Enum::Enum,

	/// Compile flavours (Rest/Sky build products).
	pub Compile:Vec<String>,
}

use super::Dimension::{ExtensionHost, Shell, Transport, Workbench};
