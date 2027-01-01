//! # LibraryMountain::Test::ChannelServer::Registry::Registry_Maps_Vanilla_Channels: Registry_Maps_Vanilla_Channels

#[test]
fn Fn() {

	for Window in Channels::Const.windows(2) {
		assert!(
			Window[0].0 < Window[1].0,

			"CHANNELS must stay sorted: {} >= {}",

			Window[0].0,

			Window[1].0
		);
	}

	assert_eq!(Prefix::Fn("localFilesystem"), Some("file"));

	assert_eq!(Prefix::Fn("diagnostics"), Some("diagnostics"));

	assert_eq!(Prefix::Fn("storage"), Some("storage"));

	assert_eq!(Prefix::Fn("telemetryAppender"), Some("telemetryAppender"));

	assert_eq!(Prefix::Fn("userDataSyncUtil"), Some("userDataSyncUtil"));

	assert_eq!(
		Prefix::Fn("IUserDataSyncResourceProviderService"),

		Some("IUserDataSyncResourceProviderService")
	);

	assert_eq!(
		Method::Fn("localFilesystem", "stat"),

		Some("file:stat".to_string())
	);

	assert_eq!(
		Method::Fn("diagnostics", "getSystemInfo"),

		Some("diagnostics:getSystemInfo".to_string())
	);

	assert_eq!(
		Method::Fn("telemetryAppender", "log"),

		Some("telemetryAppender:log".to_string())
	);

	assert!(HasChannel::Fn("storage"));

	assert!(!HasChannel::Fn("nope"));

	assert_eq!(Prefix::Fn("nope"), None);

	assert_eq!(Method::Fn("nope", "x"), None);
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
