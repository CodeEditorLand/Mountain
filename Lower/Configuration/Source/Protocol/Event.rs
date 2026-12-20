//! # Protocol::Event: emitted names against the declared registry
//!
//! ## Contract
//!
//! - `Declared(<Root>) -> Result<BTreeSet<String>, Vec<String>>`: reads
//!   `SkyEvent.rs` and returns the quoted values after `=> "`.
//! - `Emitted(<Root>) -> Result<BTreeSet<String>, Vec<String>>`: walks every
//!   file under `Configuration/Source` and collects the literal first argument
//!   of each `.emit(...)` call.
//! - `Missing(<Root>) -> Result<(Vec<String>, Vec<String>), Vec<String>>`:
//!   returns emitted-not-declared and declared-not-emitted names.
//! - `MUST NOT` count a name mentioned in a comment: emissions are read from
//!   parsed method calls.
//! - Refuses an unreadable registry, an empty registry or no emitted name with
//!   `Err` (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - `Emitted` skips files that cannot be read or parsed, so a missing file is
//!   not reported.
//! - Only a literal first argument to `.emit` is recorded.
//! - Reports the difference only; it does not decide which side is wrong.

use std::{collections::BTreeSet, path::Path};

/// The registry, relative to Mountain's root.
pub const REGISTRY:&str = "../Common/Configuration/Source/IPC/SkyEvent.rs";

/// The names the registry declares.
///
/// # Errors
///
/// Returns a message naming the registry path when it cannot be read, or when
/// it declares no event.
pub fn Declared(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {
	let Path = Root.join(REGISTRY);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Line in Text.lines() {
		let At = match Line.find("=> \"") {
			Some(Each) => Each + 4,

			None => continue,
		};

		let Rest = &Line[At..];

		let End = M!(Take_Some_Or(Rest.find('"'), Each, continue));

		Names.insert(Rest[..End].to_string());
	}

	match Names.is_empty() {
		true => Err(vec![format!("`{REGISTRY}` declares no event")]),

		false => Ok(Names),
	}
}

/// The names Mountain emits, read from the calls.
///
/// # Errors
///
/// Returns a message when no emitted event name is found under
/// `Configuration/Source`.
pub fn Emitted(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {
	let Files =
		crate::Protocol::Feature::Files(&Root.join("Configuration/Source"));

	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Each in Files {
		let Text =
			M!(Take_Ok_Or(std::fs::read_to_string(&Each), Each, _, continue));

		let Parsed = M!(Take_Ok_Or(syn::parse_file(&Text), Each, _, continue));

		let mut Found = Collector { Names:&mut Names };

		syn::visit::Visit::visit_file(&mut Found, &Parsed);
	}

	match Names.is_empty() {
		true => Err(vec!["`Source` emits no event".to_string()]),

		false => Ok(Names),
	}
}

/// The emitted names the registry does not declare, and the reverse.
///
/// # Errors
///
/// Returns the error from `Declared` or `Emitted` when either side yields no
/// names.
pub fn Missing(Root:&Path) -> Result<(Vec<String>, Vec<String>), Vec<String>> {
	let Declared = Declared(Root)?;

	let Emitted = Emitted(Root)?;

	let Undeclared = Emitted.difference(&Declared).cloned().collect();

	let Unemitted = Declared.difference(&Emitted).cloned().collect();

	Ok((Undeclared, Unemitted))
}

/// The emitted names a walk collects.
struct Collector<'a> {
	/// Emitted event names collected from literal `.emit` calls.
	Names:&'a mut BTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector<'_> {
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		let Literal = match (Node.method == "emit", Node.args.first()) {
			(true, Some(syn::Expr::Lit(Each))) => {
				match &Each.lit {
					syn::Lit::Str(Value) => Some(Value.value()),

					_ => None,
				}
			},

			_ => None,
		};

		match Literal {
			Some(Each) => {
				self.Names.insert(Each);
			},

			None => {},
		}

		syn::visit::visit_expr_method_call(self, Node);
	}
}
