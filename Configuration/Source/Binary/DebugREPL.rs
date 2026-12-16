//! # DebugREPL: the in-process debugger, research-preview only
//!
//! ## What this is
//!
//! A local line-protocol server inside Mountain that answers a handful of
//! read-only forms about the running process (`ping`, `state`, `where`,
//! `log [n]`, `watch`) and keeps a ring of watcher lines recorded at each
//! run turn.
//!
//! ## Why it exists
//!
//! `DebugServer=mountain` (the WebKit debug server) can eval JS in the page,
//! but it cannot say anything about the Mountain process itself: whether the
//! lifecycle advanced, which phase it is in, or what the last error was.
//! This is the smallest talkable surface for that, so a session can attach
//! with `nc 127.0.0.1 5051` while the app runs.
//!
//! ## Gating
//!
//! Compiled only with the `DebugREPL` Cargo feature (default off, research
//! preview) and started only when `DebugREPL=1` (or `on`/`true`/`yes`) is in
//! the environment. No product build carries it.
//!
//! ## What it refuses
//!
//! - Arbitrary eval: only declared forms answer; anything else is refused by
//!   name.
//! - A non-local bind: the listener is `127.0.0.1` only.
//! - A write: every form reads; nothing mutates the process.

use std::{
	collections::VecDeque,
	io::{BufRead, BufReader, Write},
	net::{TcpListener, TcpStream},
	sync::{Mutex, OnceLock},
	time::Instant,
};

use FactoryMacro::T;

/// How many watcher lines are kept.
const CAPACITY:usize = 256;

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

/// Record one watcher line (run turn, lifecycle phase, error).
pub fn Watch(Line:impl Into<String>) {
	let mut Guard = Buffer().lock().unwrap_or_else(|Each| Each.into_inner());

	if Guard.len() >= CAPACITY {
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

/// Start the local debugger when the research-preview flag is on.
pub fn Install() {
	if !Enabled() {
		return;
	}

	// Start the clock here, not at the first `state` query: `Booted` is a
	// OnceLock, so an un-primed clock reports uptime from the question, not
	// from the process.
	let _ = Booted();

	let Port = Port();

	let Listener = match TcpListener::bind(("127.0.0.1", Port)) {
		Ok(It) => It,

		Err(Cause) => {
			eprintln!("[DebugREPL] bind 127.0.0.1:{Port}: {Cause}");

			return;
		},
	};

	Watch(format!("debugrepl listening on 127.0.0.1:{Port}"));

	std::thread::spawn(move || {
		for Stream in Listener.incoming().flatten() {
			std::thread::spawn(move || Serve(Stream));
		}
	});
}

/// One client: one line in, one line out.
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

/// Answer one declared form.
fn Answer(Line:&str) -> String {
	let mut Words = Line.split_whitespace();

	let Form = Words.next().unwrap_or("");

	match Form {
		"ping" => String::from("ok pong"),

		"state" => {
			let Buf = Buffer().lock().unwrap_or_else(|Each| Each.into_inner());

			format!(
				"ok pid={} uptime_ms={} watches={} debugserver={}",
				std::process::id(),
				Booted().elapsed().as_millis(),
				Buf.len(),
				std::env::var("DebugServer")
					.unwrap_or_else(|_| String::from("off")),
			)
		},

		"where" => {
			let Buf = Buffer().lock().unwrap_or_else(|Each| Each.into_inner());

			format!("ok {}", T!(Buf.back().cloned() |> Default))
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
			let Inner = Words.next().unwrap_or("state");

			format!("ok live {}", Answer(Inner))
		},

		_ => format!("refused: unknown form `{Form}`"),
	}
}
