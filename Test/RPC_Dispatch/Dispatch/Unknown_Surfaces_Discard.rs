//! # LibraryMountain::Test::RPC_Dispatch::Dispatch::Unknown_Surfaces_Discard: Unknown_Surfaces_Discard

/// Asserts malformed and unknown surfaces are explicitly discarded.
#[test]
fn Fn() {

	for (Surface, Reason) in [
		("not-an-rpc", "Malformed_Surface"),

		("ExtHostRPC/MainThreadWorkspaceShape/extra", "Malformed_Surface"),

		("ExtHostRPC/NoSuchShape", "Unknown_Surface"),

		("ExtHostRPC/MainThreadWorkspaceShape/$missing", "Unknown_Method"),
	] {
		match Resolve(Surface) {
			Outcome::Discard(Actual) => {
				assert_eq!(Actual, Reason, "discard reason for {Surface}");
			},

			Other => panic!("expected Discard for {Surface}: {Other:?}"),
		}
	}

	match Resolve_Method("NoSuchShape", "$missing") {
		Outcome::Discard("Unknown_Method") => {},

		Other => panic!("expected Discard for unknown shape: {Other:?}"),
	}

	match Resolve_Method("MainThreadWorkspaceShape", "$missing") {
		Outcome::Discard("Unknown_Method") => {},

		Other => panic!("expected Discard for unknown method: {Other:?}"),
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
