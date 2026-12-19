//! # Mountain::Binary::Debug::WebkitServer: debug HTTP server
//!
//! ## Contract
//!
//! - `install(<Window>)`: stores the renderer webview handle; when
//!   `DebugServer` selects the Mountain layer (`1`, `true`, `on`, `yes`,
//!   `mountain`, `m`, `native`, `rust`, `both`, `all`, `dual`), starts the HTTP
//!   listener on `127.0.0.1:<DebugServerPortMountain|DebugServerPort|9933>`;
//!   when it selects Cocoon (`cocoon`, `c`, `eh`, `extension-host`, `node`,
//!   `both`, `all`, `dual`) logs that Cocoon owns its own listener.
//! - `MUST` expose `/health`, `/layers`, `/console`, `/eval`, `/execute`,
//!   `/iframes`, `/commands`, `/command`, `/vscode/diff` and `/extensions`;
//!   renderer eval uses `eval_with_callback` with a 5-second timeout and
//!   Cocoon-targeted requests proxy to `DebugServerPortCocoon` (default 9934).
//! - Refuses release builds by not compiling (mechanism:
//!   `#[cfg(debug_assertions)]` in `Debug.rs`), `DebugServer` off or unknown
//!   values by not starting the listener (mechanism: `ParseMode`), and
//!   malformed request lines/bodies or missing parameters with `io::Error` or
//!   `400` JSON errors (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - No authentication or TLS; binds loopback only.
//! - `/iframes` and other eval routes depend on the renderer window being
//!   installed and answering within 5 seconds.
//! - A missing Cocoon listener yields `502` with a JSON error.

use std::{
	collections::HashMap,
	io::{self, BufRead, BufReader, Read, Write},
	net::TcpListener,
	sync::{Arc, Mutex},
	time::Duration,
};

use once_cell::sync::Lazy;
use serde_json::{Value, json};
use tauri::{WebviewWindow, Wry};
use url::Url;

/// Global storage for the webview window used by the debug server.
static Window:Lazy<Mutex<Option<Arc<WebviewWindow<Wry>>>>> =
	Lazy::new(|| Mutex::new(None));

/// Parsed Mountain-layer activation mode. See module docs for the matrix.
#[derive(Copy, Clone, Debug)]
enum LayerMode {
	/// Server disabled.
	Off,

	/// Mountain layer only.
	Mountain,

	/// Cocoon layer only; Mountain only stores the window.
	Cocoon,

	/// Both layers enabled.
	Both,
}

/// Parses the `DebugServer` environment variable into a `LayerMode`, defaulting
/// to `Off`.
fn ParseMode() -> LayerMode {
	match std::env::var("DebugServer").ok().as_deref().map(str::trim) {
		None | Some("") | Some("0") | Some("false") | Some("off")
		| Some("no") => LayerMode::Off,

		Some(v) => {
			let v = v.to_ascii_lowercase();

			match v.as_str() {
				"mountain" | "m" | "native" | "rust" => LayerMode::Mountain,

				"cocoon" | "c" | "eh" | "extension-host" | "node" => {
					LayerMode::Cocoon
				},

				"both" | "all" | "dual" => LayerMode::Both,

				// Legacy compat: 1/true/on enables Mountain-only.
				"1" | "true" | "on" | "yes" => LayerMode::Mountain,

				_ => LayerMode::Off,
			}
		},
	}
}

/// Returns `true` when the mode includes the Mountain layer.
fn MountainEnabled(m:LayerMode) -> bool {
	matches!(m, LayerMode::Mountain | LayerMode::Both)
}

/// Returns `true` when the mode includes the Cocoon layer.
fn CocoonEnabled(m:LayerMode) -> bool {
	matches!(m, LayerMode::Cocoon | LayerMode::Both)
}

/// Returns the Mountain listener port from `DebugServerPortMountain`, then
/// `DebugServerPort`, defaulting to 9933.
fn MountainPort() -> u16 {
	std::env::var("DebugServerPortMountain")
		.or_else(|_| std::env::var("DebugServerPort"))
		.ok()
		.and_then(|p| p.parse().ok())
		.unwrap_or(9933)
}

