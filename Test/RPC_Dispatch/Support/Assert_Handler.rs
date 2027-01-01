//! # LibraryMountain::Test::RPC_Dispatch::Support::Assert_Handler: shared test helper

/// A dispatch row must resolve to a handler with the same dispatch row.
pub fn Fn(Outcome: Outcome, Shape: &str, Method: Option<&str>) {
	match Outcome {
		Outcome::Handler { Handler, Dispatch: Row } => {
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

use LibraryMountain::{
	Generated,
	RPC::Dispatch::{
		Outcome::DispatchOutcomeEnum as Outcome,
		Resolve::Fn as Resolve,
		Resolve_Method::Fn as Resolve_Method,
	},
};
