//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Cell::CellIndexForHandle: cell handle index lookup

/// Finds the index of the stored cell addressed by `CellHandle`, preferring an
/// explicit `handle` match and falling back to treating the handle as a cell
/// index when no stored cell carries an explicit `handle`.
pub(in super::super) fn Fn(Cells:&[Value], CellHandle:&str) -> Option<usize> {

	if let Some(Position) = Cells.iter().position(|Cell| {
		Cell.get("handle")
			.and_then(|Handle| {
				Handle
					.as_u64()
					.map(|Number| Number.to_string())
					.or_else(|| Handle.as_str().map(str::to_string))
			})
			.map(|Handle| Handle == CellHandle)
			.unwrap_or(false)
	}) {
		return Some(Position);
	}

	CellHandle.parse::<usize>().ok().filter(|Index| *Index < Cells.len())
}

use serde_json::Value;