/// Returns the Cocoon proxy port from `DebugServerPortCocoon`, defaulting to
/// 9934.
fn CocoonPort() -> u16 {
	std::env::var("DebugServerPortCocoon")
		.ok()
		.and_then(|p| p.parse().ok())
		.unwrap_or(9934)
}

/// Installs the Mountain-layer debug server and stores a reference to the
/// renderer webview window. Called once during app setup in debug builds.
///
/// Activation is gated by the unified `DebugServer` env var (see module
/// docs). When `cocoon`/`both` is selected, this function still installs
/// the window handle (so `/eval` keeps working for proxy requests) but
/// skips starting the Mountain HTTP listener.
pub fn install(window:&WebviewWindow<Wry>) {
	// Always store the window: even in cocoon-only mode the eval pipeline
	// stays useful for tests that imported this module directly.
	let mut guard = M!(Locked(Window));

	*guard = Some(Arc::new(window.clone()));
	drop(guard);

	let mode = ParseMode();

	if MountainEnabled(mode) {
		std::thread::spawn(|| StartServer());
	}

	if CocoonEnabled(mode) {
		eprintln!(
			"[WebkitDebug] Cocoon layer requested (port {}). Cocoon must \
			 start its own listener.",
			CocoonPort()
		);
	}
}

/// Main server loop listening for TCP connections; logs and returns when the
/// listener cannot bind.
fn StartServer() {
	let port = MountainPort();

	let listener = M!(Take_Ok(TcpListener::bind(("127.0.0.1", port)), l, e, {
		eprintln!("[WebkitDebug] Failed to bind to 127.0.0.1:{}: {}", port, e);

		return;
	}));

	eprintln!(
		"[WebkitDebug] Mountain layer listening on http://127.0.0.1:{} \
		 (mode={:?})",
		port,
		ParseMode()
	);

	for stream in listener.incoming() {
		match stream {
			Ok(mut stream) => {
				let window_opt = M!(Locked(Window)).clone();

				std::thread::spawn(move || {
					match HandleConnection(&window_opt, &mut stream) {
						Err(e) => {
							eprintln!("[WebkitDebug] Connection error: {}", e);
						},

						Ok(_) => {},
					}
				});
			},

			Err(e) => eprintln!("[WebkitDebug] Accept error: {}", e),
		}
	}
}

