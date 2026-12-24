//! # LibraryMountain::Test::ChannelServer::Codec::Vql_Matches_Vanilla_Ipjs_Fixtures: Vql_Matches_Vanilla_Ipjs_Fixtures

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
	// ctx: serialize("renderer") then undefined body.
	let Ctx = Hex_Bytes("010872656e646572657200");

	assert_eq!(
		Decode::Fn(&Ctx, true).expect("ctx frame"),
		Frame::Context(Value::String("renderer".to_string()))
	);

	// Initialize: [200] + undefined.
	let Init = Hex_Bytes("040106c80100");

	assert_eq!(EncodeInitialize::Fn(), Init);

	assert_eq!(
		Decode::Fn(&Init, false).expect("init frame"),
		Frame::Response {
			Type:ResponseType::Initialize::Const,
			ID:0,
			Data:Value::Undefined
		}
	);

	// Promise request: [100, 0, "storage", "getValue"] + object body.
	let Promise_GetValue = Hex_Bytes(
		"040406640600010773746f72616765010867657456616c756505587b226b6579223a22776f726b62656e63682e636f6c6f725468656d65222c2270726f66696c65223a6e756c6c2c22776f726b7370616365223a6e756c6c2c226170706c69636174696f6e536861726564223a66616c73657d",
	);

	let GetValue_Arg = json!({
		"applicationShared": false,
		"key": "workbench.colorTheme",
		"profile": null,
		"workspace": null,
	});

	// serde_json's default BTreeMap orders object keys alphabetically, so the
	// encoded bytes are compared through a decode round-trip (the vanilla
	// fixture bytes keep JS insertion order).
	let Encoded = EncodeRequest::Fn(
		RequestType::Promise::Const,
		0,
		"storage",
		"getValue",
		&GetValue_Arg,
	);

	match Decode::Fn(&Encoded, false).expect("encoded promise") {
		Frame::Request { Type, ID, Channel, Name, Arg } => {
			assert_eq!(Type, RequestType::Promise::Const);

			assert_eq!(ID, 0);

			assert_eq!(Channel, "storage");

			assert_eq!(Name, "getValue");

			assert_eq!(ToJSON::Fn(&Arg), GetValue_Arg);
		},

		Other => panic!("expected request, got {Other:?}"),
	}

	match Decode::Fn(&Promise_GetValue, false).expect("promise frame") {
		Frame::Request { Type, ID, Channel, Name, Arg } => {
			assert_eq!(Type, RequestType::Promise::Const);

			assert_eq!(ID, 0);

			assert_eq!(Channel, "storage");

			assert_eq!(Name, "getValue");

			assert_eq!(ToJSON::Fn(&Arg), GetValue_Arg);
		},

		Other => panic!("expected request, got {Other:?}"),
	}

	// EventListen: [102, 1, "storage", "onDidChangeStorage"] + object body.
	let Event_Listen = Hex_Bytes(
		"040406660601010773746f7261676501126f6e4469644368616e676553746f72616765053b7b2270726f66696c65223a6e756c6c2c22776f726b7370616365223a6e756c6c2c226170706c69636174696f6e536861726564223a66616c73657d",
	);

	match Decode::Fn(&Event_Listen, false).expect("listen frame") {
		Frame::Request { Type, ID, Channel, Name, .. } => {
			assert_eq!(Type, RequestType::EventListen::Const);

			assert_eq!(ID, 1);

			assert_eq!(Channel, "storage");

			assert_eq!(Name, "onDidChangeStorage");
		},

		Other => panic!("expected event listen, got {Other:?}"),
	}

	// PromiseSuccess: [201, 0] + {"value":"Default Dark Modern"}.
	let Success = Hex_Bytes(
		"040206c9010600051f7b2276616c7565223a2244656661756c74204461726b204d6f6465726e227d",
	);

	assert_eq!(
		EncodePromiseSuccess::Fn(
			0,
			&json!({ "value": "Default Dark Modern" })
		),
		Success
	);

	match Decode::Fn(&Success, false).expect("success frame") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::PromiseSuccess::Const);

			assert_eq!(ID, 0);

			assert_eq!(
				ToJSON::Fn(&Data),
				json!({ "value": "Default Dark Modern" })
			);
		},

		Other => panic!("expected response, got {Other:?}"),
	}

	// PromiseError: [202, 0] + {name, message, stack}.
	let Error = Hex_Bytes(
		"040206ca01060005487b226e616d65223a224572726f72222c226d657373616765223a224d6574686f64206e6f7420666f756e643a2078222c22737461636b223a5b2261742061222c2261742062225d7d",
	);

	match Decode::Fn(&Error, false).expect("error frame") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::PromiseError::Const);

			assert_eq!(ID, 0);

			let Body = ToJSON::Fn(&Data);

			assert_eq!(Body["name"], json!("Error"));

			assert_eq!(Body["message"], json!("Method not found: x"));
		},

		Other => panic!("expected error response, got {Other:?}"),
	}

	// EventFire: [204, 1] + {"key":"a","value":"b"}.
	let Event_Fire = Hex_Bytes(
		"040206cc01060105177b226b6579223a2261222c2276616c7565223a2262227d",
	);

	assert_eq!(
		EncodeEventFire::Fn(1, &json!({ "key": "a", "value": "b" })),
		Event_Fire
	);

	match Decode::Fn(&Event_Fire, false).expect("event fire frame") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::EventFire::Const);

			assert_eq!(ID, 1);

			assert_eq!(
				ToJSON::Fn(&Data),
				json!({ "key": "a", "value": "b" })
			);
		},

		Other => panic!("expected event fire, got {Other:?}"),
	}

	// PromiseCancel: [101, 0] + undefined.
	let Cancel = Hex_Bytes("04020665060000");

	assert_eq!(EncodeCancel::Fn(RequestType::Promise::ConstCancel::Const, 0), Cancel);

	assert_eq!(
		Decode::Fn(&Cancel, false).expect("cancel frame"),
		Frame::Cancel { Type:RequestType::Promise::ConstCancel::Const, ID:0 }
	);

	// EventDispose: [103, 1] + undefined.
	let Dispose = Hex_Bytes("04020667060100");

	assert_eq!(EncodeCancel::Fn(RequestType::EventDispose::Const, 1), Dispose);

	assert_eq!(
		Decode::Fn(&Dispose, false).expect("dispose frame"),
		Frame::Cancel { Type:RequestType::EventDispose::Const, ID:1 }
	);

	// Mixed body: [100, 7, "chan", "cmd"] + [1, "two", 300, null, true,
	// {a:[1,2]}, "x"].
	let Mixed = Hex_Bytes(
		"04040664060701046368616e0103636d6404070601010374776f06ac0205046e756c6c050474727565050b7b2261223a5b312c325d7d010178",
	);

	match Decode::Fn(&Mixed, false).expect("mixed frame") {
		Frame::Request { Type, ID, Channel, Name, Arg } => {
			assert_eq!(Type, RequestType::Promise::Const);

			assert_eq!(ID, 7);

			assert_eq!(Channel, "chan");

			assert_eq!(Name, "cmd");

			assert_eq!(
				Arg,
				Value::Array(vec![
					Value::Int(1),
					Value::String("two".to_string()),
					Value::Int(300),
					Value::Object(serde_json::Value::Null),
					Value::Object(serde_json::Value::Bool(true)),
					Value::Object(json!({ "a": [1, 2] })),
					Value::String("x".to_string()),
				])
			);
		},

		Other => panic!("expected mixed request, got {Other:?}"),
	}
}
