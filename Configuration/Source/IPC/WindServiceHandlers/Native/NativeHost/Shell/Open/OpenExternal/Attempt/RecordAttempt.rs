//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Attempt::RecordAttempt: record open attempt
//!

/// Records the latest open attempt for `URI` in `Services.UriOpenAttempts`.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) fn Fn(
	RunTime:&Arc<ApplicationRunTime>,

	URI:&str,

	Scheme:&str,

	StateName:&str,

	Candidates:&[OpenerCandidate::Struct],

	Evaluations:&[OpenerEvaluation::Struct],

	Chosen:Option<&OpenerEvaluation::Struct>,

	TargetUri:Option<&str>,

	Error:Option<&str>,
) {
	let Services =
		&RunTime.Environment.ApplicationState.Feature.MainThread.Services;

	let CandidateRows:Vec<Value> = Candidates
		.iter()
		.map(|Candidate| {
			json!({
				"extensionId": Candidate.ExtensionID.clone(),
				"id": Candidate.OpenerID.clone(),
				"registeredAt": Candidate.RegisteredAt,
			})
		})
		.collect();

	let EvaluationRows:Vec<Value> = Evaluations
		.iter()
		.map(|Evaluation| {
			json!({
				"error": Evaluation.Error.clone(),
				"id": Evaluation.OpenerID.clone(),
				"priority": Evaluation.Priority,
				"targetUri": Evaluation.TargetUri.clone(),
			})
		})
		.collect();

	let _ = Services.UriOpenAttempts.Insert(
		URI.to_string(),
		json!({
			"at": NowMillis::Fn(),
			"candidates": CandidateRows,
			"chosen": Chosen.map(|Evaluation| Evaluation.OpenerID.clone()),
			"error": Error,
			"evaluated": EvaluationRows,
			"scheme": Scheme,
			"state": StateName,
			"targetUri": TargetUri,
			"uri": URI,
		}),
	);
}

use super::super::Contract::{OpenerCandidate, OpenerEvaluation};
use super::super::Uri::{NowMillis};
use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
