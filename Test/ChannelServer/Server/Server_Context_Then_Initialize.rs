//! # LibraryMountain::Test::ChannelServer::Server::Server_Context_Then_Initialize: Server_Context_Then_Initialize

#[test]
fn Fn() {

	let mut Server = Server::new();

	assert!(Server.Context().is_none());

	assert_eq!(
		(match Server
			.Begin(&Hex_Bytes("010872656e646572657200"))
			.expect("begin")
		{
			Begin::Reply(Bytes) => Bytes,

			Other => panic!("expected initialize reply, got {Other:?}"),
		}),

		EncodeInitialize::Fn()
	);

	assert!(Server.Initialized());

	assert_eq!(Server.Context(), Some(&Value::String("renderer".to_string())));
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
