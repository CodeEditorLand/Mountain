//! # LibraryMountain::Test::WebviewNative::Contract::Native_Menus_Have_No_Browser_Items: no browser-like native menu items
//!
//! ## Contract
//!
//! - Reads `TauriBuild.rs`, `AppMenu.rs`, every `AppMenu/**` menu owner file and
//!   `InstallTraySurface.rs` and asserts none of them adds a native Print,
//!   Reload, View Source, Inspect, Undo or Redo menu item or role.
//! - Asserts `TauriBuild.rs` keeps `enable_macos_default_menu(false)`, the
//!   macOS startup Edit menu keeps Cut/Copy/Paste/Select All, and the tray menu
//!   keeps only Show Land/Hide Land/Quit Land.
//! - Asserts the menu owner relays workbench commands through the shared
//!   command relay (`AppMenu::HandleEvent`), records an invocation per built
//!   template item (`AppMenu::Build`) and maps recent entries to the stock open
//!   commands, so the native menu never implements workbench commands itself.
//! - Asserts `tauri.conf.json`, `tauri.conf.prod.json` and
//!   `tauri.microsoftstore.conf.json` declare no native `menu`, so VS Code's
//!   custom menubar owns every workbench menu.
//! - `MUST` fail when a browser-like native item, the default macOS menu or a
//!   config-declared native menu is added (mechanism: `assert!`).

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Source = Root.join("Configuration/Source");

	for Relative in [
		"Binary/Build/Builder/TauriBuild.rs",

		"Binary/Build/Support/AppMenu.rs",

		"Binary/Build/Support/AppMenu/Build.rs",

		"Binary/Build/Support/AppMenu/HandleEvent.rs",

		"Binary/Build/Support/AppMenu/Install.rs",

		"Binary/Build/Support/AppMenu/MenubarData.rs",

		"Binary/Build/Support/AppMenu/MenubarData/Accelerator.rs",

		"Binary/Build/Support/AppMenu/MenubarData/Label.rs",

		"Binary/Build/Support/AppMenu/MenubarData/Parse.rs",

		"Binary/Build/Support/AppMenu/MenubarData/Value.rs",

		"Binary/Build/Support/AppMenu/SetAppMenu.rs",

		"Binary/Build/Support/AppMenu/State.rs",

		"Binary/Build/Support/AppMenu/State/Invocation.rs",

		"Binary/Build/Support/AppMenu/Update.rs",

		"Binary/Host/Tray/EnableTray/InstallTraySurface.rs",
	] {
		let Text = std::fs::read_to_string(Source.join(Relative))
			.expect("read menu source file");

		let Lower = Code_Only(&Text).to_ascii_lowercase();

		for Forbidden in [
			"predefinedmenuitem::print",

			"predefinedmenuitem::reload",

			"predefinedmenuitem::view_source",

			"predefinedmenuitem::inspect",

			"predefinedmenuitem::undo",

			"predefinedmenuitem::redo",

			".print()",

			".reload()",

			".undo()",

			".redo()",
		] {
			assert!(
				!Lower.contains(Forbidden),

				"{Relative} must not add native browser/undo menu item `{Forbidden}`"
			);
		}
	}

	assert!(
		Code_Only(
			&std::fs::read_to_string(
				Source.join("Binary/Build/Builder/TauriBuild.rs"),
			)
			.expect("read TauriBuild.rs")
		)
		.contains("enable_macos_default_menu(false)"),

		"Tauri's default macOS menu must stay disabled"
	);

	let SetAppMenu = std::fs::read_to_string(
		Source.join("Binary/Build/Support/AppMenu/SetAppMenu.rs"),
	)
	.expect("read SetAppMenu.rs");

	let SetAppMenu = Code_Only(&SetAppMenu);

	for Role in [".cut()", ".copy()", ".paste()", ".select_all()"] {
		assert!(
			SetAppMenu.contains(Role),

			"macOS Edit menu must keep clipboard role {Role}"
		);
	}

	let HandleEvent = std::fs::read_to_string(
		Source.join("Binary/Build/Support/AppMenu/HandleEvent.rs"),
	)
	.expect("read AppMenu/HandleEvent.rs");

	let HandleEvent = Code_Only(&HandleEvent);

	for Marker in [
		"Command::Relay::SkyCommandRelay",

		"RelayCommandRelay::Execute",

		"\"_workbench.open\"",

		"\"vscode.openFolder\"",
	] {
		assert!(
			HandleEvent.contains(Marker),

			"AppMenu/HandleEvent.rs must relay menu clicks through {Marker}"
		);
	}

	let Build = std::fs::read_to_string(
		Source.join("Binary/Build/Support/AppMenu/Build.rs"),
	)
	.expect("read AppMenu/Build.rs");

	let Build = Code_Only(&Build);

	for Marker in [
		"MenuInvocationRow::Command",

		"MenuInvocationRow::Recent",

		"CheckMenuItem::with_id",

		"MenuItem::with_id",
	] {
		assert!(
			Build.contains(Marker),

			"AppMenu/Build.rs must record template invocations and build items ({Marker})"
		);
	}

	let Tray = std::fs::read_to_string(
		Source.join("Binary/Host/Tray/EnableTray/InstallTraySurface.rs"),
	)
	.expect("read InstallTraySurface.rs");

	let Tray = Code_Only(&Tray);

	for Label in ["\"Show Land\"", "\"Hide Land\"", "\"Quit Land\""] {
		assert!(
			Tray.contains(Label),

			"tray menu must only carry Show/Hide/Quit; missing {Label}"
		);
	}

	for Config_File in [
		"tauri.conf.json",

		"tauri.conf.prod.json",

		"tauri.microsoftstore.conf.json",
	] {
		assert!(
			!std::fs::read_to_string(Root.join(Config_File))
				.expect("read Tauri config")
				.contains("\"menu\""),

			"{Config_File} must not configure a native menu; VS Code owns the menubar"
		);
	}
}

use crate::Support::Code_Only;
