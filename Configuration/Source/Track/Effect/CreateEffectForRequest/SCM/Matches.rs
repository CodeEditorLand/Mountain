//! # CreateEffectForRequest::SCM::Matches: source-control method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `vscode.diff`, `$scm:openDiff`,
//!   `git.openChange`, `git.openFile` and any name starting with `$scm:`.
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table and the two `git.*` command ids
//!   only; no effect construction.

/// Returns `true` when `MethodName` is `vscode.diff`, `$scm:openDiff`,
/// `git.openChange`, `git.openFile` or starts with `$scm:`.
pub fn Fn(MethodName:&str) -> bool {

	MethodName == "git.openChange"
		|| MethodName == "git.openFile"
		|| crate::EffectClaims::Matches("SCM", MethodName)
}
