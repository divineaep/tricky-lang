#define MyAppName "Tricky"
#define MyAppVersion "2.0.0"
#define MyAppPublisher "Tricky Development"
#define MyAppExeName "tricky.exe"

[Setup]
AppId={{9A7E4C2B-6F10-4D3A-8B5E-2C1D9E7F0A22}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\Tricky
DefaultGroupName={#MyAppName}
OutputDir=..\target\release
OutputBaseFilename=Tricky-Setup-{#MyAppVersion}-win64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
ChangesAssociations=yes

[Tasks]
Name: "addtopath"; Description: "Add Tricky to PATH"; GroupDescription: "System Integration:"
Name: "assoc_trk"; Description: "Associate .trk files with Tricky"; GroupDescription: "System Integration:"

[Files]
Source: "..\target\release\tricky.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\examples\*"; DestDir: "{app}\examples"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Tricky Interactive REPL"; Filename: "{app}\{#MyAppExeName}"; Parameters: "interactive"
Name: "{group}\Uninstall Tricky"; Filename: "{uninstallexe}"

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Tasks: addtopath; Check: NeedsAddPath(ExpandConstant('{app}'))
Root: HKCU; Subkey: "Software\Classes\.trk"; ValueType: string; ValueName: ""; ValueData: "TrickyScript"; Flags: uninsdeletevalue; Tasks: assoc_trk
Root: HKCU; Subkey: "Software\Classes\TrickyScript"; ValueType: string; ValueName: ""; ValueData: "Tricky Program"; Flags: uninsdeletekey; Tasks: assoc_trk
Root: HKCU; Subkey: "Software\Classes\TrickyScript\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" run ""%1"""; Tasks: assoc_trk

[Code]
function NeedsAddPath(Param: string): boolean;
var OrigPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
  begin Result := True; exit; end;
  Result := Pos(';' + Param + ';', ';' + OrigPath + ';') = 0;
end;
