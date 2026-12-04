#define AppVersion GetEnv("ORBECAD_VERSION")
[Setup]
AppId=OrbeCad.Desktop
AppName=OrbeCad
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\OrbeCad
DefaultGroupName=OrbeCad
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\..\release-assets
OutputBaseFilename=OrbeCad-Windows-x64-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\OrbeCad.exe
[Files]
Source: "..\..\dist\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
[Icons]
Name: "{autoprograms}\OrbeCad"; Filename: "{app}\OrbeCad.exe"
