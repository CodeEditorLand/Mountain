//! # LibraryMountain::Test::ChannelServer::Server::Server_Promise_Error_Names_Unknown_Channel: Server_Promise_Error_Names_Unknown_Channel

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

	let Reply =
		Server.Finish_Promise(3, Err("Unknown channel: nope".to_string()));

	match Decode::Fn(&Reply, false).expect("reply") {
		Frame::Response { Type, Data, .. } => {
			assert_eq!(Type, ResponseType::PromiseError::Const);

			let Body = ToJSON::Fn(&Data);

			assert_eq!(Body["name"], json!("Unknown channel"));

			assert_eq!(Body["message"], json!("Unknown channel: nope"));
		},

		Other => panic!("expected error, got {Other:?}"),
	}
}
