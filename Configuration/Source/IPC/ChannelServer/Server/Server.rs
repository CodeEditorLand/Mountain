/// R5 channel server connection state.
#[derive(Clone, Debug, Default)]
pub struct Struct {

	Context:Option<VQL::Model::Value::Enum>,

	Initialized:bool,

	Client_Ready:bool,

	Listeners:BBTreeMap<i64, Listener>,

	Active_Promises:BBTreeSet<i64>,

	Next_Client_ID:i64,

	Client_Responses:BBTreeMap<i64, Result<Value, String>>,

	Ignored_Client_Events:usize,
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
		Shape::{Frame::Enum as Frame, RequestType, ResponseType},
	},
	Registry,
	Server::{
		Begin::Enum as Begin,
		CallKind::Enum as CallKind,
		Listener::Struct as Listener,
		Server::Struct as Server,
	},
	VQL,
};
