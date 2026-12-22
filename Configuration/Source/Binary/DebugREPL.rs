//! # LibraryMountain::Binary::DebugREPL: in-process debug REPL
//!
//! ## Contract
//!
//! - `Watch(<Line>)`: appends one watcher line to the bounded in-memory ring
//!   (capacity 256, oldest dropped).
//! - `Install()`: when `DebugREPL` is `1`, `on`, `true` or `yes`, binds
//!   `127.0.0.1:<DebugREPLPort|5051>`, primes the boot clock, records a
//!   listening line and serves clients line-by-line.
//! - `MUST` answer only the declared forms `ping`, `state`, `where`, `log [n]`,
//!   `watch`, `source [model|app|both]` and `live <form>`; unknown forms return
//!   `refused: unknown form` (mechanism: `match`).
//! - Refuses a non-local bind (mechanism: `127.0.0.1` literal) and process
//!   mutation from forms (mechanism: read-only `match` arms).
//!
//! ## Limits
//!
//! - Compiled only with the `DebugREPL` Cargo feature and started only when the
//!   environment flag is on; no product build carries it.
//! - No authentication, persistence or concurrency limit beyond one thread per
//!   client; watcher lines are lost on process exit.
//! - `source` only echoes the selected source name; it does not inspect source
//!   files.
//!
//! Because: the WebKit debug server evaluates page JavaScript but cannot report
//! Mountain's own lifecycle state.

use std::{
	collections::VecDeque,
	io::{BufRead, BufReader, Write},
	net::{TcpListener, TcpStream},
	sync::{Mutex, OnceLock},
	time::Instant,
};

/// How many watcher lines are kept.
const Capacity:usize = 256;

/// The watcher ring.
fn Buffer() -> &'static Mutex<VecDeque<String>> {

	static Buffer:OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

	Buffer.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Process start, for `uptime_ms`.
fn Booted() -> &'static Instant {

	static Booted:OnceLock<Instant> = OnceLock::new();

	Booted.get_or_init(Instant::now)
}

/// Records one watcher line in the bounded ring, dropping the oldest when full.
pub fn Watch(Line:impl Into<String>) {

	let mut Guard = Buffer().lock().unwrap_or_else(|Each| Each.into_inner());

	if Guard.len() >= Capacity {
		Guard.pop_front();
	}

	Guard.push_back(Line.into());
}

/// Whether the research-preview flag is on.
fn Enabled() -> bool {

	matches!(
		std::env::var("DebugREPL").ok().as_deref().map(str::trim),

		Some("1") | Some("on") | Some("true") | Some("yes")
	)
}

/// The port to listen on.
fn Port() -> u16 {

	std::env::var("DebugREPLPort")
		.ok()
		.and_then(|Each| Each.parse().ok())
		.unwrap_or(5051)
}

/// Starts the local debug REPL when the research-preview flag is on.
pub fn Install() {

	if !Enabled() {
		return;
	}

	// Start the clock here, not at the first `state` query: `Booted` is a
	// OnceLock, so an un-primed clock reports uptime from the question, not
	// from the process.
	let _ = Booted();

	let Port = Port();

	let Listener =
		M!(Take_Ok(TcpListener::bind(("127.0.0.1", Port)), It, Cause, {
			crate::ResearchPreview!(
				"repl",

				"bind 127.0.0.1:{}: {}",

				Port,

				Cause
			);

			return;
		}));

	Watch(format!("debugrepl listening on 127.0.0.1:{Port}"));

	std::thread::spawn(move || {
		for Stream in Listener.incoming().flatten() {
			std::thread::spawn(move || Serve(Stream));
		}
	});
}

/// Serves one client: reads lines until EOF and writes one reply per non-empty
/// line.
fn Serve(mut Stream:TcpStream) {

	let Reader = match Stream.try_clone() {
		Ok(It) => BufReader::new(It),

		Err(_) => return,
	};

	for Line in Reader.lines().map_while(Result::ok) {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Reply = Answer(Trimmed);

		if writeln!(Stream, "{Reply}").is_err() {
			return;
		}

		let _ = Stream.flush();
	}
}

/// Answers one declared form, returning `refused: ...` for unknown forms.
fn Answer(Line:&str) -> String {

	let mut Words = Line.split_whitespace();

	let Form = Words.next().unwrap_or("");

	match Form {
		"ping" => String::from("ok pong"),

		"state" => {
			format!(
				"ok pid={} uptime_ms={} watches={} debugserver={}",

				std::process::id(),

				Booted().elapsed().as_millis(),

				Buffer().lock().unwrap_or_else(|Each| Each.into_inner()).len(),

				std::env::var("DebugServer")
					.unwrap_or_else(|_| String::from("off")),
			)
		},

		"where" => {
			format!(
				"ok {}",

				M!(Buffer().lock().unwrap_or_else(|Each| Each.into_inner()).back().cloned() |> Default)
			)
		},

		"log" => {
			let Count:usize =
				Words.next().and_then(|Each| Each.parse().ok()).unwrap_or(20);

			let Buf = Buffer().lock().unwrap_or_else(|Each| Each.into_inner());

			let From = Buf.len().saturating_sub(Count);

			let Lines:Vec<&str> =
				Buf.iter().skip(From).map(String::as_str).collect();

			format!("ok {}", Lines.join(" | "))
		},

		"watch" => {
			let Buf = Buffer().lock().unwrap_or_else(|Each| Each.into_inner());

			let Lines:Vec<&str> = Buf.iter().map(String::as_str).collect();

			format!("ok {}", Lines.join(" | "))
		},

		"source" => {
			let Which = Words.next().unwrap_or("app");

			match Which {
				"model" | "app" | "both" => format!("ok source {Which}"),

				_ => format!("refused: unknown source `{Which}`"),
			}
		},

		"live" => {
			format!("ok live {}", Answer(Words.next().unwrap_or("state")))
		},

		_ => format!("refused: unknown form `{Form}`"),
	}
}
