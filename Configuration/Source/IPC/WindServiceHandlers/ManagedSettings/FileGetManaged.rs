//! # Mountain::IPC::WindServiceHandlers::ManagedSettings::FileGetManaged
//!
//! ## What this is
//!
//! Wire method `fileManagedSettings:getManagedSettings`: reads the raw
//! `managed-settings.json` object through `FileGetRaw` and returns its
//! normalized dot-key bag (`Normalize::Managed`).
//!
//! ## What it refuses
//!
//! - Anything `FileGetRaw` refuses: an absent or malformed file yields `{}`.

use serde_json::Value;

use super::{FileGetRaw, Normalize};

pub async fn Fn() -> Result<Value, String> {
	let Raw = FileGetRaw::Fn().await?;

	Ok(Normalize::Managed(&Raw))
}
