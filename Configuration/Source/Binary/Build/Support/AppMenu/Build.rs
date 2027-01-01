//! # LibraryMountain::Binary::Build::Support::AppMenu::Build: build the Tauri menu from the workbench template
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <MenubarData>) -> Result<(Menu, BBTreeMap<String,
//!   MenuInvocationRow>), String>`: builds the whole application menu from the
//!   workbench template and returns the item-id to invocation table the click
//!   handler reads.
//! - `With_Options(<AppHandle>, <MenubarData>, <Options>)` is the one builder:
//!   `Fn` is `With_Options` with the default options. `Options::Native_Tabs` is
//!   the upstream `currentEnableNativeTabs` flag: on macOS `window.nativeTabs`
//!   is true and the Window submenu then draws the five native tab rows;
//!   Windows/Linux never draw them (upstream returns false off macOS).
//! - Layout follows upstream `vs/platform/menubar/electron-main/menubar.ts`:
//!   macOS draws the application submenu (About Land, Preferences submenu when
//!   the template has it, Services, Hide Land / Hide Others / Show All, Quit
//!   Land), then File, Edit, Selection, View, Go, Run, Terminal, the native
//!   Window submenu (Minimize, Zoom, Always on Top, Switch Window, Bring All to
//!   Front) and Help; Windows/Linux draw File, Edit, Selection, View, Go, Run,
//!   Terminal and Help from the template, in upstream's order, and no Window
//!   menu.
//! - The Window submenu keeps upstream's row order: Minimize, Zoom, Always on
//!   Top, separator, Switch Window, the native tabs rows (separator, New Tab,
//!   Show Previous Tab, Show Next Tab, Move Tab to New Window, Merge All
//!   Windows) only when the native-tabs flag is set (macOS
//!   `window.nativeTabs`), separator, Bring All to Front. The native tabs rows
//!   carry the upstream
//!   `workbench.action.{newWindowTab,showPreviousWindowTab,showNextWindowTab,
//!   moveWindowTabToNewWindow,mergeAllWindowTabs}` command ids and record a
//!   `MenuInvocationRow::Command` row each, like the upstream
//!   `createMenuItem`/`createRoleMenuItem` rows do; the native tabs role item
//!   commands are recorded with a `Native_Tabs_Role` marker so the click
//!   handler can tell a role item that needs the OS window tab role.
//! - Actions become menu items, checkbox items when `checked` is true; the
//!   label goes through `MenubarData::Label::Menu` (mnemonics and the
//!   non-native `[binding]` suffix) and the accelerator through
//!   `MenubarData::Accelerator::Fn`. On macOS the three clipboard command ids
//!   use the native cut/copy/paste roles like upstream; every other command id
//!   keeps its workbench command. Separators, nested submenus and recent items
//!   recurse.
//! - Item ids are `menubar:<sequence>:<command-id>` (unique per build) and are
//!   recorded in the returned invocation table; the template is the only source
//!   of labels, enabled, checked, ids and accelerators.
//! - `MUST NOT` add native browser items or a native Undo/Redo role: the
//!   workbench template carries the undo/redo entries and their clicks relay
//!   the workbench commands, so the stock editor keeps the history.
//! - `With_Options` also reads the platform name labels `Label::Mnemonic_Mode`
//!   in literal mode (`Hide Land`, `Hide Others`, `Show All`, `Quit Land`,
//!   `Bring All to Front`): upstream localizes them without a mnemonic marker.
//! - Refuses a menu with no rows and any Tauri menu construction failure with
//!   `Err(String)` naming the menu or item.
//!
//! ## Limits
//!
//! - The Window submenu's native tabs items (`window.nativeTabs`) need the
//!   workbench configuration service and are not built here; the template does
//!   not carry them.
//! - The source of the native-tabs flag is the caller's
//!   `Build::Options::Native_Tabs`: `Update::Fn` keeps the renderer's
//!   `window.nativeTabs` preference, default false on every platform except
//!   where the renderer reports it; the build never reads configuration itself.
//! - An accelerator `muda` cannot parse is replaced by the `[binding]` label
//!   suffix in `Label::Menu` instead of dropping the shortcut text.
//! - The application menu title is the Land product name; update-menu state
//!   rows (Check for Updates) are not synthesized host-side, the template's
//!   update commands drive them.

/// The build options that are not part of the renderer template.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
	/// macOS `window.nativeTabs`: draw the five native tab rows in the Window
	/// submenu (upstream `currentEnableNativeTabs`).
	pub Native_Tabs: bool,
}

