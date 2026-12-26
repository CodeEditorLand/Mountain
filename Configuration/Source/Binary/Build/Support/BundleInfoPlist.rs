//! # LibraryMountain::Binary::Build::Support::BundleInfoPlist: CFBundleURLTypes fragment for the macOS app bundle
//!
//! ## Contract
//!
//! - `Xml_Escape(Value) -> String`: escapes `&`, `<`, `>`, `"` and `'` for XML
//!   text and attribute values.
//! - `Url_Types(Schemes) -> String`: returns the `<key>CFBundleURLTypes</key>`
//!   plist fragment declaring one `CFBundleURLSchemes` array entry for every
//!   valid scheme; scheme names are lowercased, duplicates collapse and invalid
//!   names (anything outside `ALPHA *( ALPHA / DIGIT / "+" / "-" / "." )`) are
//!   skipped. No valid scheme answers an empty string.
//! - `Merge_Into(Plist, Schemes) -> Result<String, String>`: inserts the
//!   fragment before the root closing `</dict>` of an existing XML plist and
//!   returns `Plist` unchanged when no scheme is valid or when
//!   `CFBundleURLTypes` is already declared. A plist without a closing
//!   `</dict>`/`</plist>` is `Err`.
//! - `Configured() -> String`: fragment for the runtime deep-link schemes
//!   (`land` plus the configured `ProductUrlProtocol`) from
//!   `Binary::Host::DeepLink::Register::Schemes`.
//!
//! ## Limits
//!
//! - Pure string/plist builder only: it does not write the app bundle, run the
//!   macOS bundler or edit `tauri.conf.json`. Tauri's macOS bundler merges a
//!   user plist supplied through `bundle.macOS.infoPlist` into the generated
//!   `Info.plist`; pointing that config key at the merged plist is a packaging
//!   step outside this module.
//! - Does not parse general XML/plist: it relies on the root closing tags and
//!   detects an existing declaration with a literal
//!   `<key>CFBundleURLTypes</key>` search.

/// Escapes the five XML predefined entities in `Value`.
pub fn Xml_Escape(Value:&str) -> String {
	let mut Escaped = String::with_capacity(Value.len());

	for Character in Value.chars() {
		match Character {
			'&' => Escaped.push_str("&amp;"),

			'<' => Escaped.push_str("&lt;"),

			'>' => Escaped.push_str("&gt;"),

			'"' => Escaped.push_str("&quot;"),

			'\'' => Escaped.push_str("&apos;"),

			_ => Escaped.push(Character),
		}
	}

	Escaped
}

/// Whether `Value` is a valid RFC 3986 URI scheme name.
fn Is_Scheme(Value:&str) -> bool {
	let mut Chars = Value.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() => {},

		_ => return false,
	}

	Chars.all(|Each| {
		Each.is_ascii_alphanumeric() || matches!(Each, '+' | '-' | '.')
	})
}

/// Lowercases, validates and deduplicates `Schemes`.
fn Normalized_Schemes(Schemes:&[String]) -> Vec<String> {
	let mut Normalized:Vec<String> = Vec::new();

	for Scheme in Schemes {
		let Lower = Scheme.trim().to_ascii_lowercase();

		if Is_Scheme(&Lower) && !Normalized.contains(&Lower) {
			Normalized.push(Lower);
		}
	}

	Normalized
}

/// Builds the `CFBundleURLTypes` plist fragment for `Schemes`.
pub fn Url_Types(Schemes:&[String]) -> String {
	let Schemes = Normalized_Schemes(Schemes);

	if Schemes.is_empty() {
		return String::new();
	}

	let mut Fragment = String::from(
		"<key>CFBundleURLTypes</key>\n\t<array>\n\t\t<dict>\n\t\t\t<key>CFBundleURLName</key>\n\t\t\t<string>Land URL Handler</string>\n\t\t\t<key>CFBundleURLSchemes</key>\n\t\t\t<array>\n",
	);

	for Scheme in &Schemes {
		Fragment.push_str("\t\t\t\t<string>");

		Fragment.push_str(&Xml_Escape(Scheme));

		Fragment.push_str("</string>\n");
	}

	Fragment.push_str("\t\t\t</array>\n\t\t</dict>\n\t</array>\n");

	Fragment
}

