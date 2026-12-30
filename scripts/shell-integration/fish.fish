#!/usr/bin/env fish
# CodeEditorLand shell integration for fish.
# Sourced via `--init-command` when LAND_SHELL_INTEGRATION=1.

function __land_osc
    printf '\033]633;%s\007' $argv[1]
end

set -g __land_nonce "$VSCODE_NONCE"
set -e VSCODE_NONCE

function __land_escape
    string replace -a '\\' '\\\\' -- $argv[1] | string replace -a ';' '\\x3b' | string replace -a \n '\\x0a' | string replace -a \r '\\x0d'
end

if set -q LAND_SHELL_INTEGRATION_ACTIVE
    exit 0
end
set -gx LAND_SHELL_INTEGRATION_ACTIVE 1

function __land_on_preexec --on-event fish_preexec
    # Explicit command line with the host nonce (OSC 633 ; E), then
    # command executed (OSC 633 ; C), matching VS Code's fish script.
    __land_osc "E;$(__land_escape "$argv[1]");$__land_nonce"
    __land_osc "C"
end

function __land_on_postexec --on-event fish_postexec
    __land_osc "D;$status"
    __land_osc "P;Cwd=$(__land_escape "$(pwd)");$__land_nonce"
    __land_osc "A"
    if test -n "$__land_nonce"
        set -l EscapedPath (__land_escape (string join ' ' $PATH))
        set -l EscapedHome (__land_escape "$HOME")
        set -l EscapedPwd (__land_escape "$PWD")
        __land_osc "EnvSingleStart;1;$__land_nonce"
        __land_osc "EnvSingleEntry;PATH;$EscapedPath;$__land_nonce"
        __land_osc "EnvSingleEntry;HOME;$EscapedHome;$__land_nonce"
        __land_osc "EnvSingleEntry;PWD;$EscapedPwd;$__land_nonce"
        __land_osc "EnvSingleEnd;$__land_nonce"
    end
end

function __land_on_prompt --on-event fish_prompt
    __land_osc "B"
end

set -gx VSCODE_SHELL_INTEGRATION 1
