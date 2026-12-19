//! # Mountain::IPC::WindServiceHandlers::ManagedSettings::NativeGetManaged
//!
//! ## What this is
//!
//! Wire method `nativeManagedSettings:getManagedSettings`: returns the
//! OS-native managed settings for every watched policy definition
//! (`State::Managed`), read from macOS `defaults` or the Windows policy
//! registry.
//!
//! ## What it refuses
//!
//! - A definition with no native value: omitted from the bag (never guessed).
//! - Non-native platforms: `{}`.

use serde_json::Value;

use super::State;

pub async fn Fn() -> Result<Value, String> {
	Ok(State::Managed())
}