/// Builds the application menu from one typed template.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	Data: &MenubarData,
) -> Result<(Menu, BBTreeMap<String, MenuInvocationRow>), String> {
	With_Options(ApplicationHandle, Data, Options::default())
}

/// Builds the application menu from one typed template and its options.
pub fn With_Options(
	ApplicationHandle: &AppHandle,

	Data: &MenubarData,

	Options: &Options,
) -> Result<(Menu, BBTreeMap<String, MenuInvocationRow>), String> {
	let mut Sequence: usize = 0;

	let mut Invocations: BBTreeMap<String, MenuInvocationRow> =
		BBTreeMap::new();

	let mut Top: Vec<NativeItem> = Vec::new();

	if cfg!(target_os = "macos") {
		Top.push(NativeItem::Submenu(Build_Application_Menu(
			ApplicationHandle,
			Data,
			&mut Sequence,
			&mut Invocations,
		)?));
	}

	for Name in ["File", "Edit", "Selection", "View", "Go", "Run", "Terminal"] {
		if let Some(Rows) = Data.Menus.get(Name) {
			Top.push(NativeItem::Submenu(Build_Submenu(
				ApplicationHandle,
				Name,
				&Rows.Items,
				Data,
				&mut Sequence,
				&mut Invocations,
			)?));
		}
	}

	if cfg!(target_os = "macos") && !Data.Menus.is_empty() {
		Top.push(NativeItem::Submenu(Build_Window_Menu(
			ApplicationHandle,
			Data,
			Options,
			&mut Sequence,
			&mut Invocations,
		)?));
	}

	if let Some(Rows) = Data.Menus.get("Help") {
		Top.push(NativeItem::Submenu(Build_Submenu(
			ApplicationHandle,
			"Help",
			&Rows.Items,
			Data,
			&mut Sequence,
			&mut Invocations,
		)?));
	}

	if Top.is_empty() {
		return Err(String::from("menubar: template has no menu rows to draw"));
	}

	let Refs: Vec<&dyn IsMenuItem<Wry>> =
		Top.iter().map(NativeItem::As_Item).collect();

	let Built = Menu::with_items(ApplicationHandle, &Refs)
		.map_err(|Error| format!("menubar: build application menu: {Error}"))?;

	Ok((Built, Invocations))
}

/// One built Tauri menu item of any kind.
enum NativeItem {
	Text(MenuItem<Wry>),

	Check(CheckMenuItem<Wry>),

	Predefined(PredefinedMenuItem<Wry>),

	Submenu(Submenu<Wry>),
}

impl NativeItem {
	/// Borrows the item as the Tauri menu item trait object.
	fn As_Item(&self) -> &dyn IsMenuItem<Wry> {
		match self {
			NativeItem::Text(Item) => Item,

			NativeItem::Check(Item) => Item,

			NativeItem::Predefined(Item) => Item,

			NativeItem::Submenu(Item) => Item,
		}
	}
}

