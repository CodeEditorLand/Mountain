//! # LibraryMountain::Route::Record: a resolved route record

/// A resolved route record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteRecordRow {
	/// Preset name (e.g. `Sidecar`, `Server`, `Static`, `IPC`).
	pub Route: String,

	/// Shell dimension.
	pub Shell: Shell::Enum::DimensionShell,

	/// Workbench dimension.
	pub Workbench: Workbench::Enum::DimensionWorkbench,

	/// Extension-host dimension.
	pub ExtensionHost: ExtensionHost::Enum::DimensionExtensionHost,

	/// Renderer transport dimension.
	pub Transport: Transport::Enum::DimensionTransportEnum,

	/// Compile flavours (Rest/Sky build products).
	pub Compile: Vec<String>,
}

use super::Dimension::{ExtensionHost, Shell, Transport, Workbench};
