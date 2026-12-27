// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Runtime/OfflineScript.ts: offline content-script event.
 *
 * @module Environment/Interface/WebviewProvider/Runtime/OfflineScript
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Environment/Interface/WebviewProvider/Runtime/OfflineScript.js`;
 *   `OfflineScript.rs` binds `__LAND_OFFLINE__` to a JSON boolean through
 *   `Script::Bind` and evaluates the result in the panel webview when offline
 *   mode changes.
 * - Marks the panel offline and dispatches `land:webview-offline` with
 *   `{ detail: { offline } }`; the final `true` is the evaluation result.
 *
 * ## Limits
 *
 * - Depends on the webview `window` global.
 */

window.__LAND_WEBVIEW_OFFLINE__ = __LAND_OFFLINE__;

window.dispatchEvent(
	new CustomEvent("land:webview-offline", {
		detail: { offline: __LAND_OFFLINE__ },
	}),
);

true;
