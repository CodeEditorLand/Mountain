//! # Protocol::Literal: every static value in one file, with its owner
//!
//! ## What this is
//!
//! One record per literal occurrence in a source file: where it is, which
//! declaration contains it, what kind of literal it is, and its value.
//!
//! ## Why it exists
//!
//! The programme's first instruction is that a static value is not a defect by
//! itself - a JavaScript keyword and a VS Code filename are different problems.
//! What is needed first is the inventory: every literal, with the declaration
//! that owns it, so a value can be classified by authority instead of guessed
//! at. This produces the candidates; the classification is a separate judgement
//! and is not claimed here.
//!
//! ## What it refuses
//!
//! - A claim of coverage: only the files named are read, so an empty result for
//!   a file means "nothing found here", never "the tree is clean".
//! - A value without its owner: a literal outside any function is attributed to
//!   the file, not to an invented scope.
//! - A computed value: only literal tokens are recorded; a `concat!` or a
//!   constant fold is not a literal and stays outside the inventory.

use std::path::Path;

use syn::spanned::Spanned;

/// One literal occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The file, relative to Mountain's root.
	pub Source:String,

	/// The line, from one.
	pub Line:usize,

	/// The function that contains it, or the file itself.
	pub Owner:String,

	/// `Str`, `Int`, `Float`, `Bool`, `Char` or `Byte`.
	pub Kind:String,

	/// The literal as written, without its quotes where it has them.
	pub Value:String,
}

/// The literals of one file.
pub fn Fn(Root:&Path, Relative:&str) -> Result<Vec<Struct>, Vec<String>> {
	let Parsed = crate::Track::Read::Fn(&Root.join(Relative))?;

	let mut Found = Collector {
		Source:Relative.to_string(),

		Owner:Relative.to_string(),

		Out:Vec::new(),
	};

	syn::visit::Visit::visit_file(&mut Found, &Parsed);

	Ok(Found.Out)
}

/// The literals a walk collects.
struct Collector {
	Source:String,

	Owner:String,

	Out:Vec<Struct>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector {
	fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
		let Previous =
			std::mem::replace(&mut self.Owner, Node.sig.ident.to_string());

		syn::visit::visit_item_fn(self, Node);

		self.Owner = Previous;
	}

	fn visit_impl_item_fn(&mut self, Node:&'ast syn::ImplItemFn) {
		let Previous =
			std::mem::replace(&mut self.Owner, Node.sig.ident.to_string());

		syn::visit::visit_impl_item_fn(self, Node);

		self.Owner = Previous;
	}

	fn visit_lit(&mut self, Node:&'ast syn::Lit) {
		let (Kind, Value) = match Node {
			syn::Lit::Str(Each) => ("Str", Each.value()),

			syn::Lit::Int(Each) => ("Int", Each.base10_digits().to_string()),

			syn::Lit::Float(Each) => {
				("Float", Each.base10_digits().to_string())
			},

			syn::Lit::Bool(Each) => ("Bool", Each.value.to_string()),

			syn::Lit::Char(Each) => ("Char", Each.value().to_string()),

			syn::Lit::ByteStr(Each) => {
				("Byte", String::from_utf8_lossy(&Each.value()).to_string())
			},

			syn::Lit::Byte(Each) => ("Byte", Each.value().to_string()),

			_ => return,
		};

		self.Out.push(Struct {
			Source:self.Source.clone(),

			Line:Node.span().start().line,

			Owner:self.Owner.clone(),

			Kind:Kind.to_string(),

			Value,
		});
	}
}
