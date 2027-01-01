//! # LibraryMountain::Test::RPC_Dispatch::Dispatch::All_Dispatch_Rows_Resolve: All_Dispatch_Rows_Resolve

/// Asserts every generated dispatch row resolves through both entry points.
#[test]
fn Fn() {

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

		assert_eq!(
			Generated::RPC::Dispatch_Method(Row.Shape, Row.Method)
				.unwrap_or_else(|| {
					panic!("dispatch method {} {}", Row.Shape, Row.Method)
				})
				.Surface,

			Row.Surface
		);

		Assert_Handler(Resolve(Row.Surface), Row.Shape, Some(Row.Method));

		Assert_Handler(
			Resolve_Method(Row.Shape, Row.Method),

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

use LibraryMountain::{
	Generated,
	RPC::Dispatch::{
		Outcome::DispatchOutcomeEnum as Outcome,
		Resolve::Fn as Resolve,
		Resolve_Method::Fn as Resolve_Method,
	},
};

use crate::Support::Assert_Handler::Fn as Assert_Handler;