/// Builds the macOS application submenu (About, Preferences, Services, Hide,
/// Quit).
fn Build_Application_Menu(
	ApplicationHandle: &AppHandle,

	Data: &MenubarData,

	Sequence: &mut usize,

	Invocations: &mut BBTreeMap<String, MenuInvocationRow>,
) -> Result<Submenu<Wry>, String> {
	let mut Items: Vec<NativeItem> = Vec::new();

	Items.push(Build_Action(
		ApplicationHandle,
		Data,
		"workbench.action.showAboutDialog",
		"About Land",
		false,
		true,
		Sequence,
		Invocations,
	)?);

	if let Some(Rows) = Data.Menus.get("Preferences") {
		Items.push(NativeItem::Predefined(Separator(ApplicationHandle)?));

		Items.push(NativeItem::Submenu(Build_Submenu(
			ApplicationHandle,
			"Preferences",
			&Rows.Items,
			Data,
			Sequence,
			Invocations,
		)?));
	}

	Items.push(NativeItem::Predefined(Separator(ApplicationHandle)?));

	Items.push(NativeItem::Predefined(
		PredefinedMenuItem::services(ApplicationHandle, None)
			.map_err(|Error| format!("menubar: services item: {Error}"))?,
	));

	Items.push(NativeItem::Predefined(Separator(ApplicationHandle)?));

	// Upstream `IMenubarNativeMenuItem` labels are localized without a
	// mnemonic marker: literal labels through the mnemonic mode owner.
	Items.push(NativeItem::Predefined(
		PredefinedMenuItem::hide(
			ApplicationHandle,
			Some(
				Label::Mnemonic_Mode(MnemonicMode::Literal, "Hide Land")
					.as_str(),
			),
		)
		.map_err(|Error| format!("menubar: hide item: {Error}"))?,
	));

	Items.push(NativeItem::Predefined(
		PredefinedMenuItem::hide_others(
			ApplicationHandle,
			Some(
				Label::Mnemonic_Mode(MnemonicMode::Literal, "Hide Others")
					.as_str(),
			),
		)
		.map_err(|Error| format!("menubar: hide others item: {Error}"))?,
	));

	Items.push(NativeItem::Predefined(
		PredefinedMenuItem::show_all(
			ApplicationHandle,
			Some(
				Label::Mnemonic_Mode(MnemonicMode::Literal, "Show All")
					.as_str(),
			),
		)
		.map_err(|Error| format!("menubar: show all item: {Error}"))?,
	));

	Items.push(NativeItem::Predefined(Separator(ApplicationHandle)?));

	Items.push(Build_Action(
		ApplicationHandle,
		Data,
		"workbench.action.quit",
		"Quit Land",
		false,
		true,
		Sequence,
		Invocations,
	)?);

	Submenu_Of(ApplicationHandle, "Land", &Items)
}

/// Builds the macOS native Window submenu.
fn Build_Window_Menu(
	ApplicationHandle: &AppHandle,

	Data: &MenubarData,

	Options: &Options,

	Sequence: &mut usize,

	Invocations: &mut BBTreeMap<String, MenuInvocationRow>,
) -> Result<Submenu<Wry>, String> {
	let Always_On_Top = ApplicationHandle
		.get_webview_window("main")
		.and_then(|Window| Window.is_always_on_top().ok())
		.unwrap_or(false);

	let mut Items: Vec<NativeItem> = Vec::new();

	Items.push(NativeItem::Predefined(
		PredefinedMenuItem::minimize(ApplicationHandle, Some("Minimize"))
			.map_err(|Error| format!("menubar: minimize item: {Error}"))?,
	));

	Items.push(NativeItem::Predefined(
		PredefinedMenuItem::zoom(ApplicationHandle, Some("Zoom"))
			.map_err(|Error| format!("menubar: zoom item: {Error}"))?,
	));

	Items.push(Build_Action(
		ApplicationHandle,
		Data,
		"workbench.action.toggleWindowAlwaysOnTop",
		"Always on Top",
		Always_On_Top,
		true,
		Sequence,
		Invocations,
	)?);

	Items.push(NativeItem::Predefined(Separator(ApplicationHandle)?));

	Items.push(Build_Action(
		ApplicationHandle,
		Data,
		"workbench.action.switchWindow",
		"Switch &&Window...",
		false,
		true,
		Sequence,
		Invocations,
	)?);

	if Options.Native_Tabs {
		Items.push(NativeItem::Predefined(Separator(ApplicationHandle)?));

		Items.push(Build_Native_Tabs_Role(
			ApplicationHandle,
			Data,
			"workbench.action.newWindowTab",
			"New Tab",
			None,
			Sequence,
			Invocations,
		)?);

		Items.push(Build_Native_Tabs_Role(
			ApplicationHandle,
			Data,
			"workbench.action.showPreviousWindowTab",
			"Show Previous Tab",
			Some("selectPreviousTab"),
			Sequence,
			Invocations,
		)?);

		Items.push(Build_Native_Tabs_Role(
			ApplicationHandle,
			Data,
			"workbench.action.showNextWindowTab",
			"Show Next Tab",
			Some("selectNextTab"),
			Sequence,
			Invocations,
		)?);

		Items.push(Build_Native_Tabs_Role(
			ApplicationHandle,
			Data,
			"workbench.action.moveWindowTabToNewWindow",
			"Move Tab to New Window",
			Some("moveTabToNewWindow"),
			Sequence,
			Invocations,
		)?);

		Items.push(Build_Native_Tabs_Role(
			ApplicationHandle,
			Data,
			"workbench.action.mergeAllWindowTabs",
			"Merge All Windows",
			Some("mergeAllWindows"),
			Sequence,
			Invocations,
		)?);
	}

	Items.push(NativeItem::Predefined(Separator(ApplicationHandle)?));

	Items.push(NativeItem::Predefined(
		PredefinedMenuItem::bring_all_to_front(
			ApplicationHandle,
			Some(
				Label::Mnemonic_Mode(
					MnemonicMode::Literal,
					"Bring All to Front",
				)
				.as_str(),
			),
		)
		.map_err(|Error| {
			format!("menubar: bring all to front item: {Error}")
		})?,
	));

	Submenu_Of(ApplicationHandle, "Window", &Items)
}

