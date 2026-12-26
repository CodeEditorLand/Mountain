//! # LibraryMountain::Test::ReplSmoke::Contract::Repl_Binds_Loopback_Literal: the REPL listens on loopback only
//!
//! ## Contract
//!
//! - Reads every `.rs` file under `Configuration/Source/Binary/Host/DebugREPL`
//!   plus `DebugREPL.rs`, and asserts the tree contains the `127.0.0.1`
//!   loopback literal and a `TcpListener::bind` call. A bind on any other
//!   address would contradict the loopback-only contract the live tests dial
//!   (`127.0.0.1`).
//! - Static: always runs, with or without a live REPL.
//! - `MUST` fail when the listener stops binding the loopback literal
//!   (mechanism: `assert!`).
//!
//! ## Limits
//!
//! - Text scan of the DebugREPL tree only (comments count). It does not prove
//!   the literal is the bind argument; the live `ping` test proves reachability
//!   on `127.0.0.1`.

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration/Source/Binary/Host");

	let mut Tree = String::new();

	let Module = Root.join("DebugREPL.rs");

	if let Ok(Text) = std::fs::read_to_string(&Module) {
		Tree.push_str(&Text);

		Tree.push('\n');
	}

	Collect(&Root.join("DebugREPL"), &mut Tree);

	assert!(
		!Tree.is_empty(),

		"no DebugREPL source found under {}",

		Root.display()
	);

	assert!(
		Tree.contains("127.0.0.1"),

		"the DebugREPL tree must bind the loopback literal `127.0.0.1`"
	);

	assert!(
		Tree.contains("TcpListener::bind"),

		"the DebugREPL tree must contain the `TcpListener::bind` listener"
	);
}

/// Appends every `.rs` file under `Dir` to `Out`, recursively.
fn Collect(Dir:&std::path::Path, Out:&mut String) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Collect(&Path, Out);
		} else if Path.extension().is_some_and(|Ext| Ext == "rs") {
			if let Ok(Text) = std::fs::read_to_string(&Path) {
				Out.push_str(&Text);

				Out.push('\n');
			}
		}
	}
}
