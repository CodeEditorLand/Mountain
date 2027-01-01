//! # Protocol::Delegation::Service::Body::Shape: which delegation shape a body is.

/// Which delegation shape a body is, and the call it makes.
///
/// The uniform body is one expression, optionally wrapped in `return`: an
/// `.await` of a call whose first argument is `self` and whose last argument
/// is `request.into_inner()`. The two dispatchers pass the `Request` wrapper
/// itself. Anything else - an extra statement, a different call shape - is
/// `Special`, because a generator cannot assume it.
pub(crate) fn Fn(Body:&syn::Block) -> (String, String) {

	let Special = (String::from("Special"), Written(Body));

	let [Statement] = Body.stmts.as_slice() else {
		return Special;
	};

	let syn::Stmt::Expr(Expression, _) = Statement else {
		return Special;
	};

	let Expression = match Expression {
		syn::Expr::Return(Return) => {
			M!(Take_Some_Or(Return.expr.as_deref(), Each, return Special))
		},

		Other => Other,
	};

	let syn::Expr::Await(Await) = Expression else {
		return Special;
	};

	let syn::Expr::Call(Call) = Await.base.as_ref() else {
		return Special;
	};

	let Written = Written(&syn::Expr::Call(Call.clone()));

	// The call must be `Handler(self, <request>)`: `self` passed first, and the
	// request either consumed by `into_inner()` or passed whole. A generator
	// may not infer a delegation from the last argument merely mentioning a
	// method named `into_inner`.
	let SelfPassed = match Call.args.first() {
		Some(syn::Expr::Path(Each)) => Each.path.is_ident("self"),

		_ => false,
	};

	let Request = |Expression:&syn::Expr| {
		match Expression {
			syn::Expr::Path(Each) => Each.path.is_ident("request"),

			_ => false,
		}
	};

	match (SelfPassed, Call.args.iter().last()) {
		(true, Some(syn::Expr::MethodCall(Each))) => {
			let Consumes = match &*Each.receiver {
				syn::Expr::Path(Path) => Path.path.is_ident("request"),

				_ => false,
			};

			match (Each.method == "into_inner", Each.args.is_empty(), Consumes)

			{
				(true, true, true) => (String::from("Uniform"), Written),

				_ => Special,
			}
		},

		(true, Some(Each)) => {
			match Request(Each) {
				true => (String::from("Dispatcher"), Written),

				false => Special,
			}
		},

		_ => Special,
	}
}

use super::Written::Fn as Written;
