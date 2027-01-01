//! # LibraryMountain::IPC::ReactorCoverage::Test::RulesClassifySyntheticCommands: synthetic route coverage
//!
//! ## Contract
//!
//! - Alias rows MUST classify `localFilesystem:stat` as `Alias("file")` and
//!   `localGit:exec` as `Alias("git")`.
//! - Ext-host namespaces derived from Swallow owner Cocoon and the FeatureCore
//!   service-plan policy MUST classify `tasks:*`, `scm:*` and `$scm:*` as
//!   `Delegate`; `language:*`, `languages:*`, `debug:*`, `auth:*`, `git:*`,
//!   `extensionHostStarter:*` and `extensionhostdebugservice:*` are Mountain
//!   RustHost (or non-ext-host) and MUST NOT classify as `Delegate`.
//! - EffectClaims and generated RPC predicate rules MUST classify only a method
//!   claimed by an ext-host-owned EffectClaims domain as `Delegate`; a Debug
//!   domain method such as `startDebugging` is not ext-host owned.
//! - Explicit telemetry/logger event rows MUST classify as `DiscardAck`; a
//!   logger request and an unknown logger method MUST NOT be discarded.
//! - Unknown methods MUST classify as `Unavailable` with the fallback reason.
//! - Generated RPC gap shapes MUST classify as `Unavailable` with the gap
//!   reason.
//!
//! ## Limits
//!
//! - Classification only; dispatch side effects are covered by the gap and
//!   alias tests.

use Reactor::Coverage::{Classification, Decision};

use crate::IPC::ReactorCoverage::{Plan, Shape};

fn Classify(command:&str) -> Classification {

	Plan::Current::Fn().classify(command, Shape::Flags::Fn(command))
}

