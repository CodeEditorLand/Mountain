//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy::Reg_Query_Rows: registry query output parser
//!
//! ## Contract
//!
//! - `Fn(Text) -> BTreeMap<String, (Type, Data)>`: parses the stdout of `reg
//!   query <key>` into `value name -> (REG_* type suffix, data)` rows.
//! - Keeps `SZ`, `EXPAND_SZ` and `DWORD` rows (data kept verbatim, e.g. `0x1`);
//!   other value types are skipped.
//!
//! ## Limits
//!
//! - Only the single-key output shape (`    Name    REG_TYPE    Data`); it does
//!   not recurse into subkeys.
//! - A value name containing the literal text `REG_` is not parsed.

/// Parses `reg query` output into `name -> (type, data)` rows.
pub(crate) fn Fn(
	Text:&str,
) -> std::collections::BTreeMap<String, (String, String)> {
	let mut Rows = std::collections::BTreeMap::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some((Left, Right)) = Trimmed.split_once("REG_") else {
			continue;
		};

		let Name = Left.trim_end();

		if Name.is_empty() {
			continue;
		}

		let Type_End = Right.find(char::is_whitespace).unwrap_or(Right.len());

		let Type = &Right[..Type_End];

		if !matches!(Type, "SZ" | "EXPAND_SZ" | "DWORD") {
			continue;
		}

		let Data = Right[Type_End..].trim_start().to_string();

		Rows.insert(Name.to_string(), (Type.to_string(), Data));
	}

	Rows
}

#[cfg(test)]
mod Test {
	use super::Fn as Rows;

	#[test]
	fn Parses_String_And_Dword_Rows() {
		let Output = "\
HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings
    AutoConfigURL    REG_SZ    http://wpad.example/proxy.pac
    ProxyEnable    REG_DWORD    0x1
    ProxyOverride    REG_SZ    <local>;*.internal
    ProxyServer    REG_SZ    http=10.0.0.1:3128;https=10.0.0.2:8443
";

		let Parsed = Rows(Output);

		assert_eq!(
			Parsed.get("ProxyEnable"),
			Some(&(String::from("DWORD"), String::from("0x1")))
		);

		assert_eq!(
			Parsed.get("ProxyServer").map(|(_, Data)| Data.as_str()),
			Some("http=10.0.0.1:3128;https=10.0.0.2:8443")
		);

		assert_eq!(
			Parsed.get("ProxyOverride").map(|(_, Data)| Data.as_str()),
			Some("<local>;*.internal")
		);

		assert_eq!(Parsed.len(), 4);
	}

	#[test]
	fn Skips_Non_String_Types_And_Header_Lines() {
		let Output = "\
HKEY_CURRENT_USER\\Environment
    Binary    REG_BINARY    00FF01
    Path    REG_EXPAND_SZ    %USERPROFILE%\\bin
";

		let Parsed = Rows(Output);

		assert_eq!(Parsed.len(), 1);

		assert_eq!(
			Parsed
				.get("Path")
				.map(|(Type, Data)| (Type.as_str(), Data.as_str())),
			Some(("EXPAND_SZ", "%USERPROFILE%\\bin"))
		);
	}
}
