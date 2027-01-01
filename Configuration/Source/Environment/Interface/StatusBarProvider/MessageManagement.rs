//! # LibraryMountain::Environment::Interface::StatusBarProvider::MessageManagement: temporary status-bar messages
//!
//! ## Contract
//!
//! - `Set::Fn(<Env>, <MessageID>, <Text>) -> Result<(), Common::ErrorCommon>`
//!   emits `StatusBarSetMessage` with `{ id, text }`.
//! - `Dispose::Fn(<Env>, <MessageID>) -> Result<(), Common::ErrorCommon>` emits
//!   `StatusBarDisposeMessage` with `{ id }`.
//! - `MUST` emit through `IPC::SkyEmit::LogSkyEmit` (main-targeted status-bar
//!   channel, logged and accounted); emit failures map to
//!   `UserInterfaceInteraction` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Stateless: nothing is retained in `ApplicationState`; the renderer owns
//!   the visible message.
//! - Nothing at this level: declaration file; `Set` and `Dispose` own the two
//!   operations.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Retires a temporary status-bar message.
pub mod Dispose;

/// Shows a temporary status-bar message.
pub mod Set;
