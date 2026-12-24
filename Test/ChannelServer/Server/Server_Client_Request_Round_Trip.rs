//! # LibraryMountain::Test::ChannelServer::Server::Server_Client_Request_Round_Trip: Server_Client_Request_Round_Trip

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

	// Client ChannelServer Initialize: [200] + undefined.
	Server.Begin(&EncodeInitialize::Fn()).expect("client init");

	assert!(Server.Client_Ready());

	let (ID, Request) =
		Server.Request_Client("urlHandler", "open", &json!({ "url": "x" }));

	assert_eq!(ID, 0);

	match Decode::Fn(&Request, false).expect("client request") {
		Frame::Request { Type, ID, Channel, Name, Arg } => {
			assert_eq!(Type, RequestType::Promise::Const);

			assert_eq!(ID, 0);

			assert_eq!(Channel, "urlHandler");

			assert_eq!(Name, "open");

			assert_eq!(ToJSON::Fn(&Arg), json!({ "url": "x" }));
		},

		Other => panic!("expected client request, got {Other:?}"),
	}

	assert_eq!(
		Server
			.Begin(&WriteFrame::Fn(
				&Header::Fn(vec![
					Int::Fn(ResponseType::PromiseSuccess::Const),
					Int::Fn(0)
				]),
				&FromJSON::Fn(&json!({ "ok": true })),
			))
			.expect("client answer"),
		Begin::None
	);

	assert_eq!(Server.Take_Client_Response(0), Some(Ok(json!({ "ok": true }))));

	assert!(Server.Take_Client_Response(0).is_none());
}
