; astromech's installer (docs/V1-DESIGN.md §7.2, §7.4, §7.5): per-user, unsigned, no elevation.
; Built by scripts/build-installer.py, which passes the defines below:
;
;   makensis /DVERSION=1.2.3 /DVERSION_NUM=1.2.3.0 /DTREE=<install tree> /DOUTFILE=<setup.exe>
;            /DICON=<icon.ico> /DLICENSE=<LICENSE> /DSIZE_KB=<the tree's size> installer\astromech.nsi
;
; TREE is the install tree (scripts/stage-install.py): everything in it is installed as it is,
; into %LOCALAPPDATA%\astromech unless another folder is picked. The player's settings, logs and
; speech models live in the install folder's `data` subfolder (crates/astromech-store/src/paths.rs),
; which an install over an earlier one never touches and an uninstall removes only when asked.
;
; It installs over what the releases built with Tauri's NSIS template left (up to
; v1.0.0-alpha.6): the same folder, the same uninstall registry key, the same Start-menu
; shortcut and the same uninstall.exe, so those upgrade in place.
;
; The uninstaller is a file of the tree, not written at install time. An install that updates
; itself (crates/astromech-core/src/update.rs) only copies the release's files, so that is the
; one way its uninstall.exe stays the uninstaller of the files it has: an install updated from a
; Tauri release would otherwise keep Tauri's, which knows nothing of `shell\`. So this script
; is compiled twice. With /DINNER it makes a throwaway program whose only act is to write
; uninstall.exe beside itself; build-installer.py runs that, puts the uninstaller in the tree,
; and compiles the installer proper.

Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!ifndef VERSION
  !error "pass /DVERSION=<version> (scripts/build-installer.py does)"
!endif
!ifndef VERSION_NUM
  !error "pass /DVERSION_NUM=<a.b.c.d>"
!endif
!ifndef TREE
  !error "pass /DTREE=<the install tree, from scripts/stage-install.py>"
!endif
!ifndef OUTFILE
  !error "pass /DOUTFILE=<the installer to write>"
!endif
!ifndef ICON
  !error "pass /DICON=<icon.ico>"
!endif
!ifndef LICENSE
  !error "pass /DLICENSE=<LICENSE>"
!endif
!ifndef SIZE_KB
  !error "pass /DSIZE_KB=<the install tree's size in KB>"
!endif

!define PRODUCT "astromech"
!define PUBLISHER "astromech contributors"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"
!define PRODUCTKEY "Software\${PUBLISHER}\${PRODUCT}"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${PRODUCT}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\${PRODUCT}"
BrandingText "${PRODUCT} ${VERSION}"

VIProductVersion "${VERSION_NUM}"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "FileDescription" "${PRODUCT} setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT; the speech worker is GPL-3.0 (see NOTICE.md)"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!ifdef INNER
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_COMPONENTS
!insertmacro MUI_UNPAGE_INSTFILES
!else
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\astromech-core.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start astromech"
; MUI's "show readme" box, used as the usual second finish-page option.
!define MUI_FINISHPAGE_SHOWREADME ""
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Create a desktop shortcut"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateDesktopShortcut
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED

!insertmacro MUI_PAGE_LICENSE "${LICENSE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!endif
!insertmacro MUI_LANGUAGE "English"

; Wait until FILE can be written (it is no running program's image), at most 15 s.
!macro WaitUnlocked FILE
  StrCpy $1 0
  ${Do}
    ${IfNot} ${FileExists} "${FILE}"
      ${Break}
    ${EndIf}
    ClearErrors
    FileOpen $0 "${FILE}" a
    ${IfNot} ${Errors}
      FileClose $0
      ${Break}
    ${EndIf}
    Sleep 250
    IntOp $1 $1 + 1
  ${LoopUntil} $1 >= 60
!macroend

; Stop the app before its files are replaced or removed.
!macro StopApp
  ; 1. The clean quit: the session ends and held keys are released. --quit returns once the app
  ; has removed core.json, which it does after that (up to 5 s); its window closes with it.
  ${If} ${FileExists} "$INSTDIR\astromech-core.exe"
    nsExec::Exec '"$INSTDIR\astromech-core.exe" --quit'
    Pop $0
  ${EndIf}
  ; 2. The window (shell\astromech-window.exe, Electron: every process of it has that name), if
  ; the app didn't take it along.
  nsExec::Exec 'taskkill /F /T /IM astromech-window.exe'
  Pop $0
  ; 3. An old release's window (astromech-shell.exe, up to v1.0.0-alpha.4; since then the
  ; forwarder, which never stays running). Ended before the forced fallback: that leaves
  ; core.json behind, and the old window's watchdog would start the core again.
  nsExec::Exec 'taskkill /F /T /IM astromech-shell.exe'
  Pop $0
  ; 4. Fallback if the app didn't answer (hung).
  nsExec::Exec 'taskkill /F /T /IM astromech-core.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM astromech-hud.exe'
  Pop $0
  nsExec::Exec 'taskkill /F /T /IM astromech-voice-worker.exe'
  Pop $0
  !insertmacro WaitUnlocked "$INSTDIR\astromech-core.exe"
  !insertmacro WaitUnlocked "$INSTDIR\astromech-hud.exe"
  !insertmacro WaitUnlocked "$INSTDIR\astromech-voice-worker.exe"
  !insertmacro WaitUnlocked "$INSTDIR\astromech-shell.exe"
  !insertmacro WaitUnlocked "$INSTDIR\shell\astromech-window.exe"
