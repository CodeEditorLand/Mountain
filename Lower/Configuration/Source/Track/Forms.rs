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
//! - `With(Expression, Table) -> Predicate::Enum`: the same reader with the
//!   generated effect-claim table. `EffectClaims::Claims("Domain")
//!   .contains(&MethodName)` becomes `Any` of that domain's exact claims, and
//!   `EffectClaims::Matches("Domain", MethodName)` becomes `Any` of its exact,
//!   prefix and suffix claims in table order.
//! - `MUST` keep an unreadable condition as `Unsupported`, which evaluates to
//!   `Unknown` (mechanism: `match`).
//! - `MUST` treat a `Gate` claim as `Unsupported` (it accepts every method and
//!   the grammar has no wildcard form), never as an exact name.
//! - Refuses a `match` arm with a guard, a wildcard arm other than `_ =>
//!   false`, and a literal arm whose body is not `true`, by making the whole
//!   match `Unsupported` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not evaluate a condition; `Evaluate` does.
//! - A comparison other than `==`, a method call other than `starts_with` or
//!   `ends_with` on `MethodName` (or `contains` on an `EffectClaims::Claims`
//!   receiver), and any other operator are `Unsupported`.
//! - `Fn` reads with an empty claim table, so a claims call without `With`
//!   accepts no method; only `Matches` supplies the real table.
//!
//! Implementation detail: `MatchForms`, `Body`, `IsMethod`, `Literal`,
//! `Render`, `ClaimForm`, `ClaimDomain`, `ClaimDomainCall`, `IsEffectClaims`
//! and `IsMethodArgument` are private and used by `Fn`/`With` alone.

use super::{Claims, Find::IsMethod, Predicate};

/// The predicate forms one expression states, with no effect-claim table.
pub fn Fn(Expression:&syn::Expr) -> Predicate::Enum {
	With(Expression, &Claims::Table::new())
}

