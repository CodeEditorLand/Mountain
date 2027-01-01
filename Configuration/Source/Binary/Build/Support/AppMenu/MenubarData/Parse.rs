//! # LibraryMountain::Binary::Build::Support::AppMenu::MenubarData::Parse: parse the IMenubarData wire JSON
//!
//! ## Contract
//!
//! - `Fn(Payload) -> Result<MenubarData, String>` reads upstream `IMenubarData`
//!   (`vs/platform/menubar/common/menubar.ts`): `menus` is an object of menu id
//!   to `{ items: MenubarMenuItem[] }`; `keybindings` is an object of command
//!   id to `{ label, userSettingsLabel?, isNative? }`.
//! - Item discrimination matches upstream's type guards exactly: separator id
//!   first, then `submenu` present, then `uri` present (recent item), else
//!   action. Optional values default like upstream: `checked` false, `enabled`
//!   true, `isNative` true; a missing or null `keybindings`/`menus` map is
//!   empty; a null keybinding entry is skipped (upstream can assign
//!   `undefined`).
//! - Refuses malformed input with `Err(String)` naming the wire, the menu and
//!   the item (`menubar:updateMenubar: ...`).
//!
//! ## Limits
//!
//! - Reads only the fields upstream reads; unknown extra fields are ignored.
//! - A recent item's `URI` object is carried as sent, never rebuilt field by
//!   field.

/// Parses one `IMenubarData` JSON payload.
pub fn Fn(Payload: &Value) -> Result<MenubarData, String> {
	let Object = Payload.as_object().ok_or_else(|| {
		String::from("menubar:updateMenubar: menu data must be an object")
	})?;

	let mut Menus: BBTreeMap<String, MenubarMenu> = BBTreeMap::new();

	match Object.get("menus") {
		None | Some(Value::Null) => {},

		Some(Value::Object(Raw)) => {
			for (ID, Raw_Menu) in Raw {
				Menus.insert(ID.clone(), Parse_Menu(ID, Raw_Menu)?);
			}
		},

		Some(_) => {
			return Err(String::from(
				"menubar:updateMenubar: `menus` must be an object",
			));
		},
	}

	let mut Keybindings: BBTreeMap<String, MenubarKeybinding> =
		BBTreeMap::new();

	match Object.get("keybindings") {
		None | Some(Value::Null) => {},

		Some(Value::Object(Raw)) => {
			for (ID, Raw_Binding) in Raw {
				if let Some(Binding) = Parse_Keybinding(ID, Raw_Binding)? {
					Keybindings.insert(ID.clone(), Binding);
				}
			}
		},

		Some(_) => {
			return Err(String::from(
				"menubar:updateMenubar: `keybindings` must be an object",
			));
		},
	}

	Ok(MenubarData { Menus, Keybindings })
}

/// Parses one `IMenubarData` JSON payload with a `<Label>` prefix on the
/// refusal messages.
///
/// Used by the persistent cache restore, where a stale or corrupted stored
/// template is reported as a restore refusal instead of a malformed wire.
pub fn Labeled(Label: &str, Payload: &Value) -> Result<MenubarData, String> {
	Fn(Payload)
		.map_err(|Message| Message.replacen("menubar:updateMenubar", Label, 1))
}

/// Parses one `{ items }` menu row.
fn Parse_Menu(Menu_ID: &str, Raw: &Value) -> Result<MenubarMenu, String> {
	let Items =
		Raw.get("items").and_then(Value::as_array).ok_or_else(|| {
			format!(
				"menubar:updateMenubar: menu `{Menu_ID}` has no items array"
			)
		})?;

	let mut Parsed: Vec<MenubarItem> = Vec::with_capacity(Items.len());

	for Raw_Item in Items {
		Parsed.push(Parse_Item(Menu_ID, Raw_Item)?);
	}

	Ok(MenubarMenu { Items: Parsed })
}

/// Parses one item with upstream's type-guard order.
fn Parse_Item(Menu_ID: &str, Raw: &Value) -> Result<MenubarItem, String> {
	let Object = Raw.as_object().ok_or_else(|| {
		format!(
			"menubar:updateMenubar: menu `{Menu_ID}` item must be an object"
		)
	})?;

	let ID = Object.get("id").and_then(Value::as_str).ok_or_else(|| {
		format!("menubar:updateMenubar: menu `{Menu_ID}` item has no string id")
	})?;

	if ID == Separator_ID {
		return Ok(MenubarItem::Separator);
	}

	let Label = Object
		.get("label")
		.and_then(Value::as_str)
		.ok_or_else(|| {
			format!(
				"menubar:updateMenubar: menu `{Menu_ID}` item `{ID}` has no string label"
			)
		})?
		.to_owned();

	if let Some(Raw_Submenu) = Object.get("submenu") {
		if !Raw_Submenu.is_null() {
			let Submenu = Parse_Menu(ID, Raw_Submenu)?;

			return Ok(MenubarItem::Submenu {
				ID: ID.to_owned(),
				Label,
				Submenu,
			});
		}
	}

	if let Some(URI) = Object.get("uri") {
		if !URI.is_null() {
			let Remote_Authority = Object
				.get("remoteAuthority")
				.and_then(Value::as_str)
				.map(str::to_owned);

			let Enabled =
				Object.get("enabled").and_then(Value::as_bool).unwrap_or(true);

			return Ok(MenubarItem::Recent {
				ID: ID.to_owned(),
				Label,
				URI: URI.clone(),
				Remote_Authority,
				Enabled,
			});
		}
	}

	let Checked =
		Object.get("checked").and_then(Value::as_bool).unwrap_or(false);

	let Enabled =
		Object.get("enabled").and_then(Value::as_bool).unwrap_or(true);

	Ok(MenubarItem::Action { ID: ID.to_owned(), Label, Checked, Enabled })
}

/// Parses one keybinding entry; a null entry is absent.
fn Parse_Keybinding(
	Command_ID: &str,

	Raw: &Value,
) -> Result<Option<MenubarKeybinding>, String> {
	if Raw.is_null() {
		return Ok(None);
	}

	let Object = Raw.as_object().ok_or_else(|| {
		format!(
			"menubar:updateMenubar: keybinding `{Command_ID}` must be an object"
		)
	})?;

	let Label = Object
		.get("label")
		.and_then(Value::as_str)
		.ok_or_else(|| {
			format!(
				"menubar:updateMenubar: keybinding `{Command_ID}` has no string label"
			)
		})?
		.to_owned();

	let User_Settings_Label = Object
		.get("userSettingsLabel")
		.and_then(Value::as_str)
		.map(str::to_owned);

	let Is_Native =
		Object.get("isNative").and_then(Value::as_bool).unwrap_or(true);

	Ok(Some(MenubarKeybinding { Label, User_Settings_Label, Is_Native }))
}

use serde_json::Value;

use super::{
	MenubarData,
	MenubarItem,
	MenubarKeybinding,
	MenubarMenu,
	Separator_ID,
};
