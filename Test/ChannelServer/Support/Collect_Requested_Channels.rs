//! # LibraryMountain::Test::ChannelServer::Support::Collect_Requested_Channels: shared test helper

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
use crate::Support::Hex_Bytes::Fn as Hex_Bytes;
use crate::Support::Rest_IPC_Paths::Fn as Rest_IPC_Paths;
use crate::Support::Rest_Vs_Out::Fn as Rest_Vs_Out;

/// Recursively collects every `getChannel("<name>")` channel name under `Dir`.
pub fn Fn(
	Dir:&std::path::Path,

	Names:&mut std::collections::BTreeSet<String>,
) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Collect_Requested_Channels(&Path, Names);

			continue;
		}

		if Path.extension().and_then(|Ext| Ext.to_str()) != Some("js") {
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(&Path) else {
			continue;
		};

		let Needle = "getChannel(\"";

		let mut Rest = Text.as_str();

		while let Some(At) = Rest.find(Needle) {
			Rest = &Rest[At + Needle.len()..];

			if let Some(End) = Rest.find('"') {
				Names.insert(Rest[..End].to_string());

				Rest = &Rest[End + 1..];
			}
		}
	}
}
