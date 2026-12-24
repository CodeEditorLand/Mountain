//! # LibraryMountain::Test::ChannelServer::Registry::Workbench_Requested_Channels_Are_Registered: Workbench_Requested_Channels_Are_Registered

#[test]
fn Fn() {
	let Some(Out_Vs) = Rest_Vs_Out() else {
		panic!(
			"Rest compiled out/vs not found (build the Rest tree before running \
			 the R5 requested-channel gate)"
		);
	};

	let mut Requested = std::collections::BTreeSet::new();

	for Sub in ["workbench", "platform", "code", "sessions"] {
		Collect_Requested_Channels(&Out_Vs.join(Sub), &mut Requested);
	}

	assert!(
		Requested.len() >= 15,
		"expected the workbench to request its main-process channels, found \
		 {:?}",
		Requested
	);

	let Mut_Unserved:Vec<&str> =
		KnownUnserved::Const.iter().map(|Row| Row.0).collect();

	let Renderer_Owned:Vec<&str> =
		RendererChannels::Const.iter().map(|Row| Row.0).collect();

	let Mut_Gaps:Vec<&str> = Requested
		.iter()
		.map(String::as_str)
		.filter(|Name| {
			!HasChannel::Fn(Name)
				&& !Renderer_Owned.contains(Name)
				&& !Mut_Unserved.contains(Name)
		})
		.collect();

	assert!(
		Mut_Gaps.is_empty(),
		"undocumented workbench channels requested but not in Channels::Const, \
		 RendererChannels::Const or KnownUnserved::Const: {:?}",
		Mut_Gaps
	);

	for (Name, _) in KnownUnserved::Const {
		assert!(
			!HasChannel::Fn(Name),
			"KNOWN_UNSERVED channel {} must not be registered",
			Name
		);
	}

	for (Name, _) in RendererChannels::Const {
		assert!(
			!HasChannel::Fn(Name),
			"renderer-owned channel {} must not be served by Mountain",
			Name
		);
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
