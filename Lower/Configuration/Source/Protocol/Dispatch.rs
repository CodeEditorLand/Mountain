//! # Protocol::Dispatch: the channels Mountain's IPC table actually matches
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: parses
//!   `DispatchMatch.rs` through `Track::Read`, visits every match and every
//!   `Compositional::Trigger!`/`Compositional::Lookup!` macro token group,
//!   keeps the `namespace:name` literal arm patterns, and returns the set from
//!   the table with the most such patterns.
//! - `MUST` choose the largest table by literal-pattern count; a tie keeps the
//!   first table in source order. The caller can compare its size with
//!   `Protocol::Channel::Scanned`.
//! - Refuses an unreadable or unparseable file (`Track::Read` `Result`) and no
//!   channel-shaped literal arm (mechanism: `match` on the empty set).
//!
//! ## Limits
//!
//! - Only `namespace:name` shapes without spaces are kept; other patterns are
//!   ignored. Prefix guards (`command.starts_with("terminal:")`) are not
//!   extracted, only exact literal arm patterns.
//! - Macro rows are read only from `Compositional::Trigger!`/`Lookup!`
//!   invocations; a dispatch table outside those macros is read only where
//!   `syn` sees a real `match`.
//! - Does not validate the chosen match against Common's channel table and does
//!   not prove which match is the dispatch beyond its size.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

/// The dispatch table, relative to Mountain's root.
pub const SOURCE:&str =
	"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs";

/// The channels the dispatch table arms name.
///
/// # Errors
///
/// Returns the error from `Track::Read` when the file cannot be read or
/// parsed, or a message when no dispatch table with literal arms is found.
pub fn Fn(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let mut Found = Collector { Names:BBTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Found, &Parsed);

	match Found.Names.is_empty() {
		true => Err(vec![format!("`{SOURCE}` has no dispatch table with literal arms")]),

		false => Ok(Found.Names),
	}
}

/// The largest set of literal patterns one dispatch table declares.
struct Collector {
	/// Channel-shaped literal patterns from the largest table seen.
	Names:BBTreeSet<String>,
}

impl Collector {
	/// Keep `Names` when it is larger than the set already recorded.
	fn Record(&mut self, Names:BBTreeSet<String>) {
		match Names.len() > self.Names.len() {
			true => self.Names = Names,

			false => {},
		}
	}
}

impl<'ast> syn::visit::Visit<'ast> for Collector {
	fn visit_expr_match(&mut self, Node:&'ast syn::ExprMatch) {
		let mut Names:BBTreeSet<String> = BBTreeSet::new();

		for Arm in &Node.arms {
			ChannelNames(&Arm.pat, &mut Names);
		}

		self.Record(Names);

		syn::visit::visit_expr_match(self, Node);
	}

	fn visit_macro(&mut self, Node:&'ast syn::Macro) {
		let Segments = &Node.path.segments;

		if Segments
			.last()
			.map(|Each| Each.ident == "Trigger" || Each.ident == "Lookup")
			.unwrap_or(false)
			&& Segments
				.first()
				.map(|Each| Each.ident == "Compositional")
				.unwrap_or(false)
		{
			WalkTokens(&Node.tokens, self);
		}

		syn::visit::visit_macro(self, Node);
	}
}

/// Add the `namespace:name` string literals one arm pattern names.
fn ChannelNames(Pattern:&syn::Pat, Names:&mut BBTreeSet<String>) {
	for Each in crate::Track::Patterns::Fn(Pattern) {
		match Each.contains(':') && !Each.contains(' ') {
			true => {
				Names.insert(Each);
			},

			false => {},
		}
	}
}

/// Descend macro token groups: parse a group as match arms and record its
/// top-level patterns, or recurse into nested groups.
fn WalkTokens(Tokens:&proc_macro2::TokenStream, Collector:&mut Collector) {
	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		let Expression = match syn::parse2::<syn::Expr>(
			quote::quote! { match __Land { #Stream } },
		) {
			Ok(Expression) => Expression,

			Err(_) => {
				WalkTokens(&Stream, Collector);

				continue;
			}
		};

		let syn::Expr::Match(Match) = &Expression else {
			WalkTokens(&Stream, Collector);

			continue;
		};

		let mut Names:BBTreeSet<String> = BBTreeSet::new();

		for Arm in &Match.arms {
			ChannelNames(&Arm.pat, &mut Names);
		}

		Collector.Record(Names);

		// Visit arm bodies so nested matches and macros keep the same
		// coverage as a real match in the syntax tree.
		syn::visit::visit_expr(Collector, &Expression);

		continue;
	}
}
