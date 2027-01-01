//! # LibraryMountain::Test::RPC_Dispatch::Dispatch::Explicit_Gaps_Are_Reported: Explicit_Gaps_Are_Reported

/// Asserts the 3 explicit gap shapes report `Gap` and have no rows.
#[test]
fn Fn() {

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

		match Resolve(Surface) {
			Outcome::Gap(Gap) => {
				assert_eq!(Gap.Surface, Surface, "resolved gap surface");

				assert_eq!(Gap.Shape, Shape, "resolved gap shape");

				assert_eq!(
					Gap.Reason, "EmptyShapeMethods",

					"resolved gap reason"
				);
			},

			Other => panic!("expected Gap for {Surface}: {Other:?}"),
		}

		match Resolve_Method(Shape, "$missing") {
			Outcome::Gap(Gap) => {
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

use LibraryMountain::{
	Generated,
	RPC::Dispatch::{
		Outcome::DispatchOutcomeEnum as Outcome,
		Resolve::Fn as Resolve,
		Resolve_Method::Fn as Resolve_Method,
	},
};

use crate::Support::Assert_Handler::Fn as Assert_Handler;
