//! # LibraryMountain::Environment::Workspace::CommandProvider::Helpers::NativeArgument: normalizes the value handed to a native command handler

/// Normalizes the value handed to a native command handler.
///
/// Multi-argument callers deliver a positional array, which a handler that
/// cares about positions inspects directly. A one-element array is unwrapped
/// to its element so single-argument native handlers keep the scalar shape
/// they already accept (e.g. `vscode.open(uri)` and
/// `workbench.action.files.save(uri)`).
pub(crate) fn Fn(Argument: Value) -> Value {
	match Argument {
		Value::Array(mut Items) if Items.len() == 1 => Items.remove(0),

		Other => Other,
	}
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
