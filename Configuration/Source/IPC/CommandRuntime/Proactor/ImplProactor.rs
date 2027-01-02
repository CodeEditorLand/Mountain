//! # LibraryMountain::IPC::CommandRuntime::Proactor::ImplProactor: Proactor trait implementation

impl ::Reactor::Actor::Proactor::Proactor for super::Struct {
	type Completion = super::Completion::Struct;

	type Event = super::Event::Enum;

	fn completed(
		&mut self,

		Completion: Self::Completion,

		Out: &mut ::Reactor::Actor::Outbox::Outbox<Self::Event>,
	) {
		let super::Completion::Struct { wire, outcome, reply } = Completion;

		let Succeeded = outcome.is_ok();

		let _ = reply.send(outcome);

		Out.push(super::Event::Enum::Completed { wire, ok: Succeeded });
	}
}