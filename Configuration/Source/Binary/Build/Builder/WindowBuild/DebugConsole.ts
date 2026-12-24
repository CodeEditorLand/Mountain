// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Build/WindowBuild/DebugConsole.ts: on-page console capture script.
 *
 * @module Binary/Build/WindowBuild/DebugConsole
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Build/WindowBuild/DebugConsole.js`; `WindowBuild.rs`
 *   includes that output as an `initialization_script` when `DebugServer` is
 *   set in a debug build.
 * - Captures `console.*`, `error`, `unhandledrejection` (ignoring VS Code's
 *   `Canceled` cancellation errors) and `securitypolicyviolation` into
 *   `window.__MOUNTAIN_DEBUG_CONSOLE` (capped at 1000 entries).
 * - Idempotent: returns immediately when `window.__MOUNTAIN_DEBUG_CONSOLE`
 *   exists.
 *
 * ## Limits
 *
 * - Installed at document start, not after load, so early script errors reach
 *   the debug console buffer.
 */

(function() {
	if (window.__MOUNTAIN_DEBUG_CONSOLE) { return; }

	window.__MOUNTAIN_DEBUG_CONSOLE = [];

	function pushLog(level, args) {
		var argStrings = Array.prototype.map.call(args, function(arg) {
			if (typeof arg === "object") {
				try { return JSON.stringify(arg); } catch (e) { return String(arg); }
			}

			return String(arg);
		});

		window.__MOUNTAIN_DEBUG_CONSOLE.push({ level: level, messages: argStrings, timestamp: Date.now() });

		if (window.__MOUNTAIN_DEBUG_CONSOLE.length > 1000) {
			window.__MOUNTAIN_DEBUG_CONSOLE = window.__MOUNTAIN_DEBUG_CONSOLE.slice(-1000);
		}
	}

	["log", "error", "warn", "info", "debug"].forEach(function(level) {
		var orig = console[level];

		console[level] = function() {
			pushLog(level, arguments);

			if (orig) { orig.apply(console, arguments); }
		};
	});

	window.addEventListener("error", function(event) {
		pushLog("error", [event.message || String(event.error || "error")]);
	});

	window.addEventListener("unhandledrejection", function(event) {
		var Reason = event.reason;

		// VS Code treats a cancelled promise as an expected outcome
		// (`isCancellationError`): a cancelled search or request must
		// not be reported as a console error.
		if (Reason && Reason.name === "Canceled" && Reason.message === "Canceled") {
			return;
		}

		var Detail =
			Reason && Reason.stack
				? String(Reason) + "\n" + Reason.stack
				: String(Reason);

		pushLog("error", ["Unhandled rejection: " + Detail]);
	});

	window.addEventListener("securitypolicyviolation", function(event) {
		pushLog("error", [
			"Content Security Policy violation: " + event.violatedDirective + " blocked " + event.blockedURI + (event.sample ? " (" + event.sample.slice(0, 80) + ")" : "")
		]);
	});
})();
