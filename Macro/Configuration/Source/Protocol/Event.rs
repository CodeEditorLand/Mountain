//! # Protocol::Event: emitted names against the declared registry
//!
//! ## What this is
//!
//! The event names Common's registry declares, and the names Mountain actually
//! emits through `.emit("...")`.
//!
//! ## Why it exists
//!
//! An event is a wire name the renderer subscribes to. A name Mountain emits
//! that the registry does not declare is one the renderer cannot know about
//! from the contract; a name declared and never emitted is a promise nothing
//! keeps. Neither is visible from one file.
//!
//! ## What it refuses
//!
//! - A text scan of the emitter: the emission is read from a method call with a
//!   literal first argument, so a name in a comment cannot count.
//! - A silent empty answer on either side.
//! - A verdict: the difference is reported; which side is wrong is a product
//!   decision.

use std::{collections::BTreeSet, path::Path};

/// The registry, relative to Mountain's root.
pub const REGISTRY:&str = "../Common/Configuration/Source/IPC/SkyEvent.rs";

/// The names the registry declares.
pub fn Declared(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {

	let Path = Root.join(REGISTRY);

	let Text = match std::fs::read_to_string(&Path) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{}: {Each}", Path.display())]);
		},
	};

	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Line in Text.lines() {
		let At = match Line.find("=> \"") {
			Some(Each) => Each + 4,

			None => continue,
		};

		let Rest = &Line[At..];

		let End = match Rest.find('"') {
			Some(Each) => Each,

			None => continue,
		};

		Names.insert(Rest[..End].to_string());
	}

	match Names.is_empty() {
		true => Err(vec![format!("`{REGISTRY}` declares no event")]),

		false => Ok(Names),
	}
}

/// The names Mountain emits, read from the calls.
pub fn Emitted(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {

	let Files =
		crate::Protocol::Feature::Files(&Root.join("Configuration/Source"));

	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Each in Files {
		let Text = match std::fs::read_to_string(&Each) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let Parsed = match syn::parse_file(&Text) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let mut Found = Collector { Names:&mut Names };

		syn::visit::Visit::visit_file(&mut Found, &Parsed);
	}

	match Names.is_empty() {
		true => Err(vec!["`Source` emits no event".to_string()]),

		false => Ok(Names),
	}
}

/// The emitted names the registry does not declare, and the reverse.
pub fn Missing(Root:&Path) -> Result<(Vec<String>, Vec<String>), Vec<String>> {

	let Declared = Declared(Root)?;

	let Emitted = Emitted(Root)?;

	let Undeclared = Emitted.difference(&Declared).cloned().collect();

	let Unemitted = Declared.difference(&Emitted).cloned().collect();

	Ok((Undeclared, Unemitted))
}

/// The emitted names a walk collects.
struct Collector<'a> {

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
