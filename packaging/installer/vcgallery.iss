; Per-user installer for vcGALLERY. Build with Inno Setup 6:
;   ISCC.exe /DVersion=1.0.1 packaging\installer\vcgallery.iss
; The release exe must already exist at target\release\vcgallery.exe.
; The output goes to dist\vcGALLERY-v<Version>-setup.exe.
;
; Open with / Default apps registration is not described here: the app does it
; itself (vcgallery.exe --register-open-with), so there is one copy of
; the registry layout, in crates/win/src/openwith.rs.

#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\..\target\release\vcgallery.exe"
#endif

[Setup]
; Never change this: it is how a newer installer finds and upgrades an older one.
AppId={{5BD2436B-AAD4-490D-BB56-F94C31886E27}
AppName=vcGALLERY
AppVersion={#Version}
AppVerName=vcGALLERY {#Version}
AppPublisher=Vibe Coded With Rust
AppPublisherURL=https://github.com/rorgoroth/vcgallery
AppSupportURL=https://github.com/rorgoroth/vcgallery/issues
AppUpdatesURL=https://github.com/rorgoroth/vcgallery/releases
VersionInfoVersion={#Version}
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\vcGALLERY
DisableDirPage=yes
DisableProgramGroupPage=yes
DefaultGroupName=vcGALLERY
UninstallDisplayIcon={app}\vcgallery.exe
UninstallDisplayName=vcGALLERY
SetupIconFile=..\..\assets\vcgallery.ico
OutputDir=..\..\dist
OutputBaseFilename=vcGALLERY-v{#Version}-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
; Close a running copy so files can be replaced (or removed on uninstall).
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion isreadme

[Icons]
Name: "{autoprograms}\vcGALLERY"; Filename: "{app}\vcgallery.exe"
Name: "{autodesktop}\vcGALLERY"; Filename: "{app}\vcgallery.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\vcgallery.exe"; Parameters: "--register-open-with"; Flags: runhidden waituntilterminated; StatusMsg: "Adding vcGALLERY to Open with..."
Filename: "{app}\vcgallery.exe"; Description: "Launch vcGALLERY"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\vcgallery.exe"; Parameters: "--unregister-open-with"; Flags: runhidden waituntilterminated; RunOnceId: "UnregisterOpenWith"
