//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelLifecycle: output channel creation and disposal
//!
//! ## Contract
//!
//! - `RegisterChannel(<Env>, <Name>, <LanguageID>) -> Result<String,
//!   Error_Common::Enum>`: validates the name (non-empty, at most 256 bytes)
//!   and language id (at most 64 bytes), inserts an `OutputChannelStateDTO`
//!   under the channel name when absent, emits `OutputCreate`, and returns the
//!   name as the channel identifier.
//! - `DisposeChannel(<Env>, <ChannelID>) -> Result<(), Error_Common::Enum>`:
//!   removes the channel, emits `OutputDispose`, and notifies the extension
//!   host's `ExtHostOutputService$setVisibleChannel` with the remaining visible
//!   channel (or `null` when none is visible).
//! - Refuses an empty or overlong name or an overlong language id with
//!   `InvalidArgument`; emit failures map to `UserInterfaceInteraction`
//!   (mechanism: `Result`).
//! - Under `ReactorOutput` `RegisterChannel` sends a typed `AddIfAbsent`
//!   command and `DisposeChannel` sends a typed `Remove` command, awaiting the
//!   actor's reply before emitting or notifying. Default-mode map mutations
//!   stay synchronous and unchanged.
//!
//! ## Limits
//!
//! - Length checks use byte lengths (`str::len`), not character counts, though
//!   the messages say "characters".
//! - `RegisterChannel` emits `OutputCreate` even when the channel already
//!   exists, and leaves the existing state untouched.
//! - `DisposeChannel` ignores the removal result and emits `OutputDispose` even
//!   for an unknown channel. The visibility notification is best-effort and
//!   derives the visible channel from `OutputChannels` (first `IsVisible` row
//!   by id), so it can differ from the workbench's active channel while the
//!   Output view is closed.

/// RegisterChannel.
pub mod RegisterChannel;

/// DisposeChannel.
pub mod DisposeChannel;

use Common::{Error::Common as Error_Common, IPC::SkyEvent};

use serde_json::json;

use tauri::Emitter;

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::Utility,
	dev_log,
};

use super::ChannelVisibility::{
	Content::NotifyVisibleChannel::Fn as NotifyVisibleChannel,
	Operations::VisibleChannelOf::Fn as VisibleChannelOf,
};
