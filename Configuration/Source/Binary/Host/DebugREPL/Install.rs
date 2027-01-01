//! # LibraryMountain::Binary::Host::DebugREPL::Install: start the debug REPL
//!
//! ## Contract
//!
//! - `Fn()`: when `Enabled::Fn` is true, primes the boot clock, binds
//!   `127.0.0.1:<Port::Fn()>` (logging a research-preview warning on failure),
//!   records the bound port in `BoundPort`, records a listening line through
//!   `Watch::Fn` and spawns the accept thread that serves each client on its
//!   own thread.
//! - `MUST` bind only the `127.0.0.1` loopback literal (mechanism: literal
//!   address passed to `TcpListener::bind`).
//!
//! ## Limits
//!
//! - No authentication; one thread per client; no concurrency limit.
//! - Does not capture the `AppHandle`: that happens later in
//!   `AppLifecycle::Window::Fn` via `Handles::Attach::Fn`; control forms answer
//!   `not_ready` until then.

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

	BoundPort::Set(Port);

	Watch::Fn(format!("debugrepl listening on 127.0.0.1:{Port}"));

	Hosted::Execution::Spawn::Thread("land-thread", 0, move || {
		for Stream in Listener.incoming().flatten() {
			Hosted::Execution::Spawn::Thread("land-thread", 0, move || {
				Serve::Fn(Stream)
			})
			.expect("Hosted thread spawn");
		}
	})
	.expect("Hosted thread spawn");
}

use std::net::TcpListener;

use super::{
	super::Config::{Booted, BoundPort, Enabled, Port},
	Serve,
	Watch,
};
