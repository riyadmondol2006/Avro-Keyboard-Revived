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
; Always Program Files: only administrators can change files there. The
; SYSTEM update task runs the program from this folder, so a folder that
; other users can write to would let them run anything as SYSTEM.
DisableDirPage=yes
; One click: "Install", then "Finish".
DisableReadyMemo=yes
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
VersionInfoVersion={#Version}
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} Setup

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
ReadyLabel1=This will install [name/ver] - easy Bangla typing for Windows 7, 8, 10 and 11.
FinishedLabel=[name] is installed.%n%nTo type Bangla, click the Bangla / English button on the small floating bar at the bottom right of the screen, or press F12.

[Files]
Source: "{#Dist}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion; Check: Is64BitInstallMode
Source: "{#Dist}\AvroKeyboardRevived-x86.exe"; DestDir: "{app}"; DestName: "{#AppExe}"; Flags: ignoreversion; Check: not Is64BitInstallMode
Source: "{#Dist}\avro_tsf_x64.dll"; DestDir: "{app}\tsf\{#Version}"; Flags: ignoreversion; Check: Is64BitInstallMode
Source: "{#Dist}\avro_tsf_x86.dll"; DestDir: "{app}\tsf\{#Version}"; Flags: ignoreversion
Source: "..\..\LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Dirs]
; Machine-wide update switch, changeable by the user from the settings app.
Name: "{commonappdata}\{#AppName}"; Permissions: users-modify

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; Comment: "Bangla keyboard settings, practice and help"

[Run]
; Register the input method for 64-bit and 32-bit programs.
; ({syswow64} is the normal system folder on 32-bit Windows.)
Filename: "{sys}\regsvr32.exe"; Parameters: "/s ""{app}\tsf\{#Version}\avro_tsf_x64.dll"""; Flags: runhidden waituntilterminated; StatusMsg: "Registering the Bangla keyboard..."; Check: Is64BitInstallMode
Filename: "{syswow64}\regsvr32.exe"; Parameters: "/s ""{app}\tsf\{#Version}\avro_tsf_x86.dll"""; Flags: runhidden waituntilterminated 32bit; StatusMsg: "Registering the Bangla keyboard..."
; Add "Bangla - Avro Keyboard Revived" to the user's input methods.
Filename: "{app}\{#AppExe}"; Parameters: "--enable-ime"; Flags: runhidden waituntilterminated runasoriginaluser; Check: not IsUpdate
; Start the floating Bangla/English bar (it also starts at every sign-in).
Filename: "{app}\{#AppExe}"; Parameters: "--topbar"; Flags: nowait skipifsilent runasoriginaluser
; An update started from the settings window runs silently (so the entry
; above is skipped) and closed the bar: start it again.
Filename: "{app}\{#AppExe}"; Parameters: "--topbar"; Flags: nowait runasoriginaluser; Check: IsRelaunch
; Open the welcome guide.
Filename: "{app}\{#AppExe}"; Description: "Open the welcome guide"; Flags: postinstall nowait skipifsilent runasoriginaluser

[Registry]
; The floating bar starts when anyone signs in (it closes itself at once
; for people who turned the bar, or starting with Windows, off).
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#AppName}"; ValueData: """{app}\{#AppExe}"" --topbar --at-sign-in"; Flags: uninsdeletevalue

