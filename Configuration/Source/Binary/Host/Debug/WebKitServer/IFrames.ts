// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Debug/WebKitServer/IFrames.ts: list iframes in the main window.
 *
 * @module Binary/Debug/WebKitServer/IFrames
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Debug/WebKitServer/IFrames.js`; `WebKitServer.rs` includes
 *   that output for the `GET /iframes` route's `EvalJS` call.
 * - Returns a JSON array of `{ src, id, name, contentWindow }` for every
 *   iframe in the document.
 *
 * ## Limits
 *
 * - Returns `"[]"` when no iframe exists.
 */

(function () {
	const frames = document.querySelectorAll(iframe);

	const arr = [];

	frames.forEach((f) => {
		arr.push({
			contentWindow: !!f.contentWindow,
			id: f.id,
			name: f.name,
			src: f.src,
		});
	});

	return JSON.stringify(arr);
})();
