//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Opener::EvaluateOpener: canOpenUri evaluation
//!

use super::super::Contract::{OpenerCandidate, OpenerEvaluation, UriOpenerTimeoutMs};
use super::super::Uri::{UriStringOf};
use serde_json::{Value, json};

/// Calls `ExtHostUriOpeners$canOpenUri` for one candidate and normalizes the
/// numeric-or-object reply.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) async fn Fn(
	Candidate:&OpenerCandidate::Struct,

	URI:&str,
) -> OpenerEvaluation::Struct {
	let Response = crate::Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",
		"ExtHostUriOpeners$canOpenUri".to_string(),
		json!({ "id": Candidate.OpenerID.clone(), "uri": URI }),
		UriOpenerTimeoutMs::Const,
	)
	.await;

	let mut Evaluation = OpenerEvaluation::Struct {
		OpenerID:Candidate.OpenerID.clone(),

		ExtensionID:Candidate.ExtensionID.clone(),

		Priority:0,

		TargetUri:None,

		Error:None,
	};

	match Response {
		Ok(Value::Number(Number)) => {
			Evaluation.Priority = Number
				.as_i64()
				.or_else(|| Number.as_f64().map(|Value_| Value_ as i64))
				.unwrap_or(0);
		},

		Ok(Value::Object(Object)) => {
			Evaluation.Priority = Object
				.get("priority")
				.and_then(Value::as_i64)
				.or_else(|| {
					Object
						.get("priority")
						.and_then(Value::as_f64)
						.map(|Number| Number as i64)
				})
				.unwrap_or(0);

			Evaluation.TargetUri =
				Object.get("targetUri").and_then(UriStringOf::Fn);
		},

		Ok(Other) => {
			Evaluation.Error =
				Some(format!("unexpected canOpenUri result: {}", Other));
		},

		Err(Error) => {
			Evaluation.Error = Some(Error.to_string());
		},
	}

	Evaluation
}
