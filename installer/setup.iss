[Setup]
AppName=Living Desktop Companion
AppVersion=1.0.0
DefaultDirName={autopf}\LivingDesktopCompanion
DefaultGroupName=Living Desktop Companion
OutputDir=output
OutputBaseFilename=LivingDesktopCompanion_Setup_v1.0.0
Compression=lzma2/ultra64
SolidCompression=yes
PrivilegesRequired=lowest
ArchitecturesInstallIn64BitMode=x64compatible

[Tasks]
Name: "desktopicon"; Description: "Buat shortcut di Desktop"; GroupDescription: "Shortcut:"
Name: "autostart"; Description: "Jalankan otomatis saat Windows menyala"; GroupDescription: "Startup:"

[Files]
Source: "..\target\release\living_desktop_companion.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Living Desktop Companion"; Filename: "{app}\living_desktop_companion.exe"
Name: "{autodesktop}\Living Desktop Companion"; Filename: "{app}\living_desktop_companion.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "LivingDesktopCompanion"; ValueData: """{app}\living_desktop_companion.exe"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\living_desktop_companion.exe"; Description: "Jalankan Living Desktop Companion sekarang"; Flags: nowait postinstall skipifsilent