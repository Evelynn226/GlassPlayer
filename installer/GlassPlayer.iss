#define Version "0.3.0"
#define Payload "..\target\installer\"
[Setup]
AppId={{4B6D1C2A-CAD3-438D-AB9B-91CBDBE66718}
AppName=GlassPlayer
AppPublisherURL=https://github.com/Evelynn226/GlassPlayer
AppUpdatesURL=https://github.com/Evelynn226/GlassPlayer/releases
AppVersion={#Version}
AppVerName=GlassPlayer {#Version}
VersionInfoVersion={#Version}.0
VersionInfoDescription=GlassPlayer 本地视频播放器
DefaultDirName={userpf}\GlassPlayer
DisableDirPage=no
DisableProgramGroupPage=yes
DisableWelcomePage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
SetupIconFile=..\assets\app.ico
UninstallDisplayIcon={app}\GlassPlayer.exe
OutputDir=..\dist
OutputBaseFilename=GlassPlayer-{#Version}-Setup-x64
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
AllowNetworkDrive=no
AllowUNCPath=no

[Languages]
Name: "zhcn"; MessagesFile: "ChineseSimplified.isl"

[Messages]
WelcomeLabel1=欢迎安装 GlassPlayer
WelcomeLabel2=此向导将为当前账户安装 GlassPlayer {#Version}。%n%n下一步可以选择安装路径。NVIDIA 插帧组件为可选下载，安装时无需联网。%n%n升级前请关闭播放器，播放记录和偏好设置将保留。
SelectDirDesc=选择 GlassPlayer 的安装位置
SelectDirBrowseLabel=输入安装路径或点击“浏览”选择文件夹。请使用当前账户可写的独立目录，方便稍后下载可选组件。

[Tasks]
Name: "desktopicon"; Description: "创建桌面快捷方式"; GroupDescription: "快捷方式"; Flags: unchecked

[Files]
Source: "{#Payload}GlassPlayer.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}GlassThumb.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}GlassVFG.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}libvapoursynth.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}libvapoursynthfilters.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}README.en.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}THIRD-PARTY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}assets\GlassPlayer.jpg"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "{#Payload}assets\app.png"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "{#Payload}docs\images\*.webp"; DestDir: "{app}\docs\images"; Flags: ignoreversion
Source: "{#Payload}licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{userprograms}\GlassPlayer"; Filename: "{app}\GlassPlayer.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\GlassPlayer"; Filename: "{app}\GlassPlayer.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\GlassPlayer.exe"; Parameters: "--register-player"; Flags: runhidden waituntilterminated
Filename: "{app}\GlassPlayer.exe"; Description: "启动 GlassPlayer"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\GlassPlayer.exe"; Parameters: "--uninstall-components"; Flags: runhidden waituntilterminated skipifdoesntexist; RunOnceId: "GlassPlayerComponents"

