//! # LibraryMountain::Test::ChannelServer::Registry::Registry_Call_Is_Transport_Neutral: Registry_Call_Is_Transport_Neutral

/// The channel path carries the transport, not a Tauri handle: `Registry::Call`
/// takes `&dyn RendererTransport` and the registry source never names
/// `AppHandle`.
#[test]
fn Fn() {
	let Source =
		include_str!("../../../Configuration/Source/IPC/ChannelServer/Registry/Call.rs");

	assert!(
		Source.contains("Transport:&dyn RendererTransport"),
		"Registry::Call must take the renderer transport"
	);

	assert!(
		!Source.contains("AppHandle"),
		"Registry must not depend on a Tauri AppHandle"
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
