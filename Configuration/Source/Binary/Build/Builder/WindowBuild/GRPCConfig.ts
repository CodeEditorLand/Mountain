// @ts-nocheck
/**
 * # Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/GRPCConfig.ts: renderer gRPC configuration globals.
 *
 * @module Binary/Build/Builder/WindowBuild/GRPCConfig
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Scripts()` into
 *   `OUT_DIR/Binary/Build/Builder/WindowBuild/GRPCConfig.js`; `WindowBuild.rs`
 *   binds `__LAND_GRPC_ENDPOINT__`, `__LAND_GRPC_TOKEN__` and
 *   `__LAND_GRPC_SHELL__` to JSON literals through `Script::Bind` and installs
 *   the result as the main window's `initialization_script`.
 * - Sets the loopback endpoint, the per-session auth token and the route shell
 *   before any page script runs, so Sky's `LoadgRPCRendererClient` can build
 *   `CreategRPCChannelClient({ Endpoint, Token, Shell })`.
 *
 * ## Limits
 *
 * - Depends on the webview `window` global.
 */

window.__LAND_GRPC_ENDPOINT__ = __LAND_GRPC_ENDPOINT__;

window.__LAND_GRPC_TOKEN__ = __LAND_GRPC_TOKEN__;

window.__LAND_GRPC_SHELL__ = __LAND_GRPC_SHELL__;
