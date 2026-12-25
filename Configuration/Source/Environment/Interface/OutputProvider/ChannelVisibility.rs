//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelVisibility: output channel visibility
//!
//! ## Contract
//!
//! - `RevealChannel(<Env>, <ChannelID>, <PreserveFocus>) -> Result<(),
//!   Error_Common::Enum>`: sets `IsVisible = true` and emits `OutputReveal`
//!   with `preserveFocus`, then notifies the extension host's
//!   `ExtHostOutputService$setVisibleChannel(ChannelID)`. Every other channel
//!   is marked hidden first, mirroring the single-visible-channel workbench
//!   (`IOutputService` has one active channel).
//! - `CloseChannel(<Env>, <ChannelID>) -> Result<(), Error_Common::Enum>`: sets
//!   `IsVisible = false` and emits `OutputReveal` with `preserveFocus: true`
//!   and `visible: false`, then notifies
//!   `ExtHostOutputService$setVisibleChannel(<remaining visible channel>)`,
//!   which is `null` only when no channel is still marked visible.
//! - `MUST` emit only after the `OutputChannels` guard is released (mechanism:
//!   the payload is returned out of `update` and emitted after it; the
//!   re-entrancy tests cover both paths).
//! - Refuses an unknown channel by logging and returning `Ok(())`; emit
//!   failures map to `UserInterfaceInteraction` (mechanism: `Result`).
//! - Under `ReactorOutput` reveal sends one typed `Reveal` command that hides
//!   every other channel and marks the target visible, close sends a typed
//!   `SetVisibility { visible: false }` command, and both await the actor's
//!   reply before emitting. `VisibleChannelOf` stays synchronous and reads the
//!   latest snapshot in ascending id order. Default-mode helpers stay
//!   synchronous and unchanged.
//!
//! ## Limits
//!
//! - Close reuses `OutputReveal`; there is no dedicated hide event.
//! - Close keeps the channel and its buffered lines in state.
//! - The extension-host visibility notification is best-effort (a failed send
//!   is logged and never fails the reveal/close). "Visible channel" is the
//!   first `IsVisible` entry by channel id in `OutputChannels`; the workbench
//!   only reports the active channel while the Output view is open, so this is
//!   an approximation when several channels were revealed by different paths.
//!   Dispose sends the remaining visible channel from `ChannelLifecycle`.

pub mod Content;

pub mod Operations;

pub mod Types;

#[cfg(test)]
mod Test;
