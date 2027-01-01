//! # LibraryMountain::RunTime::Execute::Run: direct effect execution
//!
//! ## Contract
//!
//! - `Trait::Run(Effect) -> Result<TOutput, TError>`: applies `Effect` to the
//!   required capability provider. Off an Echo worker the work is submitted at
//!   `Priority::Normal` and awaited over a oneshot channel: with `ReactorLanes`
//!   the effect is admitted on the `Normal` lane and spawned directly on Tokio;
//!   without the feature it is submitted to the Echo scheduler.
//! - `MUST` apply the effect inline when `Echo::Scheduler::InWorker::Fn()`
//!   holds: submitting to the same bounded pool can stall when every worker
//!   waits on a child and costs a second scheduler hop. The inline fast path
//!   stays active with `ReactorLanes`.
//! - With `ReactorLanes`, `MUST` also apply the effect inline when
//!   `Hosted::Execution::InLane::Fn()` holds: the caller is already an admitted
//!   lane task holding its permit, so acquiring another permit for a nested
//!   effect could exhaust the lane with its own children.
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
//! - Under `ReactorLanes`, waiting for a `Normal` lane permit delays the caller
//!   in its own task; it does not queue an extra spawned task.

#[async_trait]
impl EffectRunTime for ApplicationRunTime {
	/// Applies `Effect` inline on an Echo worker, otherwise admits it on the
	/// `Normal` execution lane (with `ReactorLanes`) or submits it to the Echo
	/// scheduler at `Priority::Normal`, then awaits the oneshot reply.
	///
	/// # Errors
	///
	/// Returns the effect's own error, or `Error_Common::Enum::IPCError` when
	/// the oneshot channel closes before the task replies.
	async fn Run<TCapabilityProvider, TError, TOutput>(
		&self,

		Effect: Action::EffectActionRow<
			Arc<TCapabilityProvider>,
			TError,
			TOutput,
		>,
	) -> Result<TOutput, TError>
	where
		TCapabilityProvider: ?Sized + Send + Sync + 'static,
		<Self as Common::Environment::Has::EnvironmentHas>::EnvironmentType:
			Requires::EnvironmentRequires<TCapabilityProvider>,
		TError: From<Error_Common::ErrorCommon> + Send + Sync + 'static,
		TOutput: Send + Sync + 'static, {
		let (ResultSender, ResultReceiver) =
			tokio::sync::oneshot::channel::<Result<TOutput, TError>>();

		let CapabilityProvider: Arc<TCapabilityProvider> =
			self.Environment.Require();

		// Already on an Echo worker: awaiting another submission to the same
		// bounded pool can stall it when every worker is a parent waiting on
		// a child, and it costs a second scheduler hop. Run the effect inline.
		if Echo::Scheduler::InWorker::Fn() {
			return Effect.Apply(CapabilityProvider).await;
		}

		// Already inside an admitted ReactorLanes task: mirror the Echo
		// worker rule and run the nested effect inline so it cannot deadlock
		// on the lane permit its caller already holds.
		#[cfg(feature = "ReactorLanes")]
		if Hosted::Execution::InLane::Fn() {
			return Effect.Apply(CapabilityProvider).await;
		}

		let Operation = async move {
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
		};

		#[cfg(feature = "ReactorLanes")]
		let _LaneTask = crate::RunTime::Execute::ReactorLanes::Submit::Fn(
			crate::RunTime::Execute::ReactorLanes::Lane::ReactorLanesLaneEnum::Normal,

			Operation,
		)
		.await;

		#[cfg(not(feature = "ReactorLanes"))]
		self.Scheduler.Submit(Operation, Priority::Normal);

		M!(Take_Ok_Or(ResultReceiver.await, Result, _, {
			let Message = "Effect execution canceled; oneshot channel closed."
				.to_string();

			dev_log!("lifecycle", "error: {}", Message);

			Err(Error_Common::ErrorCommon::IPCError { Description: Message }
				.into())
		}))
	}
}

use std::sync::Arc;

use Common::{
	Effect::{Action, RunTime::EffectRunTime},
	Environment::Requires::{self, EnvironmentRequires as _},
	Error::Common as Error_Common,
};
#[cfg(not(feature = "ReactorLanes"))]
use Echo::Task::Priority::TaskPriorityEnum as Priority;
use async_trait::async_trait;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
