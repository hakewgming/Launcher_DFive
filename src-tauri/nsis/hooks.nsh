!macro NSIS_HOOK_POSTINSTALL
  ; Create DFive client runtime folders
  CreateDirectory "$LOCALAPPDATA\DFive"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.app"
  CreateDirectory "$LOCALAPPDATA\DFive\DFive.app\data"

  ; Remove legacy shortcut name and create official short Desktop shortcut "DFive" with new icon
  Delete "$DESKTOP\DFive Launcher.lnk"
  CreateShortCut "$DESKTOP\DFive.lnk" "$INSTDIR\${MAINBINARYNAME}.exe" "" "$INSTDIR\${MAINBINARYNAME}.exe" 0

  ; Register dfive:// custom URL protocol for Direct Connect
  WriteRegStr HKCU "Software\Classes\dfive" "" "URL:DFive Protocol"
  WriteRegStr HKCU "Software\Classes\dfive" "URL Protocol" ""
  WriteRegStr HKCU "Software\Classes\dfive\DefaultIcon" "" "$INSTDIR\${MAINBINARYNAME}.exe,0"
  WriteRegStr HKCU "Software\Classes\dfive\shell\open\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$DESKTOP\DFive.lnk"
  Delete "$DESKTOP\DFive Launcher.lnk"
  DeleteRegKey HKCU "Software\Classes\dfive"
!macroend
