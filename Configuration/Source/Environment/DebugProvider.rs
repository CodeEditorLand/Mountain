//! # LibraryMountain::Environment::DebugProvider: debug provider facade
//!
//! ## Contract
//!
//! - `Debug::Trait` for `MountainEnvironment`: the impl delegates
//!   `RegisterDebugConfigurationProvider`,
//!   `RegisterDebugAdapterDescriptorFactory`, `StartDebugging`, `SendCommand`
//!   and `StopDebugging` to the child modules.
//! - `MUST` propagate child errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level: each child owns its debug operation.
//!
//! Cohesive mechanism: the Debug::Trait impl delegates to the child modules;
//! splitting the impl would separate one provider surface.

/// Connects to a debug adapter over a Unix pipe or Windows named pipe.
pub mod ConnectPipeServerAdapter;

/// Connects to a debug adapter via a TCP host:port endpoint.
pub mod ConnectServerAdapter;

/// Registers adapter descriptor factories keyed by debug type.
pub mod RegisterDebugAdapterDescriptorFactory;

/// Registers configuration provider callbacks keyed by debug type.
pub mod RegisterDebugConfigurationProvider;

/// Forwards a DAP command to an active debug adapter session.
pub mod SendCommand;

/// Spawns a debug adapter as a child process from a configured executable.
pub mod SpawnExecutableAdapter;

/// Initiates a new debug session from a folder URI and configuration.
pub mod StartDebugging;

/// Gracefully disconnects and tears down a running debug session.
pub mod StopDebugging;

use Common::{Debug, Debug::Trait as _, Error::Common as Error_Common};

use async_trait::async_trait;

use serde_json::Value;

use url::Url;

use super::MountainEnvironment::MountainEnvironment;

#[async_trait]
impl Debug::Trait for MountainEnvironment {

	/// Registers a debug configuration provider for `DebugType`.
	async fn RegisterDebugConfigurationProvider(
		&self,

		DebugType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterDebugConfigurationProvider::Fn(
			self,

			DebugType,

			ProviderHandle,

			SideCarIdentifier,
		)
		.await
	}

	/// Registers a debug adapter descriptor factory for `DebugType`.
	async fn RegisterDebugAdapterDescriptorFactory(
		&self,

		DebugType:String,

		FactoryHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterDebugAdapterDescriptorFactory::Fn(
			self,

			DebugType,

			FactoryHandle,

			SideCarIdentifier,
		)
		.await
	}

	/// Starts a debug session for the given configuration.
	async fn StartDebugging(
		&self,

		FolderURI:Option<Url>,

		Configuration:Value,
	) -> Result<String, Error_Common::Enum> {
		StartDebugging::Fn(self, FolderURI, Configuration).await
	}

	/// Forwards a DAP command to the active session.
	async fn SendCommand(
		&self,

		SessionID:String,

		Command:String,

		Arguments:Value,
	) -> Result<Value, Error_Common::Enum> {
		SendCommand::Fn(self, SessionID, Command, Arguments).await
	}

	/// Stops a debug session and notifies the extension host.
	async fn StopDebugging(
		&self,

		SessionID:String,
	) -> Result<(), Error_Common::Enum> {
		StopDebugging::Fn(self, SessionID).await
	}
}
