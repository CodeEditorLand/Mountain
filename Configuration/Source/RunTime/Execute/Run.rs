//! # LibraryMountain::RunTime::Execute::Run: direct effect execution
//!
//! ## Contract
//!
//! - `Trait::Run(Effect) -> Result<TOutput, TError>`: applies `Effect` to the
//!   required capability provider; off an Echo worker the work is submitted to
//!   the scheduler at `Priority::Normal` and awaited over a oneshot channel.
//! - `MUST` apply the effect inline when `Echo::Scheduler::InWorker::Fn()`
//!   holds:
//!   submitting to the same bounded pool can stall when every worker waits on a
//!   child and costs a second scheduler hop.
//! - Refuses a closed oneshot reply channel with `Error_Common::Enum::IPCError`
//!   ("Effect execution canceled; oneshot channel closed.") (mechanism:
//!   `Result` through `M!(Take_Ok_Or(...))`).
//!
//! ## Limits
//!
//! - Does not deliver a result to a cancelled caller: when the awaiting future
//!   is dropped, the spawned task logs the failed send and discards the result.
//! - Does not retry or bound execution time: `RunWithRetry` and
//!   `RunWithTimeout` own those.

use std::sync::Arc;

use Common::{
	Effect::{Action, RunTime::Trait},
	Environment::Requires::{self, Trait as _},
	Error::Common as Error_Common,
};
use Echo::Task::Priority::Enum as Priority;
use async_trait::async_trait;

use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};

#[async_trait]
impl Trait for ApplicationRunTime {
	/// Applies `Effect` inline on an Echo worker, otherwise submits it to the
	/// Echo scheduler at `Priority::Normal` and awaits the oneshot reply.
	///
	/// # Errors
	///
	/// Returns the effect's own error, or `Error_Common::Enum::IPCError` when
	/// the oneshot channel closes before the task replies.
	async fn Run<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect:Action::Struct<Arc<TCapabilityProvider>, TError, TOutput>,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,
		<Self as Common::Environment::Has::Trait>::EnvironmentType:
			Requires::Trait<TCapabilityProvider>,
		TError: From<Error_Common::Enum> + Send + Sync + 'static,
		TOutput: Send + Sync + 'static, {
		let (ResultSender, ResultReceiver) =
			tokio::sync::oneshot::channel::<Result<TOutput, TError>>();

		let CapabilityProvider:Arc<TCapabilityProvider> =
			self.Environment.Require();

		// Already on an Echo worker: awaiting another submission to the same
		// bounded pool can stall it when every worker is a parent waiting on
		// a child, and it costs a second scheduler hop. Run the effect inline.
	if Echo::Scheduler::InWorker::Fn() {
			return Effect.Apply(CapabilityProvider).await;
		}

		self.Scheduler.Submit(
			async move {
				if ResultSender
					.send(Effect.Apply(CapabilityProvider).await)
					.is_err()
				{
					dev_log!(
						"lifecycle",
						"error: [ApplicationRunTime] Failed to send effect \
						 result; receiver was dropped."
					);
				}
			},
			Priority::Normal,
		);

		M!(Take_Ok_Or(ResultReceiver.await, Result, _, {
			let Message = "Effect execution canceled; oneshot channel closed."
				.to_string();

			dev_log!("lifecycle", "error: {}", Message);

			Err(Error_Common::Enum::IPCError { Description:Message }.into())
		}))
	}
}
