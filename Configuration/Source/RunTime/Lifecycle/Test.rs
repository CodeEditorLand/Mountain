//! # LibraryMountain::RunTime::Lifecycle::Test: reload/restart lifecycle state-machine proofs
//!
//! ## Contract
//!
//! - Proves the canonical phase order, that every flow plan is a strictly
//!   ordered non-empty subsequence of it, that the restart flows include the
//!   process-supervisor stop and session-scope release phases, and that the
//!   machine refuses out-of-order, skipped, stale-generation and terminal
//!   transitions.
//! - Proves the transition ledger is bounded and sequence-monotonic across
//!   generations.

use super::*;

#[test]
fn Canonical_Order_Is_Quiesce_Through_Restore() {
	let Labels: Vec<&str> =
		Phase::ALL.iter().map(|Current| Current.Label()).collect();

	assert_eq!(
		Labels,
		vec![
			"quiesce",
			"save-persistence",
			"stop-process-supervisor",
			"release-session-scope",
			"start",
			"readiness",
			"restore",
		]
	);

	for (Index, Current) in Phase::ALL.iter().enumerate() {
		assert_eq!(Current.Index(), Index);

		assert_eq!(Phase::From_Str(Current.Label()), Some(*Current));
	}

	assert_eq!(Phase::From_Str("Quiesce"), None);

	assert_eq!(Phase::From_Str(""), None);
}

#[test]
fn Every_Flow_Plan_Is_A_Strict_Subsequence_Of_The_Canonical_Order() {
	for Flow_Value in Flow::ALL {
		assert_eq!(Flow::From_Str(Flow_Value.Label()), Some(*Flow_Value));

		let Planned = Flow_Value.Phases();

		assert!(!Planned.is_empty(), "{} has no phases", Flow_Value.Label());

		let mut Previous: Option<usize> = None;

		for Current in Planned {
			let Index = Current.Index();

			if let Some(Previous_Index) = Previous {
				assert!(
					Index > Previous_Index,
					"{} reorders or repeats {}",
					Flow_Value.Label(),
					Current.Label()
				);
			}

			Previous = Some(Index);
		}

		assert_eq!(Planned[0], Phase::Quiesce);

		assert!(Planned.contains(&Phase::Save_Persistence));

		assert!(Planned.contains(&Phase::Start));
	}

	assert_eq!(Flow::From_Str("Window_Reload"), None);

	assert_eq!(Flow::From_Str(""), None);
}

#[test]
fn Restart_Flows_Include_Supervisor_Stop_And_Session_Release() {
	for Flow_Value in [Flow::Extension_Host_Restart, Flow::Update_Restart] {
		assert!(
			Flow_Value.Phases().contains(&Phase::Stop_Process_Supervisor),
			"{}",
			Flow_Value.Label()
		);

		assert!(
			Flow_Value.Phases().contains(&Phase::Release_Session_Scope),
			"{}",
			Flow_Value.Label()
		);
	}

	assert!(
		Flow::Debug_Service_Reload
			.Phases()
			.contains(&Phase::Stop_Process_Supervisor)
	);

	// Debug reload's start owner releases the session before spawning; a
	// separate phase after start would erase the fresh generation.
	assert!(
		!Flow::Debug_Service_Reload
			.Phases()
			.contains(&Phase::Release_Session_Scope)
	);

	assert!(
		!Flow::Window_Reload.Phases().contains(&Phase::Stop_Process_Supervisor)
	);

	assert!(
		!Flow::Workspace_Reload
			.Phases()
			.contains(&Phase::Stop_Process_Supervisor)
	);
}

#[test]
fn Begin_Completes_And_Refuses_Skipped_Or_Out_Of_Order_Phases() {
	let mut Machine = Machine::New(Flow::Extension_Host_Restart);

	assert_eq!(Machine.State(), State::Idle);

	assert!(matches!(
		Machine.Complete(0, Phase::Quiesce),
		Err(Refusal::Not_Active)
	));

	assert_eq!(Machine.Begin().expect("begin").Generation, 1);

	assert_eq!(Machine.Phase(), Some(Phase::Quiesce));

	assert!(matches!(Machine.Begin(), Err(Refusal::Already_Active)));

	assert!(matches!(
		Machine.Complete(1, Phase::Save_Persistence),
		Err(Refusal::Phase_Mismatch { .. })
	));

	for Current in Flow::Extension_Host_Restart.Phases() {
		assert_eq!(
			Machine.Complete(1, *Current).expect("ordered phase").Generation,
			1
		);
	}

	assert_eq!(Machine.State(), State::Ready);

	assert_eq!(Machine.Completed(), Flow::Extension_Host_Restart.Phases());

	assert!(matches!(
		Machine.Complete(1, Phase::Restore),
		Err(Refusal::Already_Terminal)
	));
}

