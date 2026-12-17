//! # Mountain::Environment::DebugProvider
//!
//! ## What this is
//!
//! `Debug::Service::Trait` for `MountainEnvironment`: the single impl block
//! delegates `RegisterDebugConfigurationProvider`,
//! `RegisterDebugAdapterDescriptorFactory`, `StartDebugging`, `SendCommand` and
//! `StopDebugging` to the child modules (`ConnectPipeServerAdapter`,
//! `ConnectServerAdapter`, `RegisterDebugAdapterDescriptorFactory`,
//! `RegisterDebugConfigurationProvider`, `SendCommand`,
//! `SpawnExecutableAdapter`, `StartDebugging`, `StopDebugging`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: child errors propagate as `Common::Enum`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

use CommonLibrary::{Debug, Debug::Service::Trait as _, Error::Common};
use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use super::MountainEnvironment::MountainEnvironment;

#[async_trait]
impl Debug::Service::Trait for MountainEnvironment {
	async fn RegisterDebugConfigurationProvider(
		&self,

		DebugType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		RegisterDebugConfigurationProvider::Fn(
			self,
			DebugType,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	async fn RegisterDebugAdapterDescriptorFactory(
		&self,

		DebugType:String,

		FactoryHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		RegisterDebugAdapterDescriptorFactory::Fn(
			self,
			DebugType,
			FactoryHandle,
			SideCarIdentifier,
		)
		.await
	}

	async fn StartDebugging(
		&self,

		FolderURI:Option<Url>,

		Configuration:Value,
	) -> Result<String, Common::Enum> {
		StartDebugging::Fn(self, FolderURI, Configuration).await
	}

	async fn SendCommand(
		&self,

		SessionID:String,

		Command:String,

		Arguments:Value,
	) -> Result<Value, Common::Enum> {
		SendCommand::Fn(self, SessionID, Command, Arguments).await
	}

	async fn StopDebugging(
		&self,

		SessionID:String,
	) -> Result<(), Common::Enum> {
		StopDebugging::Fn(self, SessionID).await
	}
}
