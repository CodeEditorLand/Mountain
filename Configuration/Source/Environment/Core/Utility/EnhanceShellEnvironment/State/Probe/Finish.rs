//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::State::Probe::Finish: wait (bounded by the deadline set at [`Begin`]) for the shell to exit, then merge novel keys into `std::env`

impl Probe {
	/// Wait (bounded by the deadline set at [`Begin`]) for the shell to
	/// exit, then merge novel keys into `std::env`. Must run on the
	/// single-threaded boot path before the Tokio runtime is built -
	/// `set_var` races `getenv` from any other live thread.
	pub fn Finish(mut self) {
		loop {
			match self.Child.Try_Wait() {
				Ok(Some(_)) => break,

				Ok(None) => {
					if self.Clock.Uptime() >= self.Deadline {
						self.Child.Terminate();

						let _ = self.Child.Wait_Blocking();

						return;
					}

					std::thread::sleep(Duration::from_millis(20));
				},

				Err(_) => return,
			}
		}

		let Some(mut Pipe) = self.Child.Take_Stdout() else {
			return;
		};

		let mut StdoutBytes = Vec::new();

		if std::io::Read::read_to_end(&mut Pipe, &mut StdoutBytes).is_err() {
			return;
		}

		let Text = M!(Take_Ok_Or(String::from_utf8(StdoutBytes), S, _, return));

		for Line in Text.lines() {
			let Some((Key, Value)) = Line.split_once('=') else {
				continue;
			};

			let Key = Key.trim();

			if Key.is_empty() || !IsPortableEnvironmentName(Key) {
				continue;
			}

			// PATH is special: we only reach this point because IsTTY() was
			// false, meaning the process was launched from Finder/Dock/launchd
			// with PATH=/usr/bin:/bin:/usr/sbin:/sbin.  That minimal value
			// is NOT the user's intentional PATH - always let the shell
			// replace it so git, node, language servers, etc. are all found.
			// For every other var, preserve any explicit value the user set
			// (e.g. `FOO=bar open /Applications/X.app`).
			if Key != "PATH" && Hosted::Environment::Read::OS(Key).is_some() {
				continue;
			}

			// SAFETY: pre-window, single-threaded boot path. set_var is
			// safe at this point. Mountain's other modules read env
			// through `std::env::var` snapshots after this returns.
			unsafe { std::env::set_var(Key, Value) };
		}
	}
}

use std::time::Duration;

use Hosted::Time::Clock::Clock as _;

use super::{
	super::super::Environment::IsPortableEnvironmentName::Fn as IsPortableEnvironmentName,
	StateProbe as Probe,
};
