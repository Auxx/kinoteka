; The NSIS installer (REQ-PKG-002), built by scripts/package-windows.ps1:
;
;   makensis /DVERSION=<x.y.z> /DSRC=<dist folder> /DOUTFILE=<setup.exe> kinoteka.nsi
;
; SRC is the self-contained folder (kinoteka.exe, the Qt runtime, libmpv and
; the MSVC runtime); everything in it is installed. Paths in this file are
; relative to this file's folder (makensis changes to it).

!ifndef VERSION
  !error "Define VERSION (see the top of this file)"
!endif
!ifndef SRC
  !error "Define SRC (see the top of this file)"
!endif
!ifndef OUTFILE
  !error "Define OUTFILE (see the top of this file)"
!endif

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "x64.nsh"

!define APP "Kinoteka"
!define EXE "kinoteka.exe"
!define PUBLISHER "hexmode.org"
!define PROGID "Kinoteka.Video"
!define UNINSTALLER "uninstall.exe"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"

Name "${APP}"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\${APP}"
RequestExecutionLevel admin
BrandingText "${APP} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIFileVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "FileDescription" "${APP} ${VERSION} setup"
VIAddVersionKey "LegalCopyright" "${PUBLISHER}"

!define MUI_ICON "..\icons\kinoteka.ico"
!define MUI_UNICON "..\icons\kinoteka.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Run ${APP}"
!define MUI_FINISHPAGE_RUN_FUNCTION RunApp
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; Calls macro _OP with each extension of the folder list's video files,
; folder::VIDEO_EXTENSIONS (tests/packaging.rs checks the two agree).
!macro VideoExtensions _OP
  !insertmacro ${_OP} mkv
  !insertmacro ${_OP} mp4
  !insertmacro ${_OP} m4v
  !insertmacro ${_OP} webm
  !insertmacro ${_OP} avi
  !insertmacro ${_OP} mov
  !insertmacro ${_OP} wmv
  !insertmacro ${_OP} ts
  !insertmacro ${_OP} m2ts
  !insertmacro ${_OP} mts
  !insertmacro ${_OP} mpg
  !insertmacro ${_OP} mpeg
  !insertmacro ${_OP} ogv
  !insertmacro ${_OP} flv
!macroend

; "Open with" only: Kinoteka is offered for the extension, the default app
; stays as it is (AC-PKG-001.4).
!macro RegisterExt EXT
  WriteRegStr HKLM "Software\Classes\.${EXT}\OpenWithProgids" "${PROGID}" ""
  WriteRegStr HKLM "Software\Classes\Applications\${EXE}\SupportedTypes" ".${EXT}" ""
!macroend

!macro UnregisterExt EXT
  DeleteRegValue HKLM "Software\Classes\.${EXT}\OpenWithProgids" "${PROGID}"
!macroend

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "${APP} needs 64-bit Windows."
    Abort
  ${EndIf}
  SetRegView 64
  SetShellVarContext all
FunctionEnd

; Sets $R0 to 1 if $INSTDIR may be installed into: missing, empty, or an
; installation of Kinoteka (its exe and uninstaller). Anything else holds
; other files, which the uninstaller's recursive delete would take with it.
Function CheckInstDir
  StrCpy $R0 1
  ${DirState} "$INSTDIR" $R1
  ${If} $R1 == 1
  ${AndIfNot} ${FileExists} "$INSTDIR\${EXE}"
    StrCpy $R0 0
  ${ElseIf} $R1 == 1
  ${AndIfNot} ${FileExists} "$INSTDIR\${UNINSTALLER}"
    StrCpy $R0 0
  ${EndIf}
FunctionEnd

Function .onVerifyInstDir
  Call CheckInstDir
  ${If} $R0 == 0
    Abort
  ${EndIf}
FunctionEnd

