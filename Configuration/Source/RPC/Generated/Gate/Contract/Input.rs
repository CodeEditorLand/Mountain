//! # LibraryMountain::RPC::Generated::Gate::Contract::Input: evaluate input tables
//!
//! ## Contract
//!
//! - `Struct`: input tables for `Evaluate` (`Dispatch`, `Dispatch_Expected`,
//!   `Gaps`, `Surfaces`, `Silent`).
//!
//! ## Limits
//!
//! - Borrows the generated tables; holds no owned rows.

use crate::Generated::{
	Index::Surfaces::Row as Surface_Row,
	RPC::{Dispatch as Dispatch_Row, Gap},
};

/// Input tables for `Evaluate`.
pub struct ContractInputRow<'a> {
	/// Generated dispatch rows.
	pub Dispatch:&'a [Dispatch_Row],

	/// Expected dispatch row count.
	pub Dispatch_Expected:usize,

	/// Generated gap rows.
	pub Gaps:&'a [Gap],

	/// Generated surface rows.
	pub Surfaces:&'a [Surface_Row],

	/// Silent-null scan count.
	pub Silent:usize,
}
