//! # Mountain::RunTime::Execute::Run
//!
//! ## What this is
//!
//! `Trait::Run` for `ApplicationRunTime`: submits an `Action::Struct` to the
//! Echo work-stealing scheduler at `Priority::Normal` and awaits the oneshot
//! reply.
//!
//! ## What it refuses
//!
//! - A dropped result receiver: logs an error; a closed oneshot channel maps to
//!   `Common::Enum::IPCError` ("Effect execution canceled").

use std::sync::Arc;

use Common::{
	Effect::{Action, RunTime::Trait},
	Environment::Requires::{self, Trait as _},
	Error::Common,
};

use Echo::Task::Priority::Enum as Priority;

use async_trait::async_trait;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

#[async_trait]
impl Trait for ApplicationRunTime {

	async fn Run<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect:Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,

		<Self as Common::Environment::Has::Trait>::EnvironmentType:
			Requires::Trait<TCapabilityProvider>,

		TError: From<Common::Enum> + Send + Sync + 'static,

		TOutput: Send + Sync + 'static, {
		let (ResultSender, ResultReceiver) =
			tokio::sync::oneshot::channel::<Result<TOutput, TError>>();

		let CapabilityProvider:Arc<TCapabilityProvider> =
			self.Environment.Require();

		// Already on an Echo worker: awaiting another submission to the same
		// bounded pool can stall it when every worker is a parent waiting on
		// a child, and it costs a second scheduler hop. Run the effect inline.
		if Echo::Scheduler::InWorker() {
			return Effect.Apply(CapabilityProvider).await;
		}

		let Task = async move {
			let Result = Effect.Apply(CapabilityProvider).await;

			if ResultSender.send(Result).is_err() {
				dev_log!(
					"lifecycle",

					"error: [ApplicationRunTime] Failed to send effect \
					 result; receiver was dropped."
				);
			}
		};

		self.Scheduler.Submit(Task, Priority::Normal);

		M!(Take_Ok_Or(ResultReceiver.await, Result, _, {
			let Message = "Effect execution canceled; oneshot channel closed."
				.to_string();

			dev_log!("lifecycle", "error: {}", Message);

			Err(Common::Enum::IPCError { Description:Message }.into())
		}))
	}
}
