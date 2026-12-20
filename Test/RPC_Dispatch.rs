//! # Mountain::Test::RPC_Dispatch: generated RPC dispatch adapter test
//!
//! ## Contract
//!
//! - `All_Dispatch_Rows_Resolve`: asserts the generated `Generated::RPC` tables
//!   hold 172 handlers, 1037 methods, 565 dispatch rows and 3 gaps, and that
//!   every dispatch row resolves through `Find_Dispatch`, `Dispatch_Method`,
//!   `Dispatch::Resolve` and `Dispatch::Resolve_Method` to a `Handler` outcome
//!   carrying the matching dispatch row.
//! - `Explicit_Gaps_Are_Reported`: asserts the 3 gap shapes
//!   (`MainThreadInteractiveShape`, `MainThreadMeteredConnectionShape`,
//!   `MainThreadThemingShape`) have `EmptyShapeMethods` gap rows, resolve to
//!   the `Gap` outcome for both shape and method surfaces, and have no dispatch
//!   or method rows.
//! - `Handler_And_Method_Rows_Resolve`: asserts every `HANDLERS` row resolves
//!   to `Handler` or `Gap` and every `METHODS` row resolves to `Handler`, with
//!   a dispatch row exactly for `MainThread*Shape` methods.
//! - `Unknown_Surfaces_Discard`: asserts malformed and unknown surfaces and
//!   methods resolve to the explicit `Discard` outcome with a reason.
//! - `MUST` fail when a dispatch row does not resolve, a gap shape resolves as
//!   a handler, or an unknown surface resolves as a handler (mechanism:
//!   `assert_eq!`/`panic!`).
//!
//! ## Limits
//!
//! - Classifies table rows only; it does not execute handlers or replay RPC
//!   frames.
//! - Requires `Water_Generated`; compiled out of the default feature set.
//! - Reads the checked-in generated `RPC.rs`; does not regenerate it.

#![cfg(feature = "Water_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use Mountain::{Generated, RPC::Dispatch};

/// A dispatch row must resolve to a handler with the same dispatch row.
fn Assert_Handler(Outcome:Dispatch::Outcome, Shape:&str, Method:Option<&str>) {
	match Outcome {
		Dispatch::Outcome::Handler { Handler, Dispatch: Row } => {
			assert_eq!(
				Handler.Surface.strip_prefix("ExtHostRPC/"),
				Some(Shape),
				"handler surface for {Shape}"
			);
			assert_eq!(Handler.Shape, Shape, "handler shape for {Shape}");
			assert_eq!(Handler.Side, "MainThread", "handler side for {Shape}");
			assert_eq!(Handler.Provider, "Passthrough", "provider for {Shape}");

			if let Some(Method) = Method {
				let Row = Row.unwrap_or_else(|| {
					panic!("missing dispatch row for {Shape}/{Method}")
				});

				assert_eq!(Row.Shape, Shape, "dispatch shape for {Shape}");
				assert_eq!(Row.Method, Method, "dispatch method for {Shape}");
			} else {
				assert!(Row.is_none(), "unexpected dispatch row for {Shape}");
			}
		},

		Other => panic!("expected Handler for {Shape}: {Other:?}"),
	}
}

/// Asserts every generated dispatch row resolves through both entry points.
#[test]
fn All_Dispatch_Rows_Resolve() {
	assert_eq!(Generated::RPC::COUNT, 172, "handler count");
	assert_eq!(Generated::RPC::HANDLERS.len(), 172, "handler rows");
	assert_eq!(Generated::RPC::METHOD_COUNT, 1037, "method count");
	assert_eq!(Generated::RPC::METHODS.len(), 1037, "method rows");
	assert_eq!(Generated::RPC::DISPATCH_COUNT, 565, "dispatch count");
	assert_eq!(Generated::RPC::DISPATCH.len(), 565, "dispatch rows");
	assert_eq!(Generated::RPC::GAP_COUNT, 3, "gap count");
	assert_eq!(Generated::RPC::GAPS.len(), 3, "gap rows");

	for Row in Generated::RPC::DISPATCH {
		let Found = Generated::RPC::Find_Dispatch(Row.Surface)
			.unwrap_or_else(|| panic!("find dispatch {}", Row.Surface));

		assert_eq!(Found.Shape, Row.Shape);
		assert_eq!(Found.Method, Row.Method);

		let By_Pair = Generated::RPC::Dispatch_Method(Row.Shape, Row.Method)
			.unwrap_or_else(|| {
				panic!("dispatch method {} {}", Row.Shape, Row.Method)
			});

		assert_eq!(By_Pair.Surface, Row.Surface);

		Assert_Handler(
			Dispatch::Resolve(Row.Surface),
			Row.Shape,
			Some(Row.Method),
		);

		Assert_Handler(
			Dispatch::Resolve_Method(Row.Shape, Row.Method),
			Row.Shape,
			Some(Row.Method),
		);

		assert!(
			Generated::RPC::METHODS
				.iter()
				.any(|Method| Method.Surface == Row.Surface),
			"dispatch surface must have a method row: {}",
			Row.Surface
		);
	}
}

