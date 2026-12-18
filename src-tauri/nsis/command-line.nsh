; The Windows installer's hooks for the command line (docs/decisions/2026-12-15-the-command-line-in-the-app.md),
; included by Tauri's installer through tauri.cli.windows.conf.json.
;
; Settings › General › Command line may add $INSTDIR\cli, the folder of kalamu-cli.exe, to the
; researcher's own PATH (HKCU\Environment), never the machine's. Uninstalling takes that entry out,
; and nothing else. An update that uninstalls the old version first (the installer's "Uninstall
; before installing") would then lose it, so the uninstaller notes in Kalamu's own key that it took
; the entry out, and the next installation puts it back and clears the note. "Delete the app data"
; removes that key, note included. Nothing here adds the entry unless the researcher had.
;
; NSIS reads at most 1,023 characters into a variable: a longer PATH is left as it is rather than
; written back cut short.

!include LogicLib.nsh
!include WordFunc.nsh
!include WinMessages.nsh

!define KALAMU_CLI_NOTE "CommandLineOnPath"

; Read the raw value and its registry type together. RRF_NOEXPAND plus
; RRF_RT_REG_SZ and RRF_RT_REG_EXPAND_SZ. The Unicode buffer holds 1,024
; characters including the terminator. Skip missing, oversized or non-string values.
!macro KalamuReadPath
  System::Call 'advapi32::RegGetValueW(p 0x80000001, w "Environment", w "Path", i 0x10000006, *i .R3, w .R1, *i 2048) i.R0'
!macroend

!macro KalamuWritePath
  ClearErrors
  ${If} $R3 = 1
    WriteRegStr HKCU "Environment" "Path" $R2
  ${ElseIf} $R3 = 2
    WriteRegExpandStr HKCU "Environment" "Path" $R2
  ${Else}
    SetErrors
  ${EndIf}
!macroend

; Puts the entry back after an update that uninstalled first, when the old uninstaller noted it.
!macro NSIS_HOOK_POSTINSTALL
  Push $R0
  Push $R1
  Push $R2
  Push $R3
  ClearErrors
  ReadRegDWORD $R0 HKCU "${MANUPRODUCTKEY}" "${KALAMU_CLI_NOTE}"
  ${IfNot} ${Errors}
    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "${KALAMU_CLI_NOTE}"
    ${If} $R0 = 1
      !insertmacro KalamuReadPath
      ; A PATH that could not be read (longer than NSIS holds, or gone) is never written: the
      ; researcher adds the entry again in Settings. Otherwise, room for the entry and its
      ; separator within what NSIS holds.
      ${If} $R0 = 0
        StrLen $R2 $R1
        StrLen $R0 "$INSTDIR"
        IntOp $R2 $R2 + $R0
        ; Reserve five characters for the separator and "\cli".
        ${If} $R2 <= 1018
          ; "+": added at the end only when it is not there already.
          ${WordAdd} "$R1" ";" "+$INSTDIR\cli" $R2
          !insertmacro KalamuWritePath
          ${IfNot} ${Errors}
            SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
          ${EndIf}
        ${EndIf}
      ${EndIf}
    ${EndIf}
  ${EndIf}
  Pop $R3
  Pop $R2
  Pop $R1
  Pop $R0
!macroend

; Takes the entry out when Kalamu is uninstalled, not when an update runs the uninstaller with
; /UPDATE, which keeps everything the researcher set.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    Push $R0
    Push $R1
    Push $R2
    Push $R3
    !insertmacro KalamuReadPath
    ${If} $R0 = 0
      ; "-": every entry equal to the folder, in any case, taken out; the others kept.
      ${WordAdd} "$R1" ";" "-$INSTDIR\cli" $R2
      ${If} $R2 != $R1
        ; Keep the type even when this was the only entry, as Settings does.
        !insertmacro KalamuWritePath
        ${IfNot} ${Errors}
          WriteRegDWORD HKCU "${MANUPRODUCTKEY}" "${KALAMU_CLI_NOTE}" 1
          SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=5000
        ${EndIf}
      ${EndIf}
    ${EndIf}
    Pop $R3
    Pop $R2
    Pop $R1
    Pop $R0
  ${EndIf}
!macroend
