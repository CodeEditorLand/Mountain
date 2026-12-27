// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Runtime/PauseScript.ts: pause content-script event.
 *
 * @module Environment/Interface/WebviewProvider/Runtime/PauseScript
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Environment/Interface/WebviewProvider/Runtime/PauseScript.js`;
 *   `PauseScript.rs` includes that output through `Script!` and evaluates it in
 *   the panel webview when the panel becomes hidden.
 * - Marks the panel paused and dispatches the `land:webview-pause` event; the
 *   final `true` is the evaluation result.
 *
 * ## Limits
 *
 * - Depends on the webview `window` global.
 */

window.__LAND_WEBVIEW_PAUSED__ = true;

window.dispatchEvent(new CustomEvent("land:webview-pause"));

true;
