//! # LibraryMountain::ProcessManagement::Sidecar::Sweep_Stale: shared verified stale-owner sweep
//!
//! ## Contract
//!
//! - `Fn(Kind, Port, Image_Path, Fragments)` builds `Verify::Expected` from the image basename,
//!   command-line fragments and `Native::Current_Created_At`, runs the shared listener sweep
//!   under `block_in_place` on multi-thread runtimes, and logs the historical `<Label>Sweep` lines.
//! - Refuses an unavailable creation-time bound or missing image name without terminating anything.
//!
//! ## Limits
//!
//! - Best-effort only; unverified or foreign listeners are logged and left running.

/// Sweeps one verified stale sidecar listener on `Port`.
pub(crate) fn Fn(
	Kind: crate::ProcessManagement::Sidecar::Kind::Kind,

	Port: u16,

	Image_Path: &std::path::Path,

	Fragments: &[String],
) {
	let Fragments = Fragments.to_vec();

	match Hosted::Execution::Runtime::Current() {
		Some(Handle)
			if Handle.runtime_flavor()
				== tokio::runtime::RuntimeFlavor::MultiThread =>
		{
			tokio::task::block_in_place(|| {
				Sweep_Blocking(Kind, Port, Image_Path, &Fragments)
			});
		},

		_ => Sweep_Blocking(Kind, Port, Image_Path, &Fragments),
	}
}

fn Sweep_Blocking(
	Kind: crate::ProcessManagement::Sidecar::Kind::Kind,

	Port: u16,

	Image_Path: &std::path::Path,

	Fragments: &[String],
) {
	let Some(Created_Before) =
		Hosted::Platform::Process::Native::Current_Created_At::Fn()
	else {
		crate::dev_log!(
			Kind.Tag(),
			"warn: [{}Sweep] creation-time bound is unavailable on this platform; refusing to sweep port {} without owner verification.",
			Kind.Label(),
			Port
		);

		return;
	};

	let Some(Image) = Image_Path
		.file_name()
		.map(|Name| Name.to_string_lossy().into_owned())
		.filter(|Name| !Name.is_empty())
	else {
		crate::dev_log!(
			Kind.Tag(),
			"warn: [{}Sweep] resolved {} path {} has no image name; skipping sweep.",
			Kind.Label(),
			Kind.Image_Label(),
			Image_Path.display()
		);

		return;
	};

	let Expected = Hosted::Platform::Process::Verify::Expected::Struct {
		Image,

		Command_Line_Fragments: Fragments.to_vec(),

		Created_Before,
	};

	let Report = Hosted::Platform::Process::Sweep::Sweep_Listener::Fn(
		Port,
		&Expected,
		std::time::Duration::from_millis(500),
	);

	if Report.Candidates.is_empty() {
		crate::dev_log!(
			Kind.Tag(),
			"[{}Sweep] Port {} has no listener; nothing to sweep.",
			Kind.Label(),
			Port
		);

		return;
	}

	for Candidate in &Report.Candidates {
		if Candidate.Verdict.Is_Stale() {
			crate::dev_log!(
				Kind.Tag(),
				"[{}Sweep] Port {} stale {} PID {} (image={}) terminated={}.",
				Kind.Label(),
				Port,
				Kind.Label(),
				Candidate.PID,
				Candidate.Image.as_deref().unwrap_or("<unknown>"),
				Candidate.Terminated
			);
		} else {
			crate::dev_log!(
				Kind.Tag(),
				"warn: [{}Sweep] Port {} listener PID {} is not a verified stale {} (verdict={}, image={}); leaving it running.",
				Kind.Label(),
				Port,
				Candidate.PID,
				Kind.Label(),
				Candidate.Verdict.Label(),
				Candidate.Image.as_deref().unwrap_or("<unknown>")
			);
		}
	}
}
