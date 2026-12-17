//! # Protocol::Dispatch: the channels Mountain's IPC table actually matches
//!
//! ## What this is
//!
//! The string patterns of the largest `match` in the IPC dispatch table, read
//! from syntax rather than from a text scan.
//!
//! ## Why it exists
//!
//! A lexical scan of the dispatch file reports every quoted `namespace:name`,
//! including strings in comments and error messages, so its difference against
//! Common's channel table is a candidate set. Reading the arms of the dispatch
//! match is what turns that into a fact - and the two counts differing is
//! itself the evidence that the scan was over-reporting.
//!
//! ## What it refuses
//!
//! - A guess about which match is the dispatch: the largest by literal-pattern
//!   count is taken, and the caller can compare its size against the lexical
//!   scan to see whether the choice was plausible.
//! - A non-channel pattern: only `namespace:name` shapes are kept.
//! - A silent empty answer: no match with literal arms is an error.

use std::{collections::BTreeSet, path::Path};

/// The dispatch table, relative to Mountain's root.
pub const SOURCE:&str =
	"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs";

/// The channels the dispatch match arms name.
pub fn Fn(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {

	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let mut Found = Collector { Names:BTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Found, &Parsed);

	match Found.Names.is_empty() {
		true => Err(vec![format!("`{SOURCE}` has no match with literal arms")]),

		false => Ok(Found.Names),
	}
}

/// The largest set of literal patterns one match declares.
struct Collector {

	Names:BTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {

	fn visit_expr_match(&mut self, Node:&'ast syn::ExprMatch) {
		let mut Names:BTreeSet<String> = BTreeSet::new();

		for Arm in &Node.arms {
			for Each in crate::Track::Patterns::Fn(&Arm.pat) {
				match Each.contains(':') && !Each.contains(' ') {
					true => {
						Names.insert(Each);
					},

					false => {},
				}
			}
		}

		match Names.len() > self.Names.len() {
			true => self.Names = Names,

			false => {},
		}

		syn::visit::visit_expr_match(self, Node);
	}
}
