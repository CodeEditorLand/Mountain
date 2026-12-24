//! # LibraryMountain::Test::ChannelServer::Support::Rest_Vs_Out: shared test helper

/// Finds Rest's compiled `out/vs` tree (cwd or exe relative).
pub fn Fn() -> Option<PathBuf> {
	let mut Roots:Vec<PathBuf> = Vec::new();

	if let Ok(Cwd) = std::env::current_dir() {
		Roots.push(Cwd.join("../Rest/Target/Microsoft/VSCode/out/vs"));

		Roots.push(Cwd.join("Element/Rest/Target/Microsoft/VSCode/out/vs"));
	}

	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Roots.push(Dir.join(
				"../../../../Element/Rest/Target/Microsoft/VSCode/out/vs",
			));
		}
	}

	Roots.into_iter().find(|Path| Path.is_dir())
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
