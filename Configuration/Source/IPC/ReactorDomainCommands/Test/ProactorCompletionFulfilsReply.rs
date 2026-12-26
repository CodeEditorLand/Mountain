//! # LibraryMountain::IPC::ReactorDomainCommands::Test::ProactorCompletionFulfilsReply: one completion fulfils its reply and emits one event

#[test]
fn Fn() {
	super::Support::Run(async {
		use Reactor::Actor::{Outbox, Proactor};
		use serde_json::{Value, json};
		use tokio::sync::oneshot;

		use super::super::DomainProactor::{
			Completion,
			Event,
			Struct as DomainProactor,
		};

		let (Reply, Response) = oneshot::channel::<Result<Value, String>>();

		let mut ProactorInstance = DomainProactor;

		let mut Out = Outbox::<Event::Enum>::new();

		ProactorInstance.completed(
			Completion::Struct {
				wire:"storage:close",
				outcome:Ok(json!({ "closed": true })),
				reply:Reply,
			},
			&mut Out,
		);

		let Received = Response.await.expect("reply fulfilled");

		assert_eq!(Received, Ok(json!({ "closed": true })));

		let Events:Vec<Event::Enum> = Out.into_iter().collect();

		assert_eq!(Events.len(), 1);

		match &Events[0] {
			Event::Enum::Completed { wire, ok } => {
				assert_eq!(*wire, "storage:close");

				assert!(*ok);
			},
		}

		// A failed outcome is delivered unchanged and reports `ok = false`.
		let (Reply, Response) = oneshot::channel::<Result<Value, String>>();

		let mut Out = Outbox::<Event::Enum>::new();

		ProactorInstance.completed(
			Completion::Struct {
				wire:"environment:get",
				outcome:Err("boom".to_string()),
				reply:Reply,
			},
			&mut Out,
		);

		let Received = Response.await.expect("reply fulfilled");

		assert_eq!(Received, Err("boom".to_string()));

		let Events:Vec<Event::Enum> = Out.into_iter().collect();

		assert_eq!(Events.len(), 1);

		match &Events[0] {
			Event::Enum::Completed { wire, ok } => {
				assert_eq!(*wire, "environment:get");

				assert!(!*ok);
			},
		}
	});
}
