//! # LibraryMountain::Test::ChannelServer::Support::Bytes_Hex: shared test helper

/// Encodes bytes as lowercase hex.
pub fn Fn(Bytes:&[u8]) -> String {

	Bytes.iter().map(|Byte| format!("{:02x}", Byte)).collect()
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
	Collect_Requested_Channels::Fn as Collect_Requested_Channels,
	Hex_Bytes::Fn as Hex_Bytes,
	Rest_IPC_Paths::Fn as Rest_IPC_Paths,
	Rest_Vs_Out::Fn as Rest_Vs_Out,
};
