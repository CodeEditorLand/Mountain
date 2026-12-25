//! # LibraryMountain::Binary::Host::DebugREPL::Answer: answer one REPL form
//!
//! ## Contract
//!
//! - `Fn(<Line>) -> String`: answers `ping`, `state`, `where`, `log [n]`,
//!   `watch`, `source [model|app|both]` and `live <form>`; unknown forms and
//!   sources return `refused: ...`.
//!
//! ## Limits
//!
//! - Read-only; `source` echoes the selected name without inspecting files.

/// Answers one declared form, returning `refused: ...` for unknown forms.
pub(in super::super) fn Fn(Line:&str) -> String {
	let mut Words = Line.split_whitespace();

	let Form = Words.next().unwrap_or("");

	match Form {
		"ping" => String::from("ok pong"),

		"state" => {
			format!(
				"ok pid={} uptime_ms={} watches={} debugserver={}",
				std::process::id(),
				Booted::Fn().elapsed().as_millis(),
				Buffer::Fn()
					.lock()
					.unwrap_or_else(|Each| Each.into_inner())
					.len(),
				std::env::var("DebugServer")
					.unwrap_or_else(|_| String::from("off")),
			)
		},

		"where" => {
			format!(
				"ok {}",
				M!(Buffer::Fn().lock().unwrap_or_else(|Each| Each.into_inner()).back().cloned() |> Default)
			)
		},

		"log" => {
			let Count:usize =
				Words.next().and_then(|Each| Each.parse().ok()).unwrap_or(20);

			let Buf =
				Buffer::Fn().lock().unwrap_or_else(|Each| Each.into_inner());

			let From = Buf.len().saturating_sub(Count);

			let Lines:Vec<&str> =
				Buf.iter().skip(From).map(String::as_str).collect();

			format!("ok {}", Lines.join(" | "))
		},

		"watch" => {
			let Buf =
				Buffer::Fn().lock().unwrap_or_else(|Each| Each.into_inner());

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
			format!("ok live {}", Fn(Words.next().unwrap_or("state")))
		},

		_ => format!("refused: unknown form `{Form}`"),
	}
}

use super::{super::Config::Booted, Buffer};
