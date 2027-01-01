//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::GetWindows: single-window list
//!
//! ## Contract
//!
//! - `Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String>`: returns a
//!   one-element JSON array `[{ "id": 1, "title": <title>, "filename":
//!   <active-document-uri> }]`; `title` is
//!   `ProductRouter::Identity::Resolve("nameShort")` (runtime
//!   `ProductNameShort` override, then frozen descriptor, then generated
//!   identity) and `filename` is the workspace's active document URI.
//! - `MUST` report exactly the single main window with `id` `1`; `MUST NOT`
//!   enumerate additional windows.
//! - Refuses an unresolved title or an absent active document when ... both
//!   become `""` (mechanism: `Default` on `Option<String>`).
//!
//! ## Limits
//!
//! - Reports only `filename`, `id` and `title`; no bounds, focus or other
//!   window metadata.
//! - Always one entry even when no window exists; always `Ok`, never `Err`.

/// Returns the single main window with its title and active document URI.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Title = M!(crate::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity::Resolve("nameShort") |> Default);

	Ok(json!([{ "filename": M!(RunTime
		.Environment
		.ApplicationState
		.Workspace
		.GetActiveDocumentURI()

		|> Default), "id": 1, "title": Title }]))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
