//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Invocation::ExecuteCommandOrForward: command executor with Cocoon fallback
//!
//! ## Contract
//!
//! - `Fn(&Arc<ApplicationRunTime>, CommandInvocation::Struct, &str) ->
//!   Result<Value, String>`: executes one command through Mountain's executor
//!   and forwards to Cocoon's `ExtHostCommands` only when the executor reports
//!   `CommandNotFound`.
//!
//! ## Limits
//!
//! - Forwards through `ProxyCocoon` with the invocation's fallback method,
//!   parameters and timeout; other errors pass through unchanged.

/// Executes one command through Mountain's executor and forwards to Cocoon's
/// `ExtHostCommands` only when the executor reports `CommandNotFound`.
pub(crate) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Invocation:super::super::CommandInvocation::Struct,

	LogLabel:&str,
) -> Result<Value, String> {

	let command_executor:Arc<dyn Executor::Trait> =
		run_time.Environment.Require();

	let CommandID = Invocation.CommandID;

	let Args = Invocation.Args;

	match M!(command_executor.ExecuteCommand(CommandID.clone(), Args).await |> Text)

	{
		Err(E) if super::IsCommandNotFound::Fn(&E) => {
			dev_log!(
				"commands",

				"[{}] '{}' missing from Mountain registry; forwarding to \
				 Cocoon extension host.",
				LogLabel,

				CommandID
			);

			ProxyCocoon(
				run_time,

				Target::Enum::ExtHostCommands,

				&Invocation.FallbackMethod,

				Invocation.FallbackParams,

				Invocation.FallbackTimeout,
			)
			.await
		},

		Other => Other,
	}
}

use std::sync::Arc;

use Common::{
	Command::{Executor, Executor::Trait as _},
	Environment::Requires::Trait as _,
	IPC::DTO::Target,
};

use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
	dev_log,
};
