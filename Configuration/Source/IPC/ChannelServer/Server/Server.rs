//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server: R5 channel server connection state

/// R5 channel server connection state.
#[derive(Clone, Debug, Default)]
pub struct ServerServer {
	Context: Option<VQL::Model::Value::ModelValueEnum>,

	Initialized: bool,

	Client_Ready: bool,

	Listeners: BBTreeMap<i64, Listener>,

	Active_Promises: BBTreeSet<i64>,

	Next_Client_ID: i64,

	Client_Responses: BBTreeMap<i64, Result<Value, String>>,

	Ignored_Client_Events: usize,
}

pub mod Lifecycle;

pub mod Inspect;

pub mod Framing;

pub mod Client;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::Value;

use crate::IPC::ChannelServer::{
	Protocol::{
		self,
		Shape::{Frame::ShapeFrame as Frame, RequestType, ResponseType},
	},
	Registry,
	Server::{
		Begin::ServerBegin as Begin,
		CallKind::ServerCallKind as CallKind,
		Listener::ServerListener as Listener,
		Server::ServerServer as Server,
	},
	VQL,
};
