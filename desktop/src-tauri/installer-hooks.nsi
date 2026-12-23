; Anticore NSIS hooks. Tauri only calls macros named NSIS_HOOK_*.
; The installer runs without administrator rights, but the app, its service and
; its driver do not: stopping them needs elevation (UAC).

!define ANTICORE_HOOKS_DIR "${__FILEDIR__}"
Var AnticoreServiceWasRunning

; $0 = 0 when the service is running. State names are not localized.
!macro AnticoreQueryService
  nsExec::Exec 'cmd.exe /C sc.exe query AnticoreService | find.exe "RUNNING"'
  Pop $0
!macroend

; Sets $1 to 1 when an installed file exists but is in use.
!macro AnticoreCheckInUse file
  ${If} ${FileExists} "$INSTDIR\${file}"
    ClearErrors
    FileOpen $0 "$INSTDIR\${file}" a
    ${If} ${Errors}
      StrCpy $1 1
    ${Else}
      FileClose $0
    ${EndIf}
  ${EndIf}
!macroend

!macro AnticoreFilesInUse
  StrCpy $1 0
  !insertmacro AnticoreCheckInUse "${MAINBINARYNAME}.exe"
  !insertmacro AnticoreCheckInUse "anticore-cli.exe"
  !insertmacro AnticoreCheckInUse "WinDivert64.sys"
  ClearErrors
!macroend

; The installed app may be an older release that does not know our arguments, so
; the running parts are stopped with a script from this installer.
!macro NSIS_HOOK_PREINSTALL
  StrCpy $AnticoreServiceWasRunning 0
  anticore_check:
  !insertmacro AnticoreFilesInUse
  ${If} $1 = 1
    !insertmacro AnticoreQueryService
    ${If} $0 = 0
      StrCpy $AnticoreServiceWasRunning 1
    ${EndIf}
    InitPluginsDir
    File "/oname=$PLUGINSDIR\stop-components.ps1" "${ANTICORE_HOOKS_DIR}\installer\stop-components.ps1"
    ExecShellWait "runas" "powershell.exe" '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\stop-components.ps1" -Dir "$INSTDIR"' SW_HIDE
    !insertmacro AnticoreFilesInUse
    ${If} $1 = 1
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${PRODUCTNAME} is still running and its files cannot be replaced. Administrator approval is needed to stop it." /SD IDCANCEL IDRETRY anticore_check
      Abort
    ${EndIf}
  ${EndIf}
!macroend

; Puts the user's DNS settings back and removes the service while the app and
; its DNS backup still exist. An update keeps both.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    anticore_cleanup:
    ClearErrors
    ExecShellWait "runas" "$INSTDIR\${MAINBINARYNAME}.exe" "--uninstall-cleanup" SW_HIDE
    ${If} ${Errors}
    ${OrIf} ${FileExists} "$INSTDIR\cleanup-failed.txt"
      Delete "$INSTDIR\cleanup-failed.txt"
      MessageBox MB_ABORTRETRYIGNORE|MB_ICONEXCLAMATION "Your previous DNS settings could not be restored. Administrator approval is needed.$\n$\nIgnore removes ${PRODUCTNAME} and leaves the current DNS settings in place." /SD IDABORT IDRETRY anticore_cleanup IDIGNORE anticore_cleanup_done
      Abort
    ${EndIf}
    anticore_cleanup_done:
    ClearErrors
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $AnticoreServiceWasRunning = 1
    !insertmacro AnticoreQueryService
    ${If} $0 <> 0
      ; If refused, Windows starts the service at the next boot.
      ExecShellWait "runas" "sc.exe" "start AnticoreService" SW_HIDE
      ClearErrors
    ${EndIf}
  ${EndIf}
  ${If} ${FileExists} "$DESKTOP\${PRODUCTNAME}.lnk"
    CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe" "" "$INSTDIR\${MAINBINARYNAME}.exe" 0
    !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
  ${EndIf}
  ${If} ${FileExists} "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe" "" "$INSTDIR\${MAINBINARYNAME}.exe" 0
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  ${EndIf}
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  nsExec::Exec 'ie4uinit.exe -show'
!macroend

