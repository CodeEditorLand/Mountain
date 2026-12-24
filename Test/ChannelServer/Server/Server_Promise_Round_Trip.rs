//! # LibraryMountain::Test::ChannelServer::Server::Server_Promise_Round_Trip: Server_Promise_Round_Trip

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

	let Request = EncodeRequest::Fn(
		RequestType::Promise::Const,
		5,
		"storage",
		"getValue",
		&json!({ "key": "k" }),
	);

	let (ID, Kind, Channel, Command, Arg) =
		match Server.Begin(&Request).expect("begin") {
			Begin::Call { ID, Kind, Channel, Command, Arg } => {
				(ID, Kind, Channel, Command, Arg)
			},

			Other => panic!("expected call, got {Other:?}"),
		};

	assert_eq!(ID, 5);

	assert_eq!(Kind, CallKind::Promise);

	assert_eq!(Channel, "storage");

	assert_eq!(Command, "getValue");

	assert_eq!(Arg, json!({ "key": "k" }));

	assert_eq!(Server.Active_Promise_Count(), 1);

	let Reply = Server.Finish_Promise(ID, Ok(json!({ "value": "v" })));

	assert_eq!(Server.Active_Promise_Count(), 0);

	match Decode::Fn(&Reply, false).expect("reply") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::PromiseSuccess::Const);

			assert_eq!(ID, 5);

			assert_eq!(ToJSON::Fn(&Data), json!({ "value": "v" }));
		},

		Other => panic!("expected success, got {Other:?}"),
	}

	let Error_Reply =
		Server.Finish_Promise(6, Err("Method not found: x".to_string()));

	match Decode::Fn(&Error_Reply, false).expect("error reply") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::PromiseError::Const);

			assert_eq!(ID, 6);

			let Body = ToJSON::Fn(&Data);

			assert_eq!(Body["name"], json!("Error"));

			assert_eq!(Body["message"], json!("Method not found: x"));
		},

		Other => panic!("expected error, got {Other:?}"),
	}
}
