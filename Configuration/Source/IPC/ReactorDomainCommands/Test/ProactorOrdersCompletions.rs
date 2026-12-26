//! # LibraryMountain::IPC::ReactorDomainCommands::Test::ProactorOrdersCompletions: FIFO completions and replies

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;
		use tokio::sync::{mpsc, oneshot};
		use Reactor::Actor::{ProactorHandle, spawn_proactor};

		use super::super::DomainProactor::{
			Completion,
			Event,
			Struct as DomainProactor,
		};

		let (EventSender, mut EventReceiver) =
			mpsc::unbounded_channel::<Event::Enum>();

		let (Handle, Task):(ProactorHandle<Completion::Struct>, _) =
			spawn_proactor(DomainProactor, 8, move |Event| {
				let _ = EventSender.send(Event);
			});

		let Wires = [
			"configuration:onDidChange",
			"environment:get",
			"search:clearCache",
			"storage:close",
			"storage:logStorage",
		];

		let mut Replies = Vec::new();

		for Index in 0..5u32 {
			let (Reply, Response) =
				oneshot::channel::<Result<serde_json::Value, String>>();

			let Wire = Wires[Index as usize];

			let Outcome = if Index == 3 {
				Err(format!("boom-{}", Index))
			} else {
				Ok(json!({ "index":Index }))
			};

			Handle
				.try_send(Completion::Struct {
					wire:Wire,
					outcome:Outcome.clone(),
					reply:Reply,
				})
				.unwrap();

			Replies.push((Index, Wire, Outcome, Response));
		}

		// Each completion fulfils its own caller with the exact outcome.
		for (Index, Wire, Outcome, Response) in Replies {
			let Received = Response.await.expect("reply fulfilled by proactor");

			assert_eq!(Received, Outcome, "reply {Index} for {Wire}");
		}

		drop(Handle);

		Task.await.expect("proactor task ends");

		let mut Events = Vec::new();

		while let Some(Event) = EventReceiver.recv().await {
			Events.push(Event);
		}

		assert_eq!(Events.len(), 5);

		for (Index, Event) in Events.iter().enumerate() {
			match Event {
				Event::Enum::Completed { wire, ok } => {
					assert_eq!(*wire, Wires[Index], "event {Index} wire");

					assert_eq!(*ok, Index != 3, "event {Index} ok");
				},
			}
		}
	});
}
