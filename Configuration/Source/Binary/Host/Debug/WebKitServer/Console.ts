// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Debug/WebKitServer/Console.ts: drain the captured console buffer.
 *
 * @module Binary/Debug/WebKitServer/Console
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Debug/WebKitServer/Console.js`; `WebKitServer.rs` includes
 *   that output for the `GET /console` route's `EvalJS` call.
 * - Returns `JSON.stringify` of `window.__MOUNTAIN_DEBUG_CONSOLE` and clears
 *   the buffer.
 *
 * ## Limits
 *
 * - Returns `"[]"` when the capture script was not installed.
 */

(function () {
	const logs = window.__MOUNTAIN_DEBUG_CONSOLE || [];

	window.__MOUNTAIN_DEBUG_CONSOLE = [];

	return JSON.stringify(logs);
})();
