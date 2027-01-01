//! # LibraryMountain::ExtensionManagement::CLI::Run: dispatch the extension action
//!
//! ## Contract
//!
//! - `Fn(<CLIExtensionOutcomeRow>).await -> Result<(), String>`: resolves the
//!   user extensions root through `Extension::UserExtensionDirectory::Fn`,
//!   dispatches the one chosen action (`List`, `Install`, `Uninstall` or
//!   `Update`), prints each returned line on standard output, and returns.
//! - Refuses a request with no action with `Extension: no operation selected`
//!   (mechanism: `Result`); `CLI::Run::Fn` already requires exactly one action.
//!
//! ## Limits
//!
//! - Prints lines directly; the boot path owns the exit code (`0` on `Ok`, `1`
//!   after printing `Error: <cause>`).

/// Runs the one extension-management action and prints its lines.
///
/// # Errors
///
/// Returns the action's refusal string or the no-operation error.
pub async fn Fn(
	Request: &crate::CLI::Run::Outcome::CLIExtensionOutcomeRow,
) -> Result<(), String> {
	let Root =
		crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::UserExtensionDirectory::Fn();

	let Lines = if Request.ListExtensions {
		super::List::Fn(
			&Root,
			Request.ShowVersions,
			Request.Category.as_deref(),
		)?
	} else if !Request.InstallExtension.is_empty() {
		super::Install::Fn(
			&Request.InstallExtension,
			&Root,
			Request.PreRelease,
			Request.Force,
		)
		.await?
	} else if !Request.UninstallExtension.is_empty() {
		super::Uninstall::Fn(&Request.UninstallExtension, &Root)?
	} else if Request.UpdateExtensions {
		super::Update::Fn(&Root).await?
	} else {
		return Err(String::from("Extension: no operation selected"));
	};

	for Line in Lines {
		println!("{}", Line);
	}

	Ok(())
}
