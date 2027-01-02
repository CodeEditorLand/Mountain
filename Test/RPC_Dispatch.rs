//! # LibraryMountain::Test::RPC_Dispatch: generated RPC dispatch adapter test
//!
//! ## Contract
//!
//! - `All_Dispatch_Rows_Resolve`: asserts the generated `Generated::RPC` tables
//!   are non-empty, that each exported count (`COUNT`, `METHOD_COUNT`,
//!   `DISPATCH_COUNT`, `GAP_COUNT`) equals its row array length, and that
//!   every dispatch row resolves through `Find_Dispatch`, `Dispatch_Method`,
//!   `Resolve::Fn` and `Resolve_Method::Fn` to a `Handler` outcome carrying the
//!   matching dispatch row.
//! - `Explicit_Gaps_Are_Reported`: asserts every expected gap shape
//!   (`MainThreadInteractiveShape`, `MainThreadMeteredConnectionShape`,
//!   `MainThreadThemingShape`) has an `EmptyShapeMethods` gap row, resolves to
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
//! - Requires `Surface_Generated`; compiled out of the default feature set.
//! - Reads the checked-in generated `RPC.rs`; does not regenerate it.

#![cfg(feature = "Surface_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "RPC_Dispatch/Dispatch.rs"]
pub mod Dispatch;

#[path = "RPC_Dispatch/Support.rs"]
mod Support;
