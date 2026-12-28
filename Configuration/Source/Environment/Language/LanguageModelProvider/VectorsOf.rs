//! # LibraryMountain::Environment::Language::LanguageModelProvider::VectorsOf: fn

/// Parses an embedding reply into float vectors.
///
/// The two ext-host routes use different reply shapes: the AI embedding-vector
/// route returns `number[][]`, while `ExtHostEmbeddings$provideEmbeddings`
/// returns `{ values: number[] }[]` (the shape of `vscode.Embedding`). Both
/// are accepted here so the `LanguageModel::ComputeEmbeddings` trait path
/// returns real vectors for either registered provider kind.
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
		let Values = match Row {
			Value::Array(Values) => Values,

			Value::Object(Object) => {
				let Some(Values) =
					Object.get("values").and_then(Value::as_array)

				else {
					return Err(Error_Common::Enum::SerializationError {
						Description:format!(
							"{}: ext host returned a vector without a \
							 `values` array",
							Context
						),
					});
				};

				Values
			},

			_ => {
				return Err(Error_Common::Enum::SerializationError {
					Description:format!(
						"{}: ext host returned a non-array vector",

						Context
					),
				});
			},
		};

		let mut Vector = Vec::with_capacity(Values.len());

		for Value_ in Values {
			let Some(Number) = Value_.as_f64() else {
				return Err(Error_Common::Enum::SerializationError {
					Description:format!(
						"{}: embedding vector contains a non-numeric value",

						Context
					),
				});
			};

			Vector.push(Number as f32);
		}

		Vectors.push(Vector);
	}

	Ok(Vectors)
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::Fn;

	/// Both the AI embedding-vector `number[][]` shape and the
	/// `ExtHostEmbeddings` `{ values }[]` shape decode to float vectors.
	#[test]
	fn decodes_plain_and_values_wrapped_embedding_vectors() {
		assert_eq!(
			Fn(&json!([[0.25, 0.5], [1.0, -2.0]]), "aiEmbeddingVector")
				.expect("plain vectors"),

			vec![vec![0.25_f32, 0.5_f32], vec![1.0_f32, -2.0_f32]]
		);

		assert_eq!(
			Fn(
				&json!([
					{ "values": [0.25, 0.5] },

					{ "values": [1.0, -2.0] }
				]),

				"embeddings"
			)
			.expect("values-wrapped vectors"),

			vec![vec![0.25_f32, 0.5_f32], vec![1.0_f32, -2.0_f32]]
		);

		assert!(Fn(&json!([{ "values": [1, "bad"] }]), "embeddings").is_err());

		assert!(Fn(&json!([{ "other": [1] }]), "embeddings").is_err());

		assert!(Fn(&json!({ "values": [1] }), "embeddings").is_err());
	}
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
