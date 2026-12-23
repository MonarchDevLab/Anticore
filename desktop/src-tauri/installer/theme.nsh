; Dark Anticore look for the installer and uninstaller windows.
; The brand panel stays on the left; every page is shown to the right of it.

!define UI_BG "020617"
!define UI_FIELD "0F172A"
!define UI_TEXT "F1F5F9"
!define UI_MUTED "94A3B8"
!define UI_ACCENT_BGR 0xFFED00 ; #00EDFF
!define UI_FIELD_BGR 0x2A170F
!define UI_BG_BGR 0x170602
!define UI_TEXT_BGR 0xF9F5F1

; Read by Modern UI when the first page is declared.
!define MUI_BGCOLOR "${UI_BG}"
!define MUI_TEXTCOLOR "${UI_TEXT}"
!define MUI_INSTFILESPAGE_COLORS "${UI_MUTED} ${UI_BG}"

Var UiDpi
Var UiPanel
Var UiPanelBitmap
Var UiTitleFont

; Scales a 96 dpi length.
!macro UiScale out value
  IntOp ${out} ${value} * $UiDpi
  IntOp ${out} ${out} / 96
!macroend

!macro UiPlace id x y w h
  GetDlgItem $R0 $HWNDPARENT ${id}
  System::Call 'user32::SetWindowPos(p R0, p 0, i ${x}, i ${y}, i ${w}, i ${h}, i 0x14)'
!macroend

!macro UiFunctions un
; Shapes and colors the outer window. Called once, before the first page.
Function ${un}UiInitWindow
  Push $0
  Push $1
  Push $2
  Push $3
  Push $4
  Push $5
  Push $6
  Push $7
  Push $R0
  System::Call 'user32::GetDpiForWindow(p $HWNDPARENT) i .s'
  Pop $UiDpi
  ${If} $UiDpi < 96 ; not available before Windows 10 1607
    StrCpy $UiDpi 96
  ${EndIf}

  ; Dark buttons and scroll bars (uxtheme ordinal 135, Windows 10 1903+) and title bar.
  System::Call 'uxtheme::#135(i 2)'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 20, *i 1, i 4)'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 35, *i ${UI_BG_BGR}, i 4)'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 36, *i ${UI_TEXT_BGR}, i 4)'
  SetCtlColors $HWNDPARENT "${UI_TEXT}" "${UI_BG}"

  ; The page area keeps its own size, which depends on font and language.
  GetDlgItem $R0 $HWNDPARENT 1018
  System::Call '*(i, i, i, i) p .r7'
  System::Call 'user32::GetWindowRect(p R0, p r7)'
  System::Call '*$7(i .r0, i .r1, i .r2, i .r3)'
  IntOp $2 $2 - $0 ; page width
  IntOp $3 $3 - $1 ; page height
  !insertmacro UiScale $4 332 ; page left: panel 300 + margin 32
  !insertmacro UiScale $5 32

  ; Client size: panel, margin, page, margin by 520.
  IntOp $0 $4 + $2
  IntOp $0 $0 + $5
  !insertmacro UiScale $1 520
  System::Call '*$7(i 0, i 0, i r0, i r1)'
  System::Call 'user32::GetWindowLong(p $HWNDPARENT, i -16) i .r6'
  System::Call 'user32::AdjustWindowRectExForDpi(p r7, i r6, i 0, i 0, i $UiDpi)'
  System::Call '*$7(i .r0, i .r1, i .r5, i .r6)'
  System::Free $7
  IntOp $5 $5 - $0
  IntOp $6 $6 - $1
  System::Call 'user32::GetSystemMetrics(i 0) i .r0'
  System::Call 'user32::GetSystemMetrics(i 1) i .r1'
  IntOp $0 $0 - $5
  IntOp $0 $0 / 2
  IntOp $1 $1 - $6
  IntOp $1 $1 / 2
  System::Call 'user32::SetWindowPos(p $HWNDPARENT, p 0, i r0, i r1, i r5, i r6, i 0x14)'

  !insertmacro UiScale $0 36
  !insertmacro UiScale $1 36
  !insertmacro UiPlace 1037 $4 $0 $2 $1
  !insertmacro UiScale $0 76
  !insertmacro UiScale $1 40
  !insertmacro UiPlace 1038 $4 $0 $2 $1
  !insertmacro UiScale $0 130
  !insertmacro UiPlace 1018 $4 $0 $2 $3

  ; Buttons: Cancel on the left, Back and Next on the right.
  !insertmacro UiScale $0 456
  !insertmacro UiScale $1 32
  !insertmacro UiScale $5 104
  !insertmacro UiPlace 2 $4 $0 $5 $1
  IntOp $6 $4 + $2
  IntOp $6 $6 - $5
  !insertmacro UiPlace 1 $6 $0 $5 $1
  IntOp $6 $6 - $5
  !insertmacro UiScale $7 8
  IntOp $6 $6 - $7
  !insertmacro UiPlace 3 $6 $0 $5 $1

  ; Text and controls of the outer window.
  CreateFont $UiTitleFont "Segoe UI Semibold" 16 600
  GetDlgItem $0 $HWNDPARENT 1037
  SendMessage $0 ${WM_SETFONT} $UiTitleFont 0
  SetCtlColors $0 "${UI_TEXT}" "${UI_BG}"
  GetDlgItem $0 $HWNDPARENT 1038
  SetCtlColors $0 "${UI_MUTED}" "${UI_BG}"
  !insertmacro UiHide 1018
  !insertmacro UiHide 1028
  !insertmacro UiHide 1034
  !insertmacro UiHide 1035
  !insertmacro UiHide 1036
  !insertmacro UiHide 1039
  !insertmacro UiHide 1044
  !insertmacro UiHide 1045
  !insertmacro UiHide 1046
  !insertmacro UiHide 1256
  !insertmacro UiDarkButton 1
  !insertmacro UiDarkButton 2
  !insertmacro UiDarkButton 3

  ; Brand panel, scaled by GDI+ from the 2x picture.
  InitPluginsDir
  File "/oname=$PLUGINSDIR\side.png" "${ANTICORE_HOOKS_DIR}\installer\side.png"
  !insertmacro UiScale $0 300
  !insertmacro UiScale $1 520
  System::Call 'user32::CreateWindowEx(i 0, w "STATIC", w "", i 0x5000000E, i 0, i 0, i r0, i r1, p $HWNDPARENT, p 0, p 0, p 0) p .s'
  Pop $UiPanel
  System::Call '*(i 1, p 0, i 0, i 0) p .r2'
  System::Call 'gdiplus::GdiplusStartup(*p .r3, p r2, p 0)'
  System::Free $2
  System::Call 'gdiplus::GdipLoadImageFromFile(w "$PLUGINSDIR\side.png", *p .r4)'
  System::Call 'gdiplus::GdipCreateBitmapFromScan0(i r0, i r1, i 0, i 0x22009, p 0, *p .r5)'
  System::Call 'gdiplus::GdipGetImageGraphicsContext(p r5, *p .r6)'
  System::Call 'gdiplus::GdipSetInterpolationMode(p r6, i 7)'
  IntOp $0 $0 + 2 ; one pixel past each edge, where scaling blends with nothing
  IntOp $1 $1 + 2
  System::Call 'gdiplus::GdipDrawImageRectI(p r6, p r4, i -1, i -1, i r0, i r1)'
  System::Call 'gdiplus::GdipCreateHBITMAPFromBitmap(p r5, *p .s, i 0xFF01030B)'
  Pop $UiPanelBitmap
  System::Call 'gdiplus::GdipDeleteGraphics(p r6)'
  System::Call 'gdiplus::GdipDisposeImage(p r5)'
  System::Call 'gdiplus::GdipDisposeImage(p r4)'
  System::Call 'gdiplus::GdiplusShutdown(p r3)'
  SendMessage $UiPanel 0x172 0 $UiPanelBitmap ; STM_SETIMAGE
  System::Call 'user32::RedrawWindow(p $HWNDPARENT, p 0, p 0, i 0x185)'
  Pop $R0
  Pop $7
  Pop $6
  Pop $5
  Pop $4
  Pop $3
  Pop $2
  Pop $1
  Pop $0
