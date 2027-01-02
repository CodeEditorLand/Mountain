//! # LibraryMountain::IPC::ChannelServer::Contract::NewState: builds a fresh shared channel server state

/// Builds a fresh shared channel server state.
pub fn Fn() -> Shared { Arc::new(Mutex::new(State::new())) }

use std::sync::Arc;

use tokio::sync::Mutex;

use crate::IPC::ChannelServer::{
	Contract::Shared::ContractShared as Shared,
	Server::Server::ServerServer as State,
};
