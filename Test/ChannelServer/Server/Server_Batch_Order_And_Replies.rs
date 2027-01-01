//! # LibraryMountain::Test::ChannelServer::Server::Server_Batch_Order_And_Replies: Server_Batch_Order_And_Replies

#[tokio::test]
async fn Fn() {

	let Shared = NewState::Fn();

	let Transport = Fake_Transport;

	let Context = Hex_Bytes("010872656e646572657200");

	let Use = EncodeRequest::Fn(
		RequestType::Promise::Const,

		1,

		"storage",

		"isUsed",

		&json!({}),
	);

	let Listen = EncodeRequest::Fn(
		RequestType::EventListen::Const,

		2,

		"storage",

		"onDidChangeStorage",

		&json!({ "profile": null, "workspace": null }),
	);

	let Unknown = EncodeRequest::Fn(
		RequestType::Promise::Const,

		3,

		"nope",

		"x",

		&json!({}),
	);

	let Dispose = EncodeCancel::Fn(RequestType::EventDispose::Const, 2);

	let Encoded = FrameBatch::Encode(&[Context, Use, Listen, Unknown, Dispose])
		.expect("encode batch");

	let Replies = ProcessBatch::Fn(&Shared, &Transport, &Encoded)
		.await
		.expect("process batch");

	assert_eq!(Replies.len(), 3);

	match Decode::Fn(&Replies[0], false).expect("initialize reply") {
		Frame::Response { Type, .. } => {
			assert_eq!(Type, ResponseType::Initialize::Const);
		},

		Other => panic!("expected initialize, got {Other:?}"),
	}

	match Decode::Fn(&Replies[1], false).expect("promise success reply") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::PromiseSuccess::Const);

			assert_eq!(ID, 1);

			assert_eq!(ToJSON::Fn(&Data), json!(false));
		},

		Other => panic!("expected promise success, got {Other:?}"),
	}

	match Decode::Fn(&Replies[2], false).expect("promise error reply") {
		Frame::Response { Type, ID, Data } => {
			assert_eq!(Type, ResponseType::PromiseError::Const);

			assert_eq!(ID, 3);

			let Body = ToJSON::Fn(&Data);

			assert_eq!(Body["name"], json!("Unknown channel"));

			assert_eq!(Body["message"], json!("Unknown channel: nope"));
		},

		Other => panic!("expected promise error, got {Other:?}"),
	}

	let Guard = Shared.lock().await;

	assert_eq!(Guard.Listener_Count(), 0);

	assert_eq!(Guard.Active_Promise_Count(), 0);

	assert!(matches!(
		Resolve(Some(vec![1, 2]), None),

		Ok(Request::Single(Frame)) if Frame == vec![1, 2]
	));

	assert!(matches!(
		Resolve(None, Some("AAAA".to_string())),

		Ok(Request::Batch(Encoded)) if Encoded == "AAAA"
	));

	assert!(Resolve(Some(vec![1]), Some("AAAA".to_string())).is_err());

	assert!(Resolve(None, None).is_err());
}

struct Fake_Transport;

impl RendererTransport for Fake_Transport {

	fn Application_Handle(&self) -> Option<tauri::AppHandle> { None }

	fn Emit(&self, _Channel:&str, _Payload:Value) -> Result<(), String> {
		Ok(())
	}
}

use serde_json::{Value, json};

use LibraryMountain::{
	IPC::ChannelServer::{
		Contract::{FrameBatch, NewState},
		Dispatch::{
			Command::{Request, Resolve},
			ProcessBatch,
		},
		Protocol::{
			Codec::Decode,
			Encode::{EncodeCancel, EncodeRequest},
			Shape::{Frame::ShapeFrame as Frame, RequestType, ResponseType},
		},
		VQL::Convert::ToJSON,
	},
	Transport::RendererAdapter::Contract::RendererTransport::ContractRendererTransport as RendererTransport,
};

use crate::Support::Hex_Bytes::Fn as Hex_Bytes;
