//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::OpenURI::IsExternalOpenScheme: external scheme predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: returns true for schemes `env.openExternal` sends to
//!   the OS opener instead of the editor.

/// External schemes `env.openExternal` sends to the OS opener instead of the
/// editor; `file`, `untitled` and other schemes stay on the editor route.
/// Keep in sync with `EditorOpenExternalSchemes` in
/// `Element/Sky/Source/Function/Sky/Bridge/InstallEditorAndOutput.ts`.
pub fn Fn(Scheme:&str) -> bool {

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
