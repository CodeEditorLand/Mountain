//! # Protocol::Service: the Cocoon service delegation surface
//!
//! ## What this is
//!
//! Reads the `impl CocoonService for CocoonServiceImpl` block and records every
//! method with its request and response types and its delegation shape.
//!
//! ## Why it exists
//!
//! Generation of the delegation is blocked at the language level: a
//! `macro_rules!` cannot be defined inside an impl (measured - the compiler
//! answers "macro definition is not supported in `trait`s or `impl`s"), and a
//! macro invocation inside a `#[async_trait]` impl is not rewritten by the
//! attribute, so a generated `async fn` would not match the trait. The viable
//! route is an emitted impl block, and that needs the shapes to be known first.
//! This is the shape inventory: 116 uniform, 2 dispatchers, 1 special.
//!
//! ## What it refuses
//!
//! - A text scan: the methods are read from the parsed impl.
//! - An assumed shape: a body matching neither known form is `Special`.
//! - A silent skip: a method without a readable request or response type is an
//!   error, because a generator could not emit it.

use std::path::Path;

use quote::ToTokens;

use super::Delegate;

/// The service file, relative to Mountain's root.
pub const SOURCE:&str = "Configuration/Source/RPC/CocoonService.rs";

/// The trait whose impl is read.
pub const TRAIT:&str = "CocoonService";

/// Derive the delegation surface from one Mountain root.
pub fn Fn(Root:&Path) -> Result<Vec<Delegate::Struct>, Vec<String>> {
	let Parsed = crate::Track::Read::Fn(&Root.join(SOURCE))?;

	let Impl = Impl(&Parsed)?;

	let mut Out:Vec<Delegate::Struct> = Vec::new();

	for Each in &Impl.items {
		let syn::ImplItem::Fn(Value) = Each else {
			continue;
		};

		let Name = Value.sig.ident.to_string();

		let Request = Request(&Value.sig).ok_or_else(|| {
			vec![format!("`{Name}` has no readable request type")]
		})?;

		let Response = Response(&Value.sig).ok_or_else(|| {
			vec![format!("`{Name}` has no readable response type")]
		})?;

		let (Kind, Call) = Shape(&Value.block);

		Out.push(Delegate::Struct { Name, Request, Response, Kind, Call });
	}

	match Out.is_empty() {
		true => Err(vec![format!("`{SOURCE}` declares no `{TRAIT}` method")]),

		false => Ok(Out),
	}
}

/// The impl block of the service trait.
fn Impl<'a>(Source:&'a syn::File) -> Result<&'a syn::ItemImpl, Vec<String>> {
	for Each in &Source.items {
		let syn::Item::Impl(Value) = Each else {
			continue;
		};

		let Trait = match &Value.trait_ {
			Some((_, Path, _)) => Path,

			None => continue,
		};

		match Trait.segments.last() {
			Some(Segment) => {
				match Segment.ident == TRAIT {
					true => return Ok(Value),

					false => {},
				}
			},

			None => {},
		}
	}

	Err(vec![format!("`{SOURCE}` has no `impl {TRAIT}`")])
}

/// The request type a method is declared with.
fn Request(Signature:&syn::Signature) -> Option<String> {
	let Arg = Signature.inputs.iter().nth(1)?;

	let syn::FnArg::Typed(Typed) = Arg else {
		return None;
	};

	Deep(&Typed.ty)
}

/// The response type a method is declared with.
///
/// The declared type is `Result<Response<X>, Status>`, so the name wanted is
/// the type `Response` carries.
fn Response(Signature:&syn::Signature) -> Option<String> {
	let syn::ReturnType::Type(_, Type) = &Signature.output else {
		return None;
	};

	Deep(Argument(Type)?)
}

/// The type one generic wrapper carries.
fn Argument(Type:&syn::Type) -> Option<&syn::Type> {
	let syn::Type::Path(Path) = Type else {
		return None;
	};

	let Segment = Path.path.segments.last()?;

	let syn::PathArguments::AngleBracketed(Args) = &Segment.arguments else {
		return None;
	};

	let First = Args.args.first()?;

	let syn::GenericArgument::Type(Type) = First else {
		return None;
	};

	Some(Type)
}

/// The name of the type one wrapper carries, or of the wrapper itself.
fn Deep(Type:&syn::Type) -> Option<String> {
	match Argument(Type) {
		Some(Inner) => Some(Text(Inner)),

		None => Name(Type),
	}
}

/// One type as written, without the spaces a token stream inserts.
fn Text(Type:&syn::Type) -> String {
	Type.to_token_stream().to_string().replace(" :: ", "::")
}

/// The last segment of one path type.
fn Name(Type:&syn::Type) -> Option<String> {
	let syn::Type::Path(Path) = Type else {
		return None;
	};

	Some(Path.path.segments.last()?.ident.to_string())
}

/// Which delegation shape a body is, and the call it makes.
///
/// The uniform body is exactly one expression: an `.await` of a call whose last
/// argument is `request.into_inner()`. The two dispatchers pass the `Request`
/// wrapper itself. Anything else - an extra statement, a different call shape -
/// is `Special`, because a generator cannot assume it.
fn Shape(Body:&syn::Block) -> (String, String) {
	let Special = (String::from("Special"), Written(Body));

	let [Statement] = Body.stmts.as_slice() else {
		return Special;
	};

	let syn::Stmt::Expr(Expression, _) = Statement else {
		return Special;
	};

	let Expression = match Expression {
		syn::Expr::Return(Return) => {
			match Return.expr.as_deref() {
				Some(Each) => Each,

				None => return Special,
			}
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

/// One node as written, without the spaces a token stream inserts.
fn Written<T:quote::ToTokens>(Value:&T) -> String {
	Value
		.to_token_stream()
		.to_string()
		.replace(" :: ", "::")
		.replace(" , ", ", ")
		.replace(" (", "(")
		.replace(" )", ")")
		.replace(" . ", ".")
}

#[cfg(test)]
mod Test {

	use super::Shape;

	/// One body, classified.
	fn Classify(Text:&str) -> String {
		let Block =
			syn::parse_str::<syn::Block>(Text).expect("the fixture must parse");

		Shape(&Block).0
	}

	#[test]
	fn reads_the_uniform_delegation() {
		assert_eq!(
			Classify("{ Handler(self, request.into_inner()).await }"),
			"Uniform"
		);
	}

	#[test]
	fn reads_the_dispatcher() {
		assert_eq!(
			Classify("{ Generic::Dispatcher::Fn(self, request).await }"),
			"Dispatcher"
		);
	}

	#[test]
	fn refuses_a_lookalike_that_consumes_another_value() {
		// `into_inner` on something that is not the request binding.
		assert_eq!(
			Classify("{ Handler(self, payload.into_inner()).await }"),
			"Special"
		);
	}

	#[test]
	fn refuses_a_lookalike_that_does_not_pass_self() {
		assert_eq!(
			Classify("{ Handler(other, request.into_inner()).await }"),
			"Special"
		);
	}

	#[test]
	fn refuses_a_body_with_more_than_one_statement() {
		assert_eq!(
			Classify("{ Log(); Handler(self, request.into_inner()).await }"),
			"Special"
		);
	}
}
