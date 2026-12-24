//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::Callbacks: resolve/release and inline-completion callbacks
//!
//! Router for the resolve, release, notification and inline-completion leaves;
//! each child owns one callback helper.

/// CocoonSideCar.
#[path = "CocoonSideCar.rs"]
pub mod CocoonSideCar;

/// SessionIdOfArgument.
#[path = "SessionIdOfArgument.rs"]
pub mod SessionIdOfArgument;

/// CompletionItemsRaw.
#[path = "CompletionItemsRaw.rs"]
pub mod CompletionItemsRaw;

/// Fn.
#[path = "Fn.rs"]
pub mod Fn;

/// Release.
#[path = "Release.rs"]
pub mod Release;

/// SendLifecycleNotification.
#[path = "SendLifecycleNotification.rs"]
pub mod SendLifecycleNotification;

/// InlineLifecycle.
#[path = "InlineLifecycle.rs"]
pub mod InlineLifecycle;
