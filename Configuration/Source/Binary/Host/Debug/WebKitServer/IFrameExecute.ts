// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Debug/WebKitServer/IFrameExecute.ts: evaluate JS inside one iframe.
 *
 * @module Binary/Debug/WebKitServer/IFrameExecute
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Debug/WebKitServer/IFrameExecute.js`; `WebKitServer.rs`
 *   includes that output for the `POST /execute` iframe target and binds
 *   `__LAND_IFRAME_SELECTOR__` and `__LAND_IFRAME_JS__` to JSON literals
 *   through `Script::Bind`.
 * - Looks up the iframe, evaluates the supplied JS in its `contentWindow`,
 *   and returns the JSON-stringified result or a JSON-stringified error.
 *
 * ## Limits
 *
 * - A missing iframe returns `{"error":"iframe not found"}`; a thrown error is
 *   returned as `{"error": String(e)}`.
 */

(function () {
	const ifr = document.querySelector(__LAND_IFRAME_SELECTOR__);

	if (!ifr) return JSON.stringify({ error: "iframe not found" });

	try {
		return JSON.stringify(ifr.contentWindow.eval(__LAND_IFRAME_JS__));
	} catch (e) {
		return JSON.stringify({ error: String(e) });
	}
})();
