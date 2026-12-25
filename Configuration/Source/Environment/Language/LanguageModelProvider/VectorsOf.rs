//! # LibraryMountain::Environment::Language::LanguageModelProvider::VectorsOf: fn

/// Parses a `number[][]` embedding reply into float vectors.
pub(crate) fn Fn(
	Answer:&Value,

	Context:&str,
) -> Result<Vec<Vec<f32>>, Error_Common::Enum> {
	let Value::Array(Rows) = Answer else {
		return Err(Error_Common::Enum::SerializationError {
			Description:format!(
				"{}: ext host returned a non-array reply",
				Context
			),
		});
	};

	let mut Vectors:Vec<Vec<f32>> = Vec::with_capacity(Rows.len());

	for Row in Rows {
		let Some(Values) = Row.as_array() else {
			return Err(Error_Common::Enum::SerializationError {
				Description:format!(
					"{}: ext host returned a non-array vector",
					Context
				),
			});
		};

		let mut Vector = Vec::with_capacity(Values.len());

		for Value_ in Values {
			Vector.push(Value_.as_f64().unwrap_or(0.0) as f32);
		}

		Vectors.push(Vector);
	}

	Ok(Vectors)
}

use std::sync::Arc;

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Manager;

use url::Url;

use uuid::Uuid;

use Common::{
	Error::Common as Error_Common,
	LanguageModel,
	LanguageModel::DTO,
};

use super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct as LanguageModelState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
