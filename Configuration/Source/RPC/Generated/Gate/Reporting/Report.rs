//! # LibraryMountain::RPC::Generated::Gate::Reporting::Report: build the route-gate summary
//!
//! ## Contract
//!
//! - `Fn(MountainRoot, WaterDir) -> Result<Summary, String>`: builds the input
//!   from the compiled `Generated::RPC` and `Generated::Index::Surfaces`
//!   tables, reads the Water route partition, scans every `*.rs` under
//!   `Configuration/Source`, and evaluates the gate.
//!
//! ## Limits
//!
//! - Only compiled with `Surface_Generated`; the module is absent otherwise.

use std::path::Path;

use crate::Generated::{
	Index::Surfaces::SURFACES,
	RPC::{DISPATCH, DISPATCH_COUNT, GAPS, GAP_COUNT},
};

use super::super::{
	Contract::{ExpectedDispatch, ExpectedGaps, Input, Summary},
	Scanning::{Route_Classified, Scan_Tree},
	Verification::{Evaluate, Generated_Lookup},
};

/// Builds the route-gate summary from the compiled generated artifacts.
///
/// # Errors
///
/// Returns an error when the Water route partition is missing or malformed, a
/// source file under `Configuration/Source` is unreadable, or
/// `Store::Foundation::Discard::Scan_Source::Fn` refuses it.
pub fn Fn(
	MountainRoot:&Path,
	WaterDir:&Path,
) -> Result<Summary::Struct, String> {
	let Configuration = MountainRoot.join("Configuration");

	if DISPATCH_COUNT != DISPATCH.len() {
		return Err(format!(
			"mountain_route: DISPATCH_COUNT {} != rows {}",
			DISPATCH_COUNT,
			DISPATCH.len()
		));
	}

	if GAP_COUNT != GAPS.len() {
		return Err(format!(
			"mountain_route: GAP_COUNT {} != rows {}",
			GAP_COUNT,
			GAPS.len()
		));
	}

	let Classified = Route_Classified::Fn(WaterDir)?;

	let Scan = Scan_Tree::Fn(&Configuration.join("Source"))?;

	let Input = Input::Struct {
		Dispatch:DISPATCH,

		Dispatch_Expected:ExpectedDispatch::Const,

		Gaps:GAPS,

		Surfaces:SURFACES,

		Classified:&Classified,

		Silent:Scan.Silent,
	};

	Ok(Evaluate::Fn(&Input, &Generated_Lookup::Struct))
}
