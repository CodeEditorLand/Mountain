//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Create: Create

impl Struct {
	/// Creates a new `Struct` by parsing terminal options from a
	/// `serde_json::Value` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Name` exceeds 128 bytes, the shell path exceeds
	/// 1,024 bytes, more than 100 arguments are supplied, or an argument
	/// exceeds 4,096 bytes.
	pub fn Create(
		Identifier:u64,

		Name:String,

		OptionsValue:&Value,

		DefaultShellPath:String,
	) -> Result<Self, String> {
		// Validate name length
		if Name.len() > MaxTerminalNameLength {
			return Err(format!(
				"Terminal name exceeds maximum length of {} bytes",
				MaxTerminalNameLength
			));
		}

		let ShellPath = M!(OptionsValue
			|> Key("shellPath")
			|> Texted
			|> Or(DefaultShellPath.as_str()))
		.to_string();

		// Validate shell path length
		if ShellPath.len() > MaxShellPathLength {
			return Err(format!(
				"Shell path exceeds maximum length of {} bytes",
				MaxShellPathLength
			));
		}

		let ShellArguments = match M!(OptionsValue |> Key("shellArgs")) {
			Some(Value::Array(Array)) => {
				let Args:Vec<String> = Array
					.iter()
					.filter_map(Value::as_str)
					.map(String::from)
					.collect();

				// Validate argument count
				if Args.len() > MaxShellArguments {
					return Err(format!(
						"Shell arguments exceed maximum count of {}",
						MaxShellArguments
					));
				}

				// Validate individual argument lengths
				for Argument in &Args {
					if Argument.len() > MaxArgumentLength {
						return Err(format!(
							"Shell argument exceeds maximum length of {} bytes",
							MaxArgumentLength
						));
					}
				}

				Args
			},

			_ => Vec::new(),
		};

		// A more complete implementation would parse the `env` object.
		Ok(Self {
			CurrentWorkingDirectory:M!(OptionsValue
			|> Key("cwd")
			|> Texted
			|> Map(PathBuf::from)),
			EnvironmentVariables:None,
			Identifier,
			IsPTY:true,
			Name,
			OSProcessIdentifier:None,
			PTYInputTransmitter:None,
			PTYMaster:None,
			ProcessWaitHandle:None,
			ReaderTaskHandle:None,
			ShellArguments,
			ShellPath,
			ShellType:None,
			Title:String::new(),
		})
	}
}

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::Mutex;
use portable_pty::MasterPty;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::Mutex as TokioMutex;
use tokio::sync::mpsc as TokioMPSC;
use tokio::task::JoinHandle;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxTerminalNameLength::Const as MaxTerminalNameLength;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxShellPathLength::Const as MaxShellPathLength;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxShellArguments::Const as MaxShellArguments;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxArgumentLength::Const as MaxArgumentLength;
