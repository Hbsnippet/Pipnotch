; Extra steps for the Pipnotch installer (wired up in tauri.conf.json, bundle > windows > nsis).

; Before installing: the app was called "Notchy" up to 0.1.12. Windows sees a new name as a
; different app, so take the old one out first (quietly). Otherwise both would start with
; Windows and fight over the same port. The settings stay: their folder didn't change.
; "_?=" makes ExecWait really wait, but then the uninstaller can't delete itself: we do that.
!macro NSIS_HOOK_PREINSTALL
  Push $R1
  ReadRegStr $R1 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Notchy" "UninstallString"
  ${If} $R1 != ""
    StrCpy $R1 $R1 -1 1 ; without the quotes around it
    ${GetParent} "$R1" $R1
    ${If} ${FileExists} "$R1\uninstall.exe"
      DetailPrint "Removing the old version (Notchy)"
      ExecWait '"$R1\uninstall.exe" /S _?=$R1'
      Delete "$R1\uninstall.exe"
      RMDir "$R1"
    ${EndIf}
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Notchy"
  ${EndIf}
  Pop $R1
!macroend

; Before uninstalling: remove everything Pipnotch added to the coding agents' files
; (agent_setup.rs: Claude Code settings.json hooks + status line, Codex hooks.json,
; Antigravity hooks.json, the MCP entries). Only our own entries go.
; Antigravity BLOCKS a terminal command if its hook program is missing, so leaving our
; hook behind after the exe is gone would break Antigravity. See antigravity_hooks.rs.
!macro NSIS_HOOK_PREUNINSTALL
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --unhook-all'
!macroend
