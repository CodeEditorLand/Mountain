//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SweepStaleCocoon::SweepBlocking: verified stale-owner sweep
//!
//! ## Contract
//!
//! - `Fn(<Port>, <NodeBinary>, <ScriptPath>)`: asks
//!   `Hosted::Platform::Process::Sweep::Sweep_Listener::Fn` for every listener
//!   on `Port`, verifies each against the resolved Node image basename, the
//!   bootstrap script path in the command line and a creation time strictly
//!   older than this Mountain process, and terminates only verified `Stale`
//!   owners through the shared tree termination owner.
//! - `MUST` refuse to sweep when the host creation time cannot be read
//!   (`Native::Current_Created_At::Fn() -> None`): without the creation-time
//!   bound a listener cannot be verified as stale.
//! - `MUST` leave every non-stale listener running and log its verdict: self,
//!   unverified, foreign image, foreign command line or newer than this
//!   Mountain. There is no blind port kill.
//! - Refuses a clean port or a missing Node image name by logging and returning
//!   without terminating anything (mechanism: `match`/early return).
//!
//! ## Limits
//!
//! - Best-effort only: a failure does not abort Mountain boot; an EADDRINUSE
//!   may still surface later from Cocoon's bootstrap.
//! - Verification is only as strong as the readable identity: protected
//!   processes or unreadable command lines are `Unverified` and left running.
//! - Listener discovery is IPv4 and IPv6 on Windows and Linux `/proc` based on
//!   Linux; other Unix platforms report no listeners (safe no-op).

/// Sweeps a verified stale Cocoon listener on `Port` before Cocoon boots.
pub(crate) fn Fn(Port: u16, NodeBinary: &Path, ScriptPath: &Path) {
	let Some(Created_Before) =
		Hosted::Platform::Process::Native::Current_Created_At::Fn()
	else {
		dev_log!(
			"cocoon",
			"warn: [CocoonSweep] creation-time bound is unavailable on this \
			 platform; refusing to sweep port {} without owner verification.",
			Port
		);

		return;
	};

	let Some(Image) = NodeBinary
		.file_name()
		.map(|Name| Name.to_string_lossy().into_owned())
		.filter(|Name| !Name.is_empty())
	else {
		dev_log!(
			"cocoon",
			"warn: [CocoonSweep] resolved Node path {} has no image name; \
			 skipping sweep.",
			NodeBinary.display()
		);

		return;
	};

	let Expected = Hosted::Platform::Process::Verify::Expected::Struct {
		Image,

		Command_Line_Fragments: vec![ScriptPath.to_string_lossy().into_owned()],

		Created_Before,
	};

	let Report = Hosted::Platform::Process::Sweep::Sweep_Listener::Fn(
		Port,
		&Expected,
		Duration::from_millis(500),
	);

	if Report.Candidates.is_empty() {
		dev_log!(
			"cocoon",
			"[CocoonSweep] Port {} has no listener; nothing to sweep.",
			Port
		);

		return;
	}

	for Candidate in &Report.Candidates {
		if Candidate.Verdict.Is_Stale() {
			dev_log!(
				"cocoon",
				"[CocoonSweep] Port {} stale Cocoon PID {} (image={}) \
				 terminated={}.",
				Port,
				Candidate.PID,
				Candidate.Image.as_deref().unwrap_or("<unknown>"),
				Candidate.Terminated
			);
		} else {
			dev_log!(
				"cocoon",
				"warn: [CocoonSweep] Port {} listener PID {} is not a verified \
				 stale Cocoon (verdict={}, image={}); leaving it running.",
				Port,
				Candidate.PID,
				Candidate.Verdict.Label(),
				Candidate.Image.as_deref().unwrap_or("<unknown>")
			);
		}
	}
}

use std::{path::Path, time::Duration};

use crate::dev_log;