/// Builds one native Window tab row: a workbench command with the upstream
/// native tab role recorded when the row has one.
fn Build_Native_Tabs_Role(
	ApplicationHandle: &AppHandle,

	Data: &MenubarData,

	Command_ID: &str,

	Menu_Label: &str,

	Native_Tabs_Role: Option<&str>,

	Sequence: &mut usize,

	Invocations: &mut BBTreeMap<String, MenuInvocationRow>,
) -> Result<NativeItem, String> {
	let Binding = Data.Keybindings.get(Command_ID);

	let (Text, Accelerator) = Label::Menu(Menu_Label, Binding);

	*Sequence += 1;

	let Item_ID = format!("menubar:{}:{}", *Sequence, Command_ID);

	let Native_Tabs_Role = match Native_Tabs_Role {
		Some(Role) => {
			Some(match Role {
				"selectPreviousTab" => NativeTabsRole::Select_Previous_Tab,

				"selectNextTab" => NativeTabsRole::Select_Next_Tab,

				"moveTabToNewWindow" => NativeTabsRole::Move_Tab_To_New_Window,

				"mergeAllWindows" => NativeTabsRole::Merge_All_Windows,

				_ => {
					return Err(format!(
						"menubar: unknown native tab role `{Role}`"
					));
				},
			})
		},

		None => None,
	};

	Invocations.insert(
		Item_ID.clone(),
		MenuInvocationRow::Command {
			ID: Command_ID.to_owned(),
			Native_Tabs_Role,
			User_Settings_Label: Binding
				.and_then(|Each| Each.User_Settings_Label.clone()),
		},
	);

	let Built = MenuItem::with_id(
		ApplicationHandle,
		Item_ID,
		Text,
		true,
		Accelerator.as_deref(),
	)
	.map_err(|Error| {
		format!("menubar: native tab item `{Command_ID}`: {Error}")
	})?;

	Ok(NativeItem::Text(Built))
}

/// Builds one named top-level or nested submenu from its template rows.
fn Build_Submenu(
	ApplicationHandle: &AppHandle,

	Name: &str,

	Rows: &[MenubarItem],

	Data: &MenubarData,

	Sequence: &mut usize,

	Invocations: &mut BBTreeMap<String, MenuInvocationRow>,
) -> Result<Submenu<Wry>, String> {
	let mut Items: Vec<NativeItem> = Vec::with_capacity(Rows.len());

	for Row in Rows {
		Items.push(Build_Item(
			ApplicationHandle,
			Data,
			Row,
			Sequence,
			Invocations,
		)?);
	}

	Submenu_Of(ApplicationHandle, &Label::Mnemonic(Name), &Items)
}

/// Builds one template row.
fn Build_Item(
	ApplicationHandle: &AppHandle,

	Data: &MenubarData,

	Row: &MenubarItem,

	Sequence: &mut usize,

	Invocations: &mut BBTreeMap<String, MenuInvocationRow>,
) -> Result<NativeItem, String> {
	match Row {
		MenubarItem::Separator => {
			Ok(NativeItem::Predefined(Separator(ApplicationHandle)?))
		},

		MenubarItem::Submenu { ID: _, Label: Menu_Label, Submenu } => {
			Ok(NativeItem::Submenu(Build_Submenu(
				ApplicationHandle,
				Menu_Label,
				&Submenu.Items,
				Data,
				Sequence,
				Invocations,
			)?))
		},

		MenubarItem::Action { ID, Label: Menu_Label, Checked, Enabled } => {
			Build_Action(
				ApplicationHandle,
				Data,
				ID,
				Menu_Label,
				*Checked,
				*Enabled,
				Sequence,
				Invocations,
			)
		},

		MenubarItem::Recent {
			ID,

			Label: Menu_Label,

			URI,

			Remote_Authority,

			Enabled,
		} => {
			*Sequence += 1;

			let Item_ID = format!("menubar:{}:{}", *Sequence, ID);

			Invocations.insert(
				Item_ID.clone(),
				MenuInvocationRow::Recent {
					ID: ID.clone(),
					URI: URI.clone(),
					Remote_Authority: Remote_Authority.clone(),
				},
			);

			let Built = MenuItem::with_id(
				ApplicationHandle,
				Item_ID,
				Label::Mnemonic(Menu_Label),
				*Enabled,
				None::<&str>,
			)
			.map_err(|Error| format!("menubar: recent item `{ID}`: {Error}"))?;

			Ok(NativeItem::Text(Built))
		},
	}
}

