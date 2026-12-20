//! # Track::Forms: one expression as a recursive predicate
//!
//! ## Contract
//!
//! - `Fn(Expression) -> Predicate::Enum`: reads one expression as a recursive
//!   predicate - `==` between the `MethodName` binding and a string literal
//!   becomes `Exact`, `starts_with`/`ends_with` on it become `Prefix`/`Suffix`,
//!   `&&` and `||` become `All` and `Any`, `!` becomes `Not`, a `match` whose
//!   literal arms return `true` becomes `Any` of them, and anything else
//!   becomes `Unsupported` with its source text.
//! - `MUST` keep an unreadable condition as `Unsupported`, which evaluates to
//!   `Unknown` (mechanism: `match`).
//! - Refuses a `match` arm with a guard, a wildcard arm other than `_ =>
//!   false`, and a literal arm whose body is not `true`, by making the whole
//!   match `Unsupported` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not evaluate a condition; `Evaluate` does.
//! - A comparison other than `==`, a method call other than `starts_with` or
//!   `ends_with` on `MethodName`, and any other operator are `Unsupported`.
//!
//! Implementation detail: `MatchForms`, `Body`, `IsMethod`, `Literal` and
//! `Render` are private and used by `Fn` alone.

use super::Predicate;

/// The predicate forms one expression states.
pub fn Fn(Expression:&syn::Expr) -> Predicate::Enum {

	match Expression {
		syn::Expr::Paren(Each) => Fn(&Each.expr),

		syn::Expr::Group(Each) => Fn(&Each.expr),

		syn::Expr::Block(Each) => {
			match Each.block.stmts.last() {
				Some(syn::Stmt::Expr(Value, None)) => Fn(Value),

				_ => Predicate::Enum::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::Binary(Each) => {
			match Each.op {
				syn::BinOp::And(_) => {
					Predicate::Enum::All(vec![Fn(&Each.left), Fn(&Each.right)])
				},

				syn::BinOp::Or(_) => {
					Predicate::Enum::Any(vec![Fn(&Each.left), Fn(&Each.right)])
				},

				syn::BinOp::Eq(_) => {
					match (IsMethod(&Each.left), Literal(&Each.right)) {
						(true, Some(Text)) => Predicate::Enum::Exact(Text),

						_ => {
							match (IsMethod(&Each.right), Literal(&Each.left)) {
								(true, Some(Text)) => {
									Predicate::Enum::Exact(Text)
								},

								_ => {
									Predicate::Enum::Unsupported(Render(
										Expression,
									))
								},
							}
						},
					}
				},

				_ => Predicate::Enum::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::Unary(Each) => {
			match Each.op {
				syn::UnOp::Not(_) => {
					Predicate::Enum::Not(Box::new(Fn(&Each.expr)))
				},

				_ => Predicate::Enum::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::MethodCall(Each) => {
			// The receiver must be the method-name binding. A future predicate
			// such as `Other.starts_with("register_")` would otherwise be read
			// as a claim about the incoming method, which it is not.
			let Receiver = IsMethod(&Each.receiver);

			match (Each.method.to_string().as_str(), Each.args.len(), Receiver)

			{
				("starts_with", 1, true) => {
					match Each.args.first().and_then(Literal) {
						Some(Text) => Predicate::Enum::Prefix(Text),

						None => {
							Predicate::Enum::Unsupported(Render(Expression))
						},
					}
				},

				("ends_with", 1, true) => {
					match Each.args.first().and_then(Literal) {
						Some(Text) => Predicate::Enum::Suffix(Text),

						None => {
							Predicate::Enum::Unsupported(Render(Expression))
						},
					}
				},

				_ => Predicate::Enum::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::Match(Each) => MatchForms(Expression, Each),

		_ => Predicate::Enum::Unsupported(Render(Expression)),
	}
}

/// The predicate forms one `match` states.
fn MatchForms(Whole:&syn::Expr, Each:&syn::ExprMatch) -> Predicate::Enum {

	let mut Forms:Vec<Predicate::Enum> = Vec::new();

	for Arm in &Each.arms {
		match matches!(&Arm.pat, syn::Pat::Guard(_)) {
			true => return Predicate::Enum::Unsupported(Render(Whole)),

			false => {},
		}

		match &Arm.pat {
			// A wildcard is the fallback, and its answer decides whether the
			// literals above it are the whole claim. `_ => true` makes the
			// predicate accept every method, so recording only the literals
			// would understate it.
			syn::Pat::Wild(_) => {
				match Body(&Arm.body) {
					Some(false) => continue,

					_ => return Predicate::Enum::Unsupported(Render(Whole)),
				}
			},

			_ => {},
		}

		match Body(&Arm.body) {
			Some(true) => {
				for Text in super::Patterns::Fn(&Arm.pat) {
					Forms.push(Predicate::Enum::Exact(Text));
				}
			},

			Some(false) => return Predicate::Enum::Unsupported(Render(Whole)),

			None => return Predicate::Enum::Unsupported(Render(Whole)),
		}
	}

	match Forms.is_empty() {
		true => Predicate::Enum::Unsupported(Render(Whole)),

		false => Predicate::Enum::Any(Forms),
	}
}

/// The boolean an arm body states, when it is a literal `true` or `false`.
fn Body(Expression:&syn::Expr) -> Option<bool> {

	match Expression {
		syn::Expr::Block(Each) => {
			match Each.block.stmts.last() {
				Some(syn::Stmt::Expr(Value, None)) => Body(Value),

				_ => None,
			}
		},

		syn::Expr::Paren(Each) => Body(&Each.expr),

		syn::Expr::Lit(Each) => {
			match &Each.lit {
				syn::Lit::Bool(Bool) => Some(Bool.value),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Whether an expression is the method-name binding.
fn IsMethod(Expression:&syn::Expr) -> bool {

	match Expression {
		syn::Expr::Path(Each) => {
			match Each.path.segments.last() {
				Some(Value) => Value.ident == "MethodName",

				None => false,
			}
		},

		_ => false,
	}
}

/// The string literal an expression is, when it is one.
fn Literal(Expression:&syn::Expr) -> Option<String> {

	match Expression {
		syn::Expr::Lit(Each) => {
			match &Each.lit {
				syn::Lit::Str(Value) => Some(Value.value()),

				_ => None,
			}
		},

		_ => None,
	}
}

/// The source text of one expression, for an unclassified form.
fn Render(Expression:&syn::Expr) -> String {

	use quote::ToTokens;

	Expression.to_token_stream().to_string()
}