FunctionEnd

; Colors every control of the page that is about to be shown.
Function ${un}UiThemePage
  Push $0
  Push $1
  Push $2
  Push $3
  ; The previous page can still exist here, so take every page there is.
  FindWindow $0 "#32770" "" $HWNDPARENT
  ${DoWhile} $0 P<> 0
    SetCtlColors $0 "${UI_TEXT}" "${UI_BG}"
    System::Call 'user32::GetWindow(p r0, i 5) p .r1' ; GW_CHILD
    ${DoWhile} $1 P<> 0
      System::Call 'user32::GetClassName(p r1, w .r2, i 64)'
      System::Call 'user32::GetWindowLong(p r1, i -16) i .r3'
      IntOp $3 $3 & 0xF
      ${Select} $2
        ${Case} "Static"
          SetCtlColors $1 "${UI_TEXT}" "${UI_BG}"
        ${Case} "Button"
          ${If} $3 = 7 ; group box: the frame cannot be recolored
            ShowWindow $1 ${SW_HIDE}
          ${ElseIf} $3 < 2
            System::Call 'uxtheme::SetWindowTheme(p r1, w "DarkMode_Explorer", p 0)'
            SetCtlColors $1 "" "${UI_BG}"
          ${Else} ; themed check boxes ignore the text color
            System::Call 'uxtheme::SetWindowTheme(p r1, w "", w "")'
            SetCtlColors $1 "${UI_TEXT}" "${UI_BG}"
          ${EndIf}
        ${Case} "Edit"
          System::Call 'uxtheme::SetWindowTheme(p r1, w "DarkMode_CFD", p 0)'
          SetCtlColors $1 "${UI_TEXT}" "${UI_FIELD}"
        ${Case} "msctls_progress32"
          System::Call 'uxtheme::SetWindowTheme(p r1, w "", w "")'
          SendMessage $1 0x409 0 ${UI_ACCENT_BGR}  ; PBM_SETBARCOLOR
          SendMessage $1 0x2001 0 ${UI_FIELD_BGR} ; PBM_SETBKCOLOR
        ${Case} "SysListView32"
          System::Call 'uxtheme::SetWindowTheme(p r1, w "DarkMode_Explorer", p 0)'
      ${EndSelect}
      System::Call 'user32::GetWindow(p r1, i 2) p .r1' ; GW_HWNDNEXT
    ${Loop}
    FindWindow $0 "#32770" "" $HWNDPARENT $0
  ${Loop}
  Pop $3
  Pop $2
  Pop $1
  Pop $0
FunctionEnd
!macroend

!macro UiHide id
  GetDlgItem $R0 $HWNDPARENT ${id}
  ShowWindow $R0 ${SW_HIDE}
!macroend

!macro UiDarkButton id
  GetDlgItem $R0 $HWNDPARENT ${id}
  System::Call 'uxtheme::SetWindowTheme(p R0, w "DarkMode_Explorer", p 0)'
  SetCtlColors $R0 "" "${UI_BG}" ; the pixels around the rounded corners
!macroend

!insertmacro UiFunctions ""
!insertmacro UiFunctions "un."
