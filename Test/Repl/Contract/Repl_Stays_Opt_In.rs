//! # LibraryMountain::Test::ReplSmoke::Contract::Repl_Stays_Opt_In: the REPL is an opt-in feature
//!
//! ## Contract
//!
//! - Reads `Element/Mountain/Cargo.toml` and
//!   `Configuration/Source/Binary/Host.rs` and asserts: the `DebugREPL` feature
//!   is declared in `[features]`, is not a member of the `default` feature
//!   list, and the `DebugREPL` host module is declared behind `#[cfg(feature =
//!   "DebugREPL")]`.
//! - Static: always runs, with or without a live REPL.
//! - `MUST` fail when the REPL is compiled into default builds or the host
//!   module loses its cfg gate (mechanism: `assert!`).

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Manifest = std::fs::read_to_string(Root.join("Cargo.toml"))
		.expect("read Mountain Cargo.toml");

	let (Default, Declared) = Features(&Manifest);

	assert!(
		Declared.iter().any(|Name| Name == "DebugREPL"),

		"Cargo.toml [features] must declare `DebugREPL`; declared: {Declared:?}"
	);

	assert!(
		!Default.iter().any(|Name| Name == "DebugREPL"),

		"`DebugREPL` must not be in the default feature set; default: {Default:?}"
	);

	let Host = std::fs::read_to_string(
		Root.join("Configuration/Source/Binary/Host.rs"),
	)
	.expect("read Host.rs");

	assert!(
		Host.contains("#[cfg(feature = \"DebugREPL\")]")
			&& Host.contains("pub mod DebugREPL;"),

		"Host.rs must declare `pub mod DebugREPL;` behind `#[cfg(feature = \
		 \"DebugREPL\")]`"
	);
}

/// Returns (`default` members, declared feature keys) from the `[features]`
/// table of a Cargo manifest.
fn Features(Manifest:&str) -> (Vec<String>, Vec<String>) {

	let mut In_Features = false;

	let mut In_Default = false;

	let mut Declared = Vec::new();

	let mut Default = Vec::new();

	for Raw in Manifest.lines() {
		// Feature names never contain `#`; stripping it drops full-line and
		// inline comments in the table.
		let Line = Raw.split('#').next().unwrap_or("").trim();

		if Line.is_empty() {
			continue;
		}

		if Line.starts_with('[') {
			In_Features = Line == "[features]";

			In_Default = false;

			continue;
		}

		if !In_Features {
			continue;
		}

		if In_Default {
			if let Some(End) = Line.find(']') {
				Default.extend(Quoted(&Line[..End]));

				In_Default = false;
			} else {
				Default.extend(Quoted(Line));
			}

			continue;
		}

		let Some((Key, Value)) = Line.split_once('=') else {
			continue;
		};

		let Key = Key.trim();

		let Value = Value.trim();

		Declared.push(Key.to_string());

		if Key == "default" {
			let Some(Start) = Value.find('[') else {
				continue;
			};

			let Tail = &Value[Start..];

			if let Some(End) = Tail.find(']') {
				Default.extend(Quoted(&Tail[..End]));
			} else {
				Default.extend(Quoted(Tail));

				In_Default = true;
			}
		}
	}

	(Default, Declared)
}

/// Extracts every double-quoted name from a manifest fragment.
fn Quoted(Text:&str) -> Vec<String> {

	Text.split('"')
		.enumerate()
		.filter(|(Index, _)| Index % 2 == 1)
		.map(|(_, Each)| Each.to_string())
		.collect()
}
