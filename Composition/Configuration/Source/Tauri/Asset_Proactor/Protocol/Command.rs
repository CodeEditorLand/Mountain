//! # MountainComposition::Tauri::Asset_Proactor::Protocol::Command: typed commands accepted by the session actor

/// Typed commands accepted by the session actor.
pub enum Enum {
	/// Compute the pure plan for `Base` and reply with it.
	Plan { Base: PathBuf, Reply: oneshot::Sender<Result<Plan, Failure>> },

	/// Admit a job and register the caller as a waiter for its settlement.
	Start {
		Base: PathBuf,

		Mode: Mode,

		Reply: oneshot::Sender<Result<Report, Failure>>,
	},

	/// Admit a detached job and reply with its job id immediately.
	Submit {
		Base: PathBuf,

		Mode: Mode,

		Reply: oneshot::Sender<Result<u64, Failure>>,
	},

	/// Cancel one live job by its job id.
	Cancel { Job: u64, Reply: oneshot::Sender<bool> },

	/// Supersede every live job and bump the session generation.
	Invalidate { Reply: oneshot::Sender<u64> },

	/// Internal completion routed from the forwarding proactor.
	Completed(Completion<Task_Result, String>),

	/// Internal graceful shutdown sent by the last external handle.
	Shutdown,
}

use std::path::PathBuf;

use ::Reactor::Completion;
use tokio::sync::oneshot;

use crate::Tauri::Asset_Plan::Plan;
use crate::Tauri::Asset_Proactor::Outcome::{
	Failure::Struct as Failure,
	Report::Struct as Report,
};
use crate::Tauri::Asset_Proactor::Session::Task_Result::Enum as Task_Result;
use crate::Tauri::Asset_Proactor::Vocabulary::Mode::Enum as Mode;
