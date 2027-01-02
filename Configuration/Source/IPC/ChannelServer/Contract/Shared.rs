//! # LibraryMountain::IPC::ChannelServer::Contract::Shared: shared channel server state managed in Tauri app state

/// Shared channel server state managed in Tauri app state.
pub type ContractShared = Arc<Mutex<State>>;

use std::sync::Arc;

use tokio::sync::Mutex;

use crate::IPC::ChannelServer::Server::Server::ServerServer as State;
