//! # Protocol::Policy: the numeric values that govern runtime behaviour
//!
//! ## Contract
//!
//! - `CALL`: the call names whose numeric first argument is a runtime policy.
//! - `Fn(Root) -> Result<Vec<Struct>, Vec<String>>`: walks every `.rs` file
//!   under `Configuration/Source` and records each call named in `CALL` whose
//!   first argument is a bare decimal literal.
//! - `MUST` record only a literal first argument: an argument whose token text
//!   is not all digits and underscores is skipped (mechanism: `match`).
//! - Refuses an empty inventory by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - States the call and the literal; it does not say what the value should be.
//! - Records the first argument only, and only when it is a decimal integer.
//! - Files that cannot be read or parsed are skipped silently.
//!
//! Implementation detail: `Collector` is private and used by `Fn` alone.

use std::path::Path;

use quote::ToTokens;

/// The calls whose numeric argument is a runtime policy.
///
/// `take` is deliberately absent: `iter().take(6)` bounds a collection, not a
/// runtime policy.
pub const CALL:&[&str] = &[
	"from_millis",

	"from_secs",

	"from_micros",

	"from_nanos",

	"with_capacity",

	"reserve",

	"sleep",

	"timeout",
];

/// One policy value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The file, relative to Mountain's root.
	pub Source:String,

	/// The line, from one.
	pub Line:usize,

	/// The enclosing free function, or the file itself for an impl method or a
	/// value outside any function.
	pub Owner:String,

	/// The call, as written.
	pub Call:String,

	/// The literal argument.
	pub Value:String,
}

/// Every policy value under one root.
pub fn Fn(Root:&Path) -> Result<Vec<Struct>, Vec<String>> {

	let Files =
		crate::Protocol::Feature::Files(&Root.join("Configuration/Source"));

	let mut Out:Vec<Struct> = Vec::new();

	for Each in Files {
		let Text =
			M!(Take_Ok_Or(std::fs::read_to_string(&Each), Each, _, continue));

		let Parsed = M!(Take_Ok_Or(syn::parse_file(&Text), Each, _, continue));

		let Relative = Each
			.strip_prefix(Root)
			.map(|One| M!(One |> Lossy).replace('\\', "/"))
			.unwrap_or_else(|_| M!(Each |> Lossy).replace('\\', "/"));

		let mut Found = Collector {
			Out:&mut Out,

			Owner:Relative.clone(),

			Source:&Relative,
		};

		syn::visit::Visit::visit_file(&mut Found, &Parsed);
	}

	match Out.is_empty() {
		true => Err(vec!["no runtime policy value was found".to_string()]),

		false => Ok(Out),
	}
}

/// The policy values a walk collects.
struct Collector<'a> {

	Source:&'a str,

	Owner:String,

	Out:&'a mut Vec<Struct>,
}

impl<'ast> syn::visit::Visit<'ast> for Collector<'_> {

	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		use syn::spanned::Spanned;

		// `Duration::from_millis(500)` is a path call, not a method call; the
		// first version of this reader missed every timeout because of it.
		let Name = match Node.func.as_ref() {
			syn::Expr::Path(Each) => {
				Each.path.segments.last().map(|One| One.ident.to_string())
			},

			_ => None,
		};

		match Name {
			Some(Name) => {
				match CALL.contains(&Name.as_str()) {
					true => {
						match Node.args.first().map(ToTokens::to_token_stream) {
							Some(Tokens) => {
								let Text = Tokens.to_string();

								match Text.chars().all(|Each| {
									Each.is_ascii_digit() || Each == '_'
								}) {
									true => {
										self.Out.push(Struct {
											Call:Name,

											Line:Node.span().start().line,

											Owner:self.Owner.clone(),

											Source:self.Source.to_string(),

											Value:Text,
										});
									},

									false => {},
								}
							},

							None => {},
						}
					},

					false => {},
				}
			},

			None => {},
		}

		syn::visit::visit_expr_call(self, Node);
	}

	fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
		let Previous =
			std::mem::replace(&mut self.Owner, Node.sig.ident.to_string());

		syn::visit::visit_item_fn(self, Node);

		self.Owner = Previous;
	}

	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		use syn::spanned::Spanned;

		let Name = Node.method.to_string();

		match CALL.contains(&Name.as_str()) {
			true => {
				match Node.args.first().map(ToTokens::to_token_stream) {
					Some(Tokens) => {
						let Text = Tokens.to_string();

						match Text
							.chars()
							.all(|Each| Each.is_ascii_digit() || Each == '_')

						{
							true => {
								self.Out.push(Struct {
									Call:Name,

									Line:Node.span().start().line,

									Owner:self.Owner.clone(),

									Source:self.Source.to_string(),

									Value:Text,
								});
							},

							false => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}

		syn::visit::visit_expr_method_call(self, Node);
	}
}
