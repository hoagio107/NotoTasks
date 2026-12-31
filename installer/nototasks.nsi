; NotoTasks Rust Desktop NSIS Installer Script
; Build via: makensis /DVERSION=2.0.0 installer\nototasks.nsi

!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "2.3.2"
!endif

!define APP_NAME "NotoTasks"
!define TASKS_D2D_EXE "nototasks-d2d.exe"
!define WIDGET_EXE "notoplus-widget.exe"
!define DAEMON_EXE "notoplus-reminder-daemon.exe"
!define STAGE_DIR "..\dist\nototasks-rust-win64"
!define UNINSTALL_REG_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\NotoTasksRust"

Name "${APP_NAME} ${VERSION}"
OutFile "..\dist\NotoTasks-Rust-v${VERSION}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\NotoTasks"
InstallDirRegKey HKCU "${UNINSTALL_REG_KEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "..\apps\tasks-desktop-d2d\assets\icon.ico"
!define MUI_UNICON "..\apps\tasks-desktop-d2d\assets\icon.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${TASKS_D2D_EXE}"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Vietnamese"

Section "NotoTasks Core" SecCore
  SetOutPath "$INSTDIR"
  File "${STAGE_DIR}\${TASKS_D2D_EXE}"
  File "${STAGE_DIR}\${WIDGET_EXE}"
  File "${STAGE_DIR}\${DAEMON_EXE}"
  File "${STAGE_DIR}\icon.ico"
  File "${STAGE_DIR}\README.txt"

  ; Remove legacy GPUI binary & Start Menu shortcut from prior installations
  Delete "$INSTDIR\notoplus-tasks.exe"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME} (Classic GPUI).lnk"

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${TASKS_D2D_EXE}" "" "$INSTDIR\icon.ico"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\NotoTasks Widget.lnk" "$INSTDIR\${WIDGET_EXE}" "" "$INSTDIR\icon.ico"
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${TASKS_D2D_EXE}" "" "$INSTDIR\icon.ico"

  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayName" "${APP_NAME} (Pure Rust)"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "Publisher" "NotoTasks"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  ; Note: User Tasks/Habits Vault data & OAuth keyring credentials are intentionally preserved.
  Delete "$DESKTOP\${APP_NAME}.lnk"
  RMDir /r "$SMPROGRAMS\${APP_NAME}"
  Delete "$INSTDIR\notoplus-tasks.exe"
  Delete "$INSTDIR\${TASKS_D2D_EXE}"
  Delete "$INSTDIR\${WIDGET_EXE}"
  Delete "$INSTDIR\${DAEMON_EXE}"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_REG_KEY}"
SectionEnd
