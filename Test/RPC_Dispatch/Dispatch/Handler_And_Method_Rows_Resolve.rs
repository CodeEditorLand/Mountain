//! # LibraryMountain::Test::RPC_Dispatch::Dispatch::Handler_And_Method_Rows_Resolve: Handler_And_Method_Rows_Resolve

/// Asserts every handler and method row resolves; gaps keep their shapes.
#[test]
fn Fn() {

	for Row in Generated::RPC::HANDLERS {
		let Outcome = Resolve(Row.Surface);

		if Generated::RPC::GAPS.iter().any(|Gap| Gap.Shape == Row.Shape) {
			match Outcome {
				Outcome::Gap(Gap) => {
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
			Outcome::Handler { Handler, Dispatch: None } => {
				assert_eq!(Handler.Surface, Row.Surface, "handler surface");

				assert_eq!(Handler.Shape, Row.Shape, "handler shape");
			},

			Other => panic!("expected Handler for {}: {Other:?}", Row.Surface),
		}
	}

	for Row in Generated::RPC::METHODS {
		let Expected_Dispatch = Row.Shape.starts_with("MainThread");

		match Resolve(Row.Surface) {
			Outcome::Handler { Handler, Dispatch: Dispatch } => {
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

		match Resolve_Method(Row.Shape, Row.Method) {
			Outcome::Handler { Handler, Dispatch: Dispatch } => {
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

use LibraryMountain::{
	Generated,
	RPC::Dispatch::{
		Outcome::DispatchOutcomeEnum as Outcome,
		Resolve::Fn as Resolve,
		Resolve_Method::Fn as Resolve_Method,
	},
};

use crate::Support::Assert_Handler::Fn as Assert_Handler;
