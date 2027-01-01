//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::ImplDebug: ImplDebug

impl std::fmt::Debug for SurfaceTerminalStateDTO {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("TerminalStateDTO")
			.field("Identifier", &self.Identifier)
			.field("Name", &self.Name)
			.field("OSProcessIdentifier", &self.OSProcessIdentifier)
			.field("ShellPath", &self.ShellPath)
			.field("ShellArguments", &self.ShellArguments)
			.field("CurrentWorkingDirectory", &self.CurrentWorkingDirectory)
			.field("EnvironmentVariables", &self.EnvironmentVariables)
			.field("IsPTY", &self.IsPTY)
			.field("Title", &self.Title)
			.field("ShellType", &self.ShellType)
			.field(
				"PTYInputTransmitter",

				&self.PTYInputTransmitter.as_ref().map(|_| "<channel>"),
			)
			.field(
				"ReaderTaskHandle",

				&self.ReaderTaskHandle.as_ref().map(|_| "<task>"),
			)
			.field(
				"ProcessWaitHandle",

				&self.ProcessWaitHandle.as_ref().map(|_| "<task>"),
			)
			.field(
				"PTYMaster",

				&self.PTYMaster.as_ref().map(|_| "<master-pty>"),
			)
			.field(
				"ProcessKiller",

				&self.ProcessKiller.as_ref().map(|_| "<process-killer>"),
			)
			.field("PTYStarted", &self.PTYStarted)
			.field("PendingOutput", &self.PendingOutput.len())
			.finish()
	}
}

use std::{path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};

use crate::ApplicationState::DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO;