/// Handles a single HTTP connection, dispatches based on method and path.
fn HandleConnection(
	window_opt:&Option<Arc<WebviewWindow<Wry>>>,

	stream:&mut std::net::TcpStream,
) -> io::Result<()> {
	// Early check for window initialization
	if window_opt.is_none() {
		SendJSON(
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

			let n = reader.read_line(&mut line)?;

			if n == 0 || line == "\r\n" {
				break;
			}

			match line.find(':') {
				Some(idx) => {
					let name = line[..idx].trim().to_uppercase();

					let value = line[idx + 1..].trim().to_string();

					headers.insert(name, value);
				},

				None => {},
			}
		}

		// Read body if Content-Length present
		let body = match headers.get("CONTENT-LENGTH") {
			Some(len_str) => {
				let len:usize = len_str.parse().unwrap_or(0);

				let mut body_bytes = vec![0; len];

				reader.read_exact(&mut body_bytes)?;

				String::from_utf8_lossy(&body_bytes).to_string()
			},

			None => String::new(),
		};

		(method, path_and_query, body)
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
					"mode": format!("{:?}", ParseMode()),
					"pid": std::process::id(),
					"version": env!("CARGO_PKG_VERSION"),
				}),
			)
		},

		("GET", "/layers") => {
			(
				200,
				json!({
					"cocoon":   { "enabled": CocoonEnabled(ParseMode()),   "port": CocoonPort()   },
					"mode": format!("{:?}", ParseMode()),
					"mountain": { "enabled": MountainEnabled(ParseMode()), "port": MountainPort() },
				}),
			)
		},

		// ---------- Renderer-side primitives ---------------------------
		("GET", "/console") => {
			match EvalJS(
				window_opt,
				r#"(function() {
                const logs = window.__MOUNTAIN_DEBUG_CONSOLE || [];

                window.__MOUNTAIN_DEBUG_CONSOLE = [];

                return JSON.stringify(logs);
            })()"#,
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

			match EvalJS(window_opt, &js) {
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

			let Target = parsed_body["target"].as_str().unwrap_or("renderer");

			match Target {
				"extension-host" | "eh" | "cocoon" => {
					ProxyToCocoon("POST", "/execute", &body)
				},

				"iframe" => {
					let iframe_id =
						parsed_body["iframeId"].as_str().unwrap_or("");

					let wrapped = format!(
						r#"(function() {{
                            const ifr = document.querySelector({0});
                            if (!ifr) return JSON.stringify({{ error: "iframe not found" }});
                            try {{
                                return JSON.stringify(ifr.contentWindow.eval({1}));
                            }} catch (e) {{ return JSON.stringify({{ error: String(e) }}); }}
                        }})()"#,
						json!(format!("iframe#{}", iframe_id)),
						json!(js)
					);

					match EvalJS(window_opt, &wrapped) {
						Ok(v) => (200, json!({"result": v})),

						Err(e) => (500, json!({"error": e})),
					}
				},

				_ => {
					if js.is_empty() {
						(400, json!({"error": "empty js"}))
					} else {
						match EvalJS(window_opt, js) {
							Ok(val) => (200, json!({"result": val})),

							Err(e) => (500, json!({"error": e})),
						}
					}
				},
			}
		},

		("GET", "/iframes") => {
			match EvalJS(
				window_opt,
				r#"(function() {
                const frames = document.querySelectorAll(iframe);

                const arr = [];

                frames.forEach(f => {
                    arr.push({
                        src: f.src, id: f.id, name: f.name,
                        contentWindow: !!f.contentWindow
                    });
                });

                return JSON.stringify(arr);
            })()"#,
			) {
				Ok(value) => (200, json!({"iframes": value})),

				Err(e) => (500, json!({"error": e})),
			}
		},

		// ---------- Workbench command surface ---------------------------
		("GET", "/commands") => {
			match EvalJS(
				window_opt,
				r#"(async function(){
                try {

                  const r = require(vs/platform/commands/common/commands);

                  const all = r.CommandsRegistry.getCommands();

                  return JSON.stringify(Array.from(all.keys()).slice(0, 5000));
                } catch (e) { return JSON.stringify({error:String(e)}); }
            })()"#,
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

			let args = M!(parsed_body |> Key("args") |> Clone |> Or(json!([])));

			let js = format!(
				r#"(async function(){{
                    try {{
                      const cs = require(vs/platform/commands/common/commands).CommandsRegistry;

                      const svcID = require(vs/platform/instantiation/common/instantiation).IInstantiationService;

                      const ws = (globalThis.MonacoEnvironment || globalThis).__workbench__;

                      // Resolve through the workbench command service if available.
                      const cmdSvc = ws?.commandService
                        || ws?.services?.get?.(require(vs/platform/commands/common/commands).ICommandService);

                      if (!cmdSvc) return JSON.stringify({{error:"command service unavailable"}});

                      const args = {0};

                      const result = await cmdSvc.executeCommand({1}, ...args);

                      return JSON.stringify({{ ok: true, result: result ?? null }});
                    }} catch (e) {{ return JSON.stringify({{ ok:false, error: String(e?.stack||e) }}); }}
                }})()"#,
				args,
				json!(id)
			);

			match EvalJS(window_opt, &js) {
				Ok(v) => (200, v),

				Err(e) => (500, json!({"error": e})),
			}
		},

		("POST", "/vscode/diff") => {
			let parsed_body:Value = serde_json::from_str(&body)
				.map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

			let left = parsed_body["left"].as_str().unwrap_or("");

			let right = parsed_body["right"].as_str().unwrap_or("");

			let title = parsed_body["title"].as_str().unwrap_or("Diff");

			if left.is_empty() || right.is_empty() {
				(400, json!({"error":"left and right required"}))
			} else {
				let js = format!(
					r#"(async function(){{
                        try {{
                          const URI = require(vs/base/common/uri).URI;

                          const cmdSvc = (globalThis).__workbench__?.commandService;

                          if (!cmdSvc) return JSON.stringify({{error:"command service unavailable"}});

                          await cmdSvc.executeCommand(vscode.diff, URI.parse({0}), URI.parse({1}), {2});

                          return JSON.stringify({{ok:true}});
                        }} catch (e) {{ return JSON.stringify({{ok:false,error:String(e?.stack||e)}}); }}
                    }})()"#,
					json!(left),
					json!(right),
					json!(title)
				);

				match EvalJS(window_opt, &js) {
					Ok(v) => (200, v),

					Err(e) => (500, json!({"error": e})),
				}
			}
		},

		// ---------- Cocoon proxy ---------------------------------------
		("GET", "/extensions") => ProxyToCocoon("GET", "/extensions", ""),

		_ => {
			(404, json!({"error": "not found", "method": method, "path": path}))
		},
	};

	SendJSON(stream, status, &response_json)
}

