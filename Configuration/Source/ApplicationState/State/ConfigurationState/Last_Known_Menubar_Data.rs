//! # LibraryMountain::ApplicationState::State::ConfigurationState::Last_Known_Menubar_Data: cached native menubar template
//!
//! ## Contract
//!
//! - `Key::Const`: the global memento key upstream stores the last rendered
//!   native menubar template under (`Menubar.lastKnownMenubarStorageKey` =
//!   `lastKnownMenubarData`, `vs/platform/menubar/electron-main/menubar.ts`).
//! - `Value::Fn(&StateConfigurationState) -> Option<serde_json::Value>`: reads
//!   the stored template JSON from the global memento; `None` when no template
//!   was stored yet.
//! - `Store::Fn(&StateConfigurationState, serde_json::Value)`: writes the
//!   template JSON into the global memento (default mode synchronous; under
//!   `ReactorMementos` the writer is awaited by the caller's async path).
//! - `MUST` stay the one owner of the key and the template memento access; the
//!   menu owner (`Mountain::Binary::Build::Support::AppMenu`) calls these
//!   functions instead of naming the key or the memento API itself.
//!
//! ## Limits
//!
//! - Reads and writes the global memento only; the native menu template is
//!   machine-local user state, not synced.
//! - The stored value is validated by the menu owner when restored; this module
//!   does not parse it.

/// The global memento key of the cached native menubar template, spelled once
/// here and never repeated by callers.
pub const Key: &str = "lastKnownMenubarData";

/// Reads the cached native menubar template JSON.
pub fn Value(State: &StateConfigurationState) -> Option<serde_json::Value> {
	State.GetGlobalMementoValue(Key)
}

/// Writes the cached native menubar template JSON.
#[cfg(not(feature = "ReactorMementos"))]
pub fn Store(State: &StateConfigurationState, Stored: serde_json::Value) {
	State.SetGlobalMementoValue(String::from(Key), Stored);
}

/// Writes the cached native menubar template JSON through the global memento
/// reactor (awaited by the caller).
#[cfg(feature = "ReactorMementos")]
pub async fn Store(State: &StateConfigurationState, Stored: serde_json::Value) {
	State.SetGlobalMementoValue(String::from(Key), Stored).await;
}

use super::StateConfigurationState;
