//! # LibraryMountain::RPC::Generated::Gate::Scanning::Scan_Tree: silent-null tree scan
//!
//! ## Contract
//!
//! - `Fn(Source) -> Result<Store::Foundation::Discard::Scan::DiscardScan, String>`:
//!   sums `Store::Foundation::Discard::Scan_Source::Fn` over every `*.rs` under
//!   `Source` in sorted path order.
//! - Refuses an unreadable file or malformed Rust source with
//!   `mountain_route: <path>: ...`.

use std::path::Path;

/// Sums the silent-null scan over every `*.rs` under `Source`.
pub(crate) fn Fn(
	Source:&Path,
) -> Result<Store::Foundation::Discard::Scan::DiscardScan, String> {
	let mut Files = Vec::new();

	super::Rust_Files::Fn(Source, &mut Files);

	Files.sort();

	let mut Total = Store::Foundation::Discard::Scan::DiscardScan::default();

	for Path in Files.iter() {
		let Text = std::fs::read_to_string(Path).map_err(|Error| {
			format!("mountain_route: {}: {Error}", Path.display())
		})?;

		let Scan =
			Store::Foundation::Discard::Scan_Source::Fn(&Text).map_err(|Error| {
				format!("mountain_route: {}: {Error}", Path.display())
			})?;

		Total.Silent += Scan.Silent;

		Total.Typed += Scan.Typed;
	}

	Ok(Total)
}
