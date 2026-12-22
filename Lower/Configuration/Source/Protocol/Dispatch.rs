//! # Protocol::Dispatch: the channels Mountain's IPC table actually matches
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: parses
//!   `DispatchMatch.rs` through `Track::Read`, visits every match, keeps the
//!   `namespace:name` literal patterns, and returns the set from the match with
//!   the most such patterns.
//! - `MUST` choose the largest match by literal-pattern count; the caller can
//!   compare its size with `Protocol::Channel::Scanned`.
//! - Refuses an unreadable or unparseable file (`Track::Read` `Result`) and no
//!   channel-shaped literal arm (mechanism: `match` on the empty set).
//!
//! ## Limits
//!
//! - Only `namespace:name` shapes without spaces are kept; other patterns are
//!   ignored.
//! - Does not validate the chosen match against Common's channel table and does
//!   not prove which match is the dispatch beyond its size.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

/// The dispatch table, relative to Mountain's root.
pub const SOURCE:&str =
	"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs";

/// The channels the dispatch match arms name.
///
/// # Errors
///
/// Returns the error from `Track::Read` when the file cannot be read or
/// parsed, or a message when no match with literal arms is found.
pub fn Fn(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {

	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let mut Found = Collector { Names:BBTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Found, &Parsed);

	match Found.Names.is_empty() {
		true => Err(vec![format!("`{SOURCE}` has no match with literal arms")]),

		false => Ok(Found.Names),
	}
}

/// The largest set of literal patterns one match declares.
struct Collector {

	/// Channel-shaped literal patterns from the largest match seen.
	Names:BBTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {

	fn visit_expr_match(&mut self, Node:&'ast syn::ExprMatch) {
		let mut Names:BBTreeSet<String> = BBTreeSet::new();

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
