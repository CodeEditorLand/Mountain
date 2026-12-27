// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Debug/WebKitServer/IFrameExecute.ts: evaluate JS inside one iframe.
 *
 * @module Binary/Debug/WebKitServer/IFrameExecute
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Host/Debug/WebKitServer/IFrameExecute.js`; `WebKitServer.rs`
 *   includes that output for the `POST /execute` iframe target and replaces
 *   the single payload expression placeholder with the JSON
 *   object `{ __LAND_IFRAME_SELECTOR__, __LAND_IFRAME_JS__ }`. No runtime
 *   parser or token binder is involved.
 * - Looks up the iframe, evaluates the supplied JS in its `contentWindow`,
 *   and returns the JSON-stringified result or a JSON-stringified error.
 *
 * ## Limits
 *
 * - A missing iframe returns `{"error":"iframe not found"}`; a thrown error is
 *   returned as `{"error": String(e)}`.
 */

((__LAND_BIND__) => {
	const ifr = document.querySelector(__LAND_BIND__.__LAND_IFRAME_SELECTOR__);

	if (!ifr) return JSON.stringify({ error: "iframe not found" });

	try {
		return JSON.stringify(
			ifr.contentWindow.eval(__LAND_BIND__.__LAND_IFRAME_JS__),
		);
	} catch (e) {
		return JSON.stringify({ error: String(e) });
	}
})(__LAND_BIND_PAYLOAD__);
