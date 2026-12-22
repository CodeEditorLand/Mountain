//! # Protocol::Literal: every static value in one file, with its owner
//!
//! ## Contract
//!
//! - `Fn(Root, Relative) -> Result<Vec<Struct>, Vec<String>>`: parses
//!   `<Root>/<Relative>` and returns every literal token in source order with
//!   its file, line, owning function, kind and value.
//! - `Kind` MUST be one of `Str`, `Int`, `Float`, `Bool`, `Char` or `Byte`; a
//!   byte string and a byte are both `Byte` (mechanism: `match` on `syn::Lit`).
//! - `MUST` attribute a literal to its enclosing `fn` or impl `fn`; a literal
//!   outside any function is attributed to the file (mechanism: the `Owner`
//!   field's initial value).
//! - Refuses an unreadable or unparseable file by returning `Err` (mechanism:
//!   `Result` from `Track::Read`).
//!
//! ## Limits
//!
//! - Records literal tokens only; a `concat!` or a constant fold is not a
//!   literal and stays outside the inventory.
//! - A literal kind outside the six above is skipped.
//! - Reads only the named file, so an empty result means "nothing found here",
//!   never that the tree is clean.
//! - Does not classify a literal by authority; the inventory is the whole
//!   output.
//!
//! Implementation detail: `Collector` is private and used by `Fn` alone.

use std::path::Path;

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

	/// The value: an unescaped string or char, the base-10 digits of an
	/// integer or float, or the decimal text of a boolean or byte.
	pub Value:String,
}

/// The literals of one file.
pub fn Fn(Root:&Path, Relative:&str) -> Result<Vec<Struct>, Vec<String>> {

	let Parsed = crate::Track::Read::Fn(&Root.join(Relative))?;

	let mut Found = Collector {
		Out:Vec::new(),

		Owner:Relative.to_string(),

		Source:Relative.to_string(),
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
			Kind:Kind.to_string(),

			Line:Node.span().start().line,

			Owner:self.Owner.clone(),

			Source:self.Source.clone(),

			Value,
		});
	}
}
