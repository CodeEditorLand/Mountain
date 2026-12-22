//! # Protocol::Feature: declared flags against the ones the source tests
//!
//! ## Contract
//!
//! - `Declared(Root) -> Result<BBTreeSet<String>, Vec<String>>`: the keys of
//!   the `[features]` table in `Cargo.toml` under `Root`.
//! - `Referenced(Root) -> Result<BBTreeSet<String>, Vec<String>>`: every
//!   feature name a parsed attribute under `Configuration/Source` tests.
//! - `Undeclared(Root) -> Result<Vec<String>, Vec<String>>`: the referenced
//!   names the manifest does not declare.
//! - `UndeclaredAt(Root) -> Result<Vec<Struct>, Vec<String>>`: every test of an
//!   undeclared feature, with its file and line.
//! - `Files(Directory) -> Vec<PathBuf>`: every `.rs` file under a directory,
//!   through `Hosted::Walk`.
//! - `MUST` read feature names from parsed `syn` attributes, so a comment
//!   mentioning `feature = "x"` contributes nothing.
//! - Refuses a manifest that declares no feature, or a source tree that tests
//!   none, by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reports the difference only; whether the flag should be declared or the
//!   gate removed is a product decision.
//! - `Declared` reads `[features]` line by line rather than as TOML: only `key
//!   = ...` lines before the next `[section]` are read.
//! - A file `Referenced` or `UndeclaredAt` cannot read or parse is skipped.
//!
//! Implementation detail: `Located` and `Collector` are private and used by
//! `Referenced` and `UndeclaredAt` alone.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use quote::ToTokens;

/// The manifest, relative to Mountain's root.
pub const MANIFEST:&str = "Cargo.toml";

/// The source root, relative to Mountain's root.
pub const SOURCE:&str = "Configuration/Source";

/// The features the manifest declares.
pub fn Declared(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {

	let Path = Root.join(MANIFEST);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let mut Inside = false;

	let mut Names:BBTreeSet<String> = BBTreeSet::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Trimmed.starts_with('[') {
			true => Inside = Trimmed == "[features]",

			false => {},
		}

		if !Inside {
			continue;
		}

		let At = M!(Take_Some_Or(Trimmed.find('='), Each, continue));

		let Name = Trimmed[..At].trim();

		match Name.is_empty() || Name.starts_with('#') {
			true => {},

			false => {
				Names.insert(Name.to_string());
			},
		}
	}

	match Names.is_empty() {
		true => Err(vec![format!("`{MANIFEST}` declares no feature")]),

		false => Ok(Names),
	}
}

/// The features the source tests, read from parsed attributes.
pub fn Referenced(Root:&Path) -> Result<BBTreeSet<String>, Vec<String>> {

	let Base = Root.join(SOURCE);

	let Files = Hosted::Walk::Files::Fn(&Base, Some("rs"));

	let mut Names:BBTreeSet<String> = BBTreeSet::new();

	for Each in Files {
		let Text =
			M!(Take_Ok_Or(std::fs::read_to_string(&Each), Each, _, continue));

		let mut Found = Collector { Names:&mut Names };

		syn::visit::Visit::visit_file(
			&mut Found,

			&M!(Take_Ok_Or(syn::parse_file(&Text), Each, _, continue)),
		);
	}

	match Names.is_empty() {
		true => Err(vec![format!("`{SOURCE}` tests no feature")]),

		false => Ok(Names),
	}
}

/// One undeclared feature at the place it is tested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The feature name.
	pub Name:String,

	/// The file, relative to Mountain's root.
	pub Source:String,

	/// The line, from one.
	pub Line:usize,
}

/// Every test of an undeclared feature, with its location.
pub fn UndeclaredAt(Root:&Path) -> Result<Vec<Struct>, Vec<String>> {

	let Declared = Declared(Root)?;

	let Base = Root.join(SOURCE);

	let Files = Hosted::Walk::Files::Fn(&Base, Some("rs"));

	let mut Out:Vec<Struct> = Vec::new();

	for Each in Files {
		let Text =
			M!(Take_Ok_Or(std::fs::read_to_string(&Each), Each, _, continue));

		let Parsed = M!(Take_Ok_Or(syn::parse_file(&Text), Each, _, continue));

		let Relative = Each
			.strip_prefix(Root)
			.map(|One| M!(One |> Lossy).replace('\\', "/"))
			.unwrap_or_else(|_| M!(Each |> Lossy).replace('\\', "/"));

		let mut Found =
			Located { Declared:&Declared, Out:&mut Out, Source:&Relative };

		syn::visit::Visit::visit_file(&mut Found, &Parsed);
	}

	Ok(Out)
}

/// The undeclared features a walk collects, with their locations.
struct Located<'a> {

	Declared:&'a BBTreeSet<String>,

	Source:&'a str,

	Out:&'a mut Vec<Struct>,
}

impl<'ast> syn::visit::Visit<'ast> for Located<'_> {

	fn visit_attribute(&mut self, Node:&'ast syn::Attribute) {
		use syn::spanned::Spanned;

		let Text = Node.to_token_stream().to_string();

		let Marker = "feature = \"";

		let mut Rest = Text.as_str();

		while let Some(At) = Rest.find(Marker) {
			let Tail = &Rest[At + Marker.len()..];

			let End = M!(Take_Some_Or(Tail.find('"'), Each, break));

			let Name = Tail[..End].to_string();

			match self.Declared.contains(&Name) {
				true => {},

				false => {
					self.Out.push(Struct {
						Line:Node.span().start().line,

						Name,

						Source:self.Source.to_string(),
					});
				},
			}

			Rest = &Tail[End..];
		}

		syn::visit::visit_attribute(self, Node);
	}
}

/// The features the source tests but the manifest does not declare.
pub fn Undeclared(Root:&Path) -> Result<Vec<String>, Vec<String>> {

	let Declared = Declared(Root)?;

	let Referenced = Referenced(Root)?;

	Ok(Referenced.difference(&Declared).cloned().collect())
}

/// Collect the Rust files under one directory (shared `Hosted::Walk`).
pub fn Files(Directory:&Path) -> Vec<std::path::PathBuf> {

	Hosted::Walk::Files::Fn(Directory, Some("rs"))
}

/// The feature names a walk collects.
struct Collector<'a> {

	Names:&'a mut BBTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector<'_> {

	fn visit_attribute(&mut self, Node:&'ast syn::Attribute) {
		let Text = Node.to_token_stream().to_string();

		let Marker = "feature = \"";

		let mut Rest = Text.as_str();

		while let Some(At) = Rest.find(Marker) {
			let Tail = &Rest[At + Marker.len()..];

			match Tail.find('"') {
				Some(End) => {
					self.Names.insert(Tail[..End].to_string());

					Rest = &Tail[End..];
				},

				None => break,
			}
		}

		syn::visit::visit_attribute(self, Node);
	}
}
