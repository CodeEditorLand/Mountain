//! # CreateEffectForRequest::FileWatcher::Provider::ProviderWatch: provider watch entry

/// One provider-scheme watch started through the ext host's `$watch`.
#[derive(Clone)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher)

struct ProviderProviderWatch
{

	/// Ext-host session (random `f64`) used for `$onFileEvent` delivery.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) Session:
		f64,

	/// Stable numeric session handed to `Bridge::Watch::Watch::Fn` /
	/// `Bridge::Watch::Unwatch::Fn`.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) NumericSession:
		u64,

	/// Provider handle the change events arrive under.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) Handle:
		u32,

	/// Registered provider scheme.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) Scheme:
		String,

	/// Whether the ext host asked for correlated events (`$onFileEvent`).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) Correlated:
		bool,

	/// Root URI text of the watch for change filtering.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) RootURI:
		String,
}
