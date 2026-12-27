//! # LibraryMountain::Binary::Host::Debug::WebKitServer::HandleConnection: HTTP dispatch
//!
//! ## Contract
//!
//! - `Fn(<WindowOpt>, <Stream>) -> io::Result<()>`: reads the request line,
//!   headers and `Content-Length` body; returns `503` when no window is
//!   installed; dispatches `GET /health`, `/layers`, `/console`, `/eval`,
//!   `/iframes`, `/commands`, `/extensions` and `POST /execute`, `/command`,
//!   `/vscode/diff`; unknown routes return `404`; malformed request lines, URLs
//!   or bodies return `io::Error` or `400` JSON errors.
//!
//! ## Limits
//!
//! - `/eval` requires a `js` query parameter; `/execute` proxies to Cocoon for
//!   `extension-host`/`eh`/`cocoon` targets.

/// Handles a single HTTP connection, dispatches based on method and path.
pub(super) fn Fn(
	window_opt:&Option<Arc<WebviewWindow<Wry>>>,

	stream:&mut std::net::TcpStream,
) -> io::Result<()> {
	// Early check for window initialization
	if window_opt.is_none() {
		SendJSON::Fn(
			stream,
			503,
			&json!({"error": "debug server not initialized"}),
		)?;

		return Ok(());
	}

	// Read request data (method, path_and_query, body)
	let (method, path_and_query, body) = {
		let mut reader = BufReader::new(&mut *stream);

		let mut request_line = String::new();

		reader.read_line(&mut request_line)?;

		let request_line = request_line.trim_end();

		let parts:Vec<&str> = request_line.split_whitespace().collect();

		if parts.len() != 3 {
			return Err(io::Error::new(
				io::ErrorKind::InvalidInput,
				"bad request line",
			));
		}

		let method = parts[0].to_string();

		let path_and_query = parts[1].to_string();

		// Read headers
		let mut headers = HashMap::new();

		loop {
			let mut line = String::new();

			if reader.read_line(&mut line)? == 0 || line == "\r\n" {
				break;
			}

			match line.find(':') {
				Some(idx) => {
					headers.insert(
						line[..idx].trim().to_uppercase(),
						line[idx + 1..].trim().to_string(),
					);
				},

				None => {},
			}
		}

		// Read body if Content-Length present

		(
			method,
			path_and_query,
			match headers.get("CONTENT-LENGTH") {
				Some(len_str) => {
					let len:usize = len_str.parse().unwrap_or(0);

					let mut body_bytes = vec![0; len];

					reader.read_exact(&mut body_bytes)?;

					String::from_utf8_lossy(&body_bytes).to_string()
				},

				None => String::new(),
			},
		)
	};

	// Parse URL to get path and query
	let full_url = format!("http://localhost{}", path_and_query);

	let parsed = Url::parse(&full_url).map_err(|_| {
		io::Error::new(io::ErrorKind::InvalidInput, "invalid URL")
	})?;

	let path = parsed.path();

	let mut query_pairs = parsed.query_pairs();

	// Dispatch request
	let (status, response_json) = match (method.as_str(), path) {
		// ---------- Layer discovery -------------------------------------
		("GET", "/health") => {
			(
				200,
				json!({
					"capabilities": [
						"eval","execute","iframes","console","commands",
						"command","vscode/diff","extensions(proxy)","layers"
					],
					"layer": "mountain",
					"mode": format!("{:?}", DebugServer::Mode()),
					"pid": std::process::id(),
					"version": env!("CARGO_PKG_VERSION"),
				}),
			)
		},

		("GET", "/layers") => {
			(
				200,
				json!({
					"cocoon":   { "enabled": DebugServer::CocoonEnabled(DebugServer::Mode()),   "port": DebugServer::CocoonPort()   },
					"mode": format!("{:?}", DebugServer::Mode()),
					"mountain": { "enabled": DebugServer::MountainEnabled(DebugServer::Mode()), "port": DebugServer::MountainPort() },
				}),
			)
		},

		// ---------- Renderer-side primitives ---------------------------
		("GET", "/console") => {
			match EvalJS::Fn(
				window_opt,
				Script!("Binary/Host/Debug/WebKitServer/Console"),
			) {
				Ok(value) => (200, json!({"logs": value})),

				Err(e) => (500, json!({"error": e})),
			}
		},

		("GET", "/eval") => {
			let js = query_pairs
				.find(|(k, _)| k == "js")
				.map(|(_, v)| v.into_owned())
				.ok_or_else(|| {
					io::Error::new(
						io::ErrorKind::InvalidInput,
						"missing js parameter",
					)
				})?;

			match EvalJS::Fn(window_opt, &js) {
				Ok(value) => (200, json!({"result": value})),

				Err(e) => (500, json!({"error": e})),
			}
		},

		("POST", "/execute") => {
			let parsed_body:Value = serde_json::from_str(&body)
				.map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

			let js = parsed_body["js"].as_str().ok_or_else(|| {
				io::Error::new(io::ErrorKind::InvalidInput, "missing js field")
			})?;

			match parsed_body["target"].as_str().unwrap_or("renderer") {
				"extension-host" | "eh" | "cocoon" => {
					ProxyToCocoon::Fn("POST", "/execute", &body)
				},

				"iframe" => {
					let wrapped = match crate::Script::Bind(
						Script!("Binary/Host/Debug/WebKitServer/IFrameExecute"),
						&json!({
							"__LAND_IFRAME_JS__": js,
							"__LAND_IFRAME_SELECTOR__": format!(
								"iframe#{}",

								parsed_body["iframeId"].as_str().unwrap_or("")
							),
						}),
					) {
						Ok(Text) => Text,

						Err(Error) => {
							return SendJSON::Fn(
								stream,
								500,
								&json!({"error": Error}),
							);
						},
					};

					match EvalJS::Fn(window_opt, &wrapped) {
						Ok(v) => (200, json!({"result": v})),

						Err(e) => (500, json!({"error": e})),
					}
				},

				_ => {
					if js.is_empty() {
						(400, json!({"error": "empty js"}))
					} else {
						match EvalJS::Fn(window_opt, js) {
							Ok(val) => (200, json!({"result": val})),

							Err(e) => (500, json!({"error": e})),
						}
					}
				},
			}
		},

		("GET", "/iframes") => {
			match EvalJS::Fn(
				window_opt,
				Script!("Binary/Host/Debug/WebKitServer/IFrames"),
			) {
				Ok(value) => (200, json!({"iframes": value})),

				Err(e) => (500, json!({"error": e})),
			}
		},

		// ---------- Workbench command surface ---------------------------
		("GET", "/commands") => {
			match EvalJS::Fn(
				window_opt,
				Script!("Binary/Host/Debug/WebKitServer/Commands"),
			) {
				Ok(v) => (200, json!({"commands": v})),

				Err(e) => (500, json!({"error": e})),
			}
		},

		("POST", "/command") => {
			let parsed_body:Value = serde_json::from_str(&body)
				.map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

			let id = parsed_body["id"].as_str().ok_or_else(|| {
				io::Error::new(io::ErrorKind::InvalidInput, "missing id")
			})?;

			let Args = match parsed_body.get("args") {
				Some(Value::Null) | None => json!([]),

				Some(Value) => Value.clone(),
			};

			let js = match crate::Script::Bind(
				Script!("Binary/Host/Debug/WebKitServer/Command"),
				&json!({
					"__LAND_COMMAND_ARGS__": Args,
					"__LAND_COMMAND_ID__": id,
				}),
			) {
				Ok(Text) => Text,

				Err(Error) => {
					return SendJSON::Fn(stream, 500, &json!({"error": Error}));
				},
			};

			match EvalJS::Fn(window_opt, &js) {
				Ok(v) => (200, v),

				Err(e) => (500, json!({"error": e})),
			}
		},

		("POST", "/vscode/diff") => {
			let parsed_body:Value = serde_json::from_str(&body)
				.map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

			let left = parsed_body["left"].as_str().unwrap_or("");

			let right = parsed_body["right"].as_str().unwrap_or("");

			if left.is_empty() || right.is_empty() {
				(400, json!({"error":"left and right required"}))
			} else {
				let js = match crate::Script::Bind(
					Script!("Binary/Host/Debug/WebKitServer/VSCodeDiff"),
					&json!({
						"__LAND_LEFT__": left,
						"__LAND_RIGHT__": right,
						"__LAND_TITLE__": parsed_body["title"].as_str().unwrap_or("Diff"),
					}),
				) {
					Ok(Text) => Text,

					Err(Error) => {
						return SendJSON::Fn(
							stream,
							500,
							&json!({"error": Error}),
						);
					},
				};

				match EvalJS::Fn(window_opt, &js) {
					Ok(v) => (200, v),

					Err(e) => (500, json!({"error": e})),
				}
			}
		},

		// ---------- Cocoon proxy ---------------------------------------
		("GET", "/extensions") => ProxyToCocoon::Fn("GET", "/extensions", ""),

		_ => {
			(404, json!({"error": "not found", "method": method, "path": path}))
		},
	};

	SendJSON::Fn(stream, status, &response_json)
}

use std::{
	collections::HashMap,
	io::{self, BufRead, BufReader, Read},
	sync::Arc,
};

use serde_json::{Value, json};
use tauri::{WebviewWindow, Wry};
use url::Url;
use Common::Probe::DebugServer;

use super::{EvalJS, ProxyToCocoon, SendJSON};
