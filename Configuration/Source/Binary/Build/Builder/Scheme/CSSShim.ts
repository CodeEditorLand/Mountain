// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Build/Scheme/CSSShim.ts: CSS-as-JS shim for `vscode-file://` CSS requests.
 *
 * @module Binary/Build/Scheme/CSSShim
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Build/Scheme/CSSShim.js`; `VSCodeFileSchemeHandlerInner.rs`
 *   includes that output and binds `__LAND_CSS_URL__` to the JSON-quoted
 *   localhost CSS path through `Script::Bind`.
 * - Invokes `globalThis._LOAD_CSS_WORKER` against the localhost-form path and
 *   exports an empty default so the browser accepts the `.css` response as a
 *   JavaScript module.
 *
 * ## Limits
 *
 * - Only served for paths under `Static/Application/`; extension-contributed
 *   CSS is served as real `text/css` from disk.
 */

globalThis._LOAD_CSS_WORKER?.(__LAND_CSS_URL__); export default {};
