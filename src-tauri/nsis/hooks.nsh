!macro NSIS_HOOK_POSTINSTALL
  ; Create DFive local runtime & server workspace folders (like FiveM AppData layout)
  CreateDirectory "$LOCALAPPDATA\DFive"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.app"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.app\data"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.server"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.server\resources"

  ; Ensure Desktop shortcut exists with the custom DF icon
  CreateShortCut "$DESKTOP\DFive Launcher.lnk" "$INSTDIR\${MAINBINARYNAME}.exe" "" "$INSTDIR\${MAINBINARYNAME}.exe" 0

  ; Register dfive:// custom URL protocol for Direct Connect
  WriteRegStr HKCU "Software\Classes\dfive" "" "URL:DFive Launcher Protocol"
  WriteRegStr HKCU "Software\Classes\dfive" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\dfive\DefaultIcon" "" "$INSTDIR\${MAINBINARYNAME}.exe,0"
  WriteRegStr HKCU "Software\Classes\dfive\shell\open\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Remove Desktop shortcut and dfive:// protocol registration on uninstall
  Delete "$DESKTOP\DFive Launcher.lnk"
  DeleteRegKey HKCU "Software\Classes\dfive"
!macroend
