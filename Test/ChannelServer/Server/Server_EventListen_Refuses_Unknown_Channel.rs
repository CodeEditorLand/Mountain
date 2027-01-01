//! # LibraryMountain::Test::ChannelServer::Server::Server_EventListen_Refuses_Unknown_Channel: Server_EventListen_Refuses_Unknown_Channel

#[test]
fn Fn() {

	let mut Server = Server::new();

	Server.Begin(&Hex_Bytes("010872656e646572657200")).expect("ctx");

	let Refusal = Server
		.Finish_EventListen(2, "nope", "onX")
		.expect("unknown channel refusal");

	match Decode::Fn(&Refusal, false).expect("refusal frame") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::PromiseError::Const);

			assert_eq!(ID, 2);

			let Body = ToJSON::Fn(&Data);

			assert_eq!(Body["name"], json!("Unknown channel"));

			assert_eq!(
				Body["message"],

				json!("Channel name 'nope' is not registered")
			);
		},

		Other => panic!("expected refusal, got {Other:?}"),
	}

	assert_eq!(Server.Listener_Count(), 0);
}

use std::{
	io::{BufRead, BufReader, Write},
	path::PathBuf,
	process::{Command, Stdio},
	sync::mpsc,
	time::{Duration, Instant},
};

use serde_json::json;

use LibraryMountain::IPC::ChannelServer::{
	Protocol::{
		Codec::Decode,
		Encode::{
			EncodeCancel,
			EncodeEventFire,
			EncodeInitialize,
			EncodePromiseSuccess,
			EncodeRequest,
		},
		Shape::{Frame::ShapeFrame as Frame, RequestType, ResponseType},
	},
	Registry::{
		Channels,
		HasChannel,
		KnownUnserved,
		Method,
		Prefix,
		RendererChannels,
	},
	Server::{
		Begin::ServerBegin as Begin,
		CallKind::ServerCallKind as CallKind,
		Server::ServerServer as Server,
	},
	VQL::{
		Codec::WriteFrame,
		Convert::{FromJSON, Header, Int, ToJSON},
		Model::Value::ModelValueEnum as Value,
	},
};

use crate::Support::{
	Bytes_Hex::Fn as Bytes_Hex,
	Collect_Requested_Channels::Fn as Collect_Requested_Channels,
	Hex_Bytes::Fn as Hex_Bytes,
	Rest_IPC_Paths::Fn as Rest_IPC_Paths,
	Rest_Vs_Out::Fn as Rest_Vs_Out,
};
