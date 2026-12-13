!macro NSIS_HOOK_POSTINSTALL
  ; Create private DFive FXServer workspace folders
  CreateDirectory "$LOCALAPPDATA\DFive"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.server"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.server\bin"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.server\resources"

  ; Create Desktop shortcut for DFive FXServer Manager
  CreateShortCut "$DESKTOP\DFive FXServer Manager.lnk" "$INSTDIR\${MAINBINARYNAME}.exe" "" "$INSTDIR\${MAINBINARYNAME}.exe" 0
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$DESKTOP\DFive FXServer Manager.lnk"
!macroend
