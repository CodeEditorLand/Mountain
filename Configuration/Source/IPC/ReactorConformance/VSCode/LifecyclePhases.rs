//! # LibraryMountain::IPC::ReactorConformance::VSCode::LifecyclePhases: VS Code lifecycle-phase oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::LifecyclePhases`.
//! - With `ReactorLifecycle`, exercises the real `LifecyclePhase` handle
//!   against expectations copied from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/
//!   lifecycle/common/lifecycle.ts` (the `LifecyclePhase` numeric values and
//!   `LifecyclePhaseToString` labels) and `lifecycleService.ts` (initial
//!   `Starting` phase, the phase setter and equal-value idempotence), cited per
//!   check.
//! - Without `ReactorLifecycle`, the suite holds one `Unsupported` check naming
//!   the missing feature.
//!
//! ## Limits
//!
//! - VS Code's `phase` setter throws `'Lifecycle cannot go backwards'` when
//!   asked for a lower phase (`lifecycleService.ts:92-95`); Mountain's
//!   `SetPhase` ignores lower and equal requests. That lower-phase divergence
//!   is not asserted here.
//! - `when(phase)` barriers, `PhaseNotify` wake-ups, startup kind, shutdown
//!   events and the `lifecycleState` context key are outside this suite.
//! - Each check uses a fresh `LifecyclePhase::default()` handle.

/// Builds the `VSCode::LifecyclePhases` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::LifecyclePhases";

	#[cfg(feature = "ReactorLifecycle")]
	{
		use crate::{
			ApplicationState::State::FeatureState::Runtime::LifecyclePhase::{
				Phase::Label as PhaseLabel,
				RuntimeLifecyclePhaseRow as Lifecycle,
			},
			IPC::ReactorConformance::Runtime::Run,
			Lifecycle::{Eventually, Ready, Restored, Starting},
		};
		use super::Check::Fn as Verify;

		let Values = "VSCode::LifecyclePhases::Values";

		let Transitions = "VSCode::LifecyclePhases::Transitions";

		let mut Checks: Vec<Check> = Vec::new();

		// Oracle: lifecycle.ts:193-221 (`LifecyclePhase` enum: Starting = 1,
		// Ready = 2, Restored = 3, Eventually = 4).
		Checks.push(Verify(
			"phase-values-match-upstream-enum",
			Values,
			Family,
			|| {
				assert_eq!(Starting, 1);

				assert_eq!(Ready, 2);

				assert_eq!(Restored, 3);

				assert_eq!(Eventually, 4);
			},
		));

		// Oracle: lifecycleService.ts:38-39 (`_phase` starts at
		// `LifecyclePhase.Starting` and the `phase` getter returns it).
		Checks.push(Verify(
			"fresh-state-starts-at-starting",
			Values,
			Family,
			|| {
				let State = Lifecycle::default();

				assert_eq!(State.GetPhase(), Starting);

				assert_eq!(State.GetPhase(), 1);
			},
		));

		// Oracle: lifecycleService.ts:92-109 (the phase setter accepts a
		// higher phase and publishes it; `Ready`, `Restored` and `Eventually`
		// are reached in that order).
		Checks.push(Verify(
			"forward-transitions-advance-phase",
			Transitions,
			Family,
			|| {
				let State = Lifecycle::default();

				Run(async {
					State.SetPhase(Ready).await;

					assert_eq!(State.GetPhase(), Ready);

					State.SetPhase(Restored).await;

					assert_eq!(State.GetPhase(), Restored);

					State.SetPhase(Eventually).await;

					assert_eq!(State.GetPhase(), Eventually);
				});
			},
		));

		// Oracle: lifecycleService.ts:97-99 (`if (this._phase === value) {
		// return; }`: setting the current phase is a no-op). Repeated equal
		// phase requests leave the phase unchanged.
		Checks.push(Verify(
			"equal-phase-requests-are-idempotent",
			Transitions,
			Family,
			|| {
				let State = Lifecycle::default();

				Run(async {
					State.SetPhase(Ready).await;

					State.SetPhase(Ready).await;

					assert_eq!(State.GetPhase(), Ready);

					State.SetPhase(Eventually).await;

					State.SetPhase(Eventually).await;

					assert_eq!(State.GetPhase(), Eventually);
				});
			},
		));

		// Oracle: lifecycle.ts:224-231 (`LifecyclePhaseToString` maps Starting,
		// Ready, Restored and Eventually to those exact names).
		Checks.push(Verify(
			"phase-labels-match-upstream-names",
			"VSCode::LifecyclePhases::Labels",
			Family,
			|| {
				assert_eq!(PhaseLabel(Starting), "Starting");

				assert_eq!(PhaseLabel(Ready), "Ready");

				assert_eq!(PhaseLabel(Restored), "Restored");

				assert_eq!(PhaseLabel(Eventually), "Eventually");
			},
		));

		Suite::new("VSCode::LifecyclePhases", Family, Checks)
	}

	#[cfg(not(feature = "ReactorLifecycle"))]
	{
		Suite::new(
			"VSCode::LifecyclePhases",
			Family,
			vec![Check::Unsupported(
				"VSCode::LifecyclePhases/feature-off",
				"VSCode::LifecyclePhases::Values",
				Family,
				"ReactorLifecycle not compiled: no lifecycle-phase reactor is available to exercise",
			)],
		)
	}
}

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;
