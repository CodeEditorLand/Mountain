//! # LibraryMountain::RPC::Generated::Gate::Contract::Input: evaluate input tables
//!
//! ## Contract
//!
//! - `Struct`: input tables for `Evaluate` (`Dispatch`, `Dispatch_Expected`,
//!   `Gaps`, `Surfaces`, `Silent`); `Surfaces` borrows the canonical
//!   `Common::Notice::SurfaceDescriptor` `Surface` family rows.
//!
//! ## Limits
//!
//! - Borrows the generated tables; holds no owned rows.

use crate::Generated::{
	RPC::{Dispatch as Dispatch_Row, Gap},
};

use Common::Notice::SurfaceDescriptor as Surface_Row;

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
