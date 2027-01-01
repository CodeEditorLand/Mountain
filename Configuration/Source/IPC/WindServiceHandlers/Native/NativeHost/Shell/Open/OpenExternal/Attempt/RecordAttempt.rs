//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Attempt::RecordAttempt: record open attempt

/// Records the latest open attempt for `URI` in `Services.URIOpenAttempts`.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) fn Fn(
	RunTime: &Arc<ApplicationRunTime>,

	URI: &str,

	Scheme: &str,

	StateName: &str,

	Candidates: &[OpenerCandidate::ContractOpenerCandidate],

	Evaluations: &[OpenerEvaluation::ContractOpenerEvaluation],

	Chosen: Option<&OpenerEvaluation::ContractOpenerEvaluation>,

	TargetURI: Option<&str>,

	Error: Option<&str>,
) {
	let CandidateRows: Vec<Value> = Candidates
		.iter()
		.map(|Candidate| {
			json!({
				"extensionId": Candidate.ExtensionID.clone(),
				"id": Candidate.OpenerID.clone(),
				"registeredAt": Candidate.RegisteredAt,
			})
		})
		.collect();

	let EvaluationRows: Vec<Value> = Evaluations
		.iter()
		.map(|Evaluation| {
			json!({
				"error": Evaluation.Error.clone(),
				"id": Evaluation.OpenerID.clone(),
				"priority": Evaluation.Priority,
				"targetUri": Evaluation.TargetURI.clone(),
			})
		})
		.collect();

	let _ = crate::MainThreadWriteSync!(
		(&RunTime.Environment.ApplicationState.Feature.MainThread.Services)
			.URIOpenAttempts,
		Insert(
			URI.to_string(),
			json!({
				"at": NowMillis::Fn(),
				"candidates": CandidateRows,
				"chosen": Chosen.map(|Evaluation| Evaluation.OpenerID.clone()),
				"error": Error,
				"evaluated": EvaluationRows,
				"scheme": Scheme,
				"state": StateName,
				"targetUri": TargetURI,
				"uri": URI,
			}),
		)
	);
}

use std::sync::Arc;

use serde_json::{Value, json};

use super::super::{
	Contract::{OpenerCandidate, OpenerEvaluation},
	URI::NowMillis,
};
use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
