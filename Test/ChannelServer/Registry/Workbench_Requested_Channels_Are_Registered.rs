//! # LibraryMountain::Test::ChannelServer::Registry::Workbench_Requested_Channels_Are_Registered: Workbench_Requested_Channels_Are_Registered

#[test]
fn Fn() {

	let Some(Out_Vs) = Rest_Vs_Out() else {
		panic!(
			"Rest compiled out/vs not found (build the Rest tree before running \
			 the R5 requested-channel gate)"
		);
	};

	let mut Requested = BBTreeSet::new();

	for Sub in ["workbench", "platform", "code", "sessions"] {
		Collect_Requested_Channels(&Out_Vs.join(Sub), &mut Requested);
	}

	assert!(
		Requested.len() >= 15,

		"expected the workbench to request its main-process channels, found \
		 {:?}",
		Requested
	);

	let Unserved = KnownUnserved::Const();

	let Renderer_Owned = RendererChannels::Const();

	let Requested_Names:Vec<&str> =
		Requested.iter().map(String::as_str).collect();

	let Mut_Gaps:Vec<String> = Requested_Gaps(&Requested_Names);

	assert!(
		Mut_Gaps.is_empty(),

		"undocumented workbench channels requested but not in Channels::Const, \
		 RendererChannels::Const() or KnownUnserved::Const(): {:?}",
		Mut_Gaps
	);

	for (Name, _) in &Unserved {
		assert!(
			!HasChannel::Fn(Name),

			"KNOWN_UNSERVED channel {} must not be registered",

			Name
		);
	}

	for (Name, _) in &Renderer_Owned {
		assert!(
			!HasChannel::Fn(Name),

			"renderer-owned channel {} must not be served by Mountain",

			Name
		);
	}

	assert!(
		Requested_Classify("landUnclassifiedRequestedChannel").is_none(),

		"an unclassified requested channel must not be classified"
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
		Requested::{Classify as Requested_Classify, Gaps as Requested_Gaps},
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

use bbtree::unsync::BBTreeSet;
