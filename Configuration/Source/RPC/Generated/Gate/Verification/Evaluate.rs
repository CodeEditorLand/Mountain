//! # LibraryMountain::RPC::Generated::Gate::Verification::Evaluate: evaluate the route gate
//!
//! ## Contract
//!
//! - `Fn(Input, Lookup) -> Summary`: counts every dispatch row that resolves,
//!   checks the three explicit gap shapes, counts every `Provider:
//!   "Passthrough"` row against the Water route partition, and records the
//!   silent-null scan.
//! - Refuses nothing: returns the `Summary` with every count and failing row.

use super::super::Contract::{
	ExpectedGaps::Const as EXPECTED_GAPS,
	Input::Struct as Input,
	Lookup::Trait as Lookup,
	Summary,
};

/// Evaluates the route gate over `Input` using `Lookup`.
pub fn Fn<L:Lookup>(Input:&Input, Lookup:&L) -> Summary::Struct {
	let mut Summary =
		Summary::Struct { Gap_Expected:EXPECTED_GAPS.len(), ..Default::default() };

	for Row in Input.Dispatch {
		Summary.Dispatch_Total += 1;

		if Lookup.Resolves_Dispatch(Row) {
			Summary.Dispatch_Resolved += 1;
		} else {
			Summary
				.Dispatch_Unresolved
				.push(format!("{}/{}", Row.Shape, Row.Method));
		}
	}

	if Input.Dispatch_Expected != Summary.Dispatch_Total {
		Summary.Dispatch_Unresolved.push(format!(
			"count {} != {}",
			Summary.Dispatch_Total, Input.Dispatch_Expected
		));
	}

	Summary.Gap_Total = Input.Gaps.len();

	for (Surface, Shape) in EXPECTED_GAPS {
		let Found = Input.Gaps.iter().find(|Row| {
			Row.Surface == Surface
				&& Row.Shape == Shape
				&& !Row.Reason.is_empty()
		});

		match Found {
			Some(Row) if Lookup.Resolves_Gap(Row) => {},

			_ => Summary.Gap_Missing.push(Surface.to_string()),
		}
	}

	for Row in Input.Surfaces {
		if Row.Provider != "Passthrough" {
			continue;
		}

		Summary.Passthrough_Total += 1;

		if Input.Classified.contains(Row.Surface) {
			Summary.Passthrough_Classified += 1;
		} else {
			Summary.Passthrough_Unclassified.push(Row.Surface.to_string());
		}
	}

	Summary.Silent = Input.Silent;

	Summary
}
