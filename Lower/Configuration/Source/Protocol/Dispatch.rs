//! # Protocol::Dispatch: the channels Mountain's IPC table actually matches
//!
//! ## Contract
//!
//! - `Fn(<Root>) -> Result<BBTreeSet<String>, Vec<String>>`: parses
//!   `DispatchMatch.rs` through `Track::Read`, visits every match and every
//!   `Compositional::Trigger!`/`Compositional::Lookup!` macro token group,
//!   keeps the `namespace:name` literal arm patterns, resolves every
//!   `Store::Vocabulary::IPC::<Name>` arm pattern through
//!   `Substrate/Store/Source/Vocabulary.rs`, and returns the set from the table
//!   with the most such patterns.
//! - `MUST` choose the largest table by extracted channel-pattern count; a tie
//!   keeps the first table in source order. The caller can compare its size
//!   with `Protocol::Channel::Scanned`.
//! - Refuses an unreadable or unparseable file (`Track::Read` `Result`) and no
//!   channel-shaped literal or vocabulary-constant arm (mechanism: `match` on
//!   the empty set).
//!
//! ## Limits
//!
//! - Only `namespace:name` shapes without spaces are kept; other patterns are
//!   ignored. Prefix guards (`command.starts_with("terminal:")`) are not
//!   extracted, only exact literal arm patterns.
//! - Macro rows are read only from `Compositional::Trigger!`/`Lookup!`
//!   invocations; a dispatch table outside those macros is read only where
//!   `syn` sees a real `match`.
//! - Vocabulary constants are resolved by name through the `IPC` module of
//!   `Vocabulary.rs`; a missing or unparseable vocabulary leaves the constant
//!   arms unresolved rather than failing the read, and an alias or computed
//!   wire is ignored, never guessed. A constant that resolves to a wire without
//!   a `namespace:name` shape is ignored.
//! - Does not validate the chosen match against Common's channel table and does
//!   not prove which match is the dispatch beyond its size.

use std::{collections::BTreeMap, path::Path};

use bbtree::unsync::BBTreeSet;

/// The dispatch table, relative to Mountain's root.
pub const SOURCE:&str =
	"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs";

/// The IPC vocabulary table, relative to Mountain's root.
const VOCABULARY:&str = "../../Substrate/Store/Source/Vocabulary.rs";

/// The channels the dispatch table arms name.
///
/// # Errors
///
/// Returns the error from `Track::Read` when the file cannot be read or
/// parsed, or a message when no dispatch table with literal arms is found.
pub fn Fn(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {
	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let Vocabulary = Vocabulary_At(&Root.join(VOCABULARY));

	let mut Found =
		Collector { Names:BBTreeSet::new(), Vocabulary:&Vocabulary };

	syn::visit::Visit::visit_file(&mut Found, &Parsed);

	match Found.Names.is_empty() {
		true => {
			Err(vec![format!(
				"`{SOURCE}` has no dispatch table with channel arms"
			)])
		},

		false => Ok(Found.Names),
	}
}

/// The largest set of channel patterns one dispatch table declares.
struct Collector<'a> {
	/// Channel-shaped literal and vocabulary-constant patterns from the
	/// largest table seen.
	Names:BBTreeSet<String>,

	/// The IPC vocabulary constants the constant arm patterns resolve through.
	Vocabulary:&'a BTreeMap<String, String>,
}

impl Collector<'_> {
	/// Keep `Names` when it is larger than the set already recorded.
	fn Record(&mut self, Names:BBTreeSet<String>) {
		match Names.len() > self.Names.len() {
			true => self.Names = Names,

			false => {},
		}
	}
}

