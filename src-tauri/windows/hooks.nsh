; Extra steps for the Notchy installer (wired up in tauri.conf.json, bundle > windows > nsis).
;
; Before uninstalling: remove everything Notchy added to the coding agents' files
; (agent_setup.rs: Claude Code settings.json hooks + status line, Codex hooks.json,
; Antigravity hooks.json, the Notchy MCP entries). Only Notchy's own entries go.
; Antigravity BLOCKS a terminal command if its hook program is missing, so leaving our
; hook behind after the exe is gone would break Antigravity. See antigravity_hooks.rs.
!macro NSIS_HOOK_PREUNINSTALL
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --unhook-all'
!macroend
