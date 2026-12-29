; Per-user installer for vcGALLERY. Build with Inno Setup 6:
;   ISCC.exe /DVersion=1.0.4 packaging\installer\vcgallery.iss
; The release exe must already exist at target\release\vcgallery.exe.
; The output goes to dist\vcGALLERY-v<Version>-setup.exe.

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
; Tell Explorer to re-read file associations (the optional "viewer" task).
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked
Name: "viewer"; Description: "Register as an &image viewer (""Open with"" and Default apps)"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\vcGALLERY"; Filename: "{app}\vcgallery.exe"
Name: "{autodesktop}\vcGALLERY"; Filename: "{app}\vcgallery.exe"; Tasks: desktopicon

[Registry]
; Only with the "viewer" task, which is off by default. Windows does not let an
; installer make an app the default: this only offers it as a choice.
; The extensions are PHOTO_EXTS in crates/core/src/lib.rs.
Root: HKCU; Subkey: "Software\Classes\vcGALLERY.Photo"; ValueType: string; ValueName: ""; ValueData: "vcGALLERY Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\vcGALLERY.Photo\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\vcgallery.exe"",0"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\vcGALLERY.Photo\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\vcgallery.exe"" ""%1"""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "vcGALLERY"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\vcgallery.exe"",0"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\vcgallery.exe"" ""%1"""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY"; Flags: uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "vcGALLERY"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A vibe coded, simple and privacy focused alternative to the Windows Photos App"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "vcGALLERY"; ValueData: "Software\vcGALLERY\Capabilities"; Flags: uninsdeletevalue; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.jpg\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".jpg"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".jpg"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.jpeg\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".jpeg"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".jpeg"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.jfif\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".jfif"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".jfif"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.png\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".png"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".png"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.gif\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".gif"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".gif"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.bmp\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".bmp"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".bmp"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.webp\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".webp"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webp"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.heic\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".heic"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".heic"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.heif\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".heif"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".heif"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.avif\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".avif"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".avif"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.tif\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".tif"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".tif"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.tiff\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".tiff"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".tiff"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.jxr\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".jxr"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".jxr"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.jxl\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".jxl"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".jxl"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.dng\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".dng"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".dng"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.cr2\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".cr2"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".cr2"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.cr3\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".cr3"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".cr3"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.nef\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".nef"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".nef"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.arw\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".arw"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".arw"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.orf\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".orf"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".orf"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.rw2\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".rw2"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".rw2"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\.raf\OpenWithProgids"; ValueType: string; ValueName: "vcGALLERY.Photo"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty; Tasks: viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe\SupportedTypes"; ValueType: string; ValueName: ".raf"; ValueData: ""; Flags: uninsdeletekey; Tasks: viewer
Root: HKCU; Subkey: "Software\vcGALLERY\Capabilities\FileAssociations"; ValueType: string; ValueName: ".raf"; ValueData: "vcGALLERY.Photo"; Flags: uninsdeletekey; Tasks: viewer
; Unticked on a reinstall or upgrade: take an earlier registration away.
Root: HKCU; Subkey: "Software\Classes\vcGALLERY.Photo"; ValueType: none; Flags: deletekey dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\Applications\vcgallery.exe"; ValueType: none; Flags: deletekey dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\vcGALLERY"; ValueType: none; Flags: deletekey dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: none; ValueName: "vcGALLERY"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.jpg\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.jpeg\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.jfif\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.png\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.gif\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.bmp\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.webp\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.heic\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.heif\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.avif\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.tif\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.tiff\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.jxr\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.jxl\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.dng\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.cr2\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.cr3\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.nef\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.arw\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.orf\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.rw2\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer
Root: HKCU; Subkey: "Software\Classes\.raf\OpenWithProgids"; ValueType: none; ValueName: "vcGALLERY.Photo"; Flags: deletevalue dontcreatekey; Tasks: not viewer

[Run]
Filename: "{app}\vcgallery.exe"; Description: "Launch vcGALLERY"; Flags: nowait postinstall skipifsilent
