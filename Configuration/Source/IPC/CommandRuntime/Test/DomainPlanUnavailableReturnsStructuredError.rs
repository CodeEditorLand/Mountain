//! # LibraryMountain::IPC::CommandRuntime::Test::DomainPlanUnavailableReturnsStructuredError: unavailable and degraded plans answer structured errors

#[test]
fn Fn() {
	super::Support::Run(async {
		use Reactor::Capability::Capability::Capability;
		use Reactor::Capability::Fallback::Fallback;
		use Reactor::Capability::Plan::Plan;
		use Reactor::Capability::Requirement::Requirement;
		use Reactor::Capability::Route::Route;
		use serde_json::json;
		use Store::Foundation::Vocabulary::IPC as Wire;

		use super::super::{Dispatch, Plan as CommandPlan};

		let StorageClose = Capability::new("storage.close");

		// `storage:close` resolves to `Unavailable` only when the capability is
		// missing from the available set: an `Unavailable` requirement whose
		// capability is still present in `Available` resolves to `Native`.
		let mut WithoutClose = CommandPlan::Available::Fn::<Slice::Domain>();

		assert!(WithoutClose.remove(StorageClose));

		// A plan assembled with an `Unavailable` requirement and without the
		// capability answers a structured error naming the wire and capability,
		// never a fallback.
		let MissingUnavailable = Plan::assemble(
			&[Requirement::new(StorageClose, Fallback::Unavailable)],
			&WithoutClose,
		);

		assert_eq!(
			MissingUnavailable.resolve(StorageClose),
			Some(Route::Unavailable)
		);

		assert_eq!(
			Dispatch::TryWithPlan::Fn::<Slice::Domain>(
				Wire::Storage::Close::Const,

				&[],

				&MissingUnavailable
			)
			.await,

			Some(Err(
				"storage:close: capability storage.close unavailable in the current reactor plan"
					.to_string()
			))
		);

		// With the capability still available the plan selects the native
		// route, regardless of the declared `Unavailable` fallback.
		let AvailableUnavailable = Plan::assemble(
			&[Requirement::new(StorageClose, Fallback::Unavailable)],
			&CommandPlan::Available::Fn::<Slice::Domain>(),
		);

		assert_eq!(
			AvailableUnavailable.resolve(StorageClose),
			Some(Route::Native)
		);

		// `Degraded` is resolved by the plan but has no registered alternate
		// handler in this slice, so it returns a structured error.
		let DegradedPlan = Plan::assemble(
			&[Requirement::new(StorageClose, Fallback::Degraded)],
			&WithoutClose,
		);

		assert_eq!(DegradedPlan.resolve(StorageClose), Some(Route::Degraded));

		assert_eq!(
			Dispatch::TryWithPlan::Fn::<Slice::Domain>(Wire::Storage::Close::Const, &[], &DegradedPlan)
				.await,

			Some(Err(
				"storage:close: degraded fallback for capability storage.close is not registered"
					.to_string()
			))
		);

		// A capability absent from the plan is not native and returns `None`.
		let EmptyPlan = Plan::default();

		assert_eq!(
			Dispatch::TryWithPlan::Fn::<Slice::Domain>(
				Wire::Storage::Close::Const,
				&[],
				&EmptyPlan
			)
			.await,
			None
		);

		// A decode error on a native wire is answered without dispatch.
		let FullPlan = CommandPlan::Current::Fn::<Slice::Domain>();

		assert_eq!(
			Dispatch::TryWithPlan::Fn::<Slice::Domain>(
				Wire::Environment::Get::Const,
				&[json!(42)],
				FullPlan
			)
			.await,
			Some(Err("Argument environment key must be a string".to_string()))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;