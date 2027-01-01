//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Opener::ChooseOpener: best valid opener

/// Picks the best valid opener: `Preferred` (3) wins, a single (or first)
/// `Default` (2) wins next; `Option` (1) and `None` (0) never auto-open.
pub(in crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal) fn Fn(
	Evaluations: &[OpenerEvaluation::ContractOpenerEvaluation],
) -> Option<OpenerEvaluation::ContractOpenerEvaluation> {
	let mut Valid: Vec<&OpenerEvaluation::ContractOpenerEvaluation> =
		Evaluations
			.iter()
			.filter(|Evaluation| {
				Evaluation.Error.is_none() && Evaluation.Priority > 0
			})
			.collect();

	if Valid.is_empty() {
		return None;
	}

	Valid.sort_by(|A, B| B.Priority.cmp(&A.Priority));

	let Best = Valid[0];

	if Best.Priority >= 2 { Some((*Best).clone()) } else { None }
}

use super::super::Contract::OpenerEvaluation;
