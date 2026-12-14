; Extra steps for the Notchy installer (wired up in tauri.conf.json, bundle > windows > nsis).
;
; Before uninstalling: remove Notchy's entry from Antigravity's hooks.json.
; Antigravity BLOCKS a terminal command if its hook program is missing, so leaving our
; hook behind after the exe is gone would break Antigravity. See antigravity_hooks.rs.
!macro NSIS_HOOK_PREUNINSTALL
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --agy-unhook'
!macroend
