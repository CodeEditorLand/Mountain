//! # LibraryMountain::Environment::Workspace::CommandProvider::Helpers::RelayArguments: leaf

use std::{future::Future, pin::Pin, sync::Arc};
use Common::{
	Command::{Executor, Executor::Trait as _},
	Error::Common as Error_Common,
	IPC::DTO::Target,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Runtime, WebviewWindow};
use Vine::Client;
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{RunTime::ApplicationRunTime::Struct as ApplicationRunTime, dev_log};
#[Rail::when("Capability/CommandRelay")]
use crate::Command::Relay::CommandRelay::Trait as CommandRelay;
/// Normalizes one command argument into the positional argument array Sky's
/// `ICommandService.executeCommand` expects.
///
/// A MainThread-shape call already arrives as an array of arguments; a single
/// non-array argument from the legacy shape is wrapped in a one-element array,
/// and null becomes the empty argument list so the renderer does not silently
/// drop it.
#[Rail::when("Capability/CommandRelay")]
pub(in crate::Environment::Workspace::CommandProvider) fn Fn(Argument:Value) -> Value {
	if Argument.is_null() {
		json!([])
	} else if Argument.is_array() {
		Argument
	} else {
		json!([Argument])
	}
}
