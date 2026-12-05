; The Windows installer. Build with: ISCC /DVersion=x.y.z packaging\windows\cocoon.iss
; after the build workflow has filled dist\Cocoon (cocoon.exe, tools\ffmpeg.exe, tools\ffprobe.exe,
; licenses\). The registry lines for each file type follow the lists in crates/cocoon-core/src/formats.rs
; (one block per extension; keep it in step with that list).

[Setup]
AppId={{0C2F5D8E-3B7A-4C61-9A0E-5D4B8F2C1E73}
AppName=Cocoon
AppVersion={#Version}
AppPublisher=webhookstudios
AppPublisherURL=https://webhookstudioapps.netlify.app
DefaultDirName={autopf}\Cocoon
DefaultGroupName=Cocoon
DisableProgramGroupPage=yes
; Installs for one person without asking for an administrator.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\..\dist
OutputBaseFilename=Cocoon-{#Version}-windows-setup
SetupIconFile=..\icons\cocoon.ico
UninstallDisplayIcon={app}\cocoon.exe
LicenseFile=..\..\LICENSE
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=yes

[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked
Name: contextmenu; Description: "Add ""Convert with Cocoon"" to the right-click menu of files"

[Files]
Source: "..\..\dist\Cocoon\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\Cocoon"; Filename: "{app}\cocoon.exe"
Name: "{autodesktop}\Cocoon"; Filename: "{app}\cocoon.exe"; Tasks: desktopicon

; Lists Cocoon under "Open with" without taking over any file type, and (if chosen) adds
; "Convert with Cocoon" to the right-click menu of the files it reads.
[Registry]
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "Cocoon"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\shell\open\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".3g2"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3g2\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3g2\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3g2\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3g2\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".3gp"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3gp\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3gp\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3gp\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.3gp\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".aac"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aac\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aac\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aac\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aac\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".abw"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.abw\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.abw\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.abw\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.abw\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ac3"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ac3\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ac3\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ac3\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ac3\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".aif"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aif\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aif\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aif\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aif\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".aifc"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aifc\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aifc\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aifc\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aifc\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".aiff"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aiff\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aiff\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aiff\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.aiff\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".amr"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.amr\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.amr\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.amr\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.amr\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ape"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ape\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ape\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ape\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ape\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".asf"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.asf\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.asf\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.asf\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.asf\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".audio"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.audio\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.audio\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.audio\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.audio\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".avi"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avi\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avi\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avi\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avi\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".avif"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avif\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avif\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avif\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.avif\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".bmp"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.bmp\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.bmp\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.bmp\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.bmp\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".csv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.csv\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.csv\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.csv\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.csv\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".doc"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.doc\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.doc\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.doc\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.doc\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".docm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.docm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.docm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.docm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.docm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".document"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.document\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.document\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.document\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.document\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".docx"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.docx\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.docx\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.docx\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.docx\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".dot"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dot\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dot\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dot\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dot\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".dotx"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dotx\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dotx\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dotx\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dotx\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".dv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dv\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dv\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dv\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dv\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".epub"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.epub\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.epub\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.epub\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.epub\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".flac"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flac\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flac\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flac\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flac\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".flv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flv\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flv\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flv\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.flv\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".fodp"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fodp\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fodp\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fodp\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fodp\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".fods"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fods\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fods\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fods\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fods\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".fodt"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fodt\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fodt\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fodt\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.fodt\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".gif"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.gif\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.gif\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.gif\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.gif\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".heic"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.heic\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.heic\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.heic\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.heic\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".heif"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.heif\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.heif\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.heif\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.heif\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".htm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.htm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.htm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.htm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.htm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".html"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.html\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.html\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.html\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.html\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ico"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ico\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ico\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ico\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ico\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".image"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.image\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.image\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.image\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.image\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".jfif"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jfif\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jfif\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jfif\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jfif\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".jpe"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpe\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpe\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpe\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpe\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".jpeg"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpeg\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpeg\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpeg\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpeg\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".jpg"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpg\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpg\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpg\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jpg\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".jxl"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jxl\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jxl\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jxl\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.jxl\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".key"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.key\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.key\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.key\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.key\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".m2ts"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m2ts\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m2ts\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m2ts\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m2ts\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".m4a"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4a\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4a\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4a\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4a\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".m4b"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4b\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4b\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4b\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4b\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".m4v"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4v\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4v\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4v\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.m4v\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".md"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".mka"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mka\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mka\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mka\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mka\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".mkv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mkv\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mkv\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mkv\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mkv\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".mov"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mov\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mov\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mov\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mov\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".mp3"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp3\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp3\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp3\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp3\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".mp4"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp4\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp4\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp4\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mp4\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".mpeg"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpeg\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpeg\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpeg\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpeg\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".mpg"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpg\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpg\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpg\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mpg\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".mts"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mts\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mts\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mts\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.mts\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".numbers"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.numbers\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.numbers\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.numbers\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.numbers\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".odp"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.odp\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.odp\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.odp\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.odp\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ods"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ods\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ods\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ods\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ods\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".odt"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.odt\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.odt\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.odt\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.odt\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".oga"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.oga\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.oga\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.oga\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.oga\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ogg"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogg\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogg\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogg\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogg\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ogv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogv\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogv\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogv\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ogv\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".opus"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.opus\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.opus\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.opus\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.opus\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".otp"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.otp\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.otp\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.otp\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.otp\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ots"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ots\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ots\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ots\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ots\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ott"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ott\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ott\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ott\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ott\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pages"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pages\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pages\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pages\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pages\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pbm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pbm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pbm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pbm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pbm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pdf"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pgm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pgm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pgm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pgm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pgm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".png"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.png\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.png\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.png\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.png\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pnm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pnm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pnm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pnm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pnm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pot"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pot\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pot\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pot\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pot\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".potx"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.potx\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.potx\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.potx\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.potx\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ppm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pps"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pps\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pps\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pps\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pps\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ppsx"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppsx\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppsx\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppsx\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppsx\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ppt"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppt\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppt\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppt\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ppt\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pptm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pptm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pptm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pptm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pptm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".pptx"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pptx\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pptx\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pptx\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pptx\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".presentation"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.presentation\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.presentation\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.presentation\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.presentation\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".qoi"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.qoi\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.qoi\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.qoi\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.qoi\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".rtf"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.rtf\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.rtf\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.rtf\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.rtf\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".spreadsheet"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.spreadsheet\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.spreadsheet\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.spreadsheet\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.spreadsheet\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".svg"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.svg\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.svg\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.svg\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.svg\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".svgz"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.svgz\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.svgz\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.svgz\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.svgz\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".tga"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tga\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tga\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tga\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tga\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".tif"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tif\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tif\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tif\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tif\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".tiff"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tiff\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tiff\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tiff\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tiff\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".ts"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".tsv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tsv\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tsv\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tsv\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tsv\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".txt"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.txt\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.txt\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.txt\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.txt\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".video"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.video\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.video\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.video\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.video\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".vob"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.vob\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.vob\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.vob\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.vob\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".wav"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wav\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wav\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wav\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wav\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".wave"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wave\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wave\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wave\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wave\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".webm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".webp"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webp\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webp\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webp\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.webp\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".wma"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wma\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wma\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wma\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wma\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".wmv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wmv\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wmv\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wmv\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wmv\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".wpd"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wpd\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wpd\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wpd\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wpd\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".wv"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wv\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wv\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wv\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wv\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".xhtml"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xhtml\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xhtml\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xhtml\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xhtml\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".xls"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xls\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xls\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xls\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xls\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".xlsb"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsb\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsb\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsb\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsb\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".xlsm"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsm\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsm\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsm\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsm\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".xlsx"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsx\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsx\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsx\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlsx\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".xlt"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlt\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlt\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlt\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xlt\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\Applications\cocoon.exe\SupportedTypes"; ValueType: string; ValueName: ".xltx"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xltx\shell\Cocoon"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Convert with Cocoon"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xltx\shell\Cocoon"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\cocoon.exe"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xltx\shell\Cocoon"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Player"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xltx\shell\Cocoon\command"; ValueType: string; ValueData: """{app}\cocoon.exe"" -- ""%1"""; Tasks: contextmenu

[Run]
Filename: "{app}\cocoon.exe"; Description: "Open Cocoon"; Flags: nowait postinstall skipifsilent