/// Asserts the 3 explicit gap shapes report `Gap` and have no rows.
#[test]
fn Explicit_Gaps_Are_Reported() {
	let Expected = [
		("ExtHostRPC/MainThreadInteractiveShape", "MainThreadInteractiveShape"),
		(
			"ExtHostRPC/MainThreadMeteredConnectionShape",
			"MainThreadMeteredConnectionShape",
		),
		("ExtHostRPC/MainThreadThemingShape", "MainThreadThemingShape"),
	];

	assert_eq!(Generated::RPC::GAPS.len(), Expected.len(), "gap rows");

	for (Surface, Shape) in Expected {
		let Row = Generated::RPC::GAPS
			.iter()
			.find(|Row| Row.Surface == Surface)
			.unwrap_or_else(|| panic!("gap row for {Surface}"));

		assert_eq!(Row.Shape, Shape, "gap shape for {Surface}");

		assert_eq!(Row.Reason, "EmptyShapeMethods", "gap reason for {Surface}");

		assert!(Generated::RPC::Gap_Known(Surface), "gap known {Surface}");

		assert!(
			Generated::RPC::Find_Gap(Surface).is_some(),

			"find gap {Surface}"
		);

		assert_eq!(
			Generated::RPC::Gap_Shape(Shape).map(|Row| Row.Surface),

			Some(Surface),

			"gap shape lookup for {Shape}"
		);

		match Dispatch::Resolve(Surface) {
			Dispatch::Outcome::Gap(Gap) => {
				assert_eq!(Gap.Surface, Surface, "resolved gap surface");

				assert_eq!(Gap.Shape, Shape, "resolved gap shape");

				assert_eq!(
					Gap.Reason, "EmptyShapeMethods",

					"resolved gap reason"
				);
			},

			Other => panic!("expected Gap for {Surface}: {Other:?}"),
		}

		match Dispatch::Resolve_Method(Shape, "$missing") {
			Dispatch::Outcome::Gap(Gap) => {
				assert_eq!(Gap.Surface, Surface, "pair gap surface");

				assert_eq!(Gap.Shape, Shape, "pair gap shape");

				assert_eq!(Gap.Reason, "EmptyShapeMethods", "pair gap reason");
			},

			Other => panic!("expected Gap for {Shape}: {Other:?}"),
		}

		assert!(
			Generated::RPC::DISPATCH.iter().all(|Row| Row.Shape != Shape),

			"gap shape has no dispatch rows: {Shape}"
		);

		assert!(
			Generated::RPC::METHODS.iter().all(|Row| Row.Shape != Shape),

			"gap shape has no method rows: {Shape}"
		);
	}
}

/// Asserts every handler and method row resolves; gaps keep their shapes.
#[test]
fn Handler_And_Method_Rows_Resolve() {

	for Row in Generated::RPC::HANDLERS {
		let Outcome = Dispatch::Resolve(Row.Surface);

		if Generated::RPC::GAPS.iter().any(|Gap| Gap.Shape == Row.Shape) {
			match Outcome {
				Dispatch::Outcome::Gap(Gap) => {
					assert_eq!(
						Gap.Shape, Row.Shape,

						"gap precedence for {}",

						Row.Shape
					);
				},

				Other => panic!("expected Gap for {}: {Other:?}", Row.Surface),
			}

			continue;
		}

		match Outcome {
			Dispatch::Outcome::Handler { Handler, Dispatch: None } => {
				assert_eq!(Handler.Surface, Row.Surface, "handler surface");

				assert_eq!(Handler.Shape, Row.Shape, "handler shape");
			},

			Other => panic!("expected Handler for {}: {Other:?}", Row.Surface),
		}
	}

	for Row in Generated::RPC::METHODS {
		let Expected_Dispatch = Row.Shape.starts_with("MainThread");

		match Dispatch::Resolve(Row.Surface) {
			Dispatch::Outcome::Handler { Handler, Dispatch: Dispatch } => {
				assert_eq!(Handler.Shape, Row.Shape, "method handler shape");

				assert_eq!(
					Dispatch.is_some(),

					Expected_Dispatch,

					"dispatch presence for {}",

					Row.Surface
				);
			},

			Other => panic!("expected Handler for {}: {Other:?}", Row.Surface),
		}

		match Dispatch::Resolve_Method(Row.Shape, Row.Method) {
			Dispatch::Outcome::Handler { Handler, Dispatch: Dispatch } => {
				assert_eq!(Handler.Shape, Row.Shape, "pair handler shape");

				assert_eq!(
					Dispatch.is_some(),

					Expected_Dispatch,

					"pair dispatch presence for {}",

					Row.Surface
				);
			},

			Other => panic!("expected Handler for {}: {Other:?}", Row.Surface),
		}
	}
}

/// Asserts malformed and unknown surfaces are explicitly discarded.
#[test]
fn Unknown_Surfaces_Discard() {

	let Cases = [
		("not-an-rpc", "Malformed_Surface"),

		("ExtHostRPC/MainThreadWorkspaceShape/extra", "Malformed_Surface"),

		("ExtHostRPC/NoSuchShape", "Unknown_Surface"),

		("ExtHostRPC/MainThreadWorkspaceShape/$missing", "Unknown_Method"),
	];

	for (Surface, Reason) in Cases {
		match Dispatch::Resolve(Surface) {
			Dispatch::Outcome::Discard(Actual) => {
				assert_eq!(Actual, Reason, "discard reason for {Surface}");
			},

			Other => panic!("expected Discard for {Surface}: {Other:?}"),
		}
	}

	match Dispatch::Resolve_Method("NoSuchShape", "$missing") {
		Dispatch::Outcome::Discard("Unknown_Method") => {},

		Other => panic!("expected Discard for unknown shape: {Other:?}"),
	}

	match Dispatch::Resolve_Method("MainThreadWorkspaceShape", "$missing") {
		Dispatch::Outcome::Discard("Unknown_Method") => {},

		Other => panic!("expected Discard for unknown method: {Other:?}"),
	}
}
