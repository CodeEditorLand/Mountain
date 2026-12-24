//! # LibraryMountain::Environment::Language::CommentsProvider::Support::ThreadFromStored: fn

/// Rebuilds a `CommentThread` DTO from a stored snapshot.
pub(crate) fn Fn(
	Key:&str,

	Stored:&Value,
) -> Result<Comments::DTO::Thread::CommentThread::Struct, Error_Common::Enum> {
	let URI = Stored.get("uri").map(URIText).unwrap_or_default();

	let Range = Stored.get("range").cloned().unwrap_or(Value::Null);

	let CommentList = match Stored.get("comments") {
		Some(Value::Array(Items)) => {
			serde_json::from_value::<Vec<Comments::DTO::Content::Comment::Struct>>(Value::Array(
				Items.clone(),
			))
			.map_err(|Error| {
				Error_Common::Enum::SerializationError {
					Description:format!(
						"CommentThreads['{}'].comments: {}",
						Key, Error
					),
				}
			})?
		},

		_ => Vec::new(),
	};

	let CollapsibleState = match Stored.get("collapsibleState") {
		Some(Value_) if !Value_.is_null() => {
			Some(
				serde_json::from_value::<
					Comments::DTO::Thread::CommentThreadCollapsibleState::Enum,
				>(Value_.clone())
				.map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreads['{}'].collapsibleState: {}",
							Key, Error
						),
					}
				})?,
			)
		},

		_ => None,
	};

	let State =
		match Stored.get("state") {
			Some(Value_) if !Value_.is_null() => Some(
				serde_json::from_value::<Comments::DTO::Thread::CommentThreadState::Enum>(
					Value_.clone(),
				)
				.map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreads['{}'].state: {}",
							Key, Error
						),
					}
				})?,
			),

			_ => None,
		};

	let Applicability = match Stored.get("applicability") {
		Some(Value_) if !Value_.is_null() => {
			Some(
				serde_json::from_value::<
					Comments::DTO::Thread::CommentThreadApplicability::Enum,
				>(Value_.clone())
				.map_err(|Error| {
					Error_Common::Enum::SerializationError {
						Description:format!(
							"CommentThreads['{}'].applicability: {}",
							Key, Error
						),
					}
				})?,
			)
		},

		_ => None,
	};

	let ContextValue =
		Stored.get("contextValue").and_then(Value::as_str).map(str::to_string);

	let Label = Stored.get("label").and_then(Value::as_str).map(str::to_string);

	Ok(Comments::DTO::Thread::CommentThread::Struct {
		URI,
		Range,
		Comments:CommentList,
		CollapsibleState,
		State,
		Applicability,
		ContextValue,
		Label,
	})
}

use std::sync::Arc;
use Common::{Comments, Error::Common as Error_Common};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
use super::URIText::Fn as URIText;
