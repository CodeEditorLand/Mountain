//! # Mountain::IPC::WindServiceHandlers::NativeHost::GetWindows
//!
//! ## What this is
//!
//! Wire method `nativeHost:getWindows`: returns the single-window list with
//! active-document metadata so the workbench/extension host sees the expected
//! `IWindowsMainService` shape; title from `ProductNameShort` in the generated
//! environment table (`.env.Land*`), never a fallback literal.
//!
//! ## What it refuses
//!
//! - Multi-window lists: only the single main window is reported.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Title =
		crate::LandFixTier::Resolve("ProductNameShort").unwrap_or_default();

	let ActiveDoc = M!(RunTime
		.Environment
		.ApplicationState
		.Workspace
		.GetActiveDocumentURI()
		|> Default);

	Ok(json!([{ "id": 1, "title": Title, "filename": ActiveDoc }]))
}
