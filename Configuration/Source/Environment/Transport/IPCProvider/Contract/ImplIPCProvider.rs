//! # LibraryMountain::Environment::Transport::IPCProvider::Contract::ImplIPCProvider: leaf

#[async_trait]
impl IPC::Provider::Trait for MountainEnvironment {
	/// Sends a fire-and-forget notification to a specified sidecar.
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,
	) -> Result<(), Error_Common::Enum> {
		#[cfg(feature = "ReactorBestEffort")]
		{
			let Start = crate::IPC::DevLog::NowNano::Fn();

			let (Outcome, Answer) =
				match super::super::ReactorBestEffort::Submit::Fn(
					SideCarIdentifier.clone(),
					Method.clone(),
					Parameters,
				) {
					::Reactor::BestEffort::Outcome::Queued { .. }
					| ::Reactor::BestEffort::Outcome::Delivered { .. } => ("accepted", Ok(())),

					::Reactor::BestEffort::Outcome::Degraded {
						fallback,
						..
					} => {
						(
							"degraded",
							Err(Error_Common::Enum::IPCError {
								Description:fallback,
							}),
						)
					},

					::Reactor::BestEffort::Outcome::Dropped { reason } => {
						(
							"dropped",
							Err(Error_Common::Enum::IPCError {
								Description:reason,
							}),
						)
					},

					::Reactor::BestEffort::Outcome::Skipped { reason } => {
						(
							"skipped",
							Err(Error_Common::Enum::IPCError {
								Description:reason,
							}),
						)
					},

					::Reactor::BestEffort::Outcome::Failed {
						error, ..
					} => {
						(
							"error",
							Err(Error_Common::Enum::IPCError {
								Description:error,
							}),
						)
					},
				};

			crate::otel_span!(
				Common::Generated::TelemetrySchema::Event::IPCSideCarNotify.Id(),
				Start,
				&[
					(
						Common::Generated::TelemetrySchema::OTelAttributes::SideCar,
						SideCarIdentifier.as_str()
					),
					(
						Common::Generated::TelemetrySchema::OTelAttributes::Method,
						Method.as_str()
					),
					(
						Common::Generated::TelemetrySchema::OTelAttributes::Outcome,
						Outcome
					),
				]
			);

			Answer
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			let Start = crate::IPC::DevLog::NowNano::Fn();

			let (Outcome, Answer) =
				match Client::Connection::IsClientConnected::Fn(
					&SideCarIdentifier,
				) {
					true => {
						match Client::Dispatch::SendNotification::Fn(
							SideCarIdentifier.clone(),
							Method.clone(),
							Parameters,
						)
						.await
						{
							Ok(()) => ("sent", Ok(())),

							Err(Error) => {
								(
									"error",
									Err(Error_Common::Enum::IPCError {
										Description:Error.to_string(),
									}),
								)
							},
						}
					},

					false => {
						let Depth = Queue::Operations::Enqueue::Fn(
							&SideCarIdentifier,
							Method.clone(),
							Parameters,
						);

						dev_log!(
							"ipc",
							"sidecar '{}' not connected; queued notification \
						 (depth {})",
							SideCarIdentifier,
							Depth
						);

						("queued", Ok(()))
					},
				};

			crate::otel_span!(
				Common::Generated::TelemetrySchema::Event::IPCSideCarNotify.Id(),
				Start,
				&[
					(
						Common::Generated::TelemetrySchema::OTelAttributes::SideCar,
						SideCarIdentifier.as_str()
					),
					(
						Common::Generated::TelemetrySchema::OTelAttributes::Method,
						Method.as_str()
					),
					(
						Common::Generated::TelemetrySchema::OTelAttributes::Outcome,
						Outcome
					),
				]
			);

			Answer
		}
	}

	/// Sends an ordered batch of notifications to one sidecar.
	async fn SendNotificationBatchToSideCar(
		&self,

		SideCarIdentifier:String,

		Notifications:Vec<(String, Value)>,
	) -> Result<(), Error_Common::Enum> {
		#[cfg(feature = "ReactorBestEffort")]
		{
			let Start = crate::IPC::DevLog::NowNano::Fn();

			let mut Outcome = "accepted";

			let mut Answer:Result<(), Error_Common::Enum> = Ok(());

			for (Method, Parameters) in Notifications {
				let Submitted = super::super::ReactorBestEffort::Submit::Fn(
					SideCarIdentifier.clone(),
					Method,
					Parameters,
				);

				if !matches!(
					&Submitted,
					::Reactor::BestEffort::Outcome::Queued { .. }
						| ::Reactor::BestEffort::Outcome::Delivered { .. }
				) {
					Outcome = match Submitted.kind() {
						::Reactor::BestEffort::OutcomeKind::Degraded => {
							"degraded"
						},

						::Reactor::BestEffort::OutcomeKind::Dropped => {
							"dropped"
						},

						::Reactor::BestEffort::OutcomeKind::Skipped => {
							"skipped"
						},

						_ => "error",
					};

					Answer = Err(Error_Common::Enum::IPCError {
						Description:Submitted
							.detail()
							.unwrap_or("notification batch submission failed")
							.to_string(),
					});

					break;
				}
			}

			crate::otel_span!(
				Common::Generated::TelemetrySchema::Event::IPCSideCarNotifyBatch.Id(),
				Start,
				&[
					(
						Common::Generated::TelemetrySchema::OTelAttributes::SideCar,
						SideCarIdentifier.as_str()
					),
					(
						Common::Generated::TelemetrySchema::OTelAttributes::Outcome,
						Outcome
					),
				]
			);

			Answer
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			let Start = crate::IPC::DevLog::NowNano::Fn();

			let Answer = match Client::Connection::IsClientConnected::Fn(
				&SideCarIdentifier,
			) {
				true => {
					let mut Failure = None;

					for (Method, Parameters) in Notifications {
						if let Err(Error) =
							Client::Dispatch::SendNotification::Fn(
								SideCarIdentifier.clone(),
								Method,
								Parameters,
							)
							.await
						{
							Failure = Some(Error_Common::Enum::IPCError {
								Description:Error.to_string(),
							});

							break;
						}
					}

					match Failure {
						Some(Error) => Err(Error),

						None => Ok(()),
					}
				},

				false => {
					let Depth = Queue::Operations::EnqueueBatch::Fn(
						&SideCarIdentifier,
						Notifications,
					);

					dev_log!(
						"ipc",
						"sidecar '{}' not connected; queued notification batch \
					 (depth {})",
						SideCarIdentifier,
						Depth
					);

					Ok(())
				},
			};

			let Outcome = match &Answer {
				Ok(_) => "sent",

				Err(_) => "error",
			};

			crate::otel_span!(
				Common::Generated::TelemetrySchema::Event::IPCSideCarNotifyBatch.Id(),
				Start,
				&[
					(
						Common::Generated::TelemetrySchema::OTelAttributes::SideCar,
						SideCarIdentifier.as_str()
					),
					(
						Common::Generated::TelemetrySchema::OTelAttributes::Outcome,
						Outcome
					),
				]
			);

			Answer
		}
	}

	/// Sends a request to a specified sidecar and awaits a response.
	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let Answer = SendRequestRaw(
			&SideCarIdentifier,
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		RecordRequestSpan(
			&SideCarIdentifier,
			&Method,
			Start,
			match &Answer {
				Ok(_) => "ok",

				Err(_) => "error",
			},
		);

		WarnIfSlow(&SideCarIdentifier, &Method, ElapsedMilliseconds);

		Answer
	}

	/// Sends a request that can be cancelled through `CancelSignal`.
	async fn SendRequestToSideCarCancellable(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,

		CancelSignal:watch::Receiver<bool>,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let (Answer, Outcome) = SendRequestCancellableRaw(
			&SideCarIdentifier,
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
			CancelSignal,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		RecordRequestSpan(&SideCarIdentifier, &Method, Start, Outcome);

		WarnIfSlow(&SideCarIdentifier, &Method, ElapsedMilliseconds);

		Answer
	}

	/// Sends a request through the per-sidecar priority dispatcher.
	async fn SendRequestToSideCarWithPriority(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,

		Priority:u8,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let Answer = SendRequestWithPriority(
			&SideCarIdentifier,
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
			Priority,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		RecordRequestSpan(
			&SideCarIdentifier,
			&Method,
			Start,
			match &Answer {
				Ok(_) => "ok",

				Err(_) => "error",
			},
		);

		WarnIfSlow(&SideCarIdentifier, &Method, ElapsedMilliseconds);

		Answer
	}

	/// Sends a request coalesced with identical in-flight requests.
	async fn SendRequestToSideCarDeduplicated(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,

		DeduplicationKey:String,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let Answer = SendRequestDeduplicated(
			SideCarIdentifier.clone(),
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
			DeduplicationKey,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		RecordRequestSpan(
			&SideCarIdentifier,
			&Method,
			Start,
			match &Answer {
				Ok(_) => "ok",

				Err(_) => "error",
			},
		);

		WarnIfSlow(&SideCarIdentifier, &Method, ElapsedMilliseconds);

		Answer
	}
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use Common::{Error::Common as Error_Common, IPC, IPC::Provider::Trait as _};
use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot, watch};
use Vine::Client;

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Queue,
	Requests::{
		RecordRequestSpan::Fn as RecordRequestSpan,
		SendRequestCancellableRaw::Fn as SendRequestCancellableRaw,
		SendRequestDeduplicated::Fn as SendRequestDeduplicated,
		SendRequestRaw::Fn as SendRequestRaw,
		SendRequestWithPriority::Fn as SendRequestWithPriority,
		WarnIfSlow::Fn as WarnIfSlow,
	},
};
use crate::dev_log;
