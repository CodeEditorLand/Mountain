//! # WindowDialogs::Document::ShowTextDocument::ViewColumnFromPosition: 0-based position mapping

/// Maps the ext-host 0-based `EditorGroupColumn` to Mountain's 1-based view
/// column (`-2` = `Beside`, `-1` = active group).
pub(super) fn Fn(Position:i64) -> Option<i64> {

	if Position >= 0 {
		Some(Position + 1)
	} else if Position == -2 {
		Some(-2)
	} else {
		None
	}
}
