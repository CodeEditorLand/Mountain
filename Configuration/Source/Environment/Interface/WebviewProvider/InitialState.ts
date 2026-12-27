// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Environment/WebviewProvider/InitialState.ts: initial webview state assignment.
 *
 * @module Environment/WebviewProvider/InitialState
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Environment/WebviewProvider/InitialState.js`; `Lifecycle.rs`
 *   includes that output as the webview window's `initialization_script` and
 *   binds `__LAND_INITIAL_STATE__` to the JSON state literal through
 *   `Script::Bind`.
 * - Assigns `{ Handle, ViewType, Title }` to
 *   `window.__WEBVIEW_INITIAL_STATE__` before the webview page loads.
 *
 * ## Limits
 *
 * - Depends on the `window` global of the webview window.
 */

window.__WEBVIEW_INITIAL_STATE__ = __LAND_INITIAL_STATE__;
