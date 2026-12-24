//! # Track::Predicate::Forms::With: the predicate forms one expression states, resolving EffectClaims calls.

use crate::Track::Declaration::Claims::Table::Type as Table;
use crate::Track::Syntax::Find::IsMethod::Fn as IsMethod;
use super::super::Enum::Type as Predicate;
use super::Claim::ClaimForm::Fn as ClaimForm;
use super::Claim::ClaimDomain::Fn as ClaimDomain;
use super::Claim::ClaimDomainCall::Fn as ClaimDomainCall;
use super::Claim::IsMethodArgument::Fn as IsMethodArgument;
use super::Syntax::MatchForms::Fn as MatchForms;
use super::Syntax::Literal::Fn as Literal;
use super::Syntax::Render::Fn as Render;

/// The predicate forms one expression states, resolving `EffectClaims` calls
/// against `Table`.
pub fn Fn(Expression:&syn::Expr, Table:&Table) -> Predicate {
	match Expression {
		syn::Expr::Paren(Each) => Fn(&Each.expr, Table),

		syn::Expr::Group(Each) => Fn(&Each.expr, Table),

		syn::Expr::Block(Each) => {
			match Each.block.stmts.last() {
				Some(syn::Stmt::Expr(Value, None)) => Fn(Value, Table),

				_ => Predicate::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::Binary(Each) => {
			match Each.op {
				syn::BinOp::And(_) => {
					Predicate::All(vec![
						Fn(&Each.left, Table),
						Fn(&Each.right, Table),
					])
				},

				syn::BinOp::Or(_) => {
					Predicate::Any(vec![
						Fn(&Each.left, Table),
						Fn(&Each.right, Table),
					])
				},

				syn::BinOp::Eq(_) => {
					match (IsMethod(&Each.left), Literal(&Each.right)) {
						(true, Some(Text)) => Predicate::Exact(Text),

						_ => {
							match (IsMethod(&Each.right), Literal(&Each.left)) {
								(true, Some(Text)) => {
									Predicate::Exact(Text)
								},

								_ => {
									Predicate::Unsupported(Render(
										Expression,
									))
								},
							}
						},
					}
				},

				_ => Predicate::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::Unary(Each) => {
			match Each.op {
				syn::UnOp::Not(_) => {
					Predicate::Not(Box::new(Fn(&Each.expr, Table)))
				},

				_ => Predicate::Unsupported(Render(Expression)),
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
						Some(Text) => Predicate::Prefix(Text),

						None => {
							Predicate::Unsupported(Render(Expression))
						},
					}
				},

				("ends_with", 1, true) => {
					match Each.args.first().and_then(Literal) {
						Some(Text) => Predicate::Suffix(Text),

						None => {
							Predicate::Unsupported(Render(Expression))
						},
					}
				},

				_ => Predicate::Unsupported(Render(Expression)),
			}
		},

		syn::Expr::Call(Each) => {
			// `EffectClaims::Matches("Domain", MethodName)`.
			if let Some(Domain) = ClaimDomainCall(Each) {
				return ClaimForm(&Domain, Table, false);
			}

			Predicate::Unsupported(Render(Expression))
		},

		syn::Expr::Match(Each) => MatchForms(Expression, Each, Table),

		_ => Predicate::Unsupported(Render(Expression)),
	}
}
