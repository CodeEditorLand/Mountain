//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::Dispatcher::IsLanguageProviderNotification: provider notification predicate

/// Returns whether `Method` is handled by
/// `LanguageProviders::Dispatch::Fn`: every `register_*` / `unregister_*`
/// provider spelling, plus the camelCase and `MainThread*Shape`-qualified
/// decoration and text-document-content boundary methods.
pub(super) fn Fn(Method:&str) -> bool {

	if Method.starts_with("register_") || Method.starts_with("unregister_") {
		return true;
	}

	matches!(
		Method,

		"registerDecorationProvider"
			| "registerFileDecorationProvider"
			| "unregisterDecorationProvider"
			| "unregisterFileDecorationProvider"
			| "registerTextContentProvider"
			| "registerTextDocumentContentProvider"
			| "unregisterTextContentProvider"
			| "unregisterTextDocumentContentProvider"
			| "MainThreadDecorationsShape.registerDecorationProvider"
			| "MainThreadDecorationsShape.unregisterDecorationProvider"
			| "MainThreadDocumentContentProvidersShape.registerTextContentProvider"
			| "MainThreadDocumentContentProvidersShape.unregisterTextContentProvider"
	)
}
