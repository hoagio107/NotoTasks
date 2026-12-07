; NotoPlus Rust Desktop NSIS Installer Script
; Build via: makensis /DVERSION=2.0.0 installer\notoplus.nsi

!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "2.0.0"
!endif

!define APP_NAME "NotoPlus"
!define EXE_NAME "notoplus-desktop.exe"
!define WIDGET_EXE "notoplus-widget.exe"
!define STAGE_DIR "..\dist\notoplus-rust-win64"
!define UNINSTALL_REG_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\NotoPlusRust"

Name "${APP_NAME} ${VERSION}"
OutFile "..\dist\NotoPlus-Rust-v${VERSION}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\NotoPlus"
InstallDirRegKey HKCU "${UNINSTALL_REG_KEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "..\apps\desktop-rust\assets\icon.ico"
!define MUI_UNICON "..\apps\desktop-rust\assets\icon.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE_NAME}"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Vietnamese"

Section "NotoPlus Core" SecCore
  SetOutPath "$INSTDIR"
  File "${STAGE_DIR}\${EXE_NAME}"
  File "${STAGE_DIR}\${WIDGET_EXE}"
  File "${STAGE_DIR}\icon.ico"
  File "${STAGE_DIR}\README.txt"

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${EXE_NAME}" "" "$INSTDIR\icon.ico"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\NotoPlus Widget.lnk" "$INSTDIR\${WIDGET_EXE}" "" "$INSTDIR\icon.ico"
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${EXE_NAME}" "" "$INSTDIR\icon.ico"

  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayName" "${APP_NAME} (Pure Rust)"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "Publisher" "NotoPlus"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  ; Note: User Vault data & OAuth keyring credentials are intentionally preserved.
  Delete "$DESKTOP\${APP_NAME}.lnk"
  RMDir /r "$SMPROGRAMS\${APP_NAME}"
  Delete "$INSTDIR\${EXE_NAME}"
  Delete "$INSTDIR\${WIDGET_EXE}"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_REG_KEY}"
SectionEnd
