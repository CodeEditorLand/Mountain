//! # LibraryMountain::Test::ChannelServer::Server::Server_EventListen_And_Publish: Server_EventListen_And_Publish

#[test]
fn Fn() {
	let mut Server = Server::new();

	Server.Begin(&Hex_Bytes("010872656e646572657200")).expect("ctx");

	let Listen = EncodeRequest::Fn(
		RequestType::EventListen::Const,
		1,
		"storage",
		"onDidChangeStorage",
		&json!({ "profile": null, "workspace": null }),
	);

	let (ID, Kind, Channel, Event) = match Server.Begin(&Listen).expect("begin")
	{
		Begin::Call { ID, Kind, Channel, Command, .. } => {
			(ID, Kind, Channel, Command)
		},

		Other => panic!("expected listen call, got {Other:?}"),
	};

	assert_eq!(ID, 1);

	assert_eq!(Kind, CallKind::EventListen);

	assert_eq!(Channel, "storage");

	assert_eq!(Event, "onDidChangeStorage");

	assert!(Server.Finish_EventListen(ID, &Channel, &Event).is_none());

	assert_eq!(Server.Listener_Count(), 1);

	let Frames = Server.Publish(
		"storage",
		"onDidChangeStorage",
		&json!({ "changed": [], "deleted": ["k"] }),
	);

	assert_eq!(Frames.len(), 1);

	match Decode::Fn(&Frames[0], false).expect("event frame") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::EventFire::Const);

			assert_eq!(ID, 1);

			assert_eq!(
				ToJSON::Fn(&Data),
				json!({ "changed": [], "deleted": ["k"] })
			);
		},

		Other => panic!("expected event fire, got {Other:?}"),
	}

	assert!(Server.Publish("storage", "onOtherEvent", &json!({})).is_empty());

	assert_eq!(
		Server
			.Begin(&EncodeCancel::Fn(RequestType::EventDispose::Const, 1))
			.expect("dispose"),
		Begin::None
	);

	assert_eq!(Server.Listener_Count(), 0);

	assert!(
		Server.Publish("storage", "onDidChangeStorage", &json!({})).is_empty()
	);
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
