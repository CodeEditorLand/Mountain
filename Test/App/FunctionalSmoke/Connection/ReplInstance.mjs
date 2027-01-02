/**
 * # Mountain/Test/App/FunctionalSmoke/Connection/ReplInstance.mjs: Shared DebugREPL client instance for the configured port.
 *
 * @module Test/App/FunctionalSmoke/Connection/ReplInstance
 */

import opts from "../Value/Options.mjs";
import Repl from "./Repl.mjs";

export default new Repl(opts.port);
