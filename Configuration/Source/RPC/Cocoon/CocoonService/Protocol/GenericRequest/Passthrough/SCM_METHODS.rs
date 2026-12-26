//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Passthrough::SCM_METHODS: bare SCM method names

/// Bare MainThread SCM method names normalised to the `$scm:` wire names the
/// SCM Track domain claims.
pub(super) const Const:&[&str] = &[
	"registerSourceControl",

	"updateSourceControl",

	"unregisterSourceControl",

	"registerGroups",

	"updateGroup",

	"updateGroupLabel",

	"unregisterGroup",

	"spliceResourceStates",

	"setInputBoxValue",

	"setInputBoxPlaceholder",

	"setInputBoxEnablement",

	"setInputBoxVisibility",

	"setValidationProviderIsEnabled",

	"showValidationMessage",

	"onDidChangeHistoryProviderCurrentHistoryItemRefs",

	"onDidChangeHistoryProviderHistoryItemRefs",

	"onDidChangeArtifacts",

	"registerQuickDiffProvider",

	"unregisterQuickDiffProvider",

	"createSourceControlDiffInformation",

	"disposeSourceControlDiffInformation",
];
