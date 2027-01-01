[Setup]
AppName=Pawxel
AppVersion=1.0.0
DefaultDirName={autopf}\Pawxel
DefaultGroupName=Pawxel
OutputDir=output
OutputBaseFilename=Pawxel_Setup_v1.0.0
Compression=lzma2/ultra64
SolidCompression=yes
PrivilegesRequired=lowest
ArchitecturesInstallIn64BitMode=x64compatible

[Tasks]
Name: "desktopicon"; Description: "Buat shortcut di Desktop"; GroupDescription: "Shortcut:"
Name: "autostart"; Description: "Jalankan otomatis saat Windows menyala"; GroupDescription: "Startup:"

[Files]
Source: "..\target\release\pawxel.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Pawxel"; Filename: "{app}\pawxel.exe"
Name: "{autodesktop}\Pawxel"; Filename: "{app}\pawxel.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Pawxel"; ValueData: """{app}\pawxel.exe"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\pawxel.exe"; Description: "Jalankan Pawxel sekarang"; Flags: nowait postinstall skipifsilent