impl<'ast, 'a> syn::visit::Visit<'ast> for Collector<'a> {
	fn visit_expr_match(&mut self, Node:&'ast syn::ExprMatch) {
		let mut Names:BBTreeSet<String> = BBTreeSet::new();

		for Arm in &Node.arms {
			ChannelNames(&Arm.pat, &mut Names, self.Vocabulary);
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

/// Add the `namespace:name` string literals and vocabulary-constant wires one
/// arm pattern names.
fn ChannelNames(
	Pattern:&syn::Pat,

	Names:&mut BBTreeSet<String>,

	Vocabulary:&BTreeMap<String, String>,
) {
	for Each in crate::Track::Patterns::Fn(Pattern) {
		match Each.contains(':') && !Each.contains(' ') {
			true => {
				Names.insert(Each);
			},

			false => {},
		}
	}

	ConstantNames(Pattern, Names, Vocabulary);
}

/// Add the wires of the `Store::Vocabulary::IPC::<Name>` constants one pattern
/// names, including every case of an or-pattern and unwrapping parentheses.
fn ConstantNames(
	Pattern:&syn::Pat,

	Names:&mut BBTreeSet<String>,

	Vocabulary:&BTreeMap<String, String>,
) {
	match Pattern {
		syn::Pat::Path(Value) => {
			if let Some(Wire) = Vocabulary_Constant(&Value.path, Vocabulary) {
				Names.insert(Wire);
			}
		},

		syn::Pat::Or(Each) => {
			for Case in &Each.cases {
				ConstantNames(Case, Names, Vocabulary);
			}
		},

		syn::Pat::Paren(Each) => ConstantNames(&Each.pat, Names, Vocabulary),

		syn::Pat::Reference(Each) => {
			ConstantNames(&Each.pat, Names, Vocabulary)
		},

		_ => {},
	}
}

/// The wire a `Store::Vocabulary::IPC::<Name>` path resolves to.
fn Vocabulary_Constant(
	Path:&syn::Path,

	Vocabulary:&BTreeMap<String, String>,
) -> Option<String> {
	let Segments:Vec<String> =
		Path.segments.iter().map(|Each| Each.ident.to_string()).collect();

	if Segments.len() < 4 {
		return None;
	}

	if Segments[0] != "Store"
		|| Segments[1] != "Vocabulary"
		|| Segments[2] != "IPC"
	{
		return None;
	}

	Vocabulary
		.get(&Segments[3..].join("::"))
		.filter(|Wire| Wire.contains(':') && !Wire.contains(' '))
		.cloned()
}

/// Read the `IPC` module's string constants from `Vocabulary.rs`.
fn Vocabulary_At(Path:&Path) -> BTreeMap<String, String> {
	let Ok(Source) = std::fs::read_to_string(Path) else {
		return BTreeMap::new();
	};

	let Ok(File) = syn::parse_file(&Source) else {
		return BTreeMap::new();
	};

	let mut Map = BTreeMap::new();

	for Item in &File.items {
		let syn::Item::Mod(Module) = Item else {
			continue;
		};

		if Module.ident != "IPC" {
			continue;
		}

		let Some((_, Items)) = &Module.content else {
			continue;
		};

		for Each in Items {
			let syn::Item::Const(Constant) = Each else {
				continue;
			};

			let syn::Expr::Lit(Literal) = &*Constant.expr else {
				continue;
			};

			let syn::Lit::Str(Text) = &Literal.lit else {
				continue;
			};

			Map.insert(Constant.ident.to_string(), Text.value());
		}
	}

	Map
}

/// Descend macro token groups: parse a group as match arms and record its
/// top-level patterns, or recurse into nested groups.
fn WalkTokens(Tokens:&proc_macro2::TokenStream, Collector:&mut Collector<'_>) {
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
			},
		};

		let syn::Expr::Match(Match) = &Expression else {
			WalkTokens(&Stream, Collector);

			continue;
		};

		let mut Names:BBTreeSet<String> = BBTreeSet::new();

		for Arm in &Match.arms {
			ChannelNames(&Arm.pat, &mut Names, Collector.Vocabulary);
		}

		Collector.Record(Names);

		// Visit arm bodies so nested matches and macros keep the same
		// coverage as a real match in the syntax tree.
		syn::visit::visit_expr(Collector, &Expression);

		continue;
	}
}
