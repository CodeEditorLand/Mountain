//! # LibraryMountain::Environment::Workspace::CommandProvider::Types::CommandHandler: command dispatch strategy

/// Command dispatch strategy.
///
/// Commands are either implemented as native Rust functions or
/// delegated to extension sidecar processes via RPC.
#[Rail::gated]
pub enum TypesCommandHandler<R: Runtime + 'static> {
	/// A command handled by a native, asynchronous Rust function.
	Native(
		/// The native handler function.
		fn(
			AppHandle<R>,

			WebviewWindow<R>,

			Arc<ApplicationRunTime>,

			Value,
		)
			-> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>>,
	),

	/// A command implemented in an extension and proxied to a sidecar.
	Proxied {
		/// Sidecar that owns the extension host.
		SideCarIdentifier: String,

		/// Command identifier inside the extension host.
		CommandIdentifier: String,
	},

	/// A command owned by the UI side, reached through the composition's
	/// relay. Registered only where a relay exists - see `Command::Relay`.
	/// Carries no logic: the owner holds the behaviour, this holds the id.
	///
	/// Absent, not merely skipped, where the composition composes no relay:
	/// the variant does not exist, so a stray reference is a compile error.
	#[Rail::when("Capability/CommandRelay")]
	Relay(Arc<dyn CommandRelay>),
}

use std::{future::Future, pin::Pin, sync::Arc};

use Common::{
	Command::{Executor, Executor::CommandExecutor as _},
	Error::Common as Error_Common,
	IPC::DTO::Target,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Runtime, WebviewWindow};
use Vine::Client;

use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
#[Rail::when("Capability/CommandRelay")]
use crate::Command::Relay::CommandRelay::RelayCommandRelay as CommandRelay;