!macroend

!ifdef INNER

Function .onInit
  WriteUninstaller "$EXEDIR\uninstall.exe"
  SetErrorLevel 0
  Quit
FunctionEnd

Section "astromech"
SectionEnd

!else

Function .onInit
  ; An earlier install says where it is, unless /D= named a folder. Every installer so far wrote
  ; InstallLocation, in quotes.
  ${If} $INSTDIR == "$LOCALAPPDATA\${PRODUCT}"
    ReadRegStr $0 HKCU "${UNINSTKEY}" "InstallLocation"
    StrCpy $1 $0 1
    ${If} $1 == '"'
      StrCpy $0 $0 -1 1
    ${EndIf}
    ${If} $0 != ""
    ${AndIf} ${FileExists} "$0\astromech-core.exe"
      StrCpy $INSTDIR $0
    ${EndIf}
  ${EndIf}
FunctionEnd

Function CreateDesktopShortcut
  CreateShortcut "$DESKTOP\${PRODUCT}.lnk" "$INSTDIR\astromech-core.exe"
FunctionEnd

Section "astromech" SecMain
  SectionIn RO
  !insertmacro StopApp
  ; The window's shell is replaced whole: another Electron version's files must not stay beside
  ; this one's. Only a folder that is a shell of ours is removed.
  ${If} ${FileExists} "$INSTDIR\shell\astromech-window.exe"
    RMDir /r "$INSTDIR\shell"
  ${EndIf}
  SetOutPath "$INSTDIR"
  ; uninstall.exe is one of the tree's files.
  File /r "${TREE}\*.*"

  WriteRegStr HKCU "${PRODUCTKEY}" "" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayIcon" "$\"$INSTDIR\astromech-core.exe$\""
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTKEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTKEY}" "InstallLocation" "$\"$INSTDIR$\""
  WriteRegStr HKCU "${UNINSTKEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegStr HKCU "${UNINSTKEY}" "QuietUninstallString" "$\"$INSTDIR\uninstall.exe$\" /S"
  ; What Tauri's template called the app's executable; its installers read it when run over
  ; this install.
  WriteRegStr HKCU "${UNINSTKEY}" "MainBinaryName" "astromech-core.exe"
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${UNINSTKEY}" "EstimatedSize" ${SIZE_KB}

  CreateShortcut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\astromech-core.exe"
SectionEnd

!endif

!ifdef INNER

Section "un.astromech" UnMain
  SectionIn RO
  !insertmacro StopApp
  ; An installer that replaces this install runs the uninstaller with /UPDATE (Tauri's template
  ; does): "Start with Windows" then stays as the player set it.
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${If} ${Errors}
    DeleteRegValue HKCU "${RUNKEY}" "astromech"
  ${EndIf}

  Delete "$INSTDIR\astromech-core.exe"
  Delete "$INSTDIR\astromech-hud.exe"
  Delete "$INSTDIR\astromech-voice-worker.exe"
  Delete "$INSTDIR\astromech-shell.exe"
  Delete "$INSTDIR\starmap.db"
  Delete "$INSTDIR\NOTICE.md"
  Delete "$INSTDIR\THIRD_PARTY.md"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\COPYING-GPL-3.0.txt"
  Delete "$INSTDIR\uninstall.exe"
  ${If} ${FileExists} "$INSTDIR\shell\astromech-window.exe"
    RMDir /r "$INSTDIR\shell"
  ${EndIf}
  Delete "$SMPROGRAMS\${PRODUCT}.lnk"
  Delete "$DESKTOP\${PRODUCT}.lnk"
  DeleteRegKey HKCU "${UNINSTKEY}"
  DeleteRegKey HKCU "${PRODUCTKEY}"
  DeleteRegKey /ifempty HKCU "Software\${PUBLISHER}"
  ; Gone if nothing is left in it; the data folder keeps it otherwise.
  RMDir "$INSTDIR"
SectionEnd

; Off unless ticked, and so never part of a silent uninstall.
Section /o "un.Settings, logs and speech models" UnData
  RMDir /r "$INSTDIR\data"
  RMDir "$INSTDIR"
  ; What the window of a release built with Tauri kept (WebView2's profile), if this install
  ; was ever one.
  RMDir /r "$LOCALAPPDATA\io.github.spadaval.astromech"
SectionEnd

!endif
