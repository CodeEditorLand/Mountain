// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Build/WindowBuild/UndoRedo.ts: capture-phase Cmd+Z/Cmd+Y guard.
 *
 * @module Binary/Build/WindowBuild/UndoRedo
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Build/WindowBuild/UndoRedo.js`; `WindowBuild.rs` includes
 *   that output as the second `initialization_script` of the main window on
 *   macOS only (the platform whose WKWebView routes Cmd+Z to NSUndoManager).
 * - Calls `preventDefault()` on Cmd+Z and Cmd+Y at the capture phase so
 *   WKWebView does not route them to the native `NSUndoManager`; Monaco's own
 *   keydown handler keeps the undo/redo stack.
 *
 * ## Limits
 *
 * - Only macOS-style `metaKey` chords without Ctrl/Alt are guarded.
 */

(function() {
	document.addEventListener('keydown', function(e) {
		if (e.metaKey && !e.ctrlKey && !e.altKey) {
			if (e.key === 'z' || e.key === 'Z') { e.preventDefault(); }

			if (e.key === 'y' || e.key === 'Y') { e.preventDefault(); }
		}
	}, true);
})();
