//! # LibraryMountain::Test::ChannelServer::Support::Collect_Requested_Channels: shared test helper

/// Recursively collects every `getChannel("<name>")` channel name under `Dir`.
pub fn Fn(Dir:&std::path::Path, Names:&mut BBTreeSet<String>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Fn(&Path, Names);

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
	Hex_Bytes::Fn as Hex_Bytes,
	Rest_IPC_Paths::Fn as Rest_IPC_Paths,
	Rest_Vs_Out::Fn as Rest_Vs_Out,
};

use bbtree::unsync::BBTreeSet;
