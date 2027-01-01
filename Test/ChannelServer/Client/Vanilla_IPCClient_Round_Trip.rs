//! # LibraryMountain::Test::ChannelServer::Client::Vanilla_IPCClient_Round_Trip: Vanilla_IPCClient_Round_Trip

#[test]
fn Fn() {

	let Some((IPC_Path, Buffer_Path)) = Rest_IPC_Paths() else {
		panic!(
			"Rest compiled ipc.js/buffer.js not found (build the Rest tree before \
			 running the R5 channel round-trip gate)"
		);
	};

	let Fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Test/Fixtures/ChannelClientRoundTrip.mjs");

	let mut Child = Command::new("node")
		.arg(&Fixture)
		.arg(&IPC_Path)
		.arg(&Buffer_Path)
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.expect("spawn node fixture");

	let mut Stdin = Child.stdin.take().expect("child stdin");

	let Stdout = Child.stdout.take().expect("child stdout");

	let Stderr = Child.stderr.take().expect("child stderr");

	let (Lines_Tx, Lines_Rx) = mpsc::channel::<(bool, String)>();

	for (Is_Error, Pipe) in [
		(false, Box::new(Stdout) as Box<dyn std::io::Read + Send>),

		(true, Box::new(Stderr) as Box<dyn std::io::Read + Send>),
	] {
		let Lines_Tx = Lines_Tx.clone();

		std::thread::spawn(move || {
			for Line in BufReader::new(Pipe).lines().map_while(Result::ok) {
				if Lines_Tx.send((Is_Error, Line)).is_err() {
					break;
				}
			}
		});
	}

	drop(Lines_Tx);

	let mut Server = Server::new();

	let mut Echo_Result:Option<String> = None;

	let mut Error_Result:Option<String> = None;

	let mut Unknown_Result:Option<String> = None;

	let mut Event_Result:Option<String> = None;

	let mut Done_Result:Option<String> = None;

	let mut Stderr_Log = String::new();

	let Deadline = Instant::now() + Duration::from_secs(30);

	let mut Published = false;

	while Instant::now() < Deadline {
		let Ok((Is_Error, Line)) = Lines_Rx.recv_timeout(
			Deadline
				.saturating_duration_since(Instant::now())
				.min(Duration::from_millis(200)),
		) else {
			if Child.try_wait().ok().flatten().is_some() {
				break;
			}

			continue;
		};

		if Is_Error {
			Stderr_Log.push_str(&Line);

			Stderr_Log.push('\n');

			continue;
		}

		if let Some(Hex) = Line.strip_prefix("SEND ") {
			let Bytes = Hex_Bytes(Hex.trim());

			match Server.Begin(&Bytes).expect("server begin") {
				Begin::Reply(Frame) => {
					writeln!(Stdin, "RECV {}", Bytes_Hex(&Frame))
						.expect("write");
				},

				Begin::None => {},

				Begin::Call { ID, Kind, Channel, Command, Arg } => {
					match Kind {
						CallKind::Promise => {
							writeln!(
								Stdin,

								"RECV {}",

								Bytes_Hex(&Server.Finish_Promise(
									ID,

									match (Channel.as_str(), Command.as_str()) {
										("test", "echo") => Ok(Arg),

										("test", "missing") => {
											Err("Method not found: test.missing"
											.to_string())
										},

										(Other_Channel, _) => {
											Err(format!(
												"Unknown channel: {}",

												Other_Channel
											))
										},
									}
								))
							)
							.expect("write");
						},

						CallKind::EventListen => {
							let Refusal = Server
								.Finish_EventListen(ID, &Channel, &Command);

							if let Some(Frame) = Refusal {
								writeln!(Stdin, "RECV {}", Bytes_Hex(&Frame))
									.expect("write");
							} else if !Published {
								Published = true;

								for Frame in Server.Publish(
									"storage",

									"onDidChangeStorage",

									&json!({ "changed": [], "deleted": ["k"] }),
								) {
									writeln!(
										Stdin,

										"RECV {}",

										Bytes_Hex(&Frame)
									)
									.expect("write");
								}
							}
						},
					}
				},
			}
		} else if let Some(Rest) = Line.strip_prefix("RESULT ") {
			Echo_Result = Some(Rest.to_string());
		} else if let Some(Rest) = Line.strip_prefix("ERROR ") {
			Error_Result = Some(Rest.to_string());
		} else if let Some(Rest) = Line.strip_prefix("UNKNOWN ") {
			Unknown_Result = Some(Rest.to_string());
		} else if let Some(Rest) = Line.strip_prefix("EVENT ") {
			Event_Result = Some(Rest.to_string());
		} else if let Some(Rest) = Line.strip_prefix("DONE ") {
			Done_Result = Some(Rest.to_string());

			break;
		}
	}

	assert_eq!(
		Echo_Result.as_deref(),

		Some(r#"["hello",42]"#),

		"echo result; stderr: {Stderr_Log}"
	);

	assert_eq!(
		Error_Result.as_deref(),

		Some("Method not found: test.missing"),

		"unknown method; stderr: {Stderr_Log}"
	);

	assert_eq!(
		Unknown_Result.as_deref(),

		Some("Unknown channel: nope"),

		"unknown channel; stderr: {Stderr_Log}"
	);

	assert_eq!(
		Event_Result.as_deref(),

		Some(r#"{"changed":[],"deleted":["k"]}"#),

		"published event; stderr: {Stderr_Log}"
	);

	assert_eq!(
		Done_Result.as_deref(),

		Some(r#"[{"changed":[],"deleted":["k"]}]"#),

		"event count; stderr: {Stderr_Log}"
	);

	assert!(
		(loop {
			match Child.try_wait().expect("try_wait") {
				Some(Status) => break Status,

				None if Instant::now()

					>= (Instant::now() + Duration::from_secs(3)) =>
				{
					let _ = Child.kill();

					break Child.wait().expect("wait child");
				},

				None => std::thread::sleep(Duration::from_millis(50)),
			}
		})
		.success(),

		"fixture exit; stderr: {Stderr_Log}"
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
