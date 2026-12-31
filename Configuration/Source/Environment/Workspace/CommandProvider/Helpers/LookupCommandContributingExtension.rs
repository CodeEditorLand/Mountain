//! # LibraryMountain::Environment::Workspace::CommandProvider::Helpers::LookupCommandContributingExtension: leaf

/// Return `true` when some scanned extension declares
/// `onCommand:<CommandIdentifier>` as one of its activation events. Used
/// by the lazy-activation fallback in `ExecuteCommand` - without this
/// check we'd fire an `$activateByEvent("onCommand:X")` for every
/// unknown command, which would cause Cocoon to log "no extension
/// matching event" for every typo. Scans the cached registry; no IPC.
pub(crate) fn Fn(
	Environment:&MountainEnvironment,

	CommandIdentifier:&str,
) -> bool {
	let Event = format!("onCommand:{}", CommandIdentifier);

	let mut Found = false;

	let _ = Environment
		.ApplicationState
		.Extension
		.ScannedExtensions
		.ScannedExtensions
		.scan::<String, ()>(.., |_, Description| {
			match &Description.ActivationEvents {
				Some(Events) => {
					if Events.iter().any(|E| E == &Event) {
						Found = true;

						return std::ops::ControlFlow::Break(());
					}
				},

				None => {},
			}

			std::ops::ControlFlow::Continue(())
		});

	Found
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
