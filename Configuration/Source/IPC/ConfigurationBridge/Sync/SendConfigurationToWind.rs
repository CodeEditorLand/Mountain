//! # LibraryMountain::IPC::ConfigurationBridge::Sync::SendConfigurationToWind: send configuration to Wind frontend via IPC

impl IPCConfigurationBridge {
	/// Send configuration to Wind frontend via IPC
	pub(in crate::IPC::ConfigurationBridge) async fn SendConfigurationToWind(
		&self,

		config: WindDesktopConfiguration,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Sending configuration to Wind"
		);

		// Get the IPC server
		match self
			.runtime
			.Environment
			.ApplicationHandle
			.try_state::<crate::IPC::TauriIPCServer::Server::TauriIPCServer::ServerTauriIPCServer>(
		) {
			Some(ipc_server) => {
				let config_json = M!(serde_json::to_value(config)
					|> Context("Failed to serialize configuration"))?;

				M!(ipc_server.send(Store::Foundation::Vocabulary::IPC::Configuration::Update::Const, config_json).await
					|> Context("Failed to send configuration to Wind"))?;
			},

			None => {
				return Err("IPC Server not found".to_string());
			},
		}

		Ok(())
	}
}

use super::*;