[UninstallRun]
; First, while the program is still there: take "Bangla - Avro Keyboard
; Revived" out of the user's keyboard list.
Filename: "{app}\{#AppExe}"; Parameters: "--disable-ime"; Flags: runhidden skipifdoesntexist; RunOnceId: "DisableIme"
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /F /TN ""{#TaskName}"""; Flags: runhidden; RunOnceId: "DeleteTask"
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /F /TN ""{#TaskName} at startup"""; Flags: runhidden; RunOnceId: "DeleteTask2"
Filename: "{sys}\regsvr32.exe"; Parameters: "/u /s ""{app}\tsf\{#Version}\avro_tsf_x64.dll"""; Flags: runhidden; RunOnceId: "UnregX64"; Check: Is64BitInstallMode
Filename: "{syswow64}\regsvr32.exe"; Parameters: "/u /s ""{app}\tsf\{#Version}\avro_tsf_x86.dll"""; Flags: runhidden 32bit; RunOnceId: "UnregX86"

[UninstallDelete]
Type: files; Name: "{app}\AvroKeyboardRevived.exe.old"
Type: filesandordirs; Name: "{app}\tsf"
Type: filesandordirs; Name: "{app}\updates"

[Code]
function IsUpdate(): Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

{ /RELAUNCH=1: start the floating bar after a silent update. }
function IsRelaunch(): Boolean;
begin
  Result := ExpandConstant('{param:RELAUNCH|0}') = '1';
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

{ Text for the task XML file using only ASCII characters (anything else
  becomes a character reference), so the file's encoding cannot be misread. }
function XmlText(const S: String): String;
var
  I, C: Integer;
begin
  Result := '';
  I := 1;
  while I <= Length(S) do
  begin
    C := Ord(S[I]);
    if (C >= $D800) and (C <= $DBFF) and (I < Length(S)) then
    begin
      { A character outside the Basic Multilingual Plane (two UTF-16 units). }
      C := $10000 + (C - $D800) * $400 + (Ord(S[I + 1]) - $DC00);
      I := I + 1;
    end;
    if C = Ord('&') then
      Result := Result + '&amp;'
    else if C = Ord('<') then
      Result := Result + '&lt;'
    else if C = Ord('>') then
      Result := Result + '&gt;'
    else if (C < 32) or (C > 126) then
      Result := Result + '&#' + IntToStr(C) + ';'
    else
      Result := Result + Chr(C);
    I := I + 1;
  end;
end;

{ A Task Scheduler 1.2 task (Windows 7 and later) that runs the update
  check as SYSTEM. Unlike "schtasks /SC ...", this can say: also run on
  battery power (most home computers are laptops), and run as soon as
  possible when the computer was off at the planned time. }
function UpdateTaskXml(const Trigger: String): String;
begin
  Result :=
    '<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">' + #13#10 +
    '  <RegistrationInfo>' + #13#10 +
    '    <Description>Checks for signed updates of {#AppName} and installs them.</Description>' + #13#10 +
    '  </RegistrationInfo>' + #13#10 +
    '  <Triggers>' + #13#10 + Trigger + '  </Triggers>' + #13#10 +
    '  <Principals>' + #13#10 +
    '    <Principal id="Author">' + #13#10 +
    '      <UserId>S-1-5-18</UserId>' + #13#10 +
    '      <RunLevel>HighestAvailable</RunLevel>' + #13#10 +
    '    </Principal>' + #13#10 +
    '  </Principals>' + #13#10 +
    '  <Settings>' + #13#10 +
    '    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>' + #13#10 +
    '    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>' + #13#10 +
    '    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>' + #13#10 +
    '    <StartWhenAvailable>true</StartWhenAvailable>' + #13#10 +
    '    <ExecutionTimeLimit>PT1H</ExecutionTimeLimit>' + #13#10 +
    '  </Settings>' + #13#10 +
    '  <Actions Context="Author">' + #13#10 +
    '    <Exec>' + #13#10 +
    '      <Command>' + XmlText(ExpandConstant('{app}\{#AppExe}')) + '</Command>' + #13#10 +
    '      <Arguments>--check-updates --system</Arguments>' + #13#10 +
    '    </Exec>' + #13#10 +
    '  </Actions>' + #13#10 +
    '</Task>' + #13#10;
end;

function CreateTaskFromXml(const Name, Xml: String): Boolean;
var
  XmlFile: String;
  ResultCode: Integer;
begin
  Result := False;
  XmlFile := ExpandConstant('{tmp}\update-task.xml');
  if SaveStringToFile(XmlFile, Xml, False) then
  begin
    if Exec(ExpandConstant('{sys}\schtasks.exe'),
      '/Create /F /TN "' + Name + '" /RU SYSTEM /XML "' + XmlFile + '"',
      '', SW_HIDE, ewWaitUntilTerminated, ResultCode) then
      Result := ResultCode = 0;
    DeleteFile(XmlFile);
  end;
  if not Result then
    Log('Could not create the task "' + Name + '" from XML');
end;

{ Silent update checks running as SYSTEM (no administrator prompt): daily
  around noon (at a random time within two hours, so not every computer
  asks GitHub at once), and 15 minutes after the computer starts. The
  program itself verifies the update's signature before installing
  anything. }
procedure CreateUpdateTask();
var
  ResultCode: Integer;
  Cmd: String;
begin
  Cmd := '\"' + ExpandConstant('{app}\{#AppExe}') + '\" --check-updates --system';
  if not CreateTaskFromXml('{#TaskName}', UpdateTaskXml(
    '    <CalendarTrigger>' + #13#10 +
    '      <StartBoundary>2025-01-01T12:00:00</StartBoundary>' + #13#10 +
    '      <Enabled>true</Enabled>' + #13#10 +
    '      <RandomDelay>PT2H</RandomDelay>' + #13#10 +
    '      <ScheduleByDay>' + #13#10 +
    '        <DaysInterval>1</DaysInterval>' + #13#10 +
    '      </ScheduleByDay>' + #13#10 +
    '    </CalendarTrigger>' + #13#10)) then
    { Fall back to the basic task, so updates keep working. }
    Exec(ExpandConstant('{sys}\schtasks.exe'),
      '/Create /F /TN "{#TaskName}" /SC DAILY /ST 12:00 /RU SYSTEM /RL HIGHEST /TR "' + Cmd + '"',
      '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  if not CreateTaskFromXml('{#TaskName} at startup', UpdateTaskXml(
    '    <BootTrigger>' + #13#10 +
    '      <Enabled>true</Enabled>' + #13#10 +
    '      <Delay>PT15M</Delay>' + #13#10 +
    '    </BootTrigger>' + #13#10)) then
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

{ An automatic update moves the running program aside
  (AvroKeyboardRevived.exe.old) before it starts this installer. If the
  installation was cancelled or failed, put it back: the scheduled tasks
  and the sign-in entry need it. }
procedure DeinitializeSetup();
var
  App: String;
begin
  try
    App := ExpandConstant('{app}');
  except
    { Setup ended before the installation folder was known. }
    Exit;
  end;
  if (not FileExists(App + '\{#AppExe}')) and FileExists(App + '\{#AppExe}.old') then
    RenameFile(App + '\{#AppExe}.old', App + '\{#AppExe}');
end;
