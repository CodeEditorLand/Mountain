//! # Protocol::Feature: declared flags against the ones the source tests
//!
//! ## What this is
//!
//! The feature names `Cargo.toml` declares, and the feature names the source
//! tests with `#[cfg(feature = "...")]`.
//!
//! ## Why it exists
//!
//! A `cfg` naming a feature the manifest does not declare is a gate that can
//! never open: the code behind it is compiled out on every build, and rustc
//! says so only as a warning. The two lists live in different files, so the
//! discrepancy is invisible from either. `Telemetry` is exactly this case in
//! the current tree.
//!
//! ## What it refuses
//!
//! - A text scan: the references are read from parsed attributes, so a comment
//!   mentioning `feature = "x"` cannot contribute.
//! - A silent empty answer: a manifest with no declared feature is an error.
//! - A verdict: the difference is reported; whether the flag should be declared
//!   or the gate removed is a product decision.

use std::{collections::BTreeSet, path::Path};

use quote::ToTokens;

/// The manifest, relative to Mountain's root.
pub const MANIFEST:&str = "Cargo.toml";

/// The source root, relative to Mountain's root.
pub const SOURCE:&str = "Configuration/Source";

/// The features the manifest declares.
pub fn Declared(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {

	let Path = Root.join(MANIFEST);

	let Text = match std::fs::read_to_string(&Path) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{}: {Each}", Path.display())]);
		},
	};

	let mut Inside = false;

	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Trimmed.starts_with('[') {
			true => Inside = Trimmed == "[features]",

			false => {},
		}

		if !Inside {
			continue;
		}

		let At = match Trimmed.find('=') {
			Some(Each) => Each,

			None => continue,
		};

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
pub fn Referenced(Root:&Path) -> Result<BTreeSet<String>, Vec<String>> {

	let Base = Root.join(SOURCE);

	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	Walk(&Base, &mut Files);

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

	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	Walk(&Base, &mut Files);

	let mut Out:Vec<Struct> = Vec::new();

	for Each in Files {
		let Text = match std::fs::read_to_string(&Each) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let Parsed = match syn::parse_file(&Text) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let Relative = Each
			.strip_prefix(Root)
			.map(|One| One.to_string_lossy().to_string())
			.unwrap_or_else(|_| Each.to_string_lossy().to_string());

		let mut Found =
			Located { Declared:&Declared, Source:&Relative, Out:&mut Out };

		syn::visit::Visit::visit_file(&mut Found, &Parsed);
	}

	Ok(Out)
}

/// The undeclared features a walk collects, with their locations.
struct Located<'a> {

	Declared:&'a BTreeSet<String>,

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

			let End = match Tail.find('"') {
				Some(Each) => Each,

				None => break,
			};

			let Name = Tail[..End].to_string();

			match self.Declared.contains(&Name) {
				true => {},

				false => {
					self.Out.push(Struct {
						Name,

						Source:self.Source.to_string(),

						Line:Node.span().start().line,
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

/// Collect the Rust files under one directory.
pub fn Files(Directory:&Path) -> Vec<std::path::PathBuf> {

	let mut Out:Vec<std::path::PathBuf> = Vec::new();

	Walk(Directory, &mut Out);

	Out
}

/// Collect the Rust files under one directory.
fn Walk(Directory:&Path, Out:&mut Vec<std::path::PathBuf>) {

	let Entries = match std::fs::read_dir(Directory) {
		Ok(Each) => Each,

		Err(_) => return,
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		match Path.is_dir() {
			true => Walk(&Path, Out),

			false => {
				match Path.extension().and_then(|Each| Each.to_str())

					== Some("rs")

				{
					true => Out.push(Path),

					false => {},
				}
			},
		}
	}
}

/// The feature names a walk collects.
struct Collector<'a> {

	Names:&'a mut BTreeSet<String>,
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
