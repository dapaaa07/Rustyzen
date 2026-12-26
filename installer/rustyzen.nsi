!include "MUI2.nsh"
!include "FileFunc.nsh"

!ifndef VERSION
  !define VERSION "0.1.1"
!endif

!ifndef SRC_DIR
  !define SRC_DIR "..\target\x86_64-pc-windows-gnu\release"
!endif

!ifndef OUT_FILE
  !define OUT_FILE "..\target\release-pkg\Rustyzen-v${VERSION}-Setup.exe"
!endif

Name "Rustyzen ${VERSION}"
OutFile "${OUT_FILE}"
Unicode True
InstallDir "$PROGRAMFILES64\Rustyzen"
InstallDirRegKey HKLM "Software\Rustyzen" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma

!define MUI_ICON "..\assets\icons\installer.ico"
!define MUI_UNICON "..\assets\icons\installer.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\rustyzen.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Rustyzen"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Indonesian"

Section "Rustyzen" SecMain
  SectionIn RO

  ; Stop running instance before replacing files
  nsExec::ExecToStack 'taskkill /F /IM rustyzen.exe'
  Pop $0
  Pop $1
  Sleep 300

  SetOutPath "$INSTDIR"
  File "${SRC_DIR}\rustyzen.exe"

  SetOutPath "$INSTDIR\bin"
  File "${SRC_DIR}\bin\*.*"

  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Registry & Add/Remove Programs
  WriteRegStr HKLM "Software\Rustyzen" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "DisplayName" "Rustyzen"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "Publisher" "Rustyzen"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "DisplayIcon" "$INSTDIR\rustyzen.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "URLInfoAbout" "https://github.com/dapaaa07/Rustyzen"
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "NoRepair" 1

  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen" "EstimatedSize" "$0"

  ; Start Menu & Desktop Shortcuts
  CreateDirectory "$SMPROGRAMS\Rustyzen"
  CreateShortcut "$SMPROGRAMS\Rustyzen\Rustyzen.lnk" "$INSTDIR\rustyzen.exe"
  CreateShortcut "$SMPROGRAMS\Rustyzen\Uninstall.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\Rustyzen.lnk" "$INSTDIR\rustyzen.exe"
SectionEnd

Section "Uninstall"
  nsExec::ExecToStack 'taskkill /F /IM rustyzen.exe'
  Pop $0
  Pop $1
  Sleep 300

  nsExec::ExecToStack 'schtasks /Delete /TN "Rustyzen" /F'
  Pop $0
  Pop $1

  Delete "$DESKTOP\Rustyzen.lnk"
  Delete "$SMPROGRAMS\Rustyzen\Rustyzen.lnk"
  Delete "$SMPROGRAMS\Rustyzen\Uninstall.lnk"
  RMDir "$SMPROGRAMS\Rustyzen"

  RMDir /r "$INSTDIR\bin"
  Delete "$INSTDIR\rustyzen.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rustyzen"
  DeleteRegKey HKLM "Software\Rustyzen"
SectionEnd