#[test]
fn Fn() {

	// Common Route::Alias rows.
	let alias = Classify("localFilesystem:stat");

	assert_eq!(alias.decision(), Decision::Alias("file"));

	assert!(!alias.fell_back());

	assert_eq!(Classify("localGit:exec").decision(), Decision::Alias("git"));

	assert_eq!(Classify("watcher:watch").decision(), Decision::Alias("file"));

	assert_eq!(
		Classify("extensionManagement:install").decision(),

		Decision::Alias("extensions")
	);

	// Ext-host namespaces: Tasks (FeatureCore TierDefault Node/External) and the
	// Swallow owner Cocoon rows scm:/$scm: remain Delegate.
	for command in ["tasks:executeTask", "scm:createSourceControl", "$scm:onDidChange"] {
		let classification = Classify(command);

		assert_eq!(
			classification.decision(),

			Decision::Delegate,

			"{} classified as {:?} ({})",

			command,

			classification.decision(),

			classification.reason()
		);
	}

	// Reclassified Mountain RustHost families (Auth/Debug/SCM tier capability/
	// LanguageFeatures) and non-ext-host prefixes must NOT be Delegate.
	for command in [
		"language:provideHover",

		"languages:getAll",

		"debug:startDebugging",

		"auth:getSessions",

		"git:exec",

		"extensionHostStarter:start",

		"extensionhostdebugservice:attachSession",
	] {
		let classification = Classify(command);

		assert_ne!(
			classification.decision(),

			Decision::Delegate,

			"{} must not be ext-host Delegate ({})",

			command,

			classification.reason()
		);
	}

	// EffectClaims predicate: the Debug domain is Mountain RustHost, so a bare
	// Debug-claimed method is not ext-host Delegate.
	let claimed = Classify("startDebugging");

	assert_ne!(claimed.decision(), Decision::Delegate);

	// Generated RPC predicate: ExtHost-side method surface.
	let surface =
		Classify("ExtHostRPC/ExtHostLanguageFeaturesShape/$provideHover");

	let surface_short = Classify("ExtHostLanguageFeaturesShape.$provideHover");

	#[cfg(feature = "Surface_Generated")]
	{
		assert_eq!(surface.decision(), Decision::Delegate);

		assert!(surface.reason().contains("Generated RPC"));

		assert_eq!(surface_short.decision(), Decision::Delegate);
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		assert_eq!(surface.decision(), Decision::Unavailable);

		assert_eq!(surface_short.decision(), Decision::Unavailable);
	}

	// Common Route::Swallow Discard row: telemetry:*.
	let telemetry = Classify("telemetry:log");

	assert_eq!(telemetry.decision(), Decision::DiscardAck);

	// Explicit notification-only discard rows.
	for command in [
		"telemetryAppender:log",

		"telemetryAppender:flush",

		"customEndpointTelemetry:publicLog",

		"customEndpointTelemetry:publicLogError",

		"logger:log",

		"logger:info",

		"logger:debug",

		"logger:trace",

		"logger:warn",

		"logger:error",

		"logger:critical",

		"logger:flush",
	] {
		let classification = Classify(command);

		assert_eq!(
			classification.decision(),

			Decision::DiscardAck,

			"{} classified as {:?} ({})",

			command,

			classification.decision(),

			classification.reason()
		);
	}

	// A known logger request is not discarded; the known-wire rule falls back
	// to structured Unavailable because no native dispatch arm matched.
	let logger_request = Classify("logger:getLevel");

	assert_ne!(logger_request.decision(), Decision::DiscardAck);

	assert_eq!(logger_request.decision(), Decision::Unavailable);

	assert!(logger_request.fell_back());

	assert_eq!(logger_request.requested(), Decision::Native);

	assert!(logger_request.reason().contains("Common IPC Channel registry"));

	// An unknown logger request-shaped method is never silently discarded.
	let logger_unknown = Classify("logger:unknownRequest");

	assert_eq!(logger_unknown.decision(), Decision::Unavailable);

	assert!(!logger_unknown.fell_back());

	assert_eq!(logger_unknown.reason(), "no coverage rule matched");

	// Unknown method: structured Unavailable fallback.
	let unknown = Classify("totallyUnknown:method");

	assert_eq!(unknown.decision(), Decision::Unavailable);

	assert_eq!(unknown.reason(), "no coverage rule matched");

	assert!(unknown.is_unavailable());

	assert!(!unknown.is_covered());

	// Known wire without a native arm: Native requested, Unavailable final.
	let known = Classify("configuration:get");

	assert_eq!(known.decision(), Decision::Unavailable);

	assert_eq!(known.requested(), Decision::Native);

	assert!(known.fell_back());

	// Generated RPC gap shape: structured Unavailable with the gap reason.
	let gap = Classify("ExtHostRPC/MainThreadInteractiveShape");

	assert_eq!(gap.decision(), Decision::Unavailable);

	#[cfg(feature = "Surface_Generated")]
	assert_eq!(gap.reason(), "Generated RPC: gap shape has no dispatch rows");

	#[cfg(not(feature = "Surface_Generated"))]
	assert_eq!(gap.reason(), "no coverage rule matched");

	// Generated RPC MainThread dispatch row: Native when the generated table is
	// compiled, otherwise the rule is inert.
	let dispatch =
		Classify("ExtHostRPC/MainThreadCommandsShape/$executeCommand");

	#[cfg(feature = "Surface_Generated")]
	{
		assert_eq!(dispatch.decision(), Decision::Native);

		assert_eq!(dispatch.requested(), Decision::Native);

		assert!(!dispatch.fell_back());
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = dispatch;
	}
}

#[test]
fn Derived_Ext_Host_Ownership_Reconciles_With_FeatureCore_Policy() {

	// External/Node capability (Tasks) is ext-host owned.
	let Capabilities = Shape::ExtHost::Tier_Capabilities();

	assert!(
		Capabilities.contains(&"Tasks"),

		"Tasks (TierDefault Node/External) must be ext-host owned: {Capabilities:?}"
	);

	// Routed Mountain capabilities, PinnedNative NativeHost and Unrouted Auth
	// are not ext-host owned.
	for Capability in [
		"Auth",

		"Debug",

		"SCM",

		"LanguageFeatures",

		"NativeHost",

		"Terminal",

		"FileSystem",

		"OutputChannel",

		"Storage",
	] {
		assert!(
			!Capabilities.contains(&Capability),

			"{Capability} must not be ext-host owned: {Capabilities:?}"
		);
	}

	// Ext-host EffectClaims domains derive from the projected Effect rows mapped
	// through Route::Tier: only the Task domain follows the ext-host Tasks
	// capability; Mountain-owned domains stay native.
	let Domains = Shape::Claim::Ext_Host_Domains();

	assert!(
		Domains.contains(&"Task"),

		"Task domain must be ext-host owned: {Domains:?}"
	);

	for Domain in [
		"Authentication",

		"Debug",

		"Git",

		"LanguageFeatures",

		"Languages",

		"SCM",
	] {
		assert!(
			!Domains.contains(&Domain),

			"{Domain} must not be ext-host owned: {Domains:?}"
		);
	}
}
