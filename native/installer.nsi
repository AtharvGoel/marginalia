Unicode true
!include "LogicLib.nsh"
!include "MUI2.nsh"
!ifndef VERSION
 !define VERSION "0.5.0"
!endif
!ifdef VALIDATION
 !define PRODUCT "Marginalia Installer Test"
 !define KEY "MarginaliaTauriValidation"
!else
 !ifdef STABLE
  !define PRODUCT "Marginalia"
  !define KEY "MarginaliaTauri"
 !else
  !define PRODUCT "Marginalia Preview"
  !define KEY "MarginaliaTauriPreview"
 !endif
!endif
!define REG "Software\Microsoft\Windows\CurrentVersion\Uninstall\${KEY}"
!define WV "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!define PS "$SYSDIR\WindowsPowerShell\v1.0\powershell.exe"
Name "${PRODUCT}"
OutFile "${OUTPUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${KEY}"
InstallDirRegKey HKCU "${REG}" "InstallLocation"
!define MUI_ICON "..\branding\icon.ico"
!define MUI_UNICON "..\branding\icon.ico"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
 ReadRegStr $0 HKCU "${REG}" "InstallLocation"
 StrCmp $0 "" done
 StrCpy $INSTDIR "$0"
 done:
FunctionEnd
Function .onVerifyInstDir
 ReadRegStr $0 HKCU "${REG}" "InstallLocation"
 StrCmp $0 "" check
 StrCmp $0 "$INSTDIR" done
 Abort
 check:
 IfFileExists "$INSTDIR\*.*" 0 done
 Abort
 done:
FunctionEnd

Function Runtime
 SetRegView 32
 ReadRegStr $0 HKLM "${WV}" "pv"
 StrCmp $0 "" user
 StrCmp $0 "0.0.0.0" user ready
 user:
 ReadRegStr $0 HKCU "${WV}" "pv"
 StrCmp $0 "" download
 StrCmp $0 "0.0.0.0" download ready
 download:
 MessageBox MB_OKCANCEL|MB_ICONINFORMATION "Marginalia requires Microsoft Edge WebView2. Connect to the internet and choose OK to install it from Microsoft." /SD IDCANCEL IDOK proceed
 Abort
 proceed:
 InitPluginsDir
 SetOutPath "$PLUGINSDIR"
 nsExec::ExecToLog '"${PS}" -NoProfile -NonInteractive -Command "$$ErrorActionPreference=$\'Stop$\'; Invoke-WebRequest -UseBasicParsing https://go.microsoft.com/fwlink/p/?LinkId=2124703 -OutFile wv.exe; $$s=Get-AuthenticodeSignature .\wv.exe; if ($$s.Status -ne $\'Valid$\' -or $$s.SignerCertificate.Subject -notmatch $\'O=Microsoft Corporation,$\'){exit 1}; exit (Start-Process .\wv.exe -ArgumentList $\'/silent /install$\' -Wait -PassThru).ExitCode"'
 Pop $0
 StrCmp $0 0 ready
 MessageBox MB_ICONSTOP "Install the Evergreen WebView2 Runtime from Microsoft and retry." /SD IDOK
 Abort
 ready:
FunctionEnd

Section "${PRODUCT} (required)" core
 SectionIn RO
 Call Runtime
 SetOutPath "$INSTDIR"
 SetOverwrite on
 ClearErrors
 File /oname=Marginalia.exe "..\probe\target\release\marginalia-lab.exe"
 IfErrors 0 +2
 Abort
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortcut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\Marginalia.exe"
 WriteRegStr HKCU "${REG}" "DisplayName" "${PRODUCT}"
 WriteRegStr HKCU "${REG}" "DisplayVersion" "${VERSION}"
 WriteRegStr HKCU "${REG}" "InstallLocation" "$INSTDIR"
 WriteRegStr HKCU "${REG}" "DisplayIcon" "$INSTDIR\Marginalia.exe"
 WriteRegStr HKCU "${REG}" "Publisher" "Atharv Goel"
 WriteRegStr HKCU "${REG}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 WriteRegDWORD HKCU "${REG}" "NoModify" 1
 WriteRegDWORD HKCU "${REG}" "NoRepair" 1
