//! # LibraryMountain::RPC::Generated::Gate::Contract::Summary: route-gate report
//!
//! ## Contract
//!
//! - `Struct`: route-gate report counts and failing rows; `Passed::Fn` reports
//!   whether every route-gate condition holds and `Detail::Fn` renders the
//!   deterministic one-line count summary.
//!
//! ## Limits
//!
//! - Holds counts and failing rows only; `Evaluate` owns the decision.

/// Route-gate report counts and failing rows.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	/// Number of generated dispatch rows inspected.
	pub Dispatch_Total:usize,

	/// Number of dispatch rows that resolved through every lookup path.
	pub Dispatch_Resolved:usize,

	/// Dispatch rows that failed resolution (`Shape/Method`).
	pub Dispatch_Unresolved:Vec<String>,

	/// Number of generated gap rows inspected.
	pub Gap_Total:usize,

	/// Number of expected explicit gap shapes.
	pub Gap_Expected:usize,

	/// Expected gap shapes with no explicit gap row.
	pub Gap_Missing:Vec<String>,

	/// Number of `Provider: "Passthrough"` rows in
	/// `Generated/Surface/Surfaces.rs`.
	pub Passthrough_Total:usize,

	/// Number of `Passthrough` rows classified in the ledger.
	pub Passthrough_Classified:usize,

	/// `Passthrough` rows missing a ledger classification.
	pub Passthrough_Unclassified:Vec<String>,

	/// Raw `Ok(Value::Null)` / `Ok(json!(null))` count in `DispatchMatch.rs`.
	pub Silent:usize,
}

pub mod Passed;

pub mod Detail;
