//! # LibraryMountain::Environment::Interface::OutputProvider::ChannelContent: output channel content mutations
//!
//! ## Contract
//!
//! - `AppendToChannel(<Env>, <ChannelID>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: rejects values over 1 MB, appends to the channel
//!   buffer, trims the head when the buffer would exceed 10 MB, then emits
//!   `OutputAppend`.
//! - `ReplaceChannelContent(<Env>, <ChannelID>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: replaces the buffer and emits `OutputReplace`.
//! - `ClearChannel(<Env>, <ChannelID>) -> Result<(), Error_Common::Enum>`:
//!   clears the buffer and emits `OutputClear`.
//! - `MUST` emit only after the `OutputChannels` guard is released (mechanism:
//!   the helper returns the payload out of `update` and emits after it; the
//!   re-entrancy tests cover all three operations).
//! - Refuses an append value over 1 MB with `InvalidArgument` (mechanism:
//!   `Result`); an unknown channel logs and returns `Ok(())`; emit failures map
//!   to `UserInterfaceInteraction`.
//! - Under `ReactorOutput` the content helpers send typed `AppendContent`,
//!   `ReplaceContent` and `ClearContent` commands to the output channels
//!   reactor and await its reply before emitting; the payload is built and
//!   emitted after the await, so no write gate or snapshot borrow is held
//!   across `emit`. Default-mode helpers stay synchronous and unchanged.
//!
//! ## Limits
//!
//! - The 10 MB cap is enforced on append: the head is trimmed to leave 1 MB of
//!   headroom below the cap after the new value fits, and the trim lands on a
//!   UTF-8 character boundary. A buffer that was already over the cap before
//!   this call is trimmed down to the same budget.
//! - Only `AppendToChannel` enforces the 1 MB per-append limit; the private
//!   helpers accept any length.
//! - `ReplaceChannelContent` and `ClearChannel` impose no value size cap.

pub mod Content;

pub mod Operations;

pub mod Types;

#[cfg(test)]
mod Test;
