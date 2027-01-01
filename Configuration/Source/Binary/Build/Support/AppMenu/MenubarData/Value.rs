//! # LibraryMountain::Binary::Build::Support::AppMenu::MenubarData::Value: typed template back to wire JSON
//!
//! ## Contract
//!
//! - `Fn(&MenubarData) -> Value`: renders the typed template as the upstream
//!   `IMenubarData` wire JSON (`vs/platform/menubar/common/menubar.ts`):
//!   `menus` maps a menu id to `{ items: MenubarMenuItem[] }` and `keybindings`
//!   maps a command id to `{ label, userSettingsLabel?, isNative }`.
//! - Item rows render in the same type-guard shapes `Parse::Fn` reads: a
//!   separator is `{ id: "vscode.menubar.separator" }`; a submenu is `{ id,
//!   label, submenu }`; a recent item is `{ id, label, uri, remoteAuthority?,
//!   enabled? }`; an action is `{ id, label, checked?, enabled? }` with
//!   `checked`/`enabled` written only when they differ from upstream's implied
//!   defaults (`false`/`true`).
//! - The template round-trips through `Parse::Fn`:
//!   `Parse::Fn(&Value::Fn(Data))` equals `Data`. A recent `URI` is written
//!   verbatim.
//! - `MUST` be the one serializer: callers never build the template JSON by
//!   hand.
//!
//! ## Limits
//!
//! - Unknown extra fields the renderer sent are not carried: the typed rows are
//!   the schema, and `Parse::Fn` ignores unknown fields too.
//! - Map order is the `BBTreeMap` key order (deterministic), not the renderer's
//!   insertion order, which upstream does not depend on.

/// Renders one typed template as upstream `IMenubarData` wire JSON.
pub fn Fn(Data: &MenubarData) -> JsonValue {
	let mut Menus: BBTreeMap<String, JsonValue> = BBTreeMap::new();

	for (ID, Menu) in Data.Menus.iter() {
		Menus.insert(ID.clone(), Menu_Value(Menu));
	}

	let mut Keybindings: BBTreeMap<String, JsonValue> = BBTreeMap::new();

	for (ID, Binding) in Data.Keybindings.iter() {
		Keybindings.insert(ID.clone(), Keybinding_Value(Binding));
	}

	json!({
		"keybindings": Keybindings,
		"menus": Menus,
	})
}

/// Renders one `{ items }` menu row.
fn Menu_Value(Menu: &MenubarMenu) -> JsonValue {
	let Items: Vec<JsonValue> = Menu.Items.iter().map(Item_Value).collect();

	json!({ "items": Items })
}

/// Renders one item in the shape `Parse::Fn` discriminates.
fn Item_Value(Row: &MenubarItem) -> JsonValue {
	match Row {
		MenubarItem::Separator => json!({ "id": super::Separator_ID }),

		MenubarItem::Submenu { ID, Label, Submenu } => {
			json!({
				"id": ID,
				"label": Label,
				"submenu": Menu_Value(Submenu),
			})
		},

		MenubarItem::Recent { ID, Label, URI, Remote_Authority, Enabled } => {
			let mut Object = serde_json::Map::new();

			Object.insert(String::from("id"), json!(ID));

			Object.insert(String::from("label"), json!(Label));

			Object.insert(String::from("uri"), URI.clone());

			if let Some(Authority) = Remote_Authority {
				Object
					.insert(String::from("remoteAuthority"), json!(Authority));
			}

			if !*Enabled {
				Object.insert(String::from("enabled"), json!(false));
			}

			JsonValue::Object(Object)
		},

		MenubarItem::Action { ID, Label, Checked, Enabled } => {
			let mut Object = serde_json::Map::new();

			Object.insert(String::from("id"), json!(ID));

			Object.insert(String::from("label"), json!(Label));

			if *Checked {
				Object.insert(String::from("checked"), json!(true));
			}

			if !*Enabled {
				Object.insert(String::from("enabled"), json!(false));
			}

			JsonValue::Object(Object)
		},
	}
}

/// Renders one keybinding row.
fn Keybinding_Value(Binding: &MenubarKeybinding) -> JsonValue {
	let mut Object = serde_json::Map::new();

	Object.insert(String::from("label"), json!(Binding.Label));

	if let Some(Settings) = Binding.User_Settings_Label.as_ref() {
		Object.insert(String::from("userSettingsLabel"), json!(Settings));
	}

	Object.insert(String::from("isNative"), json!(Binding.Is_Native));

	JsonValue::Object(Object)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value as JsonValue, json};

use super::{MenubarData, MenubarItem, MenubarKeybinding, MenubarMenu};
