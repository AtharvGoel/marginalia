Unicode true
Name "Marginalia Lab"
OutFile "..\test-results\Marginalia-Lab-Setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Marginalia Lab"
Icon "..\branding\icon.ico"
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section
 SetOutPath "$INSTDIR"
 File "..\probe\target\release\marginalia-lab.exe"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortcut "$SMPROGRAMS\Marginalia Lab.lnk" "$INSTDIR\marginalia-lab.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MarginaliaLab" "DisplayName" "Marginalia Lab"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MarginaliaLab" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
 Delete "$SMPROGRAMS\Marginalia Lab.lnk"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MarginaliaLab"
 Delete "$INSTDIR\marginalia-lab.exe"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
SectionEnd
