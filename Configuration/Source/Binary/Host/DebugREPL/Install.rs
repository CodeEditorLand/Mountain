//! # LibraryMountain::Binary::Host::DebugREPL::Install: start the debug REPL
//!
//! ## Contract
//!
//! - `Fn()`: when `Enabled::Fn` is true, primes the boot clock, binds
//!   `127.0.0.1:<Port::Fn()>` (logging a research-preview warning on failure),
//!   records a listening line through `Watch::Fn` and spawns the accept thread
//!   that serves each client on its own thread.
//!
//! ## Limits
//!
//! - No authentication; one thread per client; no concurrency limit.

/// Starts the local debug REPL when the research-preview flag is on.
pub fn Fn() {
	if !Enabled::Fn() {
		return;
	}

	// Start the clock here, not at the first `state` query: `Booted` is a
	// OnceLock, so an un-primed clock reports uptime from the question, not
	// from the process.
	let _ = Booted::Fn();

	let Port = Port::Fn();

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

	Watch::Fn(format!("debugrepl listening on 127.0.0.1:{Port}"));

	std::thread::spawn(move || {
		for Stream in Listener.incoming().flatten() {
			std::thread::spawn(move || Serve::Fn(Stream));
		}
	});
}

use std::net::TcpListener;

use super::super::Config::Booted;
use super::super::Config::Enabled;
use super::super::Config::Port;
use super::Serve;
use super::Watch;