#[test]
fn Stale_Generation_Is_Rejected_After_A_New_Run_Begins() {
	let mut Machine = Machine::New(Flow::Window_Reload);

	let First = Machine.Begin().expect("begin");

	let Generation = First.Generation;

	Machine.Complete(Generation, Phase::Quiesce).expect("quiesce");

	Machine.Complete(Generation, Phase::Save_Persistence).expect("save");

	Machine.Complete(Generation, Phase::Start).expect("start");

	Machine.Complete(Generation, Phase::Restore).expect("restore");

	assert_eq!(Machine.State(), State::Ready);

	let Second = Machine.Begin().expect("second begin");

	assert_eq!(Second.Generation, Generation + 1);

	assert!(matches!(
		Machine.Complete(Generation, Phase::Quiesce),

		Err(Refusal::Stale_Generation { Supplied, Current })
			if Supplied == Generation && Current == Second.Generation
	));

	assert!(matches!(
		Machine.Fail(Generation, Phase::Quiesce, "late"),
		Err(Refusal::Stale_Generation { .. })
	));

	assert_eq!(Machine.Phase(), Some(Phase::Quiesce));
}

#[test]
fn Failure_Is_Terminal_And_A_New_Generation_Resets_Completed() {
	let mut Machine = Machine::New(Flow::Workspace_Reload);

	let Generation = Machine.Begin().expect("begin").Generation;

	Machine.Complete(Generation, Phase::Quiesce).expect("quiesce");

	Machine.Complete(Generation, Phase::Save_Persistence).expect("save");

	let Failed = Machine
		.Fail(Generation, Phase::Start, "workspace read failed")
		.expect("fail");

	assert_eq!(Failed.To, State::Failed);

	assert_eq!(Machine.State(), State::Failed);

	assert_eq!(Machine.Failure(), Some("workspace read failed"));

	assert!(matches!(
		Machine.Complete(Generation, Phase::Start),
		Err(Refusal::Already_Terminal)
	));

	assert_eq!(Machine.Begin().expect("restart").Generation, Generation + 1);

	assert_eq!(Machine.Phase(), Some(Phase::Quiesce));

	assert_eq!(Machine.Completed(), &[] as &[Phase]);

	assert_eq!(Machine.Failure(), None);
}

#[test]
fn Apply_Dispatches_Typed_Events() {
	let mut Machine = Machine::New(Flow::Update_Restart);

	let Generation = Machine.Apply(Event::Begin).expect("begin").Generation;

	assert!(matches!(
		Machine.Apply(Event::Complete { Generation, Phase: Phase::Readiness }),
		Err(Refusal::Phase_Mismatch { .. })
	));

	for Current in Flow::Update_Restart.Phases() {
		Machine
			.Apply(Event::Complete { Generation, Phase: *Current })
			.expect("ordered event");
	}

	assert_eq!(Machine.State(), State::Ready);
}

#[test]
fn History_Is_Bounded_And_Sequences_Monotonic() {
	let mut Machine = Machine::New(Flow::Window_Reload);

	let Mutations = HISTORY_CAPACITY * 2;

	for _ in 0..Mutations {
		let Generation = Machine.Begin().expect("begin").Generation;

		for Current in Flow::Window_Reload.Phases() {
			Machine.Complete(Generation, *Current).expect("phase");
		}
	}

	let History = Machine.History();

	assert_eq!(History.len(), HISTORY_CAPACITY);

	let mut Previous: u64 = 0;

	for Record in &History {
		assert!(Record.Sequence > Previous);

		Previous = Record.Sequence;
	}

	let Snapshot = Machine.Snapshot();

	assert_eq!(Snapshot.History, HISTORY_CAPACITY);

	assert_eq!(Snapshot.Sequence, Machine.Sequence());

	assert_eq!(Snapshot.Flow, Flow::Window_Reload);

	assert_eq!(Snapshot.State, State::Ready);
}
