//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::NativeGetManaged: return native managed settings
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `nativeManagedSettings:getManagedSettings`; returns
//!   `State::Policy::Managed::Fn()`, the bag of watched definitions read from
//!   the OS-native policy store.
//! - `MUST` return `Ok`; the handler never produces `Err` (mechanism: `Result`
//!   signature with a constant `Ok` body).
//!
//! ## Limits
//!
//! - Definitions with no native value are omitted from the bag rather than
//!   guessed.
//! - Non-native platforms return `{}` because `State::Policy::NativeValue::Fn`
//!   has no store to read.

/// Returns the current OS-native managed settings bag.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn() -> Result<Value, String> { Ok(State::Policy::Managed::Fn()) }

use serde_json::Value;

use super::State;
