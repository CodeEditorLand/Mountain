//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Opener::EvaluateOpener: canOpenUri evaluation

/// Calls `ExtHostURIOpeners$canOpenUri` for one candidate and normalizes the
/// numeric-or-object reply.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) async fn Fn(
	Candidate: &OpenerCandidate::ContractOpenerCandidate,

	URI: &str,
) -> OpenerEvaluation::ContractOpenerEvaluation {
	let mut Evaluation = OpenerEvaluation::ContractOpenerEvaluation {
		OpenerID: Candidate.OpenerID.clone(),

		ExtensionID: Candidate.ExtensionID.clone(),

		Priority: 0,

		TargetURI: None,

		Error: None,
	};

	match Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",
		"ExtHostUriOpeners$canOpenUri".to_string(),
		json!({ "id": Candidate.OpenerID.clone(), "uri": URI }),
		URIOpenerTimeoutMs::Const,
	)
	.await
	{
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

			Evaluation.TargetURI =
				Object.get("targetUri").and_then(URIStringOf::Fn);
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

use serde_json::{Value, json};

use super::super::{
	Contract::{OpenerCandidate, OpenerEvaluation, URIOpenerTimeoutMs},
	URI::URIStringOf,
};
