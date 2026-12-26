//! # LibraryMountain::Command::Bootstrap::Commands::VSCodeOpen::IsExternalVSCodeOpenScheme: external open schemes
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for the external schemes `vscode.open` sends to
//!   the OS opener (`http`, `https`, `mailto`, `ftp`, `ftps`, `tel`, `callto`,
//!   `sms`, `ssh`, `slack`, `teams`, `zoommtg`, `x-github-client`,
//!   `github-windows`, `vsls`).
//! - `MUST` stay in sync with `IsExternalOpenScheme` in
//!   `Track/Effect/CreateEffectForRequest/WindowUI/OpenURI/
//!   IsExternalOpenScheme.rs` and `EditorOpenExternalSchemes` in Sky's
//!   `Bridge/InstallEditorAndOutput.ts`.
//!
//! ## Limits
//!
//! - Case-sensitive; the caller lowercases the scheme first.

/// External schemes `vscode.open` sends to the OS opener instead of the editor.
/// Keep in sync with `IsExternalOpenScheme` in
/// `Track/Effect/CreateEffectForRequest/WindowUI/OpenURI/IsExternalOpenScheme.
/// rs` and `EditorOpenExternalSchemes` in Sky's
/// `Bridge/InstallEditorAndOutput.ts`.
pub(in crate::Command::Bootstrap::Commands::VSCodeOpen) fn Fn(
	Scheme:&str,
) -> bool {

	matches!(
		Scheme,

		"http"
			| "https"
			| "mailto"
			| "ftp"
			| "ftps"
			| "tel"
			| "callto"
			| "sms"
			| "ssh"
			| "slack"
			| "teams"
			| "zoommtg"
			| "x-github-client"
			| "github-windows"
			| "vsls"
	)
}
