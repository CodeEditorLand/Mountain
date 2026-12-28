//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::Test::ConcurrentWrites: ConcurrentWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first writes, so they race each lazy
		// actor start as well as each other's commands.
		let State = DebugState::default();

		let Seqs = Arc::new(Mutex::new(Vec::new()));

		let mut Tasks = Vec::new();

		for Index in 0..32u32 {
			let State = State.clone();

			let Seqs = Arc::clone(&Seqs);

			Tasks.push(tokio::spawn(async move {
				State
					.AddBreakpoints(vec![BreakpointEntry {
						id:format!("bp-{Index:02}"),

						kind:"source".to_string(),

						uri:format!("file:///source-{Index:02}.rs"),

						line:1,

						column:Some(1),

						enabled:true,

						raw:json!({ "id": format!("bp-{Index:02}") }),
					}])
					.await;

				State
					.RegisterDebugConfigurationProvider(
						format!("type-{Index:02}"),

						Index,

						format!("sidecar-{Index}"),
					)
					.await
					.expect("provider");

				State
					.RegisterDebugSession(DebugSessionEntry {
						SessionID:format!("session-{Index:02}"),

						DebugType:format!("type-{Index:02}"),

						SideCarIdentifier:format!("sidecar-{Index}"),

						StdinSender:None,

						ChildPID:None,
					})
					.await
					.expect("session");

				State
					.RegisterDebugAdapterHandle(
						&format!("session-{Index:02}"),

						Index,
					)
					.await
					.expect("handle");

				let Seq = State.NextDAPSequence().await;

				Seqs.lock().expect("seq lock").push(Seq);

				let Message = json!({ "request_seq": Seq });

				assert!(State.ResolvePendingDAPRequest(Seq, &Message).await);

				assert_eq!(
					State
						.RegisterPendingDAPRequest(Seq)
						.await
						.await
						.expect("response"),

					Message
				);
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.GetBreakpoints().len(), 32);

		assert_eq!(State.GetAllDebugSessions().len(), 32);

		assert_eq!(State.GetAllDebugConfigurationProviders().len(), 32);

		for Index in 0..32u32 {
			let ID = format!("bp-{Index:02}");

			assert!(
				State.GetBreakpoints().iter().any(|Raw| Raw["id"] == json!(ID)),

				"missing breakpoint {ID}"
			);

			let SessionID = format!("session-{Index:02}");

			assert!(
				State.GetDebugSession(&SessionID).is_some(),

				"missing session {SessionID}"
			);

			assert_eq!(
				State.GetDebugAdapterHandle(&SessionID),

				Some(Index),

				"missing adapter handle for {SessionID}"
			);

			assert_eq!(
				State.GetDebugSessionIDByAdapterHandle(Index),

				Some(SessionID.clone())
			);

			assert!(
				State
					.GetDebugConfigurationProvider(&format!("type-{Index:02}"))
					.is_some(),

				"missing provider type-{Index:02}"
			);
		}

		let Active = State
			.GetActiveDebugSessionID()
			.expect("one concurrently registered session is focused");

		assert!(State.GetDebugSession(&Active).is_some());

		let mut Collected = Seqs.lock().expect("seq lock").clone();

		Collected.sort();

		assert_eq!(Collected, (1..=32u64).collect::<Vec<_>>());

		assert_eq!(State.Pending.Read(|Snapshot| Snapshot.NextDAPSeq), 33);

		assert!(
			State
				.Pending
				.Read(|Snapshot| Snapshot.PendingDAPRequests.is_empty())
		);
	});
}

use std::sync::{Arc, Mutex};

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	BreakpointEntry::Struct as BreakpointEntry,
	DebugSessionEntry::Struct as DebugSessionEntry,
	DebugState::Struct as DebugState,
};
