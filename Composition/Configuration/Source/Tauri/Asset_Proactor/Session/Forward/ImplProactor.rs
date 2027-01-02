//! # MountainComposition::Tauri::Asset_Proactor::Session::Forward::ImplProactor: Proactor trait implementation

impl ProactorTrait for super::Struct {
	type Completion = Completion<Task_Result, String>;

	type Event = Completion<Task_Result, String>;

	fn completed(
		&mut self,

		Completion: Self::Completion,

		out: &mut Outbox<Self::Event>,
	) {
		out.push(Completion);
	}
}

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Proactor::Proactor as ProactorTrait;
use ::Reactor::Operation::Completion::Completion;

use crate::Tauri::Asset_Proactor::Session::Task_Result::Enum as Task_Result;