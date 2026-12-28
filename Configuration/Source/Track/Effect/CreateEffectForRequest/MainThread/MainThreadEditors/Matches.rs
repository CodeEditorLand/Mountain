//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Matches: editor/tab/inset method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for the MainThread text-editor, editor tab/group
//!   and editor inset methods listed in the `MainThreadEditors` contract.
//!
//! ## Limits
//!
//! - Reads only the method name; does not inspect parameters or state.

/// Returns whether `MethodName` belongs to the editor/tab/inset family.
pub fn Fn(MethodName:&str) -> bool {

	matches!(
		MethodName,

		"registerTextEditorDecorationType"
			| "removeTextEditorDecorationType"
			| "trySetDecorations"
			| "trySetDecorationsFast"
			| "tryRevealRange"
			| "tryApplyEdits"
			| "tryInsertSnippet"
			| "tryHideEditor"
			| "trySetOptions"
			| "trySetSelections"
			| "tryShowEditor"
			| "getDiffInformation"
			| "closeTab"
			| "closeGroup"
			| "moveTab"
			| "createEditorInset"
			| "disposeEditorInset"
			| "MainThreadEditorInsetsShape.postMessage"
			| "MainThreadEditorInsetsShape.setHtml"
			| "MainThreadEditorInsetsShape.setOptions"
	)
}
