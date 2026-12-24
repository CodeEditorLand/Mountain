//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Operations::WillWorkspaceEditOf: leaf

use std::{
	collections::{HashMap, HashSet},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	DTO::Struct,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::Trait as _},
	Storage::Provider::Trait as _,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};
use async_trait::async_trait;
use globset::GlobBuilder;
use ignore::WalkBuilder;
use serde_json::{Value, json};
use tokio::sync::Notify;
use url::Url;
use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::WillUriStringOf::Fn as WillUriStringOf;
/// Converts the ext-host `WorkspaceEditDTO` reply of
/// `$onWillRunFileOperation` into the text-edit batch `ApplyWorkSpaceEdit`
/// accepts.
///
/// Only `textEdit` entries are converted; file-operation edits
/// (`oldResource`/`newResource`) are dropped because the applier accepts text
/// edits only.
pub(in crate::Environment::Workspace::WorkspaceProvider) fn Fn(Reply:&Value) -> Option<Struct> {
	let RawEdits = Reply
		.get("edit")
		.and_then(|Edit| Edit.get("edits"))
		.and_then(Value::as_array)?;

	let mut Grouped:Vec<(Value, Vec<Value>)> = Vec::new();

	for Each in RawEdits {
		let Some(TextEdit) = Each.get("textEdit") else {
			continue;
		};

		let Some(Uri) = Each.get("resource").and_then(WillUriStringOf) else {
			continue;
		};

		let NewText =
			TextEdit.get("text").and_then(Value::as_str).unwrap_or("");

		let Range = TextEdit.get("range").cloned().unwrap_or(Value::Null);

		let Converted = json!({
			"newText": NewText,
			"range": Range,
		});

		match Grouped
			.iter_mut()
			.find(|(Existing, _)| Existing.as_str() == Some(Uri.as_str()))
		{
			Some((_, TextEdits)) => TextEdits.push(Converted),

			None => {
				Grouped.push((Value::String(Uri), vec![Converted]));
			},
		}
	}

	Some(Struct { Edits:Grouped })
}
