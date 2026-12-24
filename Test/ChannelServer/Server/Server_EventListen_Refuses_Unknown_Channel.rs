//! # LibraryMountain::Test::ChannelServer::Server::Server_EventListen_Refuses_Unknown_Channel: Server_EventListen_Refuses_Unknown_Channel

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
			EncodeCancel, EncodeEventFire, EncodeInitialize, EncodePromiseSuccess,
			EncodeRequest,
		},
		Shape::{
			Frame::Enum as Frame,
			RequestType, ResponseType,
		},
	},
	Registry::{
		Channels, HasChannel, KnownUnserved, Method, Prefix, RendererChannels,
	},
	Server::{
		Begin::Enum as Begin, CallKind::Enum as CallKind, Server::Struct as Server,
	},
	VQL::{
		Codec::WriteFrame,
		Convert::{FromJSON, Header, Int, ToJSON},
		Model::Value::Enum as Value,
	},
};
use crate::Support::Bytes_Hex::Fn as Bytes_Hex;
use crate::Support::Collect_Requested_Channels::Fn as Collect_Requested_Channels;
use crate::Support::Hex_Bytes::Fn as Hex_Bytes;
use crate::Support::Rest_IPC_Paths::Fn as Rest_IPC_Paths;
use crate::Support::Rest_Vs_Out::Fn as Rest_Vs_Out;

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
