; LacakNet NSIS hooks.
; On a real uninstall (not an update, which also runs the uninstaller with /UPDATE),
; put DNS back to the network's own so users aren't left on a provider they can't switch off.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    ExecWait '"$INSTDIR\LacakNet.exe" --restore-dns'
  ${EndIf}
!macroend
