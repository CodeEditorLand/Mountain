//! # Protocol::Policy: the numeric values that govern runtime behaviour
//!
//! ## What this is
//!
//! Every call that sets a duration, a capacity or a bound, with the literal it
//! passes and the declaration that owns it.
//!
//! ## Why it exists
//!
//! A timeout or a queue capacity is a policy, not a fact: the audit says it
//! must be selected and validated, never inferred from upstream source. The
//! first step is therefore the inventory - where the numbers are, and who owns
//! them - so the choice can be made once instead of being scattered as
//! literals. This produces the candidates; it does not claim the values are
//! correct.
//!
//! ## What it refuses
//!
//! - An inferred policy: the record states the call and the literal; it does
//!   not say what the value should be.
//! - A computed bound: only a literal argument is recorded, so a `const` or an
//!   expression stays outside the inventory rather than being guessed.
//! - A silent empty answer: no call in the list is an error, because a tree
//!   with no timeout at all is a mistake rather than a clean result.

use std::path::Path;

use quote::ToTokens;

/// The calls whose numeric argument is a runtime policy.
///
/// `take` is deliberately absent: `iter().take(6)` bounds a collection, not a
/// runtime policy, and including it produced five false positives and zero
/// timeouts in the first pass.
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

	/// The function that contains it.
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

		let mut Found = Collector {
			Source:&Relative,

			Owner:Relative.clone(),

			Out:&mut Out,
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
											Source:self.Source.to_string(),

											Line:Node.span().start().line,

											Owner:self.Owner.clone(),

											Call:Name,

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
									Source:self.Source.to_string(),

									Line:Node.span().start().line,

									Owner:self.Owner.clone(),

									Call:Name,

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
