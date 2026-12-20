[Setup]
AppName=Kalk
SetupIconFile=..\crates\desktop\kalk.ico
AppVersion=0.1.1
AppId=io.github.almahari.kalk
DefaultDirName={localappdata}\Programs\Kalk
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Kalk-Windows-x64-Setup
UninstallDisplayIcon={app}\kalk.exe
Compression=lzma2
[Files]
Source: "..\target\release\kalk.exe"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{userprograms}\Kalk"; Filename: "{app}\kalk.exe"; IconFilename: "{app}\kalk.exe"; AppUserModelID: "io.github.almahari.kalk"
[Run]
Filename: "{app}\kalk.exe"; Description: "Launch Kalk"; Flags: postinstall nowait skipifsilent
