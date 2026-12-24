//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingResolve::SourceWeight: rank a rule by source
//!

use serde_json::Value;

/// Ranks a resolved rule by its `source` tag: user 3, dynamic 2, extension 1,
/// other 0.
pub(super) fn Fn(Rule:&Value) -> u32 {
	match M!(Rule |> Key("source") |> Texted) {
		Some("user") => 3,

		Some(Source) if Source.starts_with("dynamic") => 2,

		Some(Source) if Source.starts_with("extension") => 1,

		_ => 0,
	}
}
