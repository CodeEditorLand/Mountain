//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO: output channel state
//!
//! ## Contract
//!
//! - `Create(<Name>, <LanguageIdentifier>) -> Result<OutputChannelStateDTO,
//!   String>`: creates an empty, hidden channel.
//! - `Append(<Content>) -> Result<(), String>`: appends while the buffer stays
//!   at or below 10,000,000 bytes.
//! - `Replace(<Content>) -> Result<(), String>`: replaces the whole buffer
//!   (`extHostOutput.ts:62-68`) while the replacement stays at or below
//!   10,000,000 bytes; a refused replacement leaves the old buffer untouched.
//! - `Clear()`, `GetBufferSize() -> usize`, `GetFormattedBufferSize() ->
//!   String`, `SetVisibility(<IsVisible>)`: mutate and report channel state.
//! - `MUST` serialise camelCase fields and omit empty or unset values.
//! - Refuses a name or language identifier over 128 bytes and an append that
//!   would exceed 10,000,000 bytes (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - `FormatBytes` is a private helper; it reports powers of 1024 and has no
//!   `TB` unit.
//!
//! Implementation detail: `FormatBytes` is used only by
//! `GetFormattedBufferSize`.

/// The complete state of a single output channel, including its buffered
/// content and visibility status.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceOutputChannelStateDTO {
	/// Channel display name
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Name: String,

	/// Language identifier for syntax highlighting
	#[serde(skip_serializing_if = "Option::is_none")]
	pub LanguageIdentifier: Option<String>,

	/// Buffered output content
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Buffer: String,

	/// Whether the channel is currently visible in UI
	pub IsVisible: bool,
}

mod Support;

pub mod Create;

pub mod Append;

pub mod Replace;

pub mod Clear;

pub mod GetBufferSize;

pub mod GetFormattedBufferSize;

pub mod SetVisibility;

use serde::{Deserialize, Serialize};