/// Inserts the `CFBundleURLTypes` fragment into an existing XML plist.
pub fn Merge_Into(Plist:&str, Schemes:&[String]) -> Result<String, String> {
	let Fragment = Url_Types(Schemes);

	if Fragment.is_empty() || Plist.contains("<key>CFBundleURLTypes</key>") {
		return Ok(Plist.to_string());
	}

	let Plist_End = Plist.rfind("</plist>").ok_or_else(|| {
		String::from("BundleInfoPlist: plist has no closing </plist>")
	})?;

	let Dict_End = Plist[..Plist_End].rfind("</dict>").ok_or_else(|| {
		String::from("BundleInfoPlist: plist has no closing </dict>")
	})?;

	let mut Merged = String::with_capacity(Plist.len() + Fragment.len() + 2);

	Merged.push_str(&Plist[..Dict_End]);

	if !Merged.ends_with('\n') {
		Merged.push('\n');
	}

	Merged.push('\t');

	Merged.push_str(&Fragment);

	Merged.push_str(&Plist[Dict_End..]);

	Ok(Merged)
}

/// `CFBundleURLTypes` fragment for the configured deep-link schemes.
pub fn Configured() -> String {
	Url_Types(&crate::Binary::Host::DeepLink::Register::Schemes::Fn())
}

#[cfg(test)]
mod Test {
	use super::{Configured, Merge_Into, Url_Types, Xml_Escape};

	fn Schemes(Values:&[&str]) -> Vec<String> {
		Values.iter().map(|Value| Value.to_string()).collect()
	}

	const Plist:&str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>CFBundleIdentifier</key>\n\t<string>dev.land.editor</string>\n</dict>\n</plist>\n";

	#[test]
	fn Xml_Escape_Escapes_Markup() {
		assert_eq!(
			Xml_Escape("a&b<c>d\"e'f"),
			"a&amp;b&lt;c&gt;d&quot;e&apos;f"
		);
	}

	#[test]
	fn Url_Types_Lists_Valid_Schemes_Once() {
		let Fragment =
			Url_Types(&Schemes(&["land", "FIDDEE", "land", "  fiddee  "]));

		assert!(Fragment.contains("<key>CFBundleURLTypes</key>"));

		assert!(Fragment.contains("<key>CFBundleURLName</key>"));

		assert!(Fragment.contains("<key>CFBundleURLSchemes</key>"));

		assert_eq!(Fragment.matches("<string>land</string>").count(), 1);

		assert_eq!(Fragment.matches("<string>fiddee</string>").count(), 1);

		assert!(Fragment.contains("<array>"));
	}

	#[test]
	fn Url_Types_Skips_Invalid_Schemes() {
		let Fragment = Url_Types(&Schemes(&[
			"land",
			"1bad",
			"has space",
			"bad/scheme",
			"",
		]));

		assert!(Fragment.contains("<string>land</string>"));

		assert!(!Fragment.contains("1bad"));

		assert!(!Fragment.contains("has space"));

		assert!(!Fragment.contains("bad/scheme"));

		assert_eq!(Url_Types(&Schemes(&["1bad", "has space", ""])), "");

		assert_eq!(Url_Types(&[]), "");
	}

	#[test]
	fn Merge_Inserts_Before_Root_Close_And_Is_Idempotent() {
		let Merged = Merge_Into(Plist, &Schemes(&["land", "fiddee"])).unwrap();

		let Fragment_Position =
			Merged.find("<key>CFBundleURLTypes</key>").unwrap();

		let Identifier_Position =
			Merged.find("<key>CFBundleIdentifier</key>").unwrap();

		let Closing_Position = Merged.rfind("</dict>").unwrap();

		assert!(Identifier_Position < Fragment_Position);

		assert!(Fragment_Position < Closing_Position);

		assert!(Merged.ends_with("</dict>\n</plist>\n"));

		assert!(Merged.contains("<string>land</string>"));

		assert!(Merged.contains("<string>fiddee</string>"));

		assert_eq!(
			Merge_Into(&Merged, &Schemes(&["land", "fiddee"])).unwrap(),
			Merged
		);
	}

	#[test]
	fn Merge_Leaves_Plist_Unchanged_Without_Valid_Schemes() {
		assert_eq!(Merge_Into(Plist, &[]).unwrap(), Plist);

		assert_eq!(Merge_Into(Plist, &Schemes(&["1bad"])).unwrap(), Plist);
	}

	#[test]
	fn Merge_Rejects_Plist_Without_Closing_Tags() {
		assert!(Merge_Into("<plist><dict>", &Schemes(&["land"])).is_err());

		assert!(
			Merge_Into("<plist><dict></dict>", &Schemes(&["land"])).is_err()
		);
	}

	#[test]
	fn Configured_Always_Declares_Land() {
		let Fragment = Configured();

		assert!(Fragment.contains("<string>land</string>"));
	}
}
