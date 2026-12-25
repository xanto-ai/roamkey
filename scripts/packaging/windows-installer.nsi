; RoamKey installer for Windows. Built by scripts/package-windows.sh.
;
; Installs for the current user only, so it needs no administrator rights.
; Defines: VERSION, OUT, ICON, FILES_NSH, SIZE_KB, and SIGN (optional) - a command
; that signs the file passed as its argument.
;
; RoamKey updates itself with `/S /STAGE=<new folder>`: that only unpacks into
; the folder, which RoamKey then puts in place of the installed one. Nothing
; else on the computer is touched. Works together with /S only; the exit code is
; not 0 if anything is wrong.

Unicode true
ManifestDPIAware true
ManifestSupportedOS Win10
SetCompressor /SOLID lzma
; Without this a silent install carries on past files it could not write.
AllowSkipFiles off
RequestExecutionLevel user

!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh
!include WinVer.nsh
!include x64.nsh
!include "${FILES_NSH}"

!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\RoamKey"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"

Name "$(product)"
OutFile "${OUT}"
BrandingText "RoamKey ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "RoamKey"
VIAddVersionKey ProductVersion "${VERSION}"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey FileDescription "RoamKey Setup"
VIAddVersionKey LegalCopyright "GPL-3.0-or-later"

!ifdef SIGN
  !uninstfinalize '"${SIGN}" "%1"' = 0
!endif

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\roamkey.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; The first language is the fallback for systems with none of these.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "TradChinese"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "Korean"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "Dutch"
!insertmacro MUI_LANGUAGE "Polish"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "Arabic"
!insertmacro MUI_LANGUAGE "Hindi"
!insertmacro MUI_LANGUAGE "Indonesian"
!insertmacro MUI_LANGUAGE "Vietnamese"
!include windows-installer-strings.nsh

Var WasRunning
; Not empty with /STAGE.
Var Stage

; Leaves the folder in $Stage and $INSTDIR, or ends the installer.
Function ReadStage
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/STAGE=" $Stage
  ${If} ${Errors}
    StrCpy $Stage ""
    Return
  ${EndIf}
  StrCpy $R0 $Stage 2 1
  ${IfNot} ${Silent}
  ${OrIf} $R0 != ":\"
  ${OrIf} ${FileExists} "$Stage"
  ${OrIf} ${FileExists} "$Stage\*.*"
    SetErrorLevel 2
    Quit
  ${EndIf}
  StrCpy $INSTDIR $Stage
FunctionEnd

; Leaves in $R1 how many attempts it took, 0 if RoamKey was not running.
; A running program locks its exe, so "can it be opened for writing" tells
; whether this copy is in use without listing processes.
!macro CLOSE_RUNNING un
Function ${un}CloseRunning
  StrCpy $R1 0
  ${Do}
    ${IfNot} ${FileExists} "$INSTDIR\roamkey.exe"
      Return
    ${EndIf}
    ClearErrors
    FileOpen $R0 "$INSTDIR\roamkey.exe" a
    ${IfNot} ${Errors}
      FileClose $R0
      Return
    ${EndIf}
    ${If} $R1 = 0
      ${If} ${Cmd} `MessageBox MB_OKCANCEL|MB_ICONINFORMATION "$(close_running)" /SD IDOK IDCANCEL`
        Abort
      ${EndIf}
    ${ElseIf} $R1 = 20
      ${If} ${Cmd} `MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(close_failed)" /SD IDCANCEL IDCANCEL`
        Abort
      ${EndIf}
      StrCpy $R1 1
    ${EndIf}
    nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM roamkey.exe'
    Pop $R0
    Sleep 500
    IntOp $R1 $R1 + 1
  ${Loop}
FunctionEnd
!macroend
!insertmacro CLOSE_RUNNING ""
!insertmacro CLOSE_RUNNING "un."

; NSIS has already matched Hong Kong and Macao to the first Chinese in the list
; by now, so ask Windows itself.
!macro PICK_CHINESE
  System::Call 'kernel32::GetUserDefaultUILanguage() i .R0'
  ${If} $R0 = 3076
  ${OrIf} $R0 = 5124
    StrCpy $LANGUAGE ${LANG_TRADCHINESE}
  ${EndIf}
!macroend

Function un.onInit
  !insertmacro PICK_CHINESE
FunctionEnd

Function .onInit
  !insertmacro PICK_CHINESE
  ; Always this folder, also when /D= names another one: installing over another
  ; program's folder would replace, and later delete, files of the same name.
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\RoamKey"
  ${IfNot} ${AtLeastWin10}
  ${OrIfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "$(unsupported)" /SD IDOK
    Abort
  ${EndIf}
  Call ReadStage
FunctionEnd

Section
  ${If} $Stage == ""
    Call CloseRunning
    StrCpy $WasRunning $R1
    ; Let the installed version remove its own files first, so files that are no
    ; longer part of RoamKey do not stay behind. /UPGRADE keeps the shortcut and
    ; the start-at-login entry.
    ${If} ${FileExists} "$INSTDIR\uninstall.exe"
      ExecWait '"$INSTDIR\uninstall.exe" /S /UPGRADE _?=$INSTDIR'
    ${EndIf}
  ${EndIf}

  !insertmacro ADD_FILES
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  ${If} $Stage != ""
    Return
  ${EndIf}
  CreateShortcut "$SMPROGRAMS\RoamKey.lnk" "$INSTDIR\roamkey.exe"

  WriteRegStr HKCU "${ARP}" "DisplayName" "RoamKey"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\roamkey.exe"
  WriteRegStr HKCU "${ARP}" "Publisher" "RoamKey"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${ARP}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${ARP}" "EstimatedSize" ${SIZE_KB}
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1

  ; A silent update has no finish page to start it again, and this computer may
  ; be controlled through RoamKey right now.
  ${If} ${Silent}
  ${AndIf} $WasRunning > 0
    Exec '"$INSTDIR\roamkey.exe" --hidden'
  ${EndIf}
SectionEnd

Section Uninstall
  Call un.CloseRunning
  !insertmacro REMOVE_FILES

  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/UPGRADE" $R1
  ${If} ${Errors}
    Delete "$SMPROGRAMS\RoamKey.lnk"
    DeleteRegKey HKCU "${ARP}"

    ; Only entries that point at this copy; a portable copy keeps its own.
    ReadRegStr $R0 HKCU "${RUN}" "RoamKey"
    ${If} $R0 == '"$INSTDIR\roamkey.exe" --hidden'
      DeleteRegValue HKCU "${RUN}" "RoamKey"
    ${EndIf}

    ; The firewall rule was added with administrator rights and needs them again
    ; to go. Declining the prompt only leaves a rule for a program that is gone.
    ${IfNot} ${Silent}
      nsExec::Exec '"$SYSDIR\netsh.exe" advfirewall firewall show rule name=RoamKey'
      Pop $R0
      ${If} $R0 == 0
        ExecShellWait "runas" "$SYSDIR\netsh.exe" 'advfirewall firewall delete rule name=RoamKey program="$INSTDIR\roamkey.exe"' SW_HIDE
      ${EndIf}
    ${EndIf}

    ; Settings in %LOCALAPPDATA%\RoamKey stay, so reinstalling keeps the pairing.
    Delete "$INSTDIR\uninstall.exe"
    SetOutPath "$TEMP"
    RMDir "$INSTDIR"
  ${EndIf}
SectionEnd
