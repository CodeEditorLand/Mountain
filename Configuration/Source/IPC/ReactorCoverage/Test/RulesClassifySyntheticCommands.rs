//! # LibraryMountain::IPC::ReactorCoverage::Test::RulesClassifySyntheticCommands: synthetic route coverage
//!
//! ## Contract
//!
//! - Alias rows MUST classify `localFilesystem:stat` as `Alias("file")` and
//!   `localGit:exec` as `Alias("git")`.
//! - Ext-host namespaces derived from Swallow/Tier MUST classify `language:*`,
//!   `languages:*`, `scm:*`, `debug:*`, `tasks:*`, `auth:*`, `git:*` and
//!   `extensionHostStarter:*` as `Delegate`.
//! - EffectClaims and generated RPC predicate rules MUST classify a bare
//!   claimed method (`startDebugging`) and a generated RPC ExtHost surface as
//!   `Delegate`.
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

	// Ext-host namespaces derived from Common Swallow/Tier tables.
	for command in [
		"language:provideHover",
		"languages:getAll",
		"scm:createSourceControl",
		"$scm:onDidChange",
		"debug:startDebugging",
		"tasks:executeTask",
		"auth:getSessions",
		"git:exec",
		"extensionHostStarter:start",
		"extensionhostdebugservice:attachSession",
	] {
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

	// EffectClaims predicate: bare method claimed by the Debug domain.
	let claimed = Classify("startDebugging");

	assert_eq!(claimed.decision(), Decision::Delegate);

	assert!(claimed.reason().contains("EffectClaims"));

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
