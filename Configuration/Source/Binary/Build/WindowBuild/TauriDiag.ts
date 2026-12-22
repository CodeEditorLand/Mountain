// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Build/WindowBuild/TauriDiag.ts: Tauri IPC bridge diagnostic script.
 *
 * @module Binary/Build/WindowBuild/TauriDiag
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Build/WindowBuild/TauriDiag.js`; `WindowBuild.rs` includes
 *   that output as the first `initialization_script` of the main window.
 * - Runs at `document_start`, before any page `<script>`, and captures the
 *   Tauri IPC bridge state into `window.__MOUNTAIN_TAURI_DIAG` at
 *   initialization, `DOMContentLoaded` and `load`.
 * - Idempotent: returns immediately when `window.__MOUNTAIN_TAURI_DIAG` exists.
 *
 * ## Limits
 *
 * - Depends on the webview globals (`window`, `document`) at document start.
 */

(function() {
	if (window.__MOUNTAIN_TAURI_DIAG) { return; }

	const Stamp = (Reason) => ({
		at: Date.now(),
		reason: Reason,
		hasTAURI_INTERNALS: typeof window.__TAURI_INTERNALS__ === 'object' && window.__TAURI_INTERNALS__ !== null,
		invokeOnInternals: typeof window.__TAURI_INTERNALS__?.invoke === 'function',
		hasTAURI: typeof window.__TAURI__ === 'object' && window.__TAURI__ !== null,
		invokeOnTauriCore: typeof window.__TAURI__?.core?.invoke === 'function',
		invokeOnTauriDirect: typeof window.__TAURI__?.invoke === 'function',
		hasIPCPostMessage: typeof window.ipc?.postMessage === 'function',
		origin: window.location.origin,
		url: window.location.href,
	});

	window.__MOUNTAIN_TAURI_DIAG = { initial: Stamp('initialization_script') };

	try {

		window.addEventListener('DOMContentLoaded', () => {
			window.__MOUNTAIN_TAURI_DIAG.dom_content_loaded = Stamp('DOMContentLoaded');
		});

		window.addEventListener('load', () => {
			window.__MOUNTAIN_TAURI_DIAG.load = Stamp('load');
		});
	} catch {}
})();
