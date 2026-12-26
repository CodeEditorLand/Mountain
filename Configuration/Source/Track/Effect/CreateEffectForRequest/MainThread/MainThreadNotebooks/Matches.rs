//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Matches: notebook method predicate

/// Returns whether `MethodName` belongs to the notebook family.
pub fn Fn(MethodName:&str) -> bool {

	matches!(
		MethodName,

		"tryCreateNotebook"
			| "tryOpenNotebook"
			| "trySaveNotebook"
			| "tryShowNotebookDocument"
			| "addKernel"
			| "updateKernel"
			| "removeKernel"
			| "addKernelDetectionTask"
			| "removeKernelDetectionTask"
			| "addKernelSourceActionProvider"
			| "removeKernelSourceActionProvider"
			| "emitNotebookKernelSourceActionsChangeEvent"
			| "updateNotebookPriority"
			| "createExecution"
			| "updateExecution"
			| "completeExecution"
			| "createNotebookExecution"
			| "beginNotebookExecution"
			| "completeNotebookExecution"
			| "receiveVariable"
			| "variablesUpdated"
			| "MainThreadNotebookKernelsShape.postMessage"
			| "MainThreadNotebookRenderersShape.postMessage"
			| "registerNotebookSerializer"
			| "unregisterNotebookSerializer"
			| "registerNotebookCellStatusBarItemProvider"
			| "unregisterNotebookCellStatusBarItemProvider"
			| "emitCellStatusBarEvent"
	)
}
