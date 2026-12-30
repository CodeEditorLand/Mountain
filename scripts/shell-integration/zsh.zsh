#!/usr/bin/env zsh
# CodeEditorLand shell integration for zsh.
# Injected by setting ZDOTDIR to a temp dir whose .zshrc sources this file,
# then the user's original ~/.zshrc, when LAND_SHELL_INTEGRATION=1.

__land_osc() {
	printf '\033]633;%s\007' "$1"
}

__land_nonce="${VSCODE_NONCE:-}"
unset VSCODE_NONCE

__land_escape() {
	local Value="$1"
	Value="${Value//\\/\\\\}"
	Value="${Value//;/\\x3b}"
	Value="${Value//$'\n'/\\x0a}"
	Value="${Value//$'\r'/\\x0d}"
	print -rn -- "$Value"
}

if [[ -n "${LAND_SHELL_INTEGRATION_ACTIVE:-}" ]]; then
	return 0
fi
export LAND_SHELL_INTEGRATION_ACTIVE=1

# Re-source the user's .zshrc after integration hooks are installed.
if [[ -z "${LAND_SKIP_ZSHRC:-}" && -f "${LAND_ORIG_ZDOTDIR:-$HOME}/.zshrc" ]]; then
	export LAND_SKIP_ZSHRC=1
	# shellcheck source=/dev/null
	source "${LAND_ORIG_ZDOTDIR:-$HOME}/.zshrc"
fi

autoload -Uz add-zsh-hook

__land_preexec() {
	# Explicit command line with the host nonce (OSC 633 ; E), then
	# command executed (OSC 633 ; C), matching VS Code's zsh script.
	__land_osc "E;$(__land_escape "${1:-}");${__land_nonce}"
	__land_osc "C"
}

__land_precmd() {
	local ExitCode=$?
	__land_osc "D;${ExitCode}"
	__land_osc "P;Cwd=$(__land_escape "$(pwd)");${__land_nonce}"
	__land_osc "A"
	if [[ -n "$__land_nonce" ]]; then
		__land_osc "EnvSingleStart;1;${__land_nonce}"
		__land_osc "EnvSingleEntry;PATH;$(__land_escape "${PATH:-}");${__land_nonce}"
		__land_osc "EnvSingleEntry;HOME;$(__land_escape "${HOME:-}");${__land_nonce}"
		__land_osc "EnvSingleEntry;PWD;$(__land_escape "${PWD:-}");${__land_nonce}"
		__land_osc "EnvSingleEnd;${__land_nonce}"
	fi
}

add-zsh-hook preexec __land_preexec
add-zsh-hook precmd __land_precmd

# Append the prompt-end marker to PS1.
PS1="${PS1}%{$(__land_osc "B")%}"

export VSCODE_SHELL_INTEGRATION=1
