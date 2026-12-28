//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Operations::WillWorkspaceEditOf: leaf

/// Converts the ext-host `WorkspaceEditDTO` reply of
/// `$onWillRunFileOperation` into the text-edit batch `ApplyWorkSpaceEdit`
/// accepts.
///
/// Only `textEdit` entries are converted; file-operation edits
/// (`oldResource`/`newResource`) are dropped because the applier accepts text
/// edits only.
pub(crate) fn Fn(Reply:&Value) -> Option<Struct> {

	let RawEdits = Reply
		.get("edit")
		.and_then(|Edit| Edit.get("edits"))
		.and_then(Value::as_array)?;

	let mut Grouped:Vec<(Value, Vec<Value>)> = Vec::new();

	for Each in RawEdits {
		let Some(TextEdit) = Each.get("textEdit") else {
			continue;
		};

		let Some(URI) = Each.get("resource").and_then(WillURIStringOf) else {
			continue;
		};

		let Range = TextEdit.get("range").cloned().unwrap_or(Value::Null);

		let Converted = json!({
			"newText": TextEdit.get("text").and_then(Value::as_str).unwrap_or(""),
			"range": Range,
		});

		match Grouped
			.iter_mut()
			.find(|(Existing, _)| Existing.as_str() == Some(URI.as_str()))

		{
			Some((_, TextEdits)) => TextEdits.push(Converted),

			None => {
				Grouped.push((Value::String(URI), vec![Converted]));
			},
		}
	}

	Some(Struct { Edits:Grouped })
}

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

use super::WillURIStringOf::Fn as WillURIStringOf;
