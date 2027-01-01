//! # LibraryMountain::RPC::Generated::Gate::Reporting::Report: build the route-gate summary
//!
//! ## Contract
//!
//! - `Fn(MountainRoot) -> Result<Summary, String>`: builds the input from the
//!   compiled `Generated::RPC` table and the canonical `SurfaceDescriptor`
//!   `Surface` family rows (`Surface::Projection::Surfaces::Rows`), scans every
//!   `*.rs` under `Configuration/Source`, and evaluates the gate.
//!
//! ## Limits
//!
//! - Only compiled with `Surface_Generated`; the module is absent otherwise.

use std::path::Path;

use crate::Generated::{
	RPC::{DISPATCH, DISPATCH_COUNT, GAPS, GAP_COUNT},
};

use super::super::{
	Contract::{ExpectedDispatch, ExpectedGaps, Input, Summary},
	Scanning::Scan_Tree,
	Verification::{Evaluate, Generated_Lookup},
};

/// Builds the route-gate summary from the compiled generated artifacts.
///
/// # Errors
///
/// Returns an error when a source file under `Configuration/Source` is
/// unreadable or `Store::Foundation::Discard::Scan_Source::Fn` refuses it.
pub fn Fn(MountainRoot:&Path) -> Result<Summary::ContractSummaryRow, String> {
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

	let Scan = Scan_Tree::Fn(&Configuration.join("Source"))?;

	let Surfaces = crate::Surface::Projection::Surfaces::Rows();

	let Input = Input::ContractInputRow {
		Dispatch:DISPATCH,

		Dispatch_Expected:ExpectedDispatch::Const,

		Gaps:GAPS,

		Surfaces,

		Silent:Scan.Silent,
	};

	Ok(Evaluate::Fn(&Input, &Generated_Lookup::VerificationGenerated_Lookup))
}
