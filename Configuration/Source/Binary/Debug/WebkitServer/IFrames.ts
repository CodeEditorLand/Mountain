// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Debug/WebkitServer/IFrames.ts: list iframes in the main window.
 *
 * @module Binary/Debug/WebkitServer/IFrames
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Debug/WebkitServer/IFrames.js`; `WebkitServer.rs` includes
 *   that output for the `GET /iframes` route's `EvalJS` call.
 * - Returns a JSON array of `{ src, id, name, contentWindow }` for every
 *   iframe in the document.
 *
 * ## Limits
 *
 * - Returns `"[]"` when no iframe exists.
 */

(function() {
	const frames = document.querySelectorAll(iframe);

	const arr = [];

	frames.forEach(f => {
		arr.push({
			src: f.src, id: f.id, name: f.name,
			contentWindow: !!f.contentWindow
		});
	});

	return JSON.stringify(arr);
})()
