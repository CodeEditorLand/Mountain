//! # LibraryMountain::RPC::Generated::Gate::Contract::Input: evaluate input tables
//!
//! ## Contract
//!
//! - `Struct`: input tables for `Evaluate` (`Dispatch`, `Dispatch_Expected`,
//!   `Gaps`, `Surfaces`, `Classified`, `Silent`).
//!
//! ## Limits
//!
//! - Borrows the generated tables; holds no owned rows.

use bbtree::unsync::BBTreeSet;
use crate::Generated::{
	Index::Surfaces::Row as Surface_Row,
	RPC::{Dispatch as Dispatch_Row, Gap},
};

/// Input tables for `Evaluate`.
pub struct Struct<'a> {
	/// Generated dispatch rows.
	pub Dispatch:&'a [Dispatch_Row],

	/// Expected dispatch row count.
	pub Dispatch_Expected:usize,

	/// Generated gap rows.
	pub Gaps:&'a [Gap],

	/// Generated surface rows.
	pub Surfaces:&'a [Surface_Row],

	/// Explicitly classified surface names.
	pub Classified:&'a BBTreeSet<String>,

	/// Silent-null scan count.
	pub Silent:usize,
}
