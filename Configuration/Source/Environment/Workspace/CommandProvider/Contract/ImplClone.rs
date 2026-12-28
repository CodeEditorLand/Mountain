//! # LibraryMountain::Environment::Workspace::CommandProvider::Contract::ImplClone: leaf

impl<R:Runtime> Clone for CommandHandler<R> {

	#[Rail::gated]
	fn clone(&self) -> Self {
		match self {
			Self::Native(Function) => Self::Native(*Function),

			Self::Proxied { SideCarIdentifier, CommandIdentifier } => {
				Self::Proxied {
					CommandIdentifier:CommandIdentifier.clone(),

					SideCarIdentifier:SideCarIdentifier.clone(),
				}
			},

			#[Rail::when("Capability/CommandRelay")]
			Self::Relay(Relay) => Self::Relay(Relay.clone()),
		}
	}
}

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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Types::CommandHandler::Enum as CommandHandler,
};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

#[Rail::when("Capability/CommandRelay")]
use crate::Command::Relay::CommandRelay::Trait as CommandRelay;
