//! # MountainComposition::Model::Verify::VerifyClaims: Refuses when a `Mountain` claim in `Knowledge.redb` is not ready.

// ===========================================================================
// Claims: Mountain waits for Sky/Pages. The build polls the store when it is
// present and refuses naming the missing artefact, so a Mountain build cannot
// silently run on a tree Sky has not published yet.
// ===========================================================================
/// Refuses when a `Mountain` claim in `Knowledge.redb` is not ready.
///
/// # Errors
///
/// Returns an error naming the waiting artefacts when a claim is not ready;
/// an absent store skips the check.
pub(crate) fn Fn() -> Result<(), Box<dyn std::error::Error>> {

	if !::Generator::Fact::Legacy::Fn() {
		println!("cargo:warning=store legacy disabled; claim check skipped");

		return Ok(());
	}

	Constructive::Emit::Verify::Verify_Claims::Fn(std::path::Path::new(
		"../../Target/Knowledge.redb",
	))
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}
