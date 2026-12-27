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
 *   the same build step pre-binds `__LAND_OFFLINE__` to `true` and `false`
 *   through `Syntactic::TypeScript::Bind` into `OfflineScript.true.js` and
 *   `OfflineScript.false.js`, and `OfflineScript.rs` embeds those two strings
 *   and selects one when offline mode changes.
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
