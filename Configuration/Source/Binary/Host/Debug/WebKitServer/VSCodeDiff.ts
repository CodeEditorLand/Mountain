// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Debug/WebKitServer/VSCodeDiff.ts: open a VS Code diff editor.
 *
 * @module Binary/Debug/WebKitServer/VSCodeDiff
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Host/Debug/WebKitServer/VSCodeDiff.js`; `WebKitServer.rs`
 *   includes that output for the `POST /vscode/diff` route and replaces the
 *   single payload expression placeholder with the JSON
 *   object `{ __LAND_LEFT__, __LAND_RIGHT__, __LAND_TITLE__ }`. No runtime
 *   parser or token binder is involved.
 * - Runs `vscode.diff` through the workbench command service with the parsed
 *   left and right URIs and the given title.
 *
 * ## Limits
 *
 * - Returns `{"error":"command service unavailable"}` when no command service
 *   is reachable.
 */

(async (__LAND_BIND__) => {
	try {
		const URI = require("vs/base/common/uri").URI;

		const cmdSvc = globalThis.__workbench__?.commandService;

		if (!cmdSvc)

			return JSON.stringify({ error: "command service unavailable" });

		await cmdSvc.executeCommand(
			vscode.diff,

			URI.parse(__LAND_BIND__.__LAND_LEFT__),

			URI.parse(__LAND_BIND__.__LAND_RIGHT__),

			__LAND_BIND__.__LAND_TITLE__,
		);

		return JSON.stringify({ ok: true });
	} catch (e) {
		return JSON.stringify({ error: String(e?.stack || e), ok: false });
	}
})(__LAND_BIND_PAYLOAD__);
