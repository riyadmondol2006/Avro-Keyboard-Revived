; Avro Keyboard Revived - Windows installer (Inno Setup 6)
;
; Build (from the repository root, after building the binaries):
;   iscc /DVersion=1.0.0 /DDist=dist\windows packaging\windows\installer.iss
; Expects in {Dist}: AvroKeyboardRevived.exe (64-bit), AvroKeyboardRevived-x86.exe,
; avro_tsf_x64.dll and avro_tsf_x86.dll, all built for Windows 7 and later.
; One installer for 32-bit and 64-bit Windows 7, 8, 10 and 11.
;
; The input method DLLs are installed into a per-version folder
; (tsf\<version>\) so an update never has to overwrite a DLL that running
; programs still use: new programs load the new version, old ones keep the
; old one until they restart.

#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef Dist
  #define Dist "..\..\dist\windows"
#endif

#define AppName "Avro Keyboard Revived"
#define AppExe "AvroKeyboardRevived.exe"
#define TaskName "Avro Keyboard Revived\Automatic update"

[Setup]
AppId={{B3A1E1F4-7C2D-4E59-9A6B-5D0C8F21A7E3}
AppName={#AppName}
AppVersion={#Version}
AppVerName={#AppName} {#Version}
AppPublisher=Avro Keyboard Revived contributors
AppPublisherURL=https://github.com/riyadmondol2006/Avro-Keyboard-Revived
AppSupportURL=https://github.com/riyadmondol2006/Avro-Keyboard-Revived/issues
AppUpdatesURL=https://github.com/riyadmondol2006/Avro-Keyboard-Revived/releases
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=admin
ArchitecturesAllowed=x86compatible x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=6.1sp1
WizardStyle=modern
WizardSizePercent=120
SetupIconFile=..\..\assets\logo\avro-keyboard-revived.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
OutputDir=..\..\dist
OutputBaseFilename=AvroKeyboardRevived-{#Version}-windows-setup
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
LicenseFile=..\..\LICENSE.txt
VersionInfoVersion={#Version}
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} Setup

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
WelcomeLabel2=This will install [name/ver] - easy Bangla typing for Windows 7, 8, 10 and 11.%n%nAfter installation, choose Bangla (Windows + Space, or left Alt + Shift on Windows 7), then press F12 to switch between Bangla and English.

[Files]
Source: "{#Dist}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion; Check: Is64BitInstallMode
Source: "{#Dist}\AvroKeyboardRevived-x86.exe"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion; Check: not Is64BitInstallMode
Source: "{#Dist}\avro_tsf_x64.dll"; DestDir: "{app}\tsf\{#Version}"; Flags: ignoreversion; Check: Is64BitInstallMode
Source: "{#Dist}\avro_tsf_x86.dll"; DestDir: "{app}\tsf\{#Version}"; Flags: ignoreversion
Source: "..\..\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion isreadme

[Dirs]
; Machine-wide update switch, changeable by the user from the settings app.
Name: "{commonappdata}\{#AppName}"; Permissions: users-modify

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; Comment: "Bangla keyboard settings, practice and help"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut for the settings"; Flags: unchecked

[Run]
; Register the input method for 64-bit and 32-bit programs.
; ({syswow64} is the normal system folder on 32-bit Windows.)
Filename: "{sys}\regsvr32.exe"; Parameters: "/s ""{app}\tsf\{#Version}\avro_tsf_x64.dll"""; Flags: runhidden waituntilterminated; StatusMsg: "Registering the Bangla keyboard..."; Check: Is64BitInstallMode
Filename: "{syswow64}\regsvr32.exe"; Parameters: "/s ""{app}\tsf\{#Version}\avro_tsf_x86.dll"""; Flags: runhidden waituntilterminated 32bit; StatusMsg: "Registering the Bangla keyboard..."
; Add "Bangla - Avro Keyboard Revived" to the user's input methods.
Filename: "{app}\{#AppExe}"; Parameters: "--enable-ime"; Flags: runhidden waituntilterminated runasoriginaluser; Check: not IsUpdate
; Start the floating Bangla/English bar (it also starts at every sign-in).
Filename: "{app}\{#AppExe}"; Parameters: "--topbar"; Flags: nowait skipifsilent runasoriginaluser
; Open the welcome guide.
Filename: "{app}\{#AppExe}"; Description: "Open the welcome guide"; Flags: postinstall nowait skipifsilent runasoriginaluser

[Registry]
; The floating bar starts when anyone signs in (it closes itself at once
; for people who turned the bar, or starting with Windows, off).
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#AppName}"; ValueData: """{app}\{#AppExe}"" --topbar --at-sign-in"; Flags: uninsdeletevalue

[UninstallRun]
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /F /TN ""{#TaskName}"""; Flags: runhidden; RunOnceId: "DeleteTask"
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /F /TN ""{#TaskName} at startup"""; Flags: runhidden; RunOnceId: "DeleteTask2"
Filename: "{sys}\regsvr32.exe"; Parameters: "/u /s ""{app}\tsf\{#Version}\avro_tsf_x64.dll"""; Flags: runhidden; RunOnceId: "UnregX64"; Check: Is64BitInstallMode
Filename: "{syswow64}\regsvr32.exe"; Parameters: "/u /s ""{app}\tsf\{#Version}\avro_tsf_x86.dll"""; Flags: runhidden 32bit; RunOnceId: "UnregX86"

[InstallDelete]
Type: files; Name: "{app}\AvroKeyboardRevived.exe.old"

[UninstallDelete]
Type: files; Name: "{app}\AvroKeyboardRevived.exe.old"
Type: filesandordirs; Name: "{app}\tsf"
Type: filesandordirs; Name: "{app}\updates"

[Code]
function IsUpdate(): Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

{ Close the floating bar of this session so its program file can be
  replaced or removed. (Automatic updates run in the background, where
  this finds nothing: the bar then notices the new version and restarts
  by itself.) }
procedure CloseTopBar();
var
  Wnd: HWND;
  Tries: Integer;
begin
  Wnd := FindWindowByClassName('AvroRevivedTopBar');
  if Wnd = 0 then
    Exit;
  PostMessage(Wnd, $0010, 0, 0); { WM_CLOSE }
  Tries := 0;
  while (FindWindowByClassName('AvroRevivedTopBar') <> 0) and (Tries < 20) do
  begin
    Sleep(100);
    Tries := Tries + 1;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  CloseTopBar();
  Result := '';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    CloseTopBar();
end;

{ Silent update checks running as SYSTEM (no administrator prompt):
  daily at noon, and 15 minutes after the computer starts. The program
  itself verifies the update's signature before installing anything. }
procedure CreateUpdateTask();
var
  ResultCode: Integer;
  Cmd: String;
begin
  Cmd := '\"' + ExpandConstant('{app}\{#AppExe}') + '\" --check-updates --system';
  Exec(ExpandConstant('{sys}\schtasks.exe'),
    '/Create /F /TN "{#TaskName}" /SC DAILY /ST 12:00 /RU SYSTEM /RL HIGHEST /TR "' + Cmd + '"',
    '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{sys}\schtasks.exe'),
    '/Create /F /TN "{#TaskName} at startup" /SC ONSTART /DELAY 0015:00 /RU SYSTEM /RL HIGHEST /TR "' + Cmd + '"',
    '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

{ Remove input method folders of older versions that are no longer in use. }
procedure CleanOldVersions();
var
  FindRec: TFindRec;
  Base: String;
begin
  Base := ExpandConstant('{app}\tsf\');
  if FindFirst(Base + '*', FindRec) then
  begin
    try
      repeat
        if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY <> 0) and (FindRec.Name <> '.') and (FindRec.Name <> '..') and (FindRec.Name <> '{#Version}') then
          DelTree(Base + FindRec.Name, True, True, True);
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    CreateUpdateTask();
    CleanOldVersions();
    if not FileExists(ExpandConstant('{commonappdata}\{#AppName}\automatic-updates')) then
      SaveStringToFile(ExpandConstant('{commonappdata}\{#AppName}\automatic-updates'), 'on' + #13#10, False);
  end;
end;