/// Builds one command action row with its role/item kind and invocation.
fn Build_Action(
	ApplicationHandle: &AppHandle,

	Data: &MenubarData,

	Command_ID: &str,

	Menu_Label: &str,

	Checked: bool,

	Enabled: bool,

	Sequence: &mut usize,

	Invocations: &mut BBTreeMap<String, MenuInvocationRow>,
) -> Result<NativeItem, String> {
	let Binding = Data.Keybindings.get(Command_ID);

	let (Text, Accelerator) = Label::Menu(Menu_Label, Binding);

	if cfg!(target_os = "macos") {
		match Command_ID {
			"editor.action.clipboardCutAction" => {
				return Ok(NativeItem::Predefined(
					PredefinedMenuItem::cut(
						ApplicationHandle,
						Some(Text.as_str()),
					)
					.map_err(|Error| format!("menubar: cut role: {Error}"))?,
				));
			},

			"editor.action.clipboardCopyAction" => {
				return Ok(NativeItem::Predefined(
					PredefinedMenuItem::copy(
						ApplicationHandle,
						Some(Text.as_str()),
					)
					.map_err(|Error| format!("menubar: copy role: {Error}"))?,
				));
			},

			"editor.action.clipboardPasteAction" => {
				return Ok(NativeItem::Predefined(
					PredefinedMenuItem::paste(
						ApplicationHandle,
						Some(Text.as_str()),
					)
					.map_err(|Error| format!("menubar: paste role: {Error}"))?,
				));
			},

			_ => {},
		}
	}

	*Sequence += 1;

	let Item_ID = format!("menubar:{}:{}", *Sequence, Command_ID);

	Invocations.insert(
		Item_ID.clone(),
		MenuInvocationRow::Command {
			ID: Command_ID.to_owned(),
			Native_Tabs_Role: None,
			User_Settings_Label: Binding
				.and_then(|Each| Each.User_Settings_Label.clone()),
		},
	);

	if Checked {
		let Built = CheckMenuItem::with_id(
			ApplicationHandle,
			Item_ID,
			Text,
			Enabled,
			true,
			Accelerator.as_deref(),
		)
		.map_err(|Error| {
			format!("menubar: checkbox item `{Command_ID}`: {Error}")
		})?;

		return Ok(NativeItem::Check(Built));
	}

	let Built = MenuItem::with_id(
		ApplicationHandle,
		Item_ID,
		Text,
		Enabled,
		Accelerator.as_deref(),
	)
	.map_err(|Error| format!("menubar: item `{Command_ID}`: {Error}"))?;

	Ok(NativeItem::Text(Built))
}

/// Builds one submenu from already built items.
fn Submenu_Of(
	ApplicationHandle: &AppHandle,

	Title: &str,

	Items: &[NativeItem],
) -> Result<Submenu<Wry>, String> {
	let Refs: Vec<&dyn IsMenuItem<Wry>> =
		Items.iter().map(NativeItem::As_Item).collect();

	Submenu::with_items(ApplicationHandle, Title, true, &Refs)
		.map_err(|Error| format!("menubar: submenu `{Title}`: {Error}"))
}

/// One separator item.
fn Separator(
	ApplicationHandle: &AppHandle,
) -> Result<PredefinedMenuItem<Wry>, String> {
	PredefinedMenuItem::separator(ApplicationHandle)
		.map_err(|Error| format!("menubar: separator: {Error}"))
}

use bbtree::unsync::BBTreeMap;
use tauri::{
	AppHandle,
	Manager,
	Wry,
	menu::{
		CheckMenuItem,
		IsMenuItem,
		Menu,
		MenuItem,
		PredefinedMenuItem,
		Submenu,
	},
};

use super::{
	MenubarData::{Label, Label::MnemonicMode, MenubarData, MenubarItem},
	State::Invocation::{MenuInvocationRow, Native_Tabs_Role, NativeTabsRole},
};