SectionEnd
Section /o "Desktop shortcut" shortcut
 WriteRegStr HKCU "${REG}" "Shortcut" "1"
 CreateShortcut "$DESKTOP\${PRODUCT}.lnk" "$INSTDIR\Marginalia.exe"
SectionEnd

!macro Font FACE PATH HASH LICENSE SIZE
!ifdef CHECKFONTS
Section "${FACE} reading font (${SIZE} KiB download)"
!else
Section /o "${FACE} reading font (${SIZE} KiB download)"
!endif
 AddSize ${SIZE}
 InitPluginsDir
 SetOutPath "$PLUGINSDIR"
 nsExec::ExecToLog '"${PS}" -NoProfile -NonInteractive -Command "$$ErrorActionPreference=$\'Stop$\'; $$base=$\'https://raw.githubusercontent.com/google/fonts/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/$\'; $$url=$$base+$\'${PATH}$\'; Invoke-WebRequest -UseBasicParsing $$url -OutFile ${FACE}.ttf; Invoke-WebRequest -UseBasicParsing ($$url.Substring(0,$$url.LastIndexOf($\'/$\')+1)+$\'OFL.txt$\') -OutFile ${FACE}-OFL.txt; function FileDigest($$n){[BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([IO.File]::ReadAllBytes((Resolve-Path $$n).Path))).Replace($\'-$\',$\'$\')}; if ((FileDigest ${FACE}.ttf) -ne $\'${HASH}$\' -or (FileDigest ${FACE}-OFL.txt) -ne $\'${LICENSE}$\'){exit 1}"'
 Pop $0
 StrCmp $0 0 verified
 MessageBox MB_OK "Could not verify the ${FACE} download. The reader will still work with built-in fonts." /SD IDOK
 Goto done
 verified:
 CreateDirectory "$INSTDIR\Fonts"
 CopyFiles /SILENT "$PLUGINSDIR\${FACE}.ttf" "$INSTDIR\Fonts"
 CopyFiles /SILENT "$PLUGINSDIR\${FACE}-OFL.txt" "$INSTDIR\Fonts"
 done:
SectionEnd
!macroend
!insertmacro Font Lora "lora/Lora%5Bwght%5D.ttf" 822A6621CCBE8D97D20AC88C1C41F5615C9C2C202EAA75F272CD452AAC6475A7 1D9A970809AC804B582A6CE7F0EBC4E7FEFCBFD7FF6299CAD35EE656A21BE716 212
!insertmacro Font Literata "literata/Literata%5Bopsz%2Cwght%5D.ttf" B41138C9373112F32ABB589CC22E8674B06ED4048B0C513BE922BDD26F274440 8742963604CD89DC81437811A850018FC03B2BFAD686D7422C8235967C87614E 938

Section "Uninstall"
 Delete "$SMPROGRAMS\${PRODUCT}.lnk"
 ReadRegStr $0 HKCU "${REG}" "Shortcut"
 StrCmp $0 "1" 0 +2
 Delete "$DESKTOP\${PRODUCT}.lnk"
 Delete "$INSTDIR\Fonts\Lora.ttf"
 Delete "$INSTDIR\Fonts\Lora-OFL.txt"
 Delete "$INSTDIR\Fonts\Literata.ttf"
 Delete "$INSTDIR\Fonts\Literata-OFL.txt"
 RMDir "$INSTDIR\Fonts"
 Delete "$INSTDIR\Marginalia.exe"
 Delete "$INSTDIR\Uninstall.exe"
 DeleteRegKey HKCU "${REG}"
 RMDir "$INSTDIR"
SectionEnd
