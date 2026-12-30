#define AppVersion GetEnv("ORBECAD_VERSION")
[Setup]
AppId=OrbeCad.Desktop
AppName=OrbeCad
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\OrbeCad
DefaultGroupName=OrbeCad
PrivilegesRequired=lowest
ChangesAssociations=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\..\release-assets
OutputBaseFilename=OrbeCad-Windows-x64-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupIconFile=..\..\assets\icons\app\windows\exports\orbe.ico
UninstallDisplayIcon={app}\OrbeCad.exe
[Files]
Source: "..\..\dist\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
[Icons]
Name: "{autoprograms}\OrbeCad"; Filename: "{app}\OrbeCad.exe"

[Registry]
Root: HKCU; Subkey: "Software\Classes\.orbe"; ValueType: string; ValueData: "OrbeCad.Design"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.orbe\OpenWithProgids"; ValueType: string; ValueName: "OrbeCad.Design"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\OrbeCad.Design"; ValueType: string; ValueData: "Projeto OrbeCad"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\OrbeCad.Design\DefaultIcon"; ValueType: string; ValueData: "{app}\OrbeCad.exe,0"
Root: HKCU; Subkey: "Software\Classes\OrbeCad.Design\shell\open\command"; ValueType: string; ValueData: """{app}\OrbeCad.exe"" ""%1"""
