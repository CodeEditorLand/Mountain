//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Windows_Media_Access_Status: Windows capture consent
//!
//! ## Contract
//!
//! - `Fn(MediaType) -> &'static str`: for `microphone` reads the per-user
//!   Windows privacy consent store
//!   `HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\
//!   ConsentStore\microphone` `Value`; for `camera` reads the `webcam` store;
//!   `screen` has no per-app gate and answers `"granted"`.
//! - `Status_From_Consent(Option<&str>) -> &'static str`: `Allow` ->
//!   `"granted"`, `Deny` -> `"denied"`, a missing value -> `"granted"`
//!   (Windows' default for desktop apps), anything else -> `"unknown"`.
//! - `Consent_Value(Text) -> Option<String>`: extracts the `Value` row from
//!   `reg query ... /v Value` output (`REG_SZ`).
//! - A `reg.exe` spawn failure answers `"unknown"`.
//!
//! ## Limits
//!
//! - Reads only the machine-wide per-user consent value; per-application
//!   entries under `ConsentStore\<type>\NonPackaged\...` and the Windows 11
//!   "Let desktop apps access your camera/microphone" toggle history are not
//!   inspected beyond that value.
//! - `screen` capture is not gated by the consent store on Windows.

/// Maps a consent-store `Value` to a media access status.
pub(super) fn Status_From_Consent(Value:Option<&str>) -> &'static str {
	match Value.map(str::trim) {
		None => "granted",

		Some(Text) if Text.eq_ignore_ascii_case("Allow") => "granted",

		Some(Text) if Text.eq_ignore_ascii_case("Deny") => "denied",

		Some(_) => "unknown",
	}
}

/// Extracts the string `Value` from `reg query ... /v Value` output.
pub(super) fn Consent_Value(Text:&str) -> Option<String> {
	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some((Left, Right)) = Trimmed.split_once("REG_") else {
			continue;
		};

		if !Left.trim_end().eq_ignore_ascii_case("Value") {
			continue;
		}

		let Type_End = Right.find(char::is_whitespace).unwrap_or(Right.len());

		if !matches!((&Right[..Type_End]), "SZ" | "EXPAND_SZ") {
			return None;
		}

		return Some(Right[Type_End..].trim_start().to_string());
	}

	None
}

/// Returns the Windows capture-permission status for `MediaType`.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc) fn Fn(
	MediaType:&str,
) -> &'static str {
	let Store = match MediaType {
		"microphone" => "microphone",

		"camera" => "webcam",

		// Desktop screen capture has no per-app consent gate on Windows.
		_ => return "granted",
	};

	#[cfg(target_os = "windows")]
	{
		let Key = format!(
			"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\\
			 CapabilityAccessManager\\ConsentStore\\{Store}"
		);

		let Output = match crate::ProcessManagement::HiddenCommand::Std("reg")
			.args(["query", Key.as_str(), "/v", "Value"])
			.output()
		{
			Ok(Output) => Output,

			Err(_) => return "unknown",
		};

		if !Output.status.success() {
			// No consent value recorded yet: Windows allows desktop apps.
			return "granted";
		}

		let Text = String::from_utf8_lossy(&Output.stdout);

		Status_From_Consent(Consent_Value(&Text).as_deref())
	}

	#[cfg(not(target_os = "windows"))]
	{
		let _ = Store;

		"granted"
	}
}

#[cfg(test)]
mod Test {
	use super::{Consent_Value, Status_From_Consent};

	#[test]
	fn Consent_Value_Maps_To_Status() {
		assert_eq!(Status_From_Consent(None), "granted");

		assert_eq!(Status_From_Consent(Some("Allow")), "granted");

		assert_eq!(Status_From_Consent(Some("Deny")), "denied");

		assert_eq!(Status_From_Consent(Some("Prompt")), "unknown");
	}

	#[test]
	fn Parses_Reg_Query_Value_Row() {
		let Output = "\
HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\microphone
    Value    REG_SZ    Deny
";

		assert_eq!(Consent_Value(Output), Some(String::from("Deny")));

		assert_eq!(Consent_Value("HKEY_CURRENT_USER\\Nothing\n"), None);
	}
}
