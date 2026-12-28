//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Document::ShowTextDocument::ViewColumnOf: proto view-column mapping

/// Maps the proto `ViewColumn` enum to the 1-based workbench view column.
pub(super) fn Fn(Column:i32) -> Option<i64> {

	match Column {
		2..=10 => Some(i64::from(Column - 1)),

		_ => None,
	}
}