; Waits until the kinoteka.exe in folder $R0 is not running (a running exe
; can't be opened for writing), or aborts. Upgrading or uninstalling under a
; running Kinoteka would leave half an installation.
!macro EnsureNotRunning UN
Function ${UN}EnsureNotRunning
  ${IfNot} ${FileExists} "$R0\${EXE}"
    Return
  ${EndIf}
  retry:
  ClearErrors
  FileOpen $R1 "$R0\${EXE}" a
  ${If} ${Errors}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${APP} is running. Close it, then click Retry." /SD IDCANCEL IDRETRY retry
    Abort
  ${EndIf}
  FileClose $R1
FunctionEnd
!macroend
!insertmacro EnsureNotRunning ""
!insertmacro EnsureNotRunning "un."

; Starts Kinoteka through Explorer, so it runs as the user and not with the
; installer's administrator rights.
Function RunApp
  Exec '"$WINDIR\explorer.exe" "$INSTDIR\${EXE}"'
FunctionEnd

Section "Install"
  ; The directory page checks this too; a silent install (/D=) skips it.
  Call CheckInstDir
  ${If} $R0 == 0
    MessageBox MB_ICONSTOP "$INSTDIR holds other files. Choose an empty folder." /SD IDOK
    Abort
  ${EndIf}
  StrCpy $R0 "$INSTDIR"
  Call EnsureNotRunning

  ; An existing installation goes first, so an upgrade leaves no stale Qt
  ; files (AC-PKG-002.4). _?= runs its uninstaller in place and waits for it.
  ReadRegStr $0 HKLM "${UNINSTKEY}" "InstallLocation"
  ${If} $0 != ""
  ${AndIf} ${FileExists} "$0\${UNINSTALLER}"
    StrCpy $R0 "$0"
    Call EnsureNotRunning
    DetailPrint "Removing the installed version from $0"
    ExecWait '"$0\${UNINSTALLER}" /S _?=$0'
    Delete "$0\${UNINSTALLER}"
    RMDir "$0"
  ${EndIf}

  SetOutPath "$INSTDIR"
  File /r "${SRC}\*.*"
  WriteUninstaller "$INSTDIR\${UNINSTALLER}"

  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}"

  WriteRegStr HKLM "${UNINSTKEY}" "DisplayName" "${APP}"
  WriteRegStr HKLM "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNINSTKEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKLM "${UNINSTKEY}" "DisplayIcon" "$INSTDIR\${EXE},0"
  WriteRegStr HKLM "${UNINSTKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNINSTKEY}" "UninstallString" '"$INSTDIR\${UNINSTALLER}"'
  WriteRegStr HKLM "${UNINSTKEY}" "QuietUninstallString" '"$INSTDIR\${UNINSTALLER}" /S'
  WriteRegDWORD HKLM "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINSTKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKLM "${UNINSTKEY}" "EstimatedSize" $0

  WriteRegStr HKLM "Software\Classes\${PROGID}" "" "Video file"
  WriteRegStr HKLM "Software\Classes\${PROGID}" "FriendlyTypeName" "Video file"
  WriteRegStr HKLM "Software\Classes\${PROGID}\DefaultIcon" "" "$INSTDIR\${EXE},0"
  WriteRegStr HKLM "Software\Classes\${PROGID}\shell\open\command" "" '"$INSTDIR\${EXE}" "%1"'
  WriteRegStr HKLM "Software\Classes\Applications\${EXE}" "FriendlyAppName" "${APP}"
  WriteRegStr HKLM "Software\Classes\Applications\${EXE}\DefaultIcon" "" "$INSTDIR\${EXE},0"
  WriteRegStr HKLM "Software\Classes\Applications\${EXE}\shell\open\command" "" '"$INSTDIR\${EXE}" "%1"'
  !insertmacro VideoExtensions RegisterExt

  ; SHCNE_ASSOCCHANGED: Explorer rereads the associations.
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd

Function un.onInit
  SetRegView 64
  SetShellVarContext all
  StrCpy $R0 "$INSTDIR"
  Call un.EnsureNotRunning
FunctionEnd

; Leaves the configuration folder and the data folder alone (AC-PKG-002.5).
Section "Uninstall"
  Delete "$SMPROGRAMS\${APP}.lnk"

  !insertmacro VideoExtensions UnregisterExt
  DeleteRegKey HKLM "Software\Classes\${PROGID}"
  DeleteRegKey HKLM "Software\Classes\Applications\${EXE}"
  DeleteRegKey HKLM "${UNINSTKEY}"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'

  ${If} ${FileExists} "$INSTDIR\${EXE}"
    RMDir /r "$INSTDIR"
  ${Else}
    Delete "$INSTDIR\${UNINSTALLER}"
    RMDir "$INSTDIR"
  ${EndIf}
SectionEnd
