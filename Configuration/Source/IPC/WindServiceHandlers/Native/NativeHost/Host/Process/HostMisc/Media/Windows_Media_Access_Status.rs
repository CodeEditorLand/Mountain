//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media::Windows_Media_Access_Status: Windows capture consent
//!
//! ## Contract
//!
//! - `Fn(MediaType) -> &'static str`: for `microphone` reads the per-user
//!   Windows privacy consent store
//!   `HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\
//!   ConsentStore\microphone` `Value`; for `camera` reads the `webcam` store;
//!   `screen` has no per-app gate and answers `"granted"`.
//! - `NonPackaged_Key(Exe) -> Option<String>`: encodes an executable path into
//!   the `NonPackaged` registry key name by replacing every `\` with `#`
//!   (surrounding quotes and whitespace are trimmed; an empty path is `None`).
//! - `Status_From_App_Consent(Global, App) -> &'static str`: a per-application
//!   `NonPackaged\<encoded exe>` `Value` wins when present; otherwise the
//!   machine-wide desktop-app value is mapped.
//! - `Status_From_Consent(Option<&str>) -> &'static str`: `Allow` ->
//!   `"granted"`, `Deny` -> `"denied"`, a missing value -> `"granted"`
//!   (Windows' default for desktop apps), anything else -> `"unknown"`.
//! - `Consent_Value(Text) -> Option<String>`: extracts the `Value` row from
//!   `reg query ... /v Value` output (`REG_SZ`).
//! - A `reg.exe` spawn failure answers `"unknown"` when neither the per-app nor
//!   the machine-wide value could be read.
//!
//! ## Limits
//!
//! - The per-application key is derived from `std::env::current_exe()`; a host
//!   that cannot report its executable path falls back to the machine-wide
//!   value. The Windows 11 "Let desktop apps access your camera/microphone"
//!   toggle history and packaged-app consent keys are not inspected.
//! - The `NonPackaged` key name is the literal path with `\` replaced by `#`;
//!   the lookup relies on the registry being case-insensitive and does not
//!   normalise short (8.3) paths.
//! - `screen` capture is not gated by the consent store on Windows.

/// Maps a consent-store `Value` to a media access status.
pub(super) fn Status_From_Consent(Value: Option<&str>) -> &'static str {
	match Value.map(str::trim) {
		None => "granted",

		Some(Text) if Text.eq_ignore_ascii_case("Allow") => "granted",

		Some(Text) if Text.eq_ignore_ascii_case("Deny") => "denied",

		Some(_) => "unknown",
	}
}

/// Picks the per-application consent value when present, otherwise the
/// machine-wide desktop-app value.
pub(super) fn Status_From_App_Consent(
	Global: Option<&str>,

	App: Option<&str>,
) -> &'static str {
	match App {
		Some(Value) => Status_From_Consent(Some(Value)),

		None => Status_From_Consent(Global),
	}
}

/// Encodes an executable path into the `NonPackaged` registry key name.
pub(super) fn NonPackaged_Key(Exe: &str) -> Option<String> {
	let Exe = Exe.trim().trim_matches('"');

	if Exe.is_empty() {
		return None;
	}

	Some(Exe.replace('\\', "#"))
}

/// Extracts the string `Value` from `reg query ... /v Value` output.
pub(super) fn Consent_Value(Text: &str) -> Option<String> {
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
	MediaType: &str,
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

		let App_Key = std::env::current_exe()
			.ok()
			.and_then(|Exe| NonPackaged_Key(&Exe.to_string_lossy()))
			.map(|Encoded| format!("{Key}\\NonPackaged\\{Encoded}"));

		let Global = Query_Consent_Value(&Key);

		let App = App_Key.as_deref().map(Query_Consent_Value);

		let App_Value = App
			.as_ref()
			.and_then(|Outcome| Outcome.as_ref().ok())
			.cloned()
			.flatten();

		let Global_Value = Global.as_ref().ok().cloned().flatten();

		if Global.is_err() && App_Value.is_none() {
			return "unknown";
		}

		Status_From_App_Consent(Global_Value.as_deref(), App_Value.as_deref())
	}

	#[cfg(not(target_os = "windows"))]
	{
		let _ = Store;

		"granted"
	}
}

/// Reads the consent `Value` under one registry key: `Ok(None)` when the key
/// or value is absent, `Err(())` when `reg.exe` cannot be spawned.
#[cfg(target_os = "windows")]
fn Query_Consent_Value(Key: &str) -> Result<Option<String>, ()> {
	let Output = Hosted::Process::Run::Block(
		&Hosted::Process::Specification::Specification::New("reg")
			.With_Arguments(["query", Key, "/v", "Value"]),
		&Hosted::Process::Cancellation::New(),
	)
	.map_err(|_| ())?;

	if !Output.Success {
		return Ok(None);
	}

	let Text = Output.Stdout.Text();

	Ok(Consent_Value(&Text))
}

#[cfg(test)]
mod Test {
	use super::{
		Consent_Value,
		NonPackaged_Key,
		Status_From_App_Consent,
		Status_From_Consent,
	};

	#[test]
	fn Consent_Value_Maps_To_Status() {
		assert_eq!(Status_From_Consent(None), "granted");

		assert_eq!(Status_From_Consent(Some("Allow")), "granted");

		assert_eq!(Status_From_Consent(Some("Deny")), "denied");

		assert_eq!(Status_From_Consent(Some("Prompt")), "unknown");
	}

	#[test]
	fn Parses_Reg_Query_Value_Row() {
		assert_eq!(Consent_Value("\
HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\microphone
    Value    REG_SZ    Deny
"), Some(String::from("Deny")));

		assert_eq!(Consent_Value("HKEY_CURRENT_USER\\Nothing\n"), None);
	}

	#[test]
	fn NonPackaged_Key_Encodes_Backslashes_And_Trims_Quotes() {
		assert_eq!(
			NonPackaged_Key("C:\\Program Files\\Land\\Mountain.exe").as_deref(),
			Some("C:#Program Files#Land#Mountain.exe")
		);

		assert_eq!(
			NonPackaged_Key("  \"C:\\Land\\Mountain.exe\"  ").as_deref(),
			Some("C:#Land#Mountain.exe")
		);

		assert_eq!(NonPackaged_Key("   "), None);

		assert_eq!(NonPackaged_Key("\"\""), None);
	}

	#[test]
	fn Per_App_Consent_Overrides_Global_Consent() {
		assert_eq!(
			Status_From_App_Consent(Some("Allow"), Some("Deny")),
			"denied"
		);

		assert_eq!(
			Status_From_App_Consent(Some("Deny"), Some("Allow")),
			"granted"
		);

		assert_eq!(Status_From_App_Consent(Some("Deny"), None), "denied");

		assert_eq!(
			Status_From_App_Consent(Some("Allow"), Some("Prompt")),
			"unknown"
		);

		assert_eq!(Status_From_App_Consent(None, None), "granted");
	}
}