/// The predicate forms one expression states, resolving `EffectClaims` calls
/// against `Table`.
pub fn With(Expression:&syn::Expr, Table:&Claims::Table) -> Predicate::Enum {
	match Expression {
		syn::Expr::Paren(Each) => With(&Each.expr, Table),

		syn::Expr::Group(Each) => With(&Each.expr, Table),

		syn::Expr::Block(Each) => {
			match Each.block.stmts.last() {
				Some(syn::Stmt::Expr(Value, None)) => With(Value, Table),

				_ => Predicate::Enum::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::Binary(Each) => {
			match Each.op {
				syn::BinOp::And(_) => {
					Predicate::Enum::All(vec![
						With(&Each.left, Table),
						With(&Each.right, Table),
					])
				},

				syn::BinOp::Or(_) => {
					Predicate::Enum::Any(vec![
						With(&Each.left, Table),
						With(&Each.right, Table),
					])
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
					Predicate::Enum::Not(Box::new(With(&Each.expr, Table)))
				},

				_ => Predicate::Enum::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::MethodCall(Each) => {
			let Method = Each.method.to_string();

			// `EffectClaims::Claims("Domain").contains(&MethodName)`.
			if Method == "contains"
				&& Each.args.len() == 1
				&& IsMethodArgument(Each.args.first())
			{
				if let Some(Domain) = ClaimDomain(&Each.receiver, "Claims") {
					return ClaimForm(&Domain, Table, true);
				}
			}

			// The receiver must be the method-name binding. A future predicate
			// such as `Other.starts_with("register_")` would otherwise be read
			// as a claim about the incoming method, which it is not.
			let Receiver = IsMethod(&Each.receiver);

			match (Method.as_str(), Each.args.len(), Receiver) {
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

		syn::Expr::Call(Each) => {
			// `EffectClaims::Matches("Domain", MethodName)`.
			if let Some(Domain) = ClaimDomainCall(Each) {
				return ClaimForm(&Domain, Table, false);
			}

			Predicate::Enum::Unsupported(Render(Expression))
		},

		syn::Expr::Match(Each) => MatchForms(Expression, Each, Table),

		_ => Predicate::Enum::Unsupported(Render(Expression)),
	}
}

/// The predicate one `EffectClaims` lookup states for `Domain`.
///
/// `ExactOnly` is the `Claims` lookup, which the generated table defines as the
/// exact methods only; `Matches` reads every row kind.
fn ClaimForm(
	Domain:&str,

	Table:&Claims::Table,

	ExactOnly:bool,
) -> Predicate::Enum {
	let Some(Rows) = Table.get(Domain) else {
		return Predicate::Enum::Any(Vec::new());
	};

	let mut Forms:Vec<Predicate::Enum> = Vec::new();

	for (Method, Kind) in Rows {
		if ExactOnly && Kind.as_str() != "Exact" {
			continue;
		}

		match Kind.as_str() {
			"Exact" => Forms.push(Predicate::Enum::Exact(Method.clone())),

			"Prefix" => Forms.push(Predicate::Enum::Prefix(Method.clone())),

			"Suffix" => Forms.push(Predicate::Enum::Suffix(Method.clone())),

			"Gate" => {
				return Predicate::Enum::Unsupported(format!(
					"EffectClaims::Gate({Domain})"
				));
			},

			Other => {
				return Predicate::Enum::Unsupported(format!(
					"EffectClaims::{Other}({Domain})"
				));
			},
		}
	}

	Predicate::Enum::Any(Forms)
}

/// The domain of a `Claims("Domain")` method call, when `Expression` is one.
fn ClaimDomain(Expression:&syn::Expr, Name:&str) -> Option<String> {
	let syn::Expr::MethodCall(Each) = Expression else {
		return None;
	};

	if Each.method.to_string() != Name || Each.args.len() != 1 {
		return None;
	}

	match IsEffectClaims(&Each.receiver) {
		true => {},

		false => return None,
	}

	let syn::Expr::Lit(Value) = Each.args.first()? else {
		return None;
	};

	match &Value.lit {
		syn::Lit::Str(Text) => Some(Text.value()),

		_ => None,
	}
}

/// The domain of an `EffectClaims::Matches("Domain", MethodName)` call, when
/// `Call` is one.
fn ClaimDomainCall(Call:&syn::ExprCall) -> Option<String> {
	let syn::Expr::Path(Func) = &*Call.func else {
		return None;
	};

	let Segments:Vec<&syn::PathSegment> = Func.path.segments.iter().collect();

	let Last = Segments.last()?;

	let Previous = Segments.get(Segments.len().checked_sub(2)?)?;

	match (Previous.ident == "EffectClaims", Last.ident == "Matches") {
		(true, true) => {},

		_ => return None,
	}

	match Call.args.len() {
		2 => {},

		_ => return None,
	}

	let syn::Expr::Lit(Value) = Call.args.first()? else {
		return None;
	};

	let Domain = match &Value.lit {
		syn::Lit::Str(Text) => Text.value(),

		_ => return None,
	};

	match IsMethodArgument(Call.args.get(1)) {
		true => Some(Domain),

		false => None,
	}
}

/// Whether an expression is the `EffectClaims` module path.
fn IsEffectClaims(Expression:&syn::Expr) -> bool {
	let syn::Expr::Path(Each) = Expression else {
		return false;
	};

	match Each.path.segments.last() {
		Some(Value) => Value.ident == "EffectClaims",

		None => false,
	}
}

/// Whether one call argument is `MethodName`, optionally behind a reference.
fn IsMethodArgument(Argument:Option<&syn::Expr>) -> bool {
	let Some(Argument) = Argument else {
		return false;
	};

	match Argument {
		syn::Expr::Reference(Each) => IsMethod(&Each.expr),

		_ => IsMethod(Argument),
	}
}

/// The predicate forms one `match` states.
fn MatchForms(
	Whole:&syn::Expr,

	Each:&syn::ExprMatch,

	Table:&Claims::Table,
) -> Predicate::Enum {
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
