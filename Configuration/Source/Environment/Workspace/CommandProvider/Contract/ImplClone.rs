//! # LibraryMountain::Environment::Workspace::CommandProvider::Contract::ImplClone: `Clone` for `CommandHandler<R>`

impl<R: Runtime> Clone for CommandHandler<R> {
	#[Rail::gated]
	fn clone(&self) -> Self {
		match self {
			Self::Native(Function) => Self::Native(*Function),

			Self::Proxied { SideCarIdentifier, CommandIdentifier } => {
				Self::Proxied {
					CommandIdentifier: CommandIdentifier.clone(),

					SideCarIdentifier: SideCarIdentifier.clone(),
				}
			},

			#[Rail::when("Capability/CommandRelay")]
			Self::Relay(Relay) => Self::Relay(Relay.clone()),
		}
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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Types::CommandHandler::TypesCommandHandler as CommandHandler,
};
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
#[Rail::when("Capability/CommandRelay")]
use crate::Command::Relay::CommandRelay::RelayCommandRelay as CommandRelay;
