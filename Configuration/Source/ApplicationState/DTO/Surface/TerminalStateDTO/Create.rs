//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Create: Create

impl SurfaceTerminalStateDTO {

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

		// `env` is a `Record<string, string | null>` in VS Code's
		// `IShellLaunchConfig`: a string sets the variable, `null` removes it
		// from the inherited environment. Non-string scalars are stringified so
		// numeric values from contributed profiles still reach the shell.
		let EnvironmentVariables = match OptionsValue.get("env") {
			Some(Value::Object(Map)) => {
				let mut Variables:BBTreeMap<String, Option<String>> =
					BBTreeMap::new();

				for (Key, Raw) in Map {
					Variables.insert(
						Key.to_string(),

						match Raw {
							Value::String(Text) => Some(Text.to_string()),

							Value::Null => None,

							Other => Some(Other.to_string()),
						},
					);
				}

				Some(Variables)
			},

			_ => None,
		};

		Ok(Self {
			Columns:M!(OptionsValue |> Key("cols") |> Numbered |> Map(|N| N.min(u16::MAX as u64) as u16) |> Default).max(1),
			CurrentWorkingDirectory:M!(OptionsValue
				|> Key("cwd")
				|> Texted
				|> Map(PathBuf::from)),
			EnvironmentVariables,
			Identifier,
			IsPTY:true,
			Name,
			OSProcessIdentifier:None,
			PTYInputTransmitter:None,
			PTYMaster:None,
			PTYStarted:false,
			PendingOutput:Vec::new(),
			ProcessKiller:None,
			ProcessWaitHandle:None,
			ReplaySeed:None,
			ReaderTaskHandle:None,
			RestoredFromID:0,
			Rows:M!(OptionsValue |> Key("rows") |> Numbered |> Map(|N| N.min(u16::MAX as u64) as u16) |> Default).max(1),
			ShellArguments,
			ShellIntegrationNonce:String::new(),
			ShellPath,
			ShellType:None,
			Title:String::new(),
		})
	}
}

use std::{path::PathBuf, sync::Arc};

use bbtree::unsync::BBTreeMap;

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};

use crate::ApplicationState::DTO::Surface::TerminalStateDTO::{
	SurfaceTerminalStateDTO,
	Support::{
		MaxArgumentLength::Const as MaxArgumentLength,
		MaxShellArguments::Const as MaxShellArguments,
		MaxShellPathLength::Const as MaxShellPathLength,
		MaxTerminalNameLength::Const as MaxTerminalNameLength,
	},
};
