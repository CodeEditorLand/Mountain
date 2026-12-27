// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Runtime/ResumeScript.ts: resume content-script event.
 *
 * @module Environment/Interface/WebviewProvider/Runtime/ResumeScript
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Environment/Interface/WebviewProvider/Runtime/ResumeScript.js`;
 *   `ResumeScript.rs` includes that output through `Script!` and evaluates it
 *   in the panel webview when the panel becomes visible again.
 * - Marks the panel resumed and dispatches the `land:webview-resume` event; the
 *   final `true` is the evaluation result.
 *
 * ## Limits
 *
 * - Depends on the webview `window` global.
 */

window.__LAND_WEBVIEW_PAUSED__ = false;

window.dispatchEvent(new CustomEvent("land:webview-resume"));

true;
