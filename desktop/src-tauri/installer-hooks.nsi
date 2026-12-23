; Anticore NSIS hooks. Tauri only calls macros named NSIS_HOOK_*.
; The installer runs without administrator rights, but the app, its service and
; its driver do not: stopping them needs elevation (UAC).

!define ANTICORE_HOOKS_DIR "${__FILEDIR__}"
Var AnticoreServiceWasRunning

; $0 = 0 when the service is in the given state. State names are not localized.
!macro AnticoreQueryService state
  nsExec::Exec '"$SYSDIR\cmd.exe" /C $SYSDIR\sc.exe query AnticoreService | $SYSDIR\find.exe "${state}"'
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

!macro AnticoreCheckAllInUse
  !insertmacro AnticoreCheckInUse "anticore-desktop.exe"
  !insertmacro AnticoreCheckInUse "anticore-cli.exe"
  !insertmacro AnticoreCheckInUse "anticore.exe" ; name used by the MSI
  !insertmacro AnticoreCheckInUse "WinDivert64.sys"
!macroend

Function AnticoreFilesInUse
  StrCpy $1 0
  !insertmacro AnticoreCheckAllInUse
  ClearErrors
FunctionEnd

; Leaves $1 = 1 when the user gave up and files are still in use. The installed
; app may be an older release that does not know our arguments, so the running
; parts are stopped with a script from this installer.
Function AnticoreStopRunning
  retry:
  Call AnticoreFilesInUse
  ${If} $1 = 1
    !insertmacro AnticoreQueryService "RUNNING"
    ${If} $0 = 0
      StrCpy $AnticoreServiceWasRunning 1
    ${EndIf}
    InitPluginsDir
    File "/oname=$PLUGINSDIR\stop-components.ps1" "${ANTICORE_HOOKS_DIR}\installer\stop-components.ps1"
    ExecShellWait "runas" "powershell.exe" '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\stop-components.ps1" -Dir "$INSTDIR"' SW_HIDE
    Call AnticoreFilesInUse
    ${If} $1 = 1
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(acInUse)" /SD IDCANCEL IDRETRY retry
      StrCpy $1 1
    ${EndIf}
  ${EndIf}
FunctionEnd

; If approval is refused, Windows starts the service at the next boot.
Function AnticoreRestartService
  ${If} $AnticoreServiceWasRunning = 1
    !insertmacro AnticoreQueryService "STOPPED"
    ${If} $0 = 0
      ExecShellWait "runas" "$SYSDIR\sc.exe" "start AnticoreService" SW_HIDE
      ClearErrors
    ${EndIf}
  ${EndIf}
FunctionEnd

; The reinstall page can run the old uninstaller, which fails while the app is
; running and leaves a half-removed install. So stop before that page: when the
; welcome page is left, or at startup in passive mode, which does not show it.
Function AnticoreWelcomeLeave
  Call AnticoreStopRunning
  ${If} $1 = 1
    Abort
  ${EndIf}
FunctionEnd

!define MUI_CUSTOMFUNCTION_GUIINIT AnticoreGuiInit
Function AnticoreGuiInit
  Call UiInitWindow
  ${GetOptions} $CMDLINE "/P" $0
  ${IfNot} ${Errors}
    Call AnticoreStopRunning
    ${If} $1 = 1
      SetErrorLevel 1
      Quit
    ${EndIf}
  ${EndIf}
FunctionEnd

!define MUI_CUSTOMFUNCTION_UNGUIINIT un.UiInitWindow

!define MUI_CUSTOMFUNCTION_ABORT AnticoreRestartService

; Covers silent mode and a folder chosen on the directory page.
!macro NSIS_HOOK_PREINSTALL
  Call AnticoreStopRunning
  ${If} $1 = 1
    Abort
  ${EndIf}
!macroend

; Puts the user's DNS settings back and removes the service while the app and
; its DNS backup still exist. An update keeps both.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    anticore_cleanup:
    ClearErrors
    SetDetailsPrint none ; not a raw command line on the page
    ExecShellWait "runas" "$INSTDIR\${MAINBINARYNAME}.exe" "--uninstall-cleanup" SW_HIDE
    SetDetailsPrint both
    ${If} ${Errors}
    ${OrIf} ${FileExists} "$INSTDIR\cleanup-failed.txt"
      Delete "$INSTDIR\cleanup-failed.txt"
      MessageBox MB_ABORTRETRYIGNORE|MB_ICONEXCLAMATION "$(acDnsFailed)" /SD IDABORT IDRETRY anticore_cleanup IDIGNORE anticore_cleanup_done
      Abort
    ${EndIf}
    anticore_cleanup_done:
    ; Without approval nothing was stopped. Going on would report success but
    ; leave the running engine and its service behind.
    StrCpy $1 0
    !insertmacro AnticoreCheckAllInUse
    ${If} $1 = 1
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(acInUse)" /SD IDCANCEL IDRETRY anticore_cleanup
      Abort
    ${EndIf}
    ClearErrors
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  SetAutoClose true ; go on to the finish page
  Call AnticoreRestartService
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

