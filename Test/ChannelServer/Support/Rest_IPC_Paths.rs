//! # LibraryMountain::Test::ChannelServer::Support::Rest_IPC_Paths: shared test helper

/// Finds Rest's compiled `ipc.js` and `buffer.js` (cwd or exe relative).
pub fn Fn() -> Option<(PathBuf, PathBuf)> {

	let mut Roots:Vec<PathBuf> = Vec::new();

	if let Ok(CWD) = std::env::current_dir() {
		Roots.push(CWD.join("../Rest/Target/Microsoft/VSCode/out/vs/base"));

		Roots
			.push(CWD.join("Element/Rest/Target/Microsoft/VSCode/out/vs/base"));
	}

	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Roots.push(Dir.join(
				"../../../../Element/Rest/Target/Microsoft/VSCode/out/vs/base",
			));
		}
	}

	for Root in Roots {
		let IPC = Root.join("parts/ipc/common/ipc.js");

		let Buffer = Root.join("common/buffer.js");

		if IPC.is_file() && Buffer.is_file() {
			return Some((IPC, Buffer));
		}
	}

	None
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
	Rest_Vs_Out::Fn as Rest_Vs_Out,
};