/// Evaluates JavaScript in the webview and returns the result as a
/// `serde_json::Value`.
///
/// Returns an error string when the window is missing, the eval callback
/// fails, the 5-second timeout expires, or the result is not valid JSON.
fn EvalJS(
	window_opt:&Option<Arc<WebviewWindow<Wry>>>,

	js:&str,
) -> Result<Value, String> {
	let window = window_opt.as_ref().ok_or("debug server not initialized")?;

	let (tx, rx) = std::sync::mpsc::sync_channel(1);

	M!(window.eval_with_callback(js.to_string(), move |result| {
		let _ = tx.send(result);
	}) |> Text)?;

	let result_str = rx
		.recv_timeout(Duration::from_secs(5))
		.map_err(|_| "timeout waiting for eval result".to_string())?;

	M!(serde_json::from_str(&result_str) |> Text)
}

/// Best-effort forward to the Cocoon DebugServer over loopback.
///
/// Returns `(status, json)`. Returns `502` when Cocoon is unreachable or the
/// write/read fails; otherwise returns `200` with the parsed JSON body (or a
/// `{"raw": ...}` wrapper when parsing fails).
fn ProxyToCocoon(method:&str, path:&str, body:&str) -> (u16, Value) {
	use std::net::{SocketAddr, TcpStream};

	let port = CocoonPort();

	let addr = SocketAddr::from(([127, 0, 0, 1], port));

	let mut stream = match TcpStream::connect_timeout(
		&addr,
		Duration::from_millis(300),
	) {
		Ok(s) => s,

		Err(e) => {
			return (
				502,
				json!({"detail":e.to_string(),"error":"cocoon layer unreachable","port":port}),
			);
		},
	};

	let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));

	let req = format!(
		"{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: \
		 application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
		method,
		path,
		body.len(),
		body
	);

	if stream.write_all(req.as_bytes()).is_err() {
		return (502, json!({"error":"cocoon write failed"}));
	}

	let mut buf = String::new();

	if stream.read_to_string(&mut buf).is_err() {
		return (502, json!({"error":"cocoon read failed"}));
	}

	// Split headers/body.
	let body_idx = buf.find("\r\n\r\n").map(|i| i + 4).unwrap_or(buf.len());

	let body_str = &buf[body_idx..];

	let parsed:Value = serde_json::from_str(body_str)
		.unwrap_or_else(|_| json!({"raw": body_str}));

	(200, parsed)
}

/// Sends a JSON response with the given status code.
fn SendJSON(
	stream:&mut std::net::TcpStream,

	status:u16,

	value:&Value,
) -> io::Result<()> {
	let body = serde_json::to_string(value).map_err(|_| {
		io::Error::new(io::ErrorKind::InvalidInput, "serialization error")
	})?;

	let status_text = match status {
		200 => "OK",

		400 => "Bad Request",

		404 => "Not Found",

		500 => "Internal Server Error",

		502 => "Bad Gateway",

		503 => "Service Unavailable",

		_ => "OK",
	};

	let headers = format!(
		"HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: \
		 {}\r\nConnection: close\r\n\r\n",
		status,
		status_text,
		body.len()
	);

	stream.write_all(headers.as_bytes())?;

	stream.write_all(body.as_bytes())?;

	stream.flush()?;

	Ok(())
}
