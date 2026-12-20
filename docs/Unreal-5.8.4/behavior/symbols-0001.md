# Записи 1–1000

[По модулям](README.md) · [Следующий том](symbols-0002.md)

<a id="sym-1"></a>

## ACLPlugin_Android

Platforms/Android/Plugins/Animation/ACLPlugin/Source/ACLPlugin/ACLPlugin_Android.Build.cs, строка 9 · method

```
ACLPlugin_Android(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–13

```
12 Вызывает PrivateDefinitions.Add("UE_RTM_NO_BIT_CAST")
```

<a id="sym-2"></a>

## RigLogicLib_Android

Platforms/Android/Plugins/Animation/RigLogic/Source/RigLogicLib/RigLogicLib_Android.Build.cs, строка 6 · method

```
RigLogicLib_Android(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–11

```
8 Вызывает PrivateDefinitions.Add("RL_AUTODETECT_SSE")
9 Вызывает PrivateDefinitions.Add("RL_AUTODETECT_NEON")
10 Вызывает PrivateDefinitions.Add("RL_AUTODETECT_HALF_FLOATS")
```

<a id="sym-3"></a>

## RigLogicLib_IOS

Platforms/IOS/Plugins/Animation/RigLogic/Source/RigLogicLib/RigLogicLib_IOS.Build.cs, строка 6 · method

```
RigLogicLib_IOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–10

```
8 Вызывает PrivateDefinitions.Add("RL_AUTODETECT_NEON")
9 Вызывает PrivateDefinitions.Add("RL_AUTODETECT_HALF_FLOATS")
```

<a id="sym-4"></a>

## OodleNetworkHandlerComponent_VisionOS

Platforms/VisionOS/Plugins/Compression/OodleNetwork/Source/OodleNetworkHandlerComponent_VisionOS.Build.cs, строка 12 · method

```
OodleNetworkHandlerComponent_VisionOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-5"></a>

## AudioCapture_VisionOS

Platforms/VisionOS/Plugins/Runtime/AudioCapture/Source/AudioCapture_VisionOS.Build.cs, строка 7 · method

```
AudioCapture_VisionOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–13

```
9 Если Target.Platform == UnrealTargetPlatform.VisionOS
11   Вызывает PrivateDependencyModuleNames.Add("AudioCaptureAudioUnit")
```

<a id="sym-6"></a>

## OXRVisionOS

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/OXRVisionOS.Build.cs, строка 10 · method

```
OXRVisionOS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–28

```
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "MetalRHI", "OpenXR", "OpenXRHMD", "OXRVisionOSSettings", })
25 Вызывает PublicWeakFrameworks.Add("Metal")
26 Вызывает PublicWeakFrameworks.Add("ARKit")
27 Вызывает PrivateIncludePathModuleNames.Add("OpenXRHMD")
```

<a id="sym-7"></a>

## OXRVisionOSSettings

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOSSettings/OXRVisionOSSettings.build.cs, строка 8 · method

```
OXRVisionOSSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
18 Вызывает PublicDependencyModuleNames.Add("DeveloperSettings")
21 Вызывает PrivateIncludePathModuleNames.Add("Settings")
```

<a id="sym-8"></a>

## VisionOSPlatformEditor

Platforms/VisionOS/Source/Developer/VisionOSPlatformEditor/VisionOSPlatformEditor.Build.cs, строка 7 · method

```
VisionOSPlatformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в BinariesSubFolder значение "VisionOS"
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "PropertyEditor", "SlateCore", "VisionOSRuntimeSettings", } )
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
29 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "GameProjectGeneration", } )
```

<a id="sym-9"></a>

## VisionOSTargetPlatform

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatform/VisionOSTargetPlatform.Build.cs, строка 7 · method

```
VisionOSTargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в BinariesSubFolder значение "IOS"
10 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.VisionOS)
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "TargetPlatform", "DesktopPlatform", } )
```

<a id="sym-10"></a>

## VisionOSTargetPlatformControls

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatformControls/VisionOSTargetPlatformControls.Build.cs, строка 7 · method

```
VisionOSTargetPlatformControls(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в BinariesSubFolder значение "IOS"
12 Записывает в ShortName значение "VisionOSTPCon"
13 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.VisionOS)
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "LaunchDaemonMessages", "IOSTargetPlatformControls", "Projects" } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "TargetDeviceServices", } )
35 Если Target.bCompileAgainstEngine
37   Вызывает PrivateDependencyModuleNames.Add("Engine")
40 Вызывает PrivateIncludePaths.AddRange( new string[] { "Developer/IOS/IOSTargetPlatformControls/Private" } )
```

<a id="sym-11"></a>

## VisionOSTargetPlatformSettings

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatformSettings/VisionOSTargetPlatformSettings.Build.cs, строка 7 · method

```
VisionOSTargetPlatformSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в BinariesSubFolder значение "IOS"
12 Записывает в ShortName значение "VisionOSTPSet"
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "IOSTargetPlatformSettings", } )
25 Если Target.bCompileAgainstEngine
27   Вызывает PrivateDependencyModuleNames.Add("Engine")
30 Вызывает PrivateIncludePaths.AddRange( new string[] { "Developer/IOS/IOSTargetPlatformSettings/Private" } )
```

<a id="sym-12"></a>

## MakefileTargetPlatform_VisionOS

Platforms/VisionOS/Source/Programs/AutomationTool/Scripts/BuildCMakeLib_VisionOS.Automation.cs, строка 19 · method

```
MakefileTargetPlatform_VisionOS(string Architecture)
```

Границы Ctags · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-13"></a>

## NinjaBuildTargetPlatform_VisionOS

Platforms/VisionOS/Source/Programs/AutomationTool/Scripts/BuildCMakeLib_VisionOS.Automation.cs, строка 32 · method

```
NinjaBuildTargetPlatform_VisionOS(string Architecture)
```

Границы Ctags · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-14"></a>

## VisionOSPlatform

Platforms/VisionOS/Source/Programs/AutomationTool/VisionOSPlatform.Automation.cs, строка 14 · method

```
VisionOSPlatform()
```

Границы Ctags · строки 14–18

```
17 Записывает в TargetIniPlatformType значение UnrealTargetPlatform.IOS
```

<a id="sym-15"></a>

## PrepForUATPackageOrDeploy

Platforms/VisionOS/Source/Programs/AutomationTool/VisionOSPlatform.Automation.cs, строка 20 · method

```
PrepForUATPackageOrDeploy(UnrealTargetConfiguration Config, FileReference ProjectFile, string InProjectName, DirectoryReference InProjectDirectory, FileReference Executable, DirectoryReference InEngineDir, bool bForDistribution, string CookFlavor, bool bIsDataDeploy, bool bCreateStubIPA, bool bIsUEGame)
```

AST · строки 20–33

```
22 Объявляет — string TargetName = Path.GetFileNameWithoutExtension(Executable.FullName).Split("-".ToCharArray())[0];
23 Объявляет — FileReference TargetReceiptFileName;
24 Если bIsUEGame
26   Записывает в TargetReceiptFileName значение TargetReceipt.GetDefaultPath(InEngineDir, "UnrealGame", UnrealTargetPlatform.VisionOS, Config, null)
29 Иначе
30   Записывает в TargetReceiptFileName значение TargetReceipt.GetDefaultPath(InProjectDirectory, TargetName, UnrealTargetPlatform.VisionOS, Config, null)
32 Возвращает VisionOSExports.PrepForUATPackageOrDeploy(Config, ProjectFile, InProjectName, InProjectDirectory, Executable, InEngineDir, bForDistribution, CookFlavor, bIsDataDeploy, bCreateStubIPA, TargetReceiptFileName, Log.Logger)
```

<a id="sym-16"></a>

## DeployGeneratePList

Platforms/VisionOS/Source/Programs/AutomationTool/VisionOSPlatform.Automation.cs, строка 35 · method

```
DeployGeneratePList(FileReference ProjectFile, UnrealTargetConfiguration Config, DirectoryReference ProjectDirectory, bool bIsUEGame, string GameName, bool bIsClient, string ProjectName, DirectoryReference InEngineDir, DirectoryReference AppDirectory, TargetReceipt Receipt)
```

AST · строки 35–38

```
37 Возвращает VisionOSExports.GeneratePList(ProjectFile, Config, ProjectDirectory, bIsUEGame, GameName, bIsClient, ProjectName, InEngineDir, AppDirectory, Receipt, Log.Logger)
```

<a id="sym-17"></a>

## GetCookPlatform

Platforms/VisionOS/Source/Programs/AutomationTool/VisionOSPlatform.Automation.cs, строка 40 · method

```
GetCookPlatform(bool bDedicatedServer, bool bIsClientOnly)
```

AST · строки 40–43

```
42 Возвращает bIsClientOnly ? "VisionOSClient" : "VisionOS"
```

<a id="sym-18"></a>

## GetFilesToDeployOrStage

Platforms/VisionOS/Source/Programs/AutomationTool/VisionOSPlatform.Automation.cs, строка 45 · method

```
GetFilesToDeployOrStage(ProjectParams Params, DeploymentContext SC)
```

AST · строки 45–160

```
51 Объявляет — FileReference SourcePath = FileReference.Combine(SC.LocalRoot, "Engine", "Binaries", "VisionOS", "AssetCatalog", "Assets.car");
52 Если FileReference.Exists(SourcePath)
54   Вызывает SC.StageFile(StagedFileType.SystemNonUFS, SourcePath, new StagedFileReference("Assets.car"))
60 Объявляет — DirectoryReference SourcePath = DirectoryReference.Combine((SC.IsCodeBasedProject ? SC.ProjectRoot : SC.EngineRoot), "Intermediate", "VisionOS", "FrameworkAssets");
61 Если DirectoryReference.Exists(SourcePath)
63   Вызывает SC.StageFiles(StagedFileType.SystemNonUFS, SourcePath, StageFilesSearch.AllDirectories, StagedDirectoryReference.Root)
69 Объявляет — FileReference SourcePath = FileReference.Combine(SC.ProjectRoot, "Binaries", "VisionOS", "AssetCatalog", "Assets.car");
70 Если FileReference.Exists(SourcePath)
72   Вызывает SC.StageFile(StagedFileType.SystemNonUFS, SourcePath, new StagedFileReference("Assets.car"))
77 Если GetCodeSignDesirability(Params)
80   Объявляет — string TargetName = SC.StageExecutables[0].Split("-".ToCharArray())[0];
81   Объявляет — DirectoryReference SourcePath = DirectoryReference.Combine((SC.IsCodeBasedProject ? SC.ProjectRoot : SC.EngineRoot), "Intermediate", "VisionOS");
82   Объявляет — FileReference TargetPListFile = FileReference.Combine(SourcePath, (SC.IsCodeBasedProject ? TargetName : "UnrealGame") + "-Info.plist");
86   Вызывает Console.WriteLine("CookPlat {0}, this {1}", GetCookPlatform(false, false), ToString())
87   Если !SC.IsCodeBasedProject
89     Вызывает UnrealBuildTool.PlatformExports.SetRemoteIniPath(SC.ProjectRoot.FullName)
92   Если SC.StageTargetConfigurations.Count != 1
94     Выбрасывает исключение — throw new AutomationException("iOS is currently only able to package one target configuration at a time, but StageTargetConfigurations contained {0} configurations", SC.StageTargetConfigurations.Count);
97   Объявляет — var TargetConfiguration = SC.StageTargetConfigurations[0];
99   Вызывает DeployGeneratePList( SC.RawProjectPath, TargetConfiguration, (SC.IsCodeBasedProject ? SC.ProjectRoot : SC.EngineRoot), !SC.IsCodeBasedProject, (SC.IsCodeBasedProject ? TargetName : "UnrealGame"), Params.Client, SC.ShortProjectName, SC.EngineRoot, DirectoryReference.Combine((SC.IsCodeBasedProject ? SC.ProjectRoot : SC.EngineRoot), "Binaries", "VisionOS", "Payload", (SC.IsCodeBasedProject ? SC.ShortProjectName : "UnrealGame") + ".app"), SC.StageTargets[0].Receipt)
119   Объявляет — ConfigHierarchy PlatformGameConfig;
120   Объявляет — bool bIncludeSymbols = false;
121   Если Params.EngineConfigs.TryGetValue(SC.StageTargetPlatform.PlatformType, out PlatformGameConfig)
123     Вызывает PlatformGameConfig.GetBool("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "bGenerateCrashReportSymbols", out bIncludeSymbols)
125   Если bIncludeSymbols
127     Объявляет — FileReference SymbolFileName = FileReference.Combine((SC.IsCodeBasedProject ? SC.ProjectRoot : SC.EngineRoot), "Binaries", "VisionOS", SC.StageExecutables[0] + ".udebugsymbols");
128     Если FileReference.Exists(SymbolFileName)
130       Вызывает SC.StageFile(StagedFileType.NonUFS, SymbolFileName, new StagedFileReference((Params.ShortProjectName + ".udebugsymbols").ToLowerInvariant()))
134   Вызывает SC.StageFile(StagedFileType.SystemNonUFS, TargetPListFile, new StagedFileReference("Info.plist"))
140 Вызывает StageMovieFiles(DirectoryReference.Combine(SC.EngineRoot, "Content", "Movies"), SC)
141 Вызывает StageMovieFiles(DirectoryReference.Combine(SC.ProjectRoot, "Content", "Movies"), SC)
146 Объявляет — DirectoryReference CookOutputDir;
147 Если !String.IsNullOrEmpty(Params.CookOutputDir)
149   Записывает в CookOutputDir значение DirectoryReference.Combine(new DirectoryReference(Params.CookOutputDir), SC.CookPlatform)
151 Иначе
151   Если Params.CookInEditor
153     Записывает в CookOutputDir значение DirectoryReference.Combine(SC.ProjectRoot, "Saved", "EditorCooked", SC.CookPlatform)
156   Иначе
157     Записывает в CookOutputDir значение DirectoryReference.Combine(SC.ProjectRoot, "Saved", "Cooked", SC.CookPlatform)
```

<a id="sym-19"></a>

## base

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEBuildVisionOS.cs, строка 15 · method

```
base(ProjectFile, UnrealTargetPlatform.VisionOS, Bundle)
```

Границы Ctags · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-20"></a>

## VisionOSPlatform

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEBuildVisionOS.cs, строка 25 · method

```
VisionOSPlatform(UEBuildPlatformSDK InSDK, ILogger Logger)
```

Границы Ctags · строки 25–28

```
27 Пустое тело функции.
```

<a id="sym-21"></a>

## ValidateTarget

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEBuildVisionOS.cs, строка 30 · method

```
ValidateTarget(TargetRules Target)
```

AST · строки 30–41

```
32 Вызывает base.ValidateTarget(Target)
35 Если Target.GlobalDefinitions.Contains("HAS_METAL=0")
37   Вызывает Target.GlobalDefinitions.Remove("HAS_METAL=0")
38   Вызывает Target.GlobalDefinitions.Add("HAS_METAL=1")
39   Вызывает Target.ExtraModuleNames.Add("MetalRHI")
```

<a id="sym-22"></a>

## ModifyModuleRulesForOtherPlatform

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEBuildVisionOS.cs, строка 53 · method

```
ModifyModuleRulesForOtherPlatform(string ModuleName, ModuleRules Rules, ReadOnlyTargetRules Target)
```

AST · строки 53–86

```
55 Вызывает base.ModifyModuleRulesForOtherPlatform(ModuleName, Rules, Target)
57 Объявляет — bool bIsPlatformAvailableForTarget = UEBuildPlatform.IsPlatformAvailableForTarget(Platform, Target, bIgnoreSDKCheck: true);
58 Объявляет — bool bIsPlatformAvailableForTargetWithSDK = UEBuildPlatform.IsPlatformAvailableForTarget(Platform, Target);
60 Если !bIsPlatformAvailableForTarget
62   Завершает вызов без значения
65 Если !Target.bBuildRequiresCookedData
67   Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Win64
69     Если (ModuleName == "Engine" && Target.bBuildDeveloperTools) || (ModuleName == "TargetPlatform" && Target.bForceBuildTargetPlatforms)
72       Вызывает Rules.DynamicallyLoadedModuleNames.Add("VisionOSTargetPlatformSettings")
73       Если bIsPlatformAvailableForTargetWithSDK
75         Вызывает Rules.DynamicallyLoadedModuleNames.Add("VisionOSTargetPlatform")
76         Вызывает Rules.DynamicallyLoadedModuleNames.Add("VisionOSTargetPlatformControls")
82 Если ModuleName == "UnrealEd" && bIsPlatformAvailableForTargetWithSDK
84   Вызывает Rules.DynamicallyLoadedModuleNames.Add("VisionOSPlatformEditor")
```

<a id="sym-23"></a>

## SetUpEnvironment

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEBuildVisionOS.cs, строка 94 · method

```
SetUpEnvironment(ReadOnlyTargetRules Target, CppCompileEnvironment CompileEnvironment, LinkEnvironment LinkEnvironment)
```

AST · строки 94–111

```
96 Вызывает base.SetUpEnvironment(Target, CompileEnvironment, LinkEnvironment)
97 Вызывает CompileEnvironment.Definitions.Add("PLATFORM_VISIONOS=1")
98 Вызывает CompileEnvironment.Definitions.Add("UE_PLATFORM_VISIONOS=1")
100 Если SDKVersionFloat < 2.0
102   Вызывает CompileEnvironment.Definitions.Add("VISIONOS_MAJOR_VERSION=1")
105 Иначе
106   Вызывает CompileEnvironment.Definitions.Add("VISIONOS_MAJOR_VERSION=2")
110 Вызывает CompileEnvironment.Definitions.Add("OVERRIDE_PLATFORM_HEADER_NAME=IOS")
```

<a id="sym-24"></a>

## CreateToolChain

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEBuildVisionOS.cs, строка 118 · method

```
CreateToolChain(ReadOnlyTargetRules Target)
```

AST · строки 118–124

```
120 Объявляет — VisionOSProjectSettings ProjectSettings = ((VisionOSPlatform)UEBuildPlatform.GetBuildPlatform(UnrealTargetPlatform.VisionOS)).ReadProjectSettings(Target.ProjectFile);
121 Объявляет — VisionOSToolChain NewToolChain = new VisionOSToolChain(Target, ProjectSettings, Logger);
122 Записывает в SDKVersionFloat значение NewToolChain.SDKVersionFloat
123 Возвращает NewToolChain
```

<a id="sym-25"></a>

## Deploy

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEBuildVisionOS.cs, строка 126 · method

```
Deploy(TargetReceipt Receipt)
```

AST · строки 126–129

```
128 Вызывает new UEDeployVisionOS(Logger).PrepTargetForDeployment(Receipt)
```

<a id="sym-26"></a>

## RegisterBuildPlatforms

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEBuildVisionOS.cs, строка 139 · method

```
RegisterBuildPlatforms(ILogger Logger)
```

AST · строки 139–147

```
141 Объявляет — ApplePlatformSDK SDK = new(Logger);
144 Вызывает UEBuildPlatform.RegisterBuildPlatform(new VisionOSPlatform(SDK, Logger), Logger)
145 Вызывает UEBuildPlatform.RegisterPlatformWithGroup(UnrealTargetPlatform.VisionOS, UnrealPlatformGroup.Apple)
146 Вызывает UEBuildPlatform.RegisterPlatformWithGroup(UnrealTargetPlatform.VisionOS, UnrealPlatformGroup.IOS)
```

<a id="sym-27"></a>

## UEDeployVisionOS

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEDeployVisionOS.cs, строка 16 · method

```
UEDeployVisionOS(ILogger InLogger)
```

Границы Ctags · строки 16–19

```
18 Пустое тело функции.
```

<a id="sym-28"></a>

## GetTargetPlatformName

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEDeployVisionOS.cs, строка 21 · method

```
GetTargetPlatformName()
```

AST · строки 21–24

```
23 Возвращает "VisionOS"
```

<a id="sym-29"></a>

## GenerateVisionOSPList

Platforms/VisionOS/Source/Programs/UnrealBuildTool/UEDeployVisionOS.cs, строка 26 · method

```
GenerateVisionOSPList(string ProjectDirectory, bool bIsUnrealGame, string GameName, bool bIsClient, string ProjectName, string InEngineDir, string AppDirectory, UnrealPluginLanguage? UPL, string? BundleID)
```

AST · строки 26–191

```
31 Объявляет — string BuildDirectory = ProjectDirectory + "/Build/VisionOS";
32 Объявляет — bool bSkipDefaultPNGs = false;
33 Объявляет — string IntermediateDirectory = (bIsUnrealGame ? InEngineDir : ProjectDirectory) + "/Intermediate/VisionOS";
34 Объявляет — string PListFile = IntermediateDirectory + "/" + GameName + "-Info.plist";
36 Записывает в VersionUtilities.BuildDirectory значение BuildDirectory
37 Записывает в VersionUtilities.GameName значение GameName
40 Объявляет — string OldPListData = File.Exists(PListFile) ? File.ReadAllText(PListFile) : "";
45 Объявляет — DirectoryReference? DirRef = bIsUnrealGame ? (!String.IsNullOrEmpty(UnrealBuildTool.GetRemoteIniPath()) ? new DirectoryReference(UnrealBuildTool.GetRemoteIniPath()!) : null) : new DirectoryReference(ProjectDirectory);
46 Объявляет — ConfigHierarchy Ini = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, DirRef, UnrealTargetPlatform.IOS);
49 Вызывает Ini.GetString("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "BundleDisplayName", out string BundleDisplayName)
52 Вызывает Ini.GetString("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "BundleIdentifier", out string BundleIdentifier)
53 Если !String.IsNullOrEmpty(BundleID)
55   Записывает в BundleIdentifier значение BundleID
59 Вызывает Ini.GetString("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "BundleName", out string BundleName)
62 Вызывает Ini.GetString("/Script/IOSRuntimeSettings.IOSRuntimeSettings", "VersionInfo", out string BundleShortVersion)
65 Объявляет — string RequiredCaps = "\t\t<string>arm64</string>\n";
75 Объявляет — StringBuilder Text = new();
76 Вызывает Text.AppendLine("<?xml version=\"1.0\" encoding=\"UTF-8\"?>")
77 Вызывает Text.AppendLine("<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">")
78 Вызывает Text.AppendLine("<plist version=\"1.0\">")
79 Вызывает Text.AppendLine("<dict>")
80 Вызывает Text.AppendLine("\t<key>CFBundleDevelopmentRegion</key>")
81 Вызывает Text.AppendLine("\t<string>en</string>")
82 Вызывает Text.AppendLine("\t<key>CFBundleDisplayName</key>")
83 Вызывает Text.AppendLine(String.Format("\t<string>{0}</string>", EncodeBundleName(BundleDisplayName, ProjectName)))
84 Вызывает Text.AppendLine("\t<key>CFBundleExecutable</key>")
85 Объявляет — string BundleExecutable = bIsUnrealGame ? (bIsClient ? "UnrealClient" : "UnrealGame") : (bIsClient ? GameName + "Client" : GameName);
88 Вызывает Text.AppendLine(String.Format("\t<string>{0}</string>", BundleExecutable))
89 Вызывает Text.AppendLine("\t<key>CFBundleIdentifier</key>")
90 Объявляет — string SanitizedBundleIdentifier = BundleIdentifier .Replace("[PROJECT_NAME]", ProjectName, StringComparison.Ordinal) .Replace("_", "", StringComparison.Ordinal);
93 Вызывает Text.AppendLine($"\t<string>{SanitizedBundleIdentifier}</string>")
94 Вызывает Text.AppendLine("\t<key>CFBundleInfoDictionaryVersion</key>")
95 Вызывает Text.AppendLine("\t<string>6.0</string>")
96 Вызывает Text.AppendLine("\t<key>CFBundleName</key>")
97 Вызывает Text.AppendLine(String.Format("\t<string>{0}</string>", EncodeBundleName(BundleName, ProjectName)))
98 Вызывает Text.AppendLine("\t<key>CFBundlePackageType</key>")
99 Вызывает Text.AppendLine("\t<string>APPL</string>")
100 Вызывает Text.AppendLine("\t<key>CFBundleSignature</key>")
101 Вызывает Text.AppendLine("\t<string>????</string>")
102 Вызывает Text.AppendLine("\t<key>CFBundleVersion</key>")
103 Вызывает Text.AppendLine(String.Format("\t<string>{0}</string>", VersionUtilities.UpdateBundleVersion(OldPListData)))
104 Вызывает Text.AppendLine("\t<key>CFBundleShortVersionString</key>")
105 Вызывает Text.AppendLine(String.Format("\t<string>{0}</string>", BundleShortVersion))
106 Вызывает Text.AppendLine("\t<key>LSRequiresIPhoneOS</key>")
107 Вызывает Text.AppendLine("\t<true/>")
108 Вызывает Text.AppendLine("\t<key>UIRequiredDeviceCapabilities</key>")
109 Вызывает Text.AppendLine("\t<array>")
110 Перебор — foreach (string Line in RequiredCaps.Split("\r\n".ToCharArray()))
112   Если !String.IsNullOrWhiteSpace(Line)
114     Вызывает Text.AppendLine(Line)
117 Вызывает Text.AppendLine("\t</array>")
119 Вызывает Text.AppendLine("\t<key>TVTopShelfImage</key>")
120 Вызывает Text.AppendLine("\t<dict>")
121 Вызывает Text.AppendLine("\t\t<key>TVTopShelfPrimaryImageWide</key>")
122 Вызывает Text.AppendLine("\t\t<string>Top Shelf Image Wide</string>")
123 Вызывает Text.AppendLine("\t</dict>")
124 Вызывает Text.AppendLine("\t<key>CFBundleIcons</key>")
125 Вызывает Text.AppendLine("\t<dict>")
126 Вызывает Text.AppendLine("\t\t<key>CFBundlePrimaryIcon</key>")
127 Вызывает Text.AppendLine("\t\t<string>App Icon</string>")
128 Вызывает Text.AppendLine("\t</dict>")
129 Вызывает Text.AppendLine("\t<key>UILaunchStoryboardName</key>")
130 Вызывает Text.AppendLine("\t<string>LaunchScreen</string>")
133 Если !String.IsNullOrEmpty(OldPListData)
135   Объявляет — int index = OldPListData.IndexOf("ICloudContainerIdentifier", StringComparison.Ordinal);
136   Если index > 0
138     Записывает в index значение OldPListData.IndexOf("<string>", index, StringComparison.Ordinal) + 8
139     Объявляет — int length = OldPListData.IndexOf("</string>", index, StringComparison.Ordinal) - index;
140     Объявляет — string ICloudContainerIdentifier = OldPListData.Substring(index, length);
141     Вызывает Text.AppendLine("\t<key>ICloudContainerIdentifier</key>")
142     Вызывает Text.AppendLine(String.Format("\t<string>{0}</string>", ICloudContainerIdentifier))
146 Вызывает Text.AppendLine("</dict>")
147 Вызывает Text.AppendLine("</plist>")
150 Если !Directory.Exists(IntermediateDirectory)
152   Вызывает Directory.CreateDirectory(IntermediateDirectory)
155 Если UPL != null
158   Объявляет — XDocument XDoc;
159   Защищённый блок — try
161     Записывает в XDoc значение XDocument.Parse(Text.ToString())
163     Обработчик исключения — catch (Exception e)
165       Выбрасывает исключение — throw new BuildException("plist is invalid {0}\n{1}", e, Text.ToString());
168   Записывает в XDoc.DocumentType!.InternalSubset значение ""
169   Вызывает UPL.ProcessPluginNode("None", "iosPListUpdates", "", ref XDoc)
170   Объявляет — string result = XDoc.Declaration?.ToString() + "\n" + XDoc.ToString().Replace( "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\"[]>", "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">", StringComparison.Ordinal);
174   Вызывает File.WriteAllText(PListFile, result)
177 Иначе
178   Вызывает File.WriteAllText(PListFile, Text.ToString())
181 Если BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Mac
183   Если !Directory.Exists(AppDirectory)
185     Вызывает Directory.CreateDirectory(AppDirectory)
187   Вызывает File.WriteAllText(AppDirectory + "/Info.plist", Text.ToString())
190 Возвращает bSkipDefaultPNGs
```

<a id="sym-30"></a>

## PrepForUATPackageOrDeploy

Platforms/VisionOS/Source/Programs/UnrealBuildTool/VisionOSExports.cs, строка 29 · method

```
PrepForUATPackageOrDeploy(UnrealTargetConfiguration Config, FileReference ProjectFile, string InProjectName, DirectoryReference InProjectDirectory, FileReference Executable, DirectoryReference InEngineDir, bool bForDistribution, string CookFlavor, bool bIsDataDeploy, bool bCreateStubIPA, FileReference BuildReceiptFileName, ILogger Logger)
```

AST · строки 29–33

```
31 Объявляет — TargetReceipt Receipt = TargetReceipt.Read(BuildReceiptFileName);
32 Возвращает new UEDeployVisionOS(Logger).PrepForUATPackageOrDeploy(Config, ProjectFile, InProjectName, InProjectDirectory.FullName, Executable, InEngineDir.FullName, bCreateStubIPA, Receipt)
```

<a id="sym-31"></a>

## GeneratePList

Platforms/VisionOS/Source/Programs/UnrealBuildTool/VisionOSExports.cs, строка 50 · method

```
GeneratePList(FileReference ProjectFile, UnrealTargetConfiguration Config, DirectoryReference ProjectDirectory, bool bIsUnrealGame, string GameName, bool bIsClient, string ProjectName, DirectoryReference InEngineDir, DirectoryReference AppDirectory, TargetReceipt Receipt, ILogger Logger)
```

AST · строки 50–53

```
52 Возвращает new UEDeployVisionOS(Logger).GeneratePList(ProjectFile, Config, ProjectDirectory.FullName, bIsUnrealGame, GameName, bIsClient, ProjectName, InEngineDir.FullName, AppDirectory.FullName, Receipt)
```

<a id="sym-32"></a>

## VisionOSProjectGenerator

Platforms/VisionOS/Source/Programs/UnrealBuildTool/VisionOSProjectGenerator.cs, строка 16 · method

```
VisionOSProjectGenerator(CommandLineArguments Arguments, ILogger Logger)
```

Границы Ctags · строки 16–19

```
18 Пустое тело функции.
```

<a id="sym-33"></a>

## GetPlatforms

Platforms/VisionOS/Source/Programs/UnrealBuildTool/VisionOSProjectGenerator.cs, строка 24 · method

```
GetPlatforms()
```

AST · строки 24–27

```
26 Передаёт управление итератору — yield return UnrealTargetPlatform.VisionOS;
```

<a id="sym-34"></a>

## VisionOSToolChain

Platforms/VisionOS/Source/Programs/UnrealBuildTool/VisionOSToolChain.cs, строка 11 · method

```
VisionOSToolChain(ReadOnlyTargetRules InTarget, VisionOSProjectSettings InProjectSettings, ILogger InLogger)
```

Границы Ctags · строки 11–14

```
13 Пустое тело функции.
```

<a id="sym-35"></a>

## VisionOSToolChainSettings

Platforms/VisionOS/Source/Programs/UnrealBuildTool/VisionOSToolChainSettings.cs, строка 9 · method

```
VisionOSToolChainSettings(IOSProjectSettings ProjectSettings, ILogger Logger)
```

Границы Ctags · строки 9–12

```
11 Пустое тело функции.
```

<a id="sym-36"></a>

## Chaos_Windows

Platforms/Windows/Source/Runtime/Experimental/Chaos/Chaos_Windows.Build.cs, строка 10 · method

```
Chaos_Windows(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–16

```
13 Вызывает PublicDefinitions.Add("USE_ISPC_OPTIMIZED_VECTORGATHER=0")
15 Вызывает PublicDefinitions.Add("USE_ISPC_OPTIMIZED_VECTORSCATTER=0")
```

<a id="sym-37"></a>

## Paper2D

Plugins/2D/Paper2D/Source/Paper2D/Paper2D.Build.cs, строка 7 · method

```
Paper2D(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "SlateCore", "Slate", "NavigationSystem" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Renderer", } )
28 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
33   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-38"></a>

## Paper2DEditor

Plugins/2D/Paper2D/Source/Paper2DEditor/Paper2DEditor.Build.cs, строка 7 · method

```
Paper2DEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "AssetTools", "Slate", "SlateCore", "Engine", "InputCore", "ImageCore", "EditorFramework", "UnrealEd", // for AssetEditorSubsystem "KismetWidgets", "Kismet", // for FWorkflowCentricApplication "PropertyEditor", "RenderCore", "Paper2D", "ContentBrowser", "WorkspaceMenuStructure", "MeshPaint", "EditorWidgets", "Projects", "NavigationSystem", "ToolMenus", "ToolWidgets" })
37 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Json", })
42 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", "LevelEditor" })
50 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-39"></a>

## PaperSpriteSheetImporter

Plugins/2D/Paper2D/Source/PaperSpriteSheetImporter/PaperSpriteSheetImporter.Build.cs, строка 7 · method

```
PaperSpriteSheetImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json", "Slate", "SlateCore", "Engine", "Paper2D", "UnrealEd", "Paper2DEditor", "AssetTools", "ContentBrowser", "ToolMenus", })
25 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry" })
30 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry" })
```

<a id="sym-40"></a>

## PaperTiledImporter

Plugins/2D/Paper2D/Source/PaperTiledImporter/PaperTiledImporter.Build.cs, строка 7 · method

```
PaperTiledImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "Paper2D", "UnrealEd", "Paper2DEditor" })
20 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "AssetRegistry" })
26 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "AssetRegistry" })
```

<a id="sym-41"></a>

## SmartSnapping

Plugins/2D/Paper2D/Source/SmartSnapping/SmartSnapping.Build.cs, строка 7 · method

```
SmartSnapping(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "LevelEditor", "ViewportSnapping" })
```

<a id="sym-42"></a>

## SpriterImporter

Plugins/2D/Paper2D/Source/SpriterImporter/SpriterImporter.Build.cs, строка 7 · method

```
SpriterImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "Paper2D", "EditorFramework", "UnrealEd", "Paper2DEditor" })
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "AssetRegistry" })
27 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "AssetRegistry" })
```

<a id="sym-43"></a>

## AISupportModule

Plugins/AI/AISupport/Source/AISupportModule/AISupportModule.Build.cs, строка 7 · method

```
AISupportModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NavigationSystem", "AIModule" } )
```

<a id="sym-44"></a>

## EnvironmentQueryEditor

Plugins/AI/EnvironmentQueryEditor/Source/EnvironmentQueryEditor/EnvironmentQueryEditor.Build.cs, строка 7 · method

```
EnvironmentQueryEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AIGraph", "AIModule", "AssetDefinition", "Core", "CoreUObject", "Engine", "GraphEditor", "InputCore", "KismetWidgets", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-45"></a>

## HTNPlanner

Plugins/AI/HTNPlanner/Source/HTNPlanner/HTNPlanner.Build.cs, строка 7 · method

```
HTNPlanner(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTags", "GameplayTasks", "AIModule" } )
20 Если Target.bBuildEditor == true
22   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
23   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
26 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-46"></a>

## HTNTestSuite

Plugins/AI/HTNPlanner/Source/HTNTestSuite/HTNTestSuite.Build.cs, строка 9 · method

```
HTNTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–38

```
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "HTNPlanner", "AITestSuite", } )
27 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
33 Если Target.bBuildEditor == true
35   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-47"></a>

## MLAdapter

Plugins/AI/MLAdapter/Source/MLAdapter/MLAdapter.Build.cs, строка 7 · method

```
MLAdapter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–63

```
10 Вызывает StaticAnalyzerDisabledCheckers.Add("unix.Malloc")
13 Записывает в bEnableExceptions значение true
14 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EnhancedInput", "GameplayTags", "AIModule", "InputCore", "Json", "JsonUtilities", "GameplayAbilities", "NNE" } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings" } )
39 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
43   Вызывает PublicDefinitions.Add("WITH_RPCLIB=1")
44   Вызывает PrivateDependencyModuleNames.Add("RPCLib")
46   Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture == UnrealArch.Arm64
48     Вызывает PrivateDefinitions.Add("__arm64")
52 Иначе
53   Вызывает PublicDefinitions.Add("WITH_RPCLIB=0")
56 Если Target.bBuildEditor == true
58   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
59   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
62 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-48"></a>

## MLAdapterTestSuite

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/MLAdapterTestSuite.Build.cs, строка 10 · method

```
MLAdapterTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–53

```
13 Записывает в bEnableExceptions значение true
14 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
16 Вызывает PublicIncludePaths.AddRange(new string[] { })
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "AITestSuite", "MLAdapter", "JsonUtilities", } )
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
33   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
37 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
41   Вызывает PublicDefinitions.Add("WITH_RPCLIB=1")
42   Вызывает PrivateDependencyModuleNames.Add("RPCLib")
44   Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture == UnrealArch.Arm64
46     Вызывает PrivateDefinitions.Add("__arm64")
50 Иначе
51   Вызывает PublicDefinitions.Add("WITH_RPCLIB=0")
```

<a id="sym-49"></a>

## MassAIBehavior

Plugins/AI/MassAI/Source/MassAIBehavior/MassAIBehavior.Build.cs, строка 7 · method

```
MassAIBehavior(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–59

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
11 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AIModule" } )
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MassCore", "MassEntity", "Core", "CoreUObject", "Engine", "DeveloperSettings", "GameplayTags", "MassActors", "MassCommon", "MassLOD", "MassMovement", "MassNavigation", "MassNavMeshNavigation", "MassZoneGraphNavigation", "MassRepresentation", "MassSignals", "MassSmartObjects", "MassSpawner", "MassSimulation", "NavigationSystem", "SmartObjectsModule", "StateTreeModule", "ZoneGraph", "ZoneGraphAnnotations", "MassGameplayExternalTraits", "NavCorridor" } )
48 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyBindingUtils" } )
54 Если Target.bBuildEditor == true
56   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
57   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-50"></a>

## MassAIBehaviorEditor

Plugins/AI/MassAI/Source/MassAIBehaviorEditor/MassAIBehaviorEditor.Build.cs, строка 7 · method

```
MassAIBehaviorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AIModule", "AppFramework", "Core", "CoreUObject", "Engine", "InputCore", "PropertyEditor", "MassAIBehavior", "MassCore", "MassEntity", "Slate", "SlateCore", } )
```

<a id="sym-51"></a>

## MassAIDebug

Plugins/AI/MassAI/Source/MassAIDebug/MassAIDebug.Build.cs, строка 7 · method

```
MassAIDebug(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "MassCore", "MassEntity", "NavigationSystem", "StateTreeModule", "MassGameplayDebug", "MassActors", "MassAIBehavior", "MassCommon", "MassMovement", "MassNavigation", "MassNavMeshNavigation", "MassZoneGraphNavigation", "MassAIReplication", "MassSmartObjects", "MassSpawner", "MassSimulation", "MassRepresentation", "MassSignals", "MassLOD", "MassSmartObjects", "SmartObjectsModule", } )
43 Если Target.bBuildEditor == true
45   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
46   Вызывает PublicDependencyModuleNames.Add("MassEntityEditor")
49 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-52"></a>

## MassAIReplication

Plugins/AI/MassAI/Source/MassAIReplication/MassAIReplication.Build.cs, строка 7 · method

```
MassAIReplication(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "MassCore", "MassEntity", "MassCommon", "MassSpawner", "MassSimulation", "MassLOD", "NetCore", "MassNavigation", "MassZoneGraphNavigation", "MassReplication", "ZoneGraph" } )
33 Если Target.bBuildEditor == true
35   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-53"></a>

## MassAITestSuite

Plugins/AI/MassAI/Source/MassAITestSuite/MassAITestSuite.Build.cs, строка 9 · method

```
MassAITestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–48

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
15 Вызывает PublicIncludePaths.AddRange( new string[] { } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "AITestSuite", "MassActors", "MassAIBehavior", "MassCommon", "MassNavigation", "MassAIReplication", "MassSmartObjects", "MassSpawner", "MassRepresentation" } )
38 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
44 Если Target.bBuildEditor == true
46   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-54"></a>

## MassNavMeshNavigation

Plugins/AI/MassAI/Source/MassNavMeshNavigation/MassNavMeshNavigation.Build.cs, строка 7 · method

```
MassNavMeshNavigation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "MassCore", "MassEntity", "Core", "CoreUObject", "Engine", "MassCommon", "MassLOD", "MassSignals", "MassSpawner", "MassMovement", "MassNavigation", "NavCorridor" } )
```

<a id="sym-55"></a>

## MassNavigation

Plugins/AI/MassAI/Source/MassNavigation/MassNavigation.Build.cs, строка 7 · method

```
MassNavigation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "MassCore", "MassEntity", "Core", "CoreUObject", "Engine", "MassCommon", "MassLOD", "MassSignals", "MassSimulation", "MassSpawner", "MassMovement", "DeveloperSettings" } )
29 Если Target.bCompileAgainstEditor
31   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-56"></a>

## MassNavigationEditor

Plugins/AI/MassAI/Source/MassNavigationEditor/MassNavigationEditor.Build.cs, строка 7 · method

```
MassNavigationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "AssetTools", "EditorFramework", "UnrealEd", "RHI", "Slate", "SlateCore", "PropertyEditor", "MassCore", "MassEntity", "DetailCustomizations", "MassCommon", "MassNavigation", "MassZoneGraphNavigation", "ZoneGraph", } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "KismetWidgets", "ToolMenus", "AppFramework", "Projects", } )
```

<a id="sym-57"></a>

## MassZoneGraphNavigation

Plugins/AI/MassAI/Source/MassZoneGraphNavigation/MassZoneGraphNavigation.Build.cs, строка 7 · method

```
MassZoneGraphNavigation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "MassCore", "MassEntity", "Core", "CoreUObject", "Engine", "MassCommon", "MassLOD", "MassSignals", "MassSimulation", "MassSpawner", "MassMovement", "MassNavigation", "ZoneGraph", "ZoneGraphAnnotations", "DeveloperSettings", "MassGameplayExternalTraits" } )
33 Если Target.bBuildEditor == true
35   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-58"></a>

## MassCrowd

Plugins/AI/MassCrowd/Source/MassCrowd/MassCrowd.Build.cs, строка 7 · method

```
MassCrowd(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "MassCore", "MassEntity", "Core", "CoreUObject", "Engine", "MassActors", "MassCommon", "MassLOD", "MassMovement", "MassNavigation", "MassZoneGraphNavigation", "MassReplication", "MassAIReplication", "MassSignals", "MassSimulation", "MassSpawner", "MassRepresentation", "MassAIBehavior", "NetCore", "StateTreeModule", "ZoneGraph", "ZoneGraphAnnotations", "ZoneGraphDebug" } )
40 Вызывает SetupIrisSupport(Target)
```

<a id="sym-59"></a>

## ACLPlugin

Plugins/Animation/ACLPlugin/Source/ACLPlugin/ACLPlugin.Build.cs, строка 10 · method

```
ACLPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–28

```
12 Объявляет — string ACLSDKDir = Path.GetFullPath(Path.Combine(ModuleDirectory, "../ThirdParty"));
14 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ACLSDKDir, "acl/includes"))
15 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ACLSDKDir, "acl/external/rtm/includes"))
17 Вызывает PublicDependencyModuleNames.Add("Core")
18 Вызывает PublicDependencyModuleNames.Add("CoreUObject")
19 Вызывает PublicDependencyModuleNames.Add("Engine")
21 Вызывает PrivateDependencyModuleNames.Add("TraceLog")
23 Если Target.bBuildEditor
25   Вызывает PrivateDependencyModuleNames.Add("DesktopPlatform")
26   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-60"></a>

## ACLPluginEditor

Plugins/Animation/ACLPlugin/Source/ACLPluginEditor/ACLPluginEditor.Build.cs, строка 10 · method

```
ACLPluginEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–29

```
12 Объявляет — string ACLSDKDir = Path.GetFullPath(Path.Combine(ModuleDirectory, "../ThirdParty"));
14 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Public"))
15 Вызывает PublicIncludePaths.Add(Path.Combine(ACLSDKDir, "acl/external/sjson-cpp/includes"))
17 Вызывает PublicDependencyModuleNames.Add("ACLPlugin")
18 Вызывает PublicDependencyModuleNames.Add("AnimationDataController")
19 Вызывает PublicDependencyModuleNames.Add("Core")
20 Вызывает PublicDependencyModuleNames.Add("CoreUObject")
21 Вызывает PublicDependencyModuleNames.Add("Engine")
23 Вызывает PrivateDependencyModuleNames.Add("EditorStyle")
24 Вызывает PrivateDependencyModuleNames.Add("Slate")
25 Вызывает PrivateDependencyModuleNames.Add("SlateCore")
26 Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
28 Вызывает PrivateDefinitions.Add("ACL_USE_SJSON")
```

<a id="sym-61"></a>

## AnimationData

Plugins/Animation/AnimationData/Source/AnimationData/AnimationData.build.cs, строка 7 · method

```
AnimationData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "Sequencer", "AnimGraph", "ControlRig", "ControlRigDeveloper", "UnrealEd", "AnimationDataController", "AnimationCore", "AnimationBlueprintLibrary", "AnimationEditor", "TimeManagement" })
28 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AnimGraphRuntime", "MovieSceneTools", } )
```

<a id="sym-62"></a>

## AnimationLocomotionLibraryEditor

Plugins/Animation/AnimationLocomotionLibrary/Source/Editor/AnimationLocomotionLibraryEditor.Build.cs, строка 7 · method

```
AnimationLocomotionLibraryEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimGraphRuntime", "AnimationModifiers", "AnimationBlueprintLibrary" })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { })
25 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
30 Записывает в ShortName значение "AnimLLEd"
```

<a id="sym-63"></a>

## AnimationLocomotionLibraryRuntime

Plugins/Animation/AnimationLocomotionLibrary/Source/Runtime/AnimationLocomotionLibraryRuntime.Build.cs, строка 7 · method

```
AnimationLocomotionLibraryRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimGraphRuntime", "AnimationCore", "Core", "CoreUObject", "Engine", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { })
24 Записывает в ShortName значение "AnimLLRun"
```

<a id="sym-64"></a>

## AnimationModifierLibrary

Plugins/Animation/AnimationModifierLibrary/Source/AnimationModifierLibrary/AnimationModifierLibrary.Build.cs, строка 9 · method

```
AnimationModifierLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationModifiers", "AnimationBlueprintLibrary" } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
34 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-65"></a>

## AnimationWarpingEditor

Plugins/Animation/AnimationWarping/Source/Editor/AnimationWarpingEditor.Build.cs, строка 7 · method

```
AnimationWarpingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimationWarpingRuntime", "AnimGraph", "AnimGraphRuntime", "AnimationModifiers", "AnimationBlueprintLibrary", "AnimationModifierLibrary", "Core", "CoreUObject", "Engine", })
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", })
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "EditorFramework", "Kismet", "UnrealEd", } )
```

<a id="sym-66"></a>

## AnimationWarpingRuntime

Plugins/Animation/AnimationWarping/Source/Runtime/AnimationWarpingRuntime.Build.cs, строка 7 · method

```
AnimationWarpingRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraphRuntime", "Core", "CoreUObject", "Engine", })
```

<a id="sym-67"></a>

## AnimatorKitSettings

Plugins/Animation/AnimatorKit/Source/AnimatorKitSettings/AnimatorKitSettings.Build.cs, строка 7 · method

```
AnimatorKitSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "ControlRigEditor" } )
```

<a id="sym-68"></a>

## SpeechAnimationSolver

Plugins/Animation/AudioDrivenAnimation/StreamingADA/Source/SpeechAnimationSolver/SpeechAnimationSolver.Build.cs, строка 7 · method

```
SpeechAnimationSolver(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NNE", "AudioPlatformConfiguration", })
```

<a id="sym-69"></a>

## BlendSpaceMotionAnalysis

Plugins/Animation/BlendSpaceMotionAnalysis/Source/BlendSpaceMotionAnalysis/BlendSpaceMotionAnalysis.Build.cs, строка 9 · method

```
BlendSpaceMotionAnalysis(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–22

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Persona", } )
```

<a id="sym-70"></a>

## BlendStackEditor

Plugins/Animation/BlendStack/Source/Editor/BlendStackEditor.Build.cs, строка 8 · method

```
BlendStackEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimGraph", "AnimGraphRuntime", "AnimationCore", "Core", "CoreUObject", "Engine", "BlendStack", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "SlateCore", "UnrealEd" } )
```

<a id="sym-71"></a>

## BlendStack

Plugins/Animation/BlendStack/Source/Runtime/BlendStack.Build.cs, строка 7 · method

```
BlendStack(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", "AnimGraphRuntime", } )
```

<a id="sym-72"></a>

## ControlRig

Plugins/Animation/ControlRig/Source/ControlRig/ControlRig.Build.cs, строка 7 · method

```
ControlRig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–69

```
9 Записывает в NumIncludedBytesPerUnityCPPOverride значение 688128
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimGraphRuntime", "MovieScene", "MovieSceneTracks", "PropertyPath", "TimeManagement", "DeveloperSettings", "SlateCore" } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "LevelSequence", "RigVM", "RHI", "Constraints" } )
40 Если Target.bBuildEditor == true
42   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", "RigVMDeveloper", "AnimGraph", "Json", "Serialization", "JsonUtilities", "AnimationBlueprintLibrary", } )
56   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "BlueprintGraph", "PropertyEditor", } )
66   Вызывает PrivateIncludePathModuleNames.Add("ControlRigEditor")
67   Вызывает DynamicallyLoadedModuleNames.Add("ControlRigEditor")
```

<a id="sym-73"></a>

## ControlRigDeveloper

Plugins/Animation/ControlRig/Source/ControlRigDeveloper/ControlRigDeveloper.Build.cs, строка 7 · method

```
ControlRigDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–70

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimGraphRuntime", "ControlRig", "Core", "CoreUObject", "Engine", "KismetCompiler", "MovieScene", "MovieSceneTracks", "PropertyPath", "Slate", "SlateCore", "InputCore", "TimeManagement", "EditorWidgets", "MessageLog", "RigVM", "ToolWidgets", } )
34 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "VisualGraphUtils", } )
42 Если Target.bBuildEditor == true
44   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "Kismet", "AnimGraph", "BlueprintGraph", "PropertyEditor", "RigVMDeveloper", "GraphEditor", "ApplicationCore", "RigVMEditor", } )
60   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationEditorWidgets", } )
67   Вызывает PrivateIncludePathModuleNames.Add("ControlRigEditor")
68   Вызывает DynamicallyLoadedModuleNames.Add("ControlRigEditor")
```

<a id="sym-74"></a>

## ControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/ControlRigEditor.Build.cs, строка 7 · method

```
ControlRigEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–103

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MainFrame", "AppFramework", "RigVMEditor", "CurveEditor", "InteractiveToolsFramework", "TweeningUtilsEditor" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "DetailCustomizations", "Slate", "SlateCore", "InputCore", "Engine", "EditorFramework", "UnrealEd", "KismetCompiler", "BlueprintGraph", "ControlRig", "ControlRigDeveloper", "KismetCompiler", "EditorStyle", "EditorWidgets", "ApplicationCore", "AnimationCore", "PropertyEditor", "AnimGraph", "AnimGraphRuntime", "MovieScene", "MovieSceneTracks", "MovieSceneTools", "SequencerCore", "Sequencer", "LevelSequenceEditor", "ClassViewer", "AssetTools", "ContentBrowser", "ContentBrowserData", "LevelEditor", "SceneOutliner", "EditorInteractiveToolsFramework", "LevelSequence", "GraphEditor", "PropertyPath", "Persona", "UMG", "TimeManagement", "PropertyPath", "WorkspaceMenuStructure", "Json", "DesktopPlatform", "ToolMenus", "RigVM", "RigVMDeveloper", "RigVMEditor", "AnimationEditor", "MessageLog", "SequencerScripting", "SequencerScriptingEditor", "PropertyAccessEditor", "KismetWidgets", "PythonScriptPlugin", "AdvancedPreviewScene", "ToolWidgets", "AnimationWidgets", "AnimationEditorWidgets", "ActorPickerMode", "Constraints", "AnimationEditMode", "SequencerWidgets", "DeveloperSettings", "TweeningUtils", "Blutility", "UMGEditor", "TypedElementFramework" } )
96 Объявляет — bool bAddBlueprintEditorDependency = true;
97 Если bAddBlueprintEditorDependency
99   Вызывает PublicDependencyModuleNames.Add("Kismet")
102 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX")
```

<a id="sym-75"></a>

## ControlRigSpline

Plugins/Animation/ControlRigSpline/Source/ControlRigSpline/ControlRigSpline.build.cs, строка 9 · method

```
ControlRigSpline(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–20

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigVM", "ControlRig", })
```

<a id="sym-76"></a>

## DNACalibLib

Plugins/Animation/DNACalib/Source/DNACalibLib/DNACalibLib.Build.cs, строка 7 · method

```
DNACalibLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в IWYUSupport значение IWYUSupport.None
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigLogicLib" } )
21 Если Target.Type == TargetType.Editor
23   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
26 Записывает в Type значение ModuleType.CPlusPlus
28 Если Target.LinkType != TargetLinkType.Monolithic
30   Вызывает PrivateDefinitions.Add("DNAC_BUILD_SHARED=1")
31   Вызывает PublicDefinitions.Add("DNAC_SHARED=1")
```

<a id="sym-77"></a>

## DNACalibLibTest

Plugins/Animation/DNACalib/Source/DNACalibLibTest/DNACalibLibTest.Build.cs, строка 10 · method

```
DNACalibLibTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–42

```
12 Записывает в bUseUnity значение false
14 Если Target.Platform == UnrealTargetPlatform.Win64
16   Вызывает PublicDefinitions.Add("GTEST_OS_WINDOWS=1")
19 Объявляет — string DNACalibLibPath = Path.GetFullPath(Path.Combine(ModuleDirectory, "../DNACalibLib"));
21 Если Target.LinkType == TargetLinkType.Monolithic || Target.bMergeModules
23   Вызывает PublicDependencyModuleNames.Add("DNACalibLib")
25   Записывает в CppCompileWarningSettings.ModuleIncludePrivateWarningLevel значение WarningLevel.Off
26   Вызывает PrivateIncludePaths.Add(Path.Combine(DNACalibLibPath, "Private"))
29 Иначе
30   Вызывает PrivateDefinitions.Add("DNACALIB_MODULE_DISCARD")
31   Вызывает ConditionalAddModuleDirectory(new DirectoryReference(DNACalibLibPath))
34 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GoogleTest", "RigLogicLib" } )
```

<a id="sym-78"></a>

## DNACalibModule

Plugins/Animation/DNACalib/Source/DNACalibModule/DNACalibModule.Build.cs, строка 7 · method

```
DNACalibModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigLogicModule", } )
19 Если Target.Type == TargetType.Editor
21   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DNACalibLib", "RigLogicLib" } )
```

<a id="sym-79"></a>

## OptimusCore

Plugins/Animation/DeformerGraph/Source/OptimusCore/OptimusCore.Build.cs, строка 8 · method

```
OptimusCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–49

```
10 Записывает в NumIncludedBytesPerUnityCPPOverride значение 688128
12 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDirectory, "Source/Runtime/Renderer/Private"))
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SlateCore" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "Core", "CoreUObject", "Engine", "OptimusSettings", "Projects", "RenderCore", "Renderer", "RHI", "RigVM", "ControlRig", "StaticMeshDescription", "MeshDescription" } )
40 Если Target.bBuildEditor == true
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RigVMDeveloper", } )
```

<a id="sym-80"></a>

## OptimusDeveloper

Plugins/Animation/DeformerGraph/Source/OptimusDeveloper/OptimusDeveloper.Build.cs, строка 7 · method

```
OptimusDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "OptimusCore", } )
```

<a id="sym-81"></a>

## OptimusEditor

Plugins/Animation/DeformerGraph/Source/OptimusEditor/OptimusEditor.Build.cs, строка 7 · method

```
OptimusEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "SlateCore", "Slate", "GraphEditor", "Engine", "EditorFramework", "UnrealEd", "AssetTools", "AdvancedPreviewScene", "InputCore", "RHI", "ToolMenus", "ToolWidgets", "ComputeFramework", "OptimusCore", "OptimusDeveloper", "BlueprintGraph", // For the graph pin colors "Persona", "MessageLog", "PropertyEditor", "KismetCompiler", "SourceCodeAccess", "StructUtilsEditor" } )
```

<a id="sym-82"></a>

## OptimusSettings

Plugins/Animation/DeformerGraph/Source/OptimusSettings/OptimusSettings.Build.cs, строка 7 · method

```
OptimusSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "Core", "CoreUObject", "DeveloperSettings", "Engine", "RenderCore", "RHI", } )
```

<a id="sym-83"></a>

## EaseCurveTool

Plugins/Animation/EaseCurveTool/Source/EaseCurveTool/EaseCurveTool.Build.cs, строка 7 · method

```
EaseCurveTool(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetDefinition", "ApplicationCore", "ContentBrowser", "CoreUObject", "CurveEditor", "DeveloperSettings", "EditorSubsystem", "Engine", "InputCore", "Json", "MovieScene", "MovieSceneTools", "Projects", "PropertyEditor", "Sequencer", "SequencerCore", "Slate", "SlateCore", "ToolMenus", "UnrealEd", "WorkspaceMenuStructure" })
```

<a id="sym-84"></a>

## GameplayInsights

Plugins/Animation/GameplayInsights/Source/GameplayInsights/GameplayInsights.Build.cs, строка 7 · method

```
GameplayInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–63

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "SlateCore", "Slate", "TraceLog", "TraceAnalysis", "TraceServices", "TraceInsights", "TraceInsightsCore", "AssetRegistry", "ApplicationCore", "RewindDebuggerInterface", "ToolWidgets" })
28 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TraceServices" } )
35 Если Target.bCompileAgainstEngine
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "CoreUObject", })
45 Если Target.Type == TargetType.Editor
47   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationBlueprintEditor", "Persona", "EditorFramework", "UnrealEd", "GameplayInsightsEditor", "EditorWidgets", "ToolMenus", "Kismet", "SubobjectEditor", "AnimGraph", "AnimGraphRuntime" })
```

<a id="sym-85"></a>

## GameplayInsightsEditor

Plugins/Animation/GameplayInsights/Source/GameplayInsightsEditor/GameplayInsightsEditor.Build.cs, строка 7 · method

```
GameplayInsightsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
15 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GameplayInsights" })
21 Если Target.bCompileAgainstEngine
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "CoreUObject", })
```

<a id="sym-86"></a>

## RewindDebugger

Plugins/Animation/GameplayInsights/Source/RewindDebugger/RewindDebugger.Build.cs, строка 7 · method

```
RewindDebugger(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorPickerMode", "Core", "CoreUObject", "DeveloperSettings", "Engine", "GameplayInsights", "InputCore", "LevelSequence", // required for hard coded level sequence special case in ObjectTrack "RewindDebuggerInterface", "RewindDebuggerRuntime", "Slate", "SlateCore", "Sockets", "StatusBar", "ToolMenus", "ToolWidgets", "TraceAnalysis", "TraceBasedDebuggers", "TraceBasedDebuggersAnalysis", "TraceInsights", "TraceLog", "TraceServices", "UnrealEd", })
```

<a id="sym-87"></a>

## RewindDebuggerRuntime

Plugins/Animation/GameplayInsights/Source/RewindDebuggerRuntime/RewindDebuggerRuntime.Build.cs, строка 7 · method

```
RewindDebuggerRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RewindDebuggerRuntimeInterface", "TraceBasedDebuggers", "TraceLog", })
```

<a id="sym-88"></a>

## RewindDebuggerVLog

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLog/RewindDebuggerVLog.Build.cs, строка 7 · method

```
RewindDebuggerVLog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "GameplayInsights", "InputCore", "LogVisualizer", "RewindDebuggerInterface", "RewindDebuggerRuntime", "RewindDebuggerVLogRuntime", "Slate", "SlateCore", "ToolMenus", "TraceAnalysis", "TraceBasedDebuggers", "TraceServices", "UnrealEd" })
```

<a id="sym-89"></a>

## RewindDebuggerVLogRuntime

Plugins/Animation/GameplayInsights/Source/RewindDebuggerVLogRuntime/RewindDebuggerVLogRuntime.Build.cs, строка 7 · method

```
RewindDebuggerVLogRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RewindDebuggerRuntimeInterface", "TraceBasedDebuggers", "TraceLog" })
```

<a id="sym-90"></a>

## GeneSplicerEditor

Plugins/Animation/GeneSplicer/Source/GeneSplicerEditor/GeneSplicerEditor.Build.cs, строка 7 · method

```
GeneSplicerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeneSplicerModule" // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RigLogicModule", "UnrealEd" // ... add private dependencies that you statically link with here ... } )
47 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-91"></a>

## GeneSplicerLib

Plugins/Animation/GeneSplicer/Source/GeneSplicerLib/GeneSplicerLib.Build.cs, строка 7 · method

```
GeneSplicerLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigLogicLib" } )
19 Если Target.Type == TargetType.Editor
21   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
24 Записывает в Type значение ModuleType.CPlusPlus
26 Если Target.LinkType != TargetLinkType.Monolithic
28   Вызывает PrivateDefinitions.Add("GS_BUILD_SHARED=1")
29   Вызывает PublicDefinitions.Add("GS_SHARED=1")
32 Вызывает PrivateDefinitions.Add("GS_AUTODETECT_SSE=1")
```

<a id="sym-92"></a>

## GeneSplicerLibTest

Plugins/Animation/GeneSplicer/Source/GeneSplicerLibTest/GeneSplicerLibTest.Build.cs, строка 10 · method

```
GeneSplicerLibTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–46

```
12 Записывает в bUseUnity значение false
14 Если Target.Platform == UnrealTargetPlatform.Win64
16   Если Target.Architecture != UnrealArch.Arm64
18     Вызывает PrivateDefinitions.Add("GS_BUILD_WITH_SSE=1")
20   Вызывает PublicDefinitions.Add("GTEST_OS_WINDOWS=1")
23 Объявляет — string GeneSplicerLibPath = Path.GetFullPath(Path.Combine(ModuleDirectory, "../GeneSplicerLib"));
25 Если Target.LinkType == TargetLinkType.Monolithic
27   Вызывает PublicDependencyModuleNames.Add("GeneSplicerLib")
29   Записывает в CppCompileWarningSettings.ModuleIncludePrivateWarningLevel значение WarningLevel.Off
30   Вызывает PrivateIncludePaths.Add(Path.Combine(GeneSplicerLibPath, "Private"))
33 Иначе
34   Вызывает PrivateDefinitions.Add("GENESPLICER_MODULE_DISCARD")
35   Вызывает ConditionalAddModuleDirectory(new DirectoryReference(GeneSplicerLibPath))
38 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GoogleTest", "RigLogicLib" } )
```

<a id="sym-93"></a>

## GeneSplicerModule

Plugins/Animation/GeneSplicer/Source/GeneSplicerModule/GeneSplicerModule.Build.cs, строка 7 · method

```
GeneSplicerModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigLogicModule", "Projects" } )
20 Если Target.Type == TargetType.Editor
22   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
23   Вызывает PublicDependencyModuleNames.Add("MessageLog")
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RigLogicModule", "RigLogicLib", "GeneSplicerLib" } )
```

<a id="sym-94"></a>

## IKRig

Plugins/Animation/IKRig/Source/IKRig/IKRig.Build.cs, строка 7 · method

```
IKRig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "AnimationCore", })
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ControlRig", "RigVM", "Core", "PBIK" })
32 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... })
38 Если Target.bBuildEditor == true
40   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "MessageLog", })
47   Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AnimationWidgets", })
```

<a id="sym-95"></a>

## IKRigDeveloper

Plugins/Animation/IKRig/Source/IKRigDeveloper/IKRigDeveloper.Build.cs, строка 7 · method

```
IKRigDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "IKRig", } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
25 Если Target.bBuildEditor == true
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "AnimGraph", "BlueprintGraph", "Slate", "SlateCore", "Persona", "StructUtilsEditor", } )
```

<a id="sym-96"></a>

## IKRigEditor

Plugins/Animation/IKRig/Source/IKRigEditor/IKRigEditor.Build.cs, строка 9 · method

```
IKRigEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–58

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AdvancedPreviewScene", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "CoreUObject", "Engine", "Slate", "SlateCore", "AssetTools", "EditorWidgets", "Kismet", "KismetWidgets", "Persona", "SkeletonEditor", "ContentBrowser", "AnimationBlueprintLibrary", "MessageLog", "StructUtilsEditor", "PropertyEditor", "BlueprintGraph", "AnimGraph", "AnimGraphRuntime", "IKRig", "IKRigDeveloper", "ToolWidgets", "AnimationCore", "AnimationWidgets", "ApplicationCore", "MeshDescription", "SkeletalMeshDescription" } )
```

<a id="sym-97"></a>

## IKRigUAF

Plugins/Animation/IKRig/Source/IKRigUAF/IKRigUAF.build.cs, строка 7 · method

```
IKRigUAF(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigVM", "UAF", "UAFAnimGraph", "IKRig" } )
```

<a id="sym-98"></a>

## LiveLink

Plugins/Animation/LiveLink/Source/LiveLink/LiveLink.Build.cs, строка 7 · method

```
LiveLink(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LiveLinkInterface", "LiveLinkMessageBusFramework", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationCore", "HeadMountedDisplay", "InputCore", "LiveLinkAnimationCore", //Adding dependency to make sure this runtime module is pulled when packaging if LiveLink plugin is enabled. "Media", "Messaging", "Projects", "SlateCore", "Slate", "TimeManagement", "CinematicCamera" // Used for the broadcast component to populate camera data. })
35 Если Target.bBuildEditor
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", "UnrealEd", })
```

<a id="sym-99"></a>

## LiveLinkComponents

Plugins/Animation/LiveLink/Source/LiveLinkComponents/LiveLinkComponents.Build.cs, строка 7 · method

```
LiveLinkComponents(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LiveLinkInterface", })
18 Если Target.bCompileAgainstEditor
20   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "UnrealEd", })
```

<a id="sym-100"></a>

## LiveLinkEditor

Plugins/Animation/LiveLink/Source/LiveLinkEditor/LiveLinkEditor.Build.cs, строка 7 · method

```
LiveLinkEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–59

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "LiveLinkAnimationCore", "LiveLinkInterface", "LiveLink", "SlateCore", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AnimGraph", "AssetRegistry", "BlueprintGraph", "ClassViewer", "Core", "CoreUObject", "DetailCustomizations", "EditorStyle", "EditorWidgets", "Engine", "EngineAssetDefinitions", "InputCore", "KismetCompiler", "GraphEditor", "LiveLinkComponents", "LiveLinkDevice", "LiveLinkGraphNode", "LiveLinkMessageBusFramework", "LiveLinkMovieScene", "MessageLog", "MovieScene", "Persona", "PlacementMode", "Projects", "PropertyEditor", "Settings", "Sequencer", "Slate", "TimeManagement", "EditorFramework", "UnrealEd", "WorkspaceMenuStructure", "ToolMenus", "ToolWidgets", } )
```

<a id="sym-101"></a>

## LiveLinkGraphNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/LiveLinkGraphNode.Build.cs, строка 7 · method

```
LiveLinkGraphNode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "KismetCompiler", "LiveLink", "LiveLinkAnimationCore", "LiveLinkInterface", "SlateCore", } )
30 Если Target.bBuildEditor == true
32   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimGraph", } )
39   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "BlueprintGraph", } )
```

<a id="sym-102"></a>

## LiveLinkMovieScene

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/LiveLinkMovieScene.Build.cs, строка 7 · method

```
LiveLinkMovieScene(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "LiveLinkInterface", "MovieScene", "MovieSceneTracks", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", })
```

<a id="sym-103"></a>

## LiveLinkMultiUser

Plugins/Animation/LiveLink/Source/LiveLinkMultiUser/LiveLinkMultiUser.Build.cs, строка 7 · method

```
LiveLinkMultiUser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertSyncClient", // Dependancy to register our transaction filters. Needs to enable that plugin. Would be better to have modular feature interface functionality "Core", "CoreUObject", "LiveLinkComponents", })
```

<a id="sym-104"></a>

## LiveLinkSequencer

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/LiveLinkSequencer.Build.cs, строка 7 · method

```
LiveLinkSequencer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "LiveLinkComponents", "LiveLinkInterface", "LiveLinkMovieScene", "MovieScene", "TakeTrackRecorders", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HeadMountedDisplay", "LevelSequence", "LiveLink", "MovieSceneTools", "MovieSceneTracks", "Projects", "Sequencer", "SequenceRecorder", "SerializedRecorderInterface", "Slate", "SlateCore", "TakesCore", "TakeMovieScene", "TakeRecorderSources", "TakeRecorder", "TargetPlatform", "EditorFramework", "UnrealEd", } )
```

<a id="sym-105"></a>

## LiveLinkCurveDebugUI

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/LiveLinkCurveDebugUI.Build.cs, строка 7 · method

```
LiveLinkCurveDebugUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LiveLinkInterface", "Slate", "SlateCore", "InputCore" } )
22 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "WorkspaceMenuStructure" } )
30 Объявляет — bool IsDesktopPlatformType = Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Win64 || Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Mac || Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Linux;
33 Если Target.Type == TargetType.Editor || (Target.Type == TargetType.Program && IsDesktopPlatformType)
35   Вызывает PublicDefinitions.Add("LIVELINK_CURVE_DEBUG_UI_HAS_DESKTOP_PLATFORM=1")
38 Иначе
39   Вызывает PublicDefinitions.Add("LIVELINK_CURVE_DEBUG_UI_HAS_DESKTOP_PLATFORM=0")
42 Если Target.bBuildEditor == true
44   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
45   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-106"></a>

## LiveLinkDevice

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/LiveLinkDevice.Build.cs, строка 7 · method

```
LiveLinkDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "LiveLinkInterface", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "JsonUtilities", "Projects", "Slate", "SlateCore", "ToolWidgets", } )
29 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-107"></a>

## LiveLinkExampleDevice

Plugins/Animation/LiveLinkExampleDevice/Source/LiveLinkExampleDevice/LiveLinkExampleDevice.Build.cs, строка 7 · method

```
LiveLinkExampleDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "LiveLinkDevice", "LiveLinkHub", "Networking", "Projects", "Slate", "SlateCore", } )
24 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-108"></a>

## LiveLinkGenericRecordingDevice

Plugins/Animation/LiveLinkGenericRecordingDevice/Source/LiveLinkGenericRecordingDevice/LiveLinkGenericRecordingDevice.Build.cs, строка 7 · method

```
LiveLinkGenericRecordingDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // Add public include paths here } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { // Add private include paths here } )
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "LiveLinkDevice", "Projects" } )
42 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // Add dynamically loaded modules here } )
```

<a id="sym-109"></a>

## LiveLinkHub

Plugins/Animation/LiveLinkHub/Source/LiveLinkHub/LiveLinkHub.Build.cs, строка 8 · method

```
LiveLinkHub(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–79

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "LiveLinkInterface" // Can be removed in 5.10. This dependency was added because some headers were moved to LiveLinkInterface module. })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "AssetTools", "ContentBrowser", "ContentBrowserAssetDataSource", "ContentBrowserData", "EditorStyle", "Engine", "InputCore", "Json", "JsonUtilities", "LiveLink", "LiveLinkEditor", "LiveLinkHubMessaging", "LiveLinkInterface", "LiveLinkMessageBusFramework", "MediaAssets", "MediaIOCore", "MediaProfile", "Messaging", "ProjectSettingsViewer", "SharedSettingsWidgets", "Settings", "SettingsEditor", "Slate", "SlateCore", "StatusBar", "TimeManagement", "ToolMenus", "ToolWidgets", "TraceLog", "UnrealEd", "OutputLog", "NamingTokens", "MessageBusTesterEditor" })
58 Если Target.Configuration != UnrealTargetConfiguration.Shipping
60   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SlateReflector", })
65   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "SlateReflector", })
70   Если Target.bBuildTargetDeveloperTools
72     Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SessionServices", "SessionFrontend", })
```

<a id="sym-110"></a>

## LiveLinkHubEditor

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubEditor/LiveLinkHubEditor.Build.cs, строка 7 · method

```
LiveLinkHubEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "Engine", "LauncherPlatform", "LiveLink", "LiveLinkEditor", "LiveLinkHub", "LiveLinkHubMessaging", "LiveLinkInterface", "Serialization", "Slate", "SlateCore", "ToolMenus", "UnrealEd" })
```

<a id="sym-111"></a>

## LiveLinkHubMessaging

Plugins/Animation/LiveLinkHub/Source/LiveLinkHubMessaging/LiveLinkHubMessaging.build.cs, строка 7 · method

```
LiveLinkHubMessaging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TimeManagement", "LiveLinkMessageBusFramework" })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LiveLink", "LiveLinkInterface", "Messaging", "SlateCore" })
28 Если Target.bCompileAgainstEditor
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Settings", "Slate", "UnrealEd" })
```

<a id="sym-112"></a>

## LiveLinkUnrealDevice

Plugins/Animation/LiveLinkUnrealDevice/Source/LiveLinkUnrealDevice/LiveLinkUnrealDevice.Build.cs, строка 7 · method

```
LiveLinkUnrealDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "LiveLink", "LiveLinkDevice", "LiveLinkHub", "LiveLinkHubMessaging", "LiveLinkSequencer", "Messaging", "Networking", "Projects", "Slate", "SlateCore", "TakeRecorder", "TakesCore", } )
30 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-113"></a>

## ChaosClothGenerator

Plugins/Animation/MLDeformer/ChaosClothGenerator/Source/ChaosClothGenerator/ChaosClothGenerator.build.cs, строка 7 · method

```
ChaosClothGenerator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ChaosClothAssetEngine", "Engine", "GeometryCache", "MeshDescription", "MLDeformerFramework", "MLDeformerFrameworkEditor", "PropertyEditor", "RenderCore", "SkeletalMeshDescription", "Slate", "SlateCore", "UnrealEd", "DataflowSimulation" } )
55 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-114"></a>

## ChaosFleshGenerator

Plugins/Animation/MLDeformer/ChaosFleshGenerator/Source/ChaosFleshGenerator/ChaosFleshGenerator.build.cs, строка 7 · method

```
ChaosFleshGenerator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–66

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ChaosCore", "Chaos", // ... add other public dependencies that you statically link with here ... } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ChaosFlesh", "ChaosFleshEngine", "ChaosFleshNodes", "DataflowCore", "DataflowEditor", "DataflowEngine", "DataflowSimulation", "Engine", "GeometryCache", "MLDeformerFramework", "MLDeformerFrameworkEditor", "PropertyEditor", "RenderCore", "Slate", "SlateCore", "UnrealEd" } )
60 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-115"></a>

## MLDeformerFramework

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFramework/MLDeformerFramework.Build.cs, строка 7 · method

```
MLDeformerFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RenderCore", "RHI", "GeometryCache", "OptimusCore", "RenderCore", "ComputeFramework", "Projects", "MeshDescription", "SkeletalMeshDescription" } )
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-116"></a>

## MLDeformerFrameworkEditor

Plugins/Animation/MLDeformer/MLDeformerFramework/Source/MLDeformerFrameworkEditor/MLDeformerFrameworkEditor.Build.cs, строка 9 · method

```
MLDeformerFrameworkEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–82

```
11 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "SequencerWidgets" } )
25 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "GeometryCache", } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "EditorFramework", "UnrealEd", "CoreUObject", "Engine", "Slate", "SlateCore", "EditorStyle", "Persona", "MLDeformerFramework", "Projects", "PropertyEditor", "AnimationEditMode", "AnimGraph", "ToolWidgets", "EditorWidgets", "GeometryCache", "TimeManagement", "RenderCore", "RHI", "Json", "AssetDefinition", "SkeletalMeshDescription", "ApplicationCore", "PythonScriptPlugin", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", "MeshModelingTools", "MeshModelingToolsEditorOnly", "MeshModelingToolsEditorOnlyExp", "MeshModelingToolsExp", "ModelingComponentsEditorOnly", "ModelingToolsEditorMode", "ModelingComponents", "SkeletalMeshEditor", "SkeletalMeshUtilitiesCommon", "WidgetRegistration", "StatusBar" } )
76 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Persona", } )
```

<a id="sym-117"></a>

## NearestNeighborModel

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModel/NearestNeighborModel.Build.cs, строка 7 · method

```
NearestNeighborModel(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "CoreUObject", "Engine", "GeometryCache", "MLDeformerFramework", "MeshDescription", "NNE", "NNERuntimeBasicCpu", "OptimusCore", "Projects", "RHI", "RenderCore", "SkeletalMeshDescription", } )
54 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-118"></a>

## NearestNeighborModelEditor

Plugins/Animation/MLDeformer/NearestNeighborModel/Source/NearestNeighborModelEditor/NearestNeighborModelEditor.Build.cs, строка 9 · method

```
NearestNeighborModelEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–50

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorWidgets", "EditorStyle", "DesktopPlatform", "GeometryCache", "MLDeformerFramework", "MLDeformerFrameworkEditor", "NearestNeighborModel", "Projects", "PropertyEditor", "ToolWidgets", "ComputeFramework", "RenderCore", "RHI", "SkeletalMeshDescription", } )
45 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-119"></a>

## NeuralMorphModel

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModel/NeuralMorphModel.Build.cs, строка 7 · method

```
NeuralMorphModel(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "CoreUObject", "Engine", "GeometryCache", "OptimusCore", "Projects", "RenderCore", "RHI", "MLDeformerFramework", "NNE", "NNERuntimeBasicCpu", } )
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-120"></a>

## NeuralMorphModelEditor

Plugins/Animation/MLDeformer/NeuralMorphModel/Source/NeuralMorphModelEditor/NeuralMorphModelEditor.Build.cs, строка 9 · method

```
NeuralMorphModelEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–43

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "UnrealEd", "CoreUObject", "Engine", "Slate", "SlateCore", "MLDeformerFramework", "MLDeformerFrameworkEditor", "NeuralMorphModel", "PropertyEditor", "ToolWidgets", "DeveloperSettings", "Json", "ApplicationCore" } )
38 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-121"></a>

## VertexDeltaModel

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModel/VertexDeltaModel.Build.cs, строка 7 · method

```
VertexDeltaModel(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "CoreUObject", "Engine", "GeometryCache", "NNE", "NNERuntimeORT", "OptimusCore", "Projects", "RenderCore", "RHI", "MLDeformerFramework" } )
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-122"></a>

## VertexDeltaModelEditor

Plugins/Animation/MLDeformer/VertexDeltaModel/Source/VertexDeltaModelEditor/VertexDeltaModelEditor.Build.cs, строка 9 · method

```
VertexDeltaModelEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–46

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "CoreUObject", "Engine", "Slate", "SlateCore", "EditorWidgets", "EditorStyle", "GeometryCache", "MLDeformerFramework", "MLDeformerFrameworkEditor", "VertexDeltaModel", "PropertyEditor", "NNE", "NNERuntimeORT", "ToolWidgets", "ComputeFramework" } )
41 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-123"></a>

## MotionWarping

Plugins/Animation/MotionWarping/Source/MotionWarping/MotionWarping.Build.cs, строка 8 · method

```
MotionWarping(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDirectory,"Source/ThirdParty/AHEasing/AHEasing-1.3.2"))
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NetCore" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", } )
32 Если Target.bBuildEditor
34   Вызывает PublicDependencyModuleNames.AddRange(new string [] { "UnrealEd", "AnimGraph", })
```

<a id="sym-124"></a>

## PerformanceCaptureCore

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCore/PerformanceCaptureCore.Build.cs, строка 7 · method

```
PerformanceCaptureCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "IKRig", "LiveLinkAnimationCore", "LiveLinkInterface" } )
```

<a id="sym-125"></a>

## PerformanceCaptureCoreEditor

Plugins/Animation/PerformanceCaptureCore/Source/PerformanceCaptureCoreEditor/PerformanceCaptureCoreEditor.Build.cs, строка 7 · method

```
PerformanceCaptureCoreEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "IKRig", "LiveLinkAnimationCore", "LiveLinkInterface", "PerformanceCaptureCore" } )
```

<a id="sym-126"></a>

## PhysicsControl

Plugins/Animation/PhysicsControl/Source/PhysicsControl/PhysicsControl.Build.cs, строка 7 · method

```
PhysicsControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraphRuntime", "Core", "CoreUObject", "Engine" } )
30 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-127"></a>

## PhysicsControlEditor

Plugins/Animation/PhysicsControl/Source/PhysicsControlEditor/PhysicsControlEditor.Build.cs, строка 6 · method

```
PhysicsControlEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–88

```
8 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "AnimationCore", "AnimationEditMode", "AnimGraph", "AnimGraphRuntime", "ApplicationCore", "AssetDefinition", "BlueprintGraph", "Chaos", "ComponentVisualizers", "Core", "CoreUObject", "EditorFramework", "EditorStyle", "Engine", "InputCore", "Persona", "PinnedCommandList", "PhysicsControl", "PhysicsControlUncookedOnly", "SkeletonEditor", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", } )
67 Если Target.bBuildEditor == true
69   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationEditor", "AnimGraph", "BlueprintGraph", "EditorFramework", "Kismet", "UnrealEd", } )
82 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-128"></a>

## PhysicsControlUncookedOnly

Plugins/Animation/PhysicsControl/Source/PhysicsControlUncookedOnly/PhysicsControlUncookedOnly.Build.cs, строка 6 · method

```
PhysicsControlUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–40

```
8 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraphRuntime", "Core", "CoreUObject", "Engine", "Persona", "PhysicsControl", "Slate", "SlateCore", } )
26 Если Target.bBuildEditor == true
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationEditor", "AnimGraph", "BlueprintGraph", "EditorFramework", "Kismet", "UnrealEd", } )
```

<a id="sym-129"></a>

## PoseSearchEditor

Plugins/Animation/PoseSearch/Source/Editor/PoseSearchEditor.Build.cs, строка 8 · method

```
PoseSearchEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–59

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "BlendStackEditor", "BlendStack", "AnimGraph", "AnimGraphRuntime", "AnimationBlueprintLibrary", "AnimationCore", "Core", "CoreUObject", "Engine", "PoseSearch", "Chooser", // Trace-related dependencies "TraceLog", "TraceAnalysis", "TraceServices", "TraceInsights", "GameplayInsights", // UI "PropertyEditor", "Slate", "SlateCore", "RewindDebuggerInterface", "UnrealEd", "InputCore", "ChooserEditor" } )
45 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AnimationEditor", "AssetDefinition", "BlueprintGraph", "EditorStyle", "DetailCustomizations", "AdvancedPreviewScene", "EditorFramework", "ToolWidgets" } )
```

<a id="sym-130"></a>

## PoseSearch

Plugins/Animation/PoseSearch/Source/Runtime/PoseSearch.Build.cs, строка 7 · method

```
PoseSearch(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Eigen", "nanoflann" )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraphRuntime", "BlendStack", "Chooser", "Core", "CoreUObject", "Engine", "TraceLog" } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[]{ "AnimationWarpingRuntime", "DeveloperSettings", "GameplayTags", "MotionWarping", "RewindDebuggerRuntimeInterface" } )
40 Если Target.bCompileAgainstEditor
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationModifiers", "AnimationBlueprintLibrary", "DerivedDataCache", "RigVM", "RigVMDeveloper", "UnrealEd" } )
```

<a id="sym-131"></a>

## RigLogicDeveloper

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/RigLogicDeveloper.Build.cs, строка 7 · method

```
RigLogicDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MessageLog", "RigLogicModule" } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", } )
27 Если Target.bBuildEditor == true
29   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimGraph", "BlueprintGraph", } )
37   Вызывает PrivateIncludePathModuleNames.Add("RigLogicEditor")
38   Вызывает DynamicallyLoadedModuleNames.Add("RigLogicEditor")
```

<a id="sym-132"></a>

## RigLogicEditor

Plugins/Animation/RigLogic/Source/RigLogicEditor/RigLogicEditor.Build.cs, строка 7 · method

```
RigLogicEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DeveloperSettings", "CoreUObject", "Engine", "ControlRig", "UnrealEd", "EditorFramework", "MainFrame", "RigLogicModule", "RigLogicLib", "PropertyEditor", "SlateCore", "ApplicationCore", "ToolMenus", "ContentBrowser", "ContentBrowserData", "AssetDefinition", "Slate", "InputCore", "EditorWidgets", "DesktopPlatform", "AssetTools", "DetailCustomizations" } )
38 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "SourceControl" } )
46 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", "UnrealEd" } )
```

<a id="sym-133"></a>

## RigLogicLib

Plugins/Animation/RigLogic/Source/RigLogicLib/RigLogicLib.Build.cs, строка 7 · method

```
RigLogicLib(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Записывает в IWYUSupport значение IWYUSupport.None
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ControlRig" } )
21 Если Target.Type == TargetType.Editor
23   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
24   Вызывает PublicDependencyModuleNames.Add("EditorFramework")
27 Записывает в Type значение ModuleType.CPlusPlus
29 Вызывает PublicDefinitions.Add("RL_BUILD_WITH_XYZ_ROTATION_ORDER")
31 Если Target.LinkType != TargetLinkType.Monolithic
33   Вызывает PrivateDefinitions.Add("RL_BUILD_SHARED")
34   Вызывает PublicDefinitions.Add("RL_SHARED")
37 Если Target.Platform == UnrealTargetPlatform.Win64
39   Вызывает PrivateDefinitions.Add("RL_BUILD_WITH_HALF_FLOATS")
40   Вызывает PrivateDefinitions.Add("TRIMD_CUSTOM_WINDOWS_H=\"WindowsPlatformUE.h\"")
41   Вызывает PrivateDefinitions.Add("TRIO_CUSTOM_WINDOWS_H=\"WindowsPlatformUE.h\"")
42   Вызывает PrivateDefinitions.Add("TRIO_WINDOWS_FILE_MAPPING_AVAILABLE")
43   Если Target.Architectures.Contains(UnrealArch.Arm64) || Target.Architectures.Contains(UnrealArch.Arm64ec)
45     Вызывает PrivateDefinitions.Add("RL_BUILD_WITH_NEON")
49 Если Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.LinuxArm64
51   Вызывает PrivateDefinitions.Add("TRIO_MREMAP_AVAILABLE")
54 Если Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.LinuxArm64 || Target.Platform == UnrealTargetPlatform.Mac
58   Вызывает PrivateDefinitions.Add("RL_BUILD_WITH_HALF_FLOATS")
59   Вызывает PrivateDefinitions.Add("TRIO_MMAP_AVAILABLE")
62 Вызывает PrivateDefinitions.Add("RL_AUTODETECT_SSE")
63 Вызывает PrivateDefinitions.Add("RL_AUTODETECT_HALF_FLOATS")
```

<a id="sym-134"></a>

## RigLogicLibTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/RigLogicLibTest.Build.cs, строка 10 · method

```
RigLogicLibTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–52

```
12 Записывает в bUseUnity значение false
13 Записывает в bDisableStaticAnalysis значение true
15 Вызывает PrivateDefinitions.Add("RL_BUILD_WITH_XYZ_ROTATION_ORDER=1")
17 Если Target.Platform == UnrealTargetPlatform.Win64
19   Если Target.Architecture == UnrealArch.X64
21     Вызывает PrivateDefinitions.Add("RL_BUILD_WITH_SSE=1")
23   Иначе
23     Если Target.Architecture == UnrealArch.Arm64 || Target.Architecture == UnrealArch.Arm64ec
25       Вызывает PrivateDefinitions.Add("RL_BUILD_WITH_NEON")
27   Вызывает PublicDefinitions.Add("GTEST_OS_WINDOWS=1")
30 Объявляет — string RigLogicLibPath = Path.GetFullPath(Path.Combine(ModuleDirectory, "../RigLogicLib"));
32 Если Target.LinkType == TargetLinkType.Monolithic || Target.bMergeModules
34   Вызывает PublicDependencyModuleNames.Add("RigLogicLib")
36   Записывает в CppCompileWarningSettings.ModuleIncludePrivateWarningLevel значение WarningLevel.Off
37   Вызывает PrivateIncludePaths.Add(Path.Combine(RigLogicLibPath, "Private"))
40 Иначе
41   Вызывает PrivateDefinitions.Add("RIGLOGIC_MODULE_DISCARD")
42   Вызывает ConditionalAddModuleDirectory(new DirectoryReference(RigLogicLibPath))
45 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GoogleTest" } )
```

<a id="sym-135"></a>

## RigLogicModule

Plugins/Animation/RigLogic/Source/RigLogicModule/RigLogicModule.Build.cs, строка 7 · method

```
RigLogicModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ControlRig", "RigLogicLib", "RigVM", "Projects" } )
22 Если Target.Type == TargetType.Editor
24   Вызывает PublicDependencyModuleNames.Add("UnrealEd")
25   Вызывает PublicDependencyModuleNames.Add("EditorFramework")
26   Вызывает PublicDependencyModuleNames.Add("MessageLog")
28   Вызывает PrivateDependencyModuleNames.Add("SkeletalMeshUtilitiesCommon")
29   Вызывает PrivateDependencyModuleNames.Add("RHI")
30   Вызывает PrivateDependencyModuleNames.Add("RenderCore")
31   Вызывает PrivateDependencyModuleNames.Add("AssetRegistry")
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraphRuntime" } )
42 Объявляет — bool bDefaultHalfFloats = true;
43 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.Mac
48   Если !Target.Architectures.Contains(UnrealArch.Arm64)
50     Записывает в bDefaultHalfFloats значение false
54 Если bDefaultHalfFloats
56   Вызывает PrivateDefinitions.Add("RIGLOGIC_DEFAULT_HALF_FLOATS")
```

<a id="sym-136"></a>

## SkeletalMeshModelingTools

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/SkeletalMeshModelingTools.Build.cs, строка 7 · method

```
SkeletalMeshModelingTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CommonMenuExtensions", "ContentBrowser", "Core", "CoreUObject", "DetailCustomizations", "EditorFramework", "EditorInteractiveToolsFramework", "Engine", "InputCore", "InteractiveToolsFramework", "MeshModelingTools", "MeshModelingToolsEditorOnly", "ModelingComponentsEditorOnly", "ModelingToolsEditorMode", "SkeletalMeshEditor", "SkeletalMeshUtilitiesCommon", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "StatusBar", "PropertyEditor", "AnimationCore", "AnimationWidgets", "ApplicationCore", "WidgetRegistration", "SkeletalMeshModifiers", "Persona", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "GeometryCore", "ModelingComponents", "MeshConversion", "InterchangeEngine", "GeometryFramework", "EditorWidgets", "DeveloperSettings", "DynamicMesh", "MeshModelingToolsEditorOnlyExp", "MeshModelingToolsExp", "GeometryScriptingEditor", "Projects" } )
59 Записывает в ShortName значение "SkelMeshModTools"
```

<a id="sym-137"></a>

## TweeningUtils

Plugins/Animation/TweeningUtils/Source/TweeningUtils/TweeningUtils.Build.cs, строка 7 · method

```
TweeningUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine" } )
```

<a id="sym-138"></a>

## TweeningUtilsEditor

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/TweeningUtilsEditor.build.cs, строка 7 · method

```
TweeningUtilsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в bRequiresPlatformSDK значение true
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "CurveEditor", "Engine", "InputCore", "SlateCore", "Slate", "TweeningUtils", "UnrealEd" })
26 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { })
```

<a id="sym-139"></a>

## AudioGameplay

Plugins/AudioGameplay/Source/AudioGameplay/AudioGameplay.Build.cs, строка 7 · method

```
AudioGameplay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "Core", "GameplayTags", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "AudioMixerCore", } )
31 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-140"></a>

## AudioGameplayTests

Plugins/AudioGameplay/Source/AudioGameplayTests/AudioGameplayTests.build.cs, строка 7 · method

```
AudioGameplayTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AudioGameplay", "Core", "GameplayTags", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
31 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-141"></a>

## AudioGameplayVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/AudioGameplayVolume.Build.cs, строка 7 · method

```
AudioGameplayVolume(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioGameplay", "CoreUObject", "Engine", } )
28 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-142"></a>

## AudioGameplayVolumeEditor

Plugins/AudioGameplayVolume/Source/AudioGameplayVolumeEditor/AudioGameplayVolumeEditor.Build.cs, строка 7 · method

```
AudioGameplayVolumeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AudioGameplayVolume", "ToolMenus", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "UnrealEd", "SlateCore", "PropertyEditor", "AudioGameplay", } )
31 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-143"></a>

## AudioInsights

Plugins/AudioInsights/Source/AudioInsights/AudioInsights.Build.cs, строка 7 · method

```
AudioInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "RewindDebuggerRuntimeInterface", "TraceInsights", "TraceServices", "ToolWidgets", } )
23 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AudioMixerCore", "AudioWidgetsCore", "BuildSettings", "CoreUObject", "DeveloperSettings", "InputCore", "OutputLog", "SessionServices", "Slate", "SlateCore", "Sockets", "TraceAnalysis", "TraceLog", "ToolMenus", } )
44 Если Target.Type == TargetType.Editor
46   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", })
52   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", })
```

<a id="sym-144"></a>

## AudioInsightsEditor

Plugins/AudioInsights/Source/AudioInsightsEditor/AudioInsightsEditor.Build.cs, строка 7 · method

```
AudioInsightsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "AudioMixerCore", "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AudioInsights", "AudioMixer", "AudioWidgets", "AudioWidgetsCore", "CoreUObject", "DeveloperSettings", "Engine", "InputCore", "OutputLog", "Projects", "SignalProcessing", "Slate", "SlateCore", "TraceAnalysis", "TraceLog", "UnrealEd", "WorkspaceMenuStructure", } )
```

<a id="sym-145"></a>

## PLUGIN_NAME

Plugins/AudioInsights/Templates/Basic/Source/PLUGIN_NAME/PLUGIN_NAME.Build.cs, строка 7 · method

```
PLUGIN_NAME(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( [ "Core", ] )
17 Вызывает PrivateDependencyModuleNames.AddRange( [ "AudioInsights", "AudioMixerCore", "CoreUObject", "InputCore", "Projects", "Slate", "SlateCore", "TraceAnalysis", ] )
30 Если Target.Type == TargetType.Editor
32   Вызывает PrivateDependencyModuleNames.AddRange( [ "AudioInsightsEditor", "Engine", ] )
```

<a id="sym-146"></a>

## AudioInsightsRuntime

Plugins/AudioInsightsRuntime/Source/AudioInsightsRuntime/AudioInsightsRuntime.Build.cs, строка 7 · method

```
AudioInsightsRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AudioMixerCore", "CoreUObject", "Engine", "SlateCore", } )
```

<a id="sym-147"></a>

## AudioModulationInsights

Plugins/AudioModulationInsights/Source/AudioModulationInsights/AudioModulationInsights.Build.cs, строка 7 · method

```
AudioModulationInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioInsights", "AudioMixerCore", "CoreUObject", "InputCore", "Projects", "Slate", "SlateCore", "TraceAnalysis", } )
30 Если Target.Type == TargetType.Editor
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioInsightsEditor", "Engine", } )
```

<a id="sym-148"></a>

## AutomationControllerRpc

Plugins/AutomationControllerRpc/Source/AutomationControllerRpc/AutomationControllerRpc.Build.cs, строка 8 · method

```
AutomationControllerRpc(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ExternalRpcRegistry", "Json", "HTTP", "HTTPServer", "SessionServices" } )
25 Если Target.Configuration != UnrealTargetConfiguration.Shipping
27   Вызывает PrivateDependencyModuleNames.Add("AutomationController")
```

<a id="sym-149"></a>

## BlueprintFileUtils

Plugins/BlueprintFileUtils/Source/BlueprintFileUtils/BlueprintFileUtils.Build.cs, строка 7 · method

```
BlueprintFileUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
34 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-150"></a>

## stageFiles

Plugins/Bridge/Source/Bridge/Bridge.Build.cs, строка 16 · method

```
stageFiles(String[] FilesToStage)
```

AST · строки 16–22

```
18 Перебор — foreach (var File in FilesToStage)
20   Вызывает RuntimeDependencies.Add(File)
```

<a id="sym-151"></a>

## Bridge

Plugins/Bridge/Source/Bridge/Bridge.Build.cs, строка 24 · method

```
Bridge(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 24–50

```
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Projects", "Core", "CoreUObject", "UnrealEd", "Engine", "InputCore", "RenderCore", "RHI", "Slate", "SlateCore", "UMG", "Json", "WebBrowser", "Networking", "Sockets", "ToolMenus", "ContentBrowserData", "PlacementMode", "MegascansPlugin", "MetaHumanSDKEditor", "ApplicationCore" })
```

<a id="sym-152"></a>

## MegascansPlugin

Plugins/Bridge/Source/MegascansPlugin/MegascansPlugin.Build.cs, строка 6 · method

```
MegascansPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–43

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "ContentBrowser", "Core", "CoreUObject", "EditorStyle", "Engine", "LevelEditor", "Settings", "Slate", "SlateCore", "Sockets", "Networking", "Json", "JsonUtilities", "MaterialEditor", "UnrealEd", "FoliageEdit", "Foliage", "HTTP", "StaticMeshEditor", "MeshBuilder", "TargetPlatform", "EditorScriptingUtilities", "Projects", "ApplicationCore", "MetaHumanSDKEditor" } )
```

<a id="sym-153"></a>

## CameraShakePreviewer

Plugins/Cameras/CameraShakePreviewer/Source/CameraShakePreviewer/CameraShakePreviewer.Build.cs, строка 7 · method

```
CameraShakePreviewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "SlateCore", "AppFramework", "GameplayCameras", "LevelEditor", "MovieScene", "MovieSceneTracks", "PropertyEditor", "Slate", "ToolMenus", "EditorFramework", "UnrealEd", } )
32 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", } )
```

<a id="sym-154"></a>

## EngineCameras

Plugins/Cameras/EngineCameras/Source/EngineCameras/EngineCameras.Build.cs, строка 8 · method

```
EngineCameras(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Legacy"))
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "Engine", "HeadMountedDisplay", "MovieScene", "MovieSceneTracks", "TemplateSequence", "TraceLog" } )
```

<a id="sym-155"></a>

## GameplayCameras

Plugins/Cameras/GameplayCameras/Source/GameplayCameras/GameplayCameras.Build.cs, строка 8 · method

```
GameplayCameras(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "DeveloperSettings", "Engine", "EnhancedInput", "GameplayTags", "HeadMountedDisplay", "MovieScene", "MovieSceneTracks", "RewindDebuggerRuntimeInterface", "StateTreeModule", "TemplateSequence", "TraceLog" } )
29 Если Target.bBuildEditor
31   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
```

<a id="sym-156"></a>

## GameplayCamerasEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/GameplayCamerasEditor.Build.cs, строка 7 · method

```
GameplayCamerasEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–76

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Kismet", "EditorWidgets", "MessageLog", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "BlueprintGraph", "CinematicCamera", "ContentBrowser", "Core", "CoreUObject", "CurveEditor", "DeveloperSettings", "EditorFramework", "EditorSubsystem", "Engine", "GameplayCameras", "GameplayCamerasUncookedOnly", "GraphEditor", "InputCore", "InteractiveToolsFramework", "Kismet", "KismetWidgets", "LevelEditor", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "Projects", "RenderCore", "RewindDebuggerInterface", "RHI", "Sequencer", "Slate", "SlateCore", "StructUtilsEditor", "StructViewer", "TimeManagement", "ToolMenus", "ToolWidgets", "TraceAnalysis", "TraceInsights", "TraceLog", "TraceServices", "UnrealEd", } )
66 Объявляет — var DynamicModuleNames = new string[] { "PropertyEditor", "WorkspaceMenuStructure", };
71 Перебор — foreach (var Name in DynamicModuleNames)
73   Вызывает PrivateIncludePathModuleNames.Add(Name)
74   Вызывает DynamicallyLoadedModuleNames.Add(Name)
```

<a id="sym-157"></a>

## GameplayCamerasUncookedOnly

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/GameplayCamerasUncookedOnly.Build.cs, строка 7 · method

```
GameplayCamerasUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "GameplayCameras" } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "Engine", "BlueprintGraph", "Kismet", "KismetCompiler", "SlateCore", "UnrealEd", } )
```

<a id="sym-158"></a>

## ChaosCloth

Plugins/ChaosCloth/Source/ChaosCloth/ChaosCloth.Build.cs, строка 7 · method

```
ChaosCloth(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ClothingSystemRuntimeCommon", "ClothingSystemRuntimeInterface", "Engine", "Chaos", "ChaosCaching", "Buoyancy", "Water" } )
23 Вызывает SetupModulePhysicsSupport(Target)
24 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
26 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-159"></a>

## ChaosClothEditor

Plugins/ChaosCloth/Source/ChaosClothEditor/ChaosClothEditor.Build.cs, строка 7 · method

```
ChaosClothEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ClothingSystemEditorInterface", "SlateCore", "Slate", "Persona", "ChaosCloth", "EditorFramework", "UnrealEd", "Engine", "DetailCustomizations", "CoreUObject", "InputCore", } )
26 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-160"></a>

## ChaosClothAsset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/ChaosClothAsset.Build.cs, строка 7 · method

```
ChaosClothAsset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "GeometryCore", "MeshConversion", "ClothingSystemRuntimeCommon", "RenderCore" } )
22 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-161"></a>

## ChaosClothAssetEngine

Plugins/ChaosClothAsset/Source/ChaosClothAssetEngine/ChaosClothAssetEngine.Build.cs, строка 7 · method

```
ChaosClothAssetEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DataflowCore", "DataflowEngine", "DataflowSimulation", "ClothingSystemRuntimeCommon" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "CoreUObject", "RenderCore", "RHI", "ChaosClothAsset", "ChaosCloth", "ChaosCaching", "ClothingSystemRuntimeInterface" } )
35 Вызывает SetupModulePhysicsSupport(Target)
37 Если Target.bBuildEditor || Target.bCompileAgainstEditor
39   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyEditor", // For adding the Cloth Component "Cloth Sim" section to the Details panel UI "Slate", // For Slate notifications "StructUtilsEditor" } )
49 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", })
```

<a id="sym-162"></a>

## ChaosClothAssetTools

Plugins/ChaosClothAsset/Source/ChaosClothAssetTools/ChaosClothAssetTools.Build.cs, строка 7 · method

```
ChaosClothAssetTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MeshConversion", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "CoreUObject", "RenderCore", "RHI", "Chaos", "ChaosCloth", "ChaosClothEditor", // For Chaos::FSimulationEditorExtender "ChaosClothAsset", "ChaosClothAssetEngine", "DataflowEditor", "DataflowEngine", "SlateCore", "ToolWidgets", "UnrealEd", "Projects", "ClothPainter", // For clothing asset exporter "ClothingSystemRuntimeInterface", "ClothingSystemRuntimeCommon", "ClothingSystemEditorInterface", // For UChaosClothAssetSKMClothingAssetFactory "GeometryCore", // For DynamicMesh conversion "MeshConversion", "MeshDescription", "SkeletalMeshDescription", // For FSkeletalMeshAttributes::DefaultSkinWeightProfileName "SkeletalMeshUtilitiesCommon" } )
47 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(GetModuleDirectory("ChaosClothAssetTools"), "Internal"))
```

<a id="sym-163"></a>

## ChaosClothAssetDataflowNodes

Plugins/ChaosClothAssetDataflowNodes/Source/ChaosClothAssetDataflowNodes/ChaosClothAssetDataflowNodes.Build.cs, строка 7 · method

```
ChaosClothAssetDataflowNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–59

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MeshResizingCore", // ... add other public dependencies that you statically link with here ... } )
18 Вызывает SetupModulePhysicsSupport(Target)
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AssetTools", "ChaosCaching", "ChaosCloth", "ChaosClothAsset", "ChaosClothAssetEngine", "ChaosClothAssetTools", "ClothingSystemRuntimeCommon", "CoreUObject", "DataflowCore", "DataflowEditor", "DataflowEngine", "DataflowNodes", "DetailCustomizations", "DynamicMesh", "Engine", "GeometryCore", "GeometryFramework", "InputCore", "MeshConversion", "MeshDescription", "MeshUtilitiesCommon", "ModelingOperatorsEditorOnly", // TODO: Someday remove editor dependencies, see UE-206172 "ModelingComponents", "ModelingOperators", "MeshConversionEngineTypes", "RenderCore", "SkeletalMeshDescription", "Slate", "SlateCore", "StaticMeshDescription", "UnrealEd", // ... add private dependencies that you statically link with here ... } )
58 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(ModuleDirectory, "Internal"))
```

<a id="sym-164"></a>

## ChaosClothAssetEditor

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/ChaosClothAssetEditor.Build.cs, строка 7 · method

```
ChaosClothAssetEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–80

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "BaseCharacterFXEditor", "Core", "UnrealEd", "InputCore", "InteractiveToolsFramework", "CoreUObject", "Engine", "Slate", "SlateCore", "Projects", "AdvancedPreviewScene", "ContentBrowser", "DynamicMesh", "EditorFramework", // FEditorModeInfo "EditorInteractiveToolsFramework", "ModelingComponentsEditorOnly", // Static/skeletal mesh tool targets "ModelingComponents", "MeshConversion", "MeshDescription", "MeshModelingToolsExp", "MeshModelingToolsEditorOnlyExp", "EditorStyle", "EditorSubsystem", "GeometryCore", "GeometryFramework", "LevelEditor", "StatusBar", "ToolMenus", "ToolWidgets", "WorkspaceMenuStructure", "ClothingSystemRuntimeCommon", "ClothingSystemEditorInterface", "ClothingSystemRuntimeInterface", "Chaos", "ChaosCloth", "ChaosClothAsset", "ChaosClothAssetEngine", "ChaosClothAssetDataflowNodes", "ClothingSystemEditor", "ChaosClothAssetTools", "ChaosClothAssetEditorTools", "DataflowCore", "DataflowEditor", "DataflowEngine", "DataflowEnginePlugin", "RenderCore", "TypedElementFramework", "TypedElementRuntime", "AssetDefinition", "EditorWidgets", "KismetWidgets", // SScrubControlPanel "AnimGraph", // UAnimSingleNodeInstance "DeveloperSettings" // ... add private dependencies that you statically link with here ... } )
78 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(ModuleDirectory, "Internal"))
79 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(GetModuleDirectory("ChaosClothAssetDataflowNodes"), "Internal"))
```

<a id="sym-165"></a>

## ChaosClothAssetEditorTools

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/ChaosClothAssetEditorTools.Build.cs, строка 7 · method

```
ChaosClothAssetEditorTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–67

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UnrealEd", "InputCore", "InteractiveToolsFramework", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RenderCore", "Slate", "SlateCore", "Projects", "AdvancedPreviewScene", "ContentBrowser", "DynamicMesh", "EditorFramework", // FEditorModeInfo "EditorInteractiveToolsFramework", "ModelingComponentsEditorOnly", // Static/skeletal mesh tool targets "ModelingComponents", "MeshModelingTools", "MeshModelingToolsExp", "EditorStyle", "EditorSubsystem", "GeometryCore", "GeometryFramework", "LevelEditor", "StatusBar", "ToolMenus", "ToolWidgets", "WorkspaceMenuStructure", "ClothingSystemRuntimeCommon", "ClothingSystemEditorInterface", "ClothingSystemRuntimeInterface", "ChaosCloth", "ChaosClothAssetTools", "ChaosClothAssetEngine", "ClothingSystemEditor", "MeshConversion", "MeshDescription", "SkeletalMeshDescription", "ChaosClothAsset", "ChaosClothAssetDataflowNodes", "DataflowCore", "DataflowEngine", "DataflowEditor", "Chaos" // FManagedArrayCollection::StaticType // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-166"></a>

## ChaosClothAssetUsdDataflowNodes

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/ChaosClothAssetUsdDataflowNodes.Build.cs, строка 8 · method

```
ChaosClothAssetUsdDataflowNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–48

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "Chaos", "Core", "CoreUObject", "ChaosClothAsset", "ChaosClothAssetDataflowNodes", "ChaosClothAssetEngine", "ChaosClothAssetTools", "DataflowCore", "DataflowEditor", "DataflowEngine", "DesktopWidgets", // For SFilePathPicker "Engine", "MeshDescription", "SlateCore", "StaticMeshDescription", "UnrealEd", "UnrealUSDWrapper", "USDClasses", "USDSchemas", "USDStage", "USDStageImporter", "USDUtilities", // ... add private dependencies that you statically link with here ... } )
47 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(GetModuleDirectory("ChaosClothAssetDataflowNodes"), "Internal"))
```

<a id="sym-167"></a>

## ChaosInsightsAnalysis

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/ChaosInsightsAnalysis.build.cs, строка 7 · method

```
ChaosInsightsAnalysis(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" })
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "TraceLog", "TraceAnalysis", "TraceServices", })
```

<a id="sym-168"></a>

## ChaosInsightsUI

Plugins/ChaosInsights/Source/ChaosInsightsUI/ChaosInsightsUI.build.cs, строка 7 · method

```
ChaosInsightsUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "InputCore", "TraceInsights", "TraceInsightsCore", "TraceServices", "ChaosInsightsAnalysis", })
```

<a id="sym-169"></a>

## ChaosOutfitAssetDataflowNodes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/ChaosOutfitAssetDataflowNodes.Build.cs, строка 7 · method

```
ChaosOutfitAssetDataflowNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Core", "CoreUObject", "Chaos", "ChaosClothAsset", "ChaosClothAssetEngine", "ChaosOutfitAssetEngine", "DataflowCore", "Engine", "MeshResizingCore", } )
```

<a id="sym-170"></a>

## ChaosOutfitAssetEditor

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/ChaosOutfitAssetEditor.Build.cs, строка 7 · method

```
ChaosOutfitAssetEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "BaseCharacterFXEditor", "ChaosClothAsset", "ChaosClothAssetEngine", "ChaosClothAssetTools", "ChaosOutfitAssetEngine", "ContentBrowser", "Core", "CoreUObject", "DataflowCore", "DataflowEditor", "DataflowEngine", "Engine", "GeometryCore", "GeometryFramework", "InputCore", "InteractiveToolsFramework", "Projects", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd" } )
40 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(GetModuleDirectory("ChaosClothAssetTools"), "Internal"))
```

<a id="sym-171"></a>

## ChaosOutfitAssetEngine

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/ChaosOutfitAssetEngine.Build.cs, строка 7 · method

```
ChaosOutfitAssetEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ChaosClothAssetEngine", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chaos", "ChaosClothAsset", "DataflowEngine", "Engine", "MeshResizingCore", "RenderCore", "RHI", } )
33 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", } )
```

<a id="sym-172"></a>

## ChaosVD

Plugins/ChaosVD/Source/ChaosVD/ChaosVD.Build.cs, строка 7 · method

```
ChaosVD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "Engine", "RenderCore", "ChaosVDRuntime", "TraceServices", "ChaosVDData", "DesktopPlatform", "Projects", "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "Slate", "SlateCore", "OutputLog", "WorkspaceMenuStructure", "TraceAnalysis", "TraceBasedDebuggers", "TraceBasedDebuggersAnalysis", "TraceInsights", "TraceLog", "GeometryFramework", "GeometryCore", "MeshConversion", "MeshDescription", "StaticMeshDescription", "DynamicMesh", "SceneOutliner", "TypedElementRuntime", "TypedElementFramework", "StatusBar", "SubobjectEditor", "SubobjectDataInterface", "PropertyEditor", "CommonMenuExtensions", "EditorWidgets", "TedsOutliner", "ChaosSolverEngine", "Sockets", } )
61 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
63 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-173"></a>

## ChaosVDBlueprint

Plugins/ChaosVD/Source/ChaosVDBlueprint/ChaosVDBlueprint.build.cs, строка 10 · method

```
ChaosVDBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–20

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chaos", "Engine" } )
```

<a id="sym-174"></a>

## ChaosVDBuiltInExtensions

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/ChaosVDBuiltInExtensions.Build.cs, строка 7 · method

```
ChaosVDBuiltInExtensions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ChaosVD", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ChaosVDData", "ChaosVDRuntime", "Slate", "SlateCore", "ToolMenus", "UnrealEd", "EditorWidgets", "TraceServices", "InputCore", "TypedElementFramework", "AppFramework", } )
35 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-175"></a>

## Chooser

Plugins/Chooser/Source/Chooser/Chooser.Build.cs, строка 7 · method

```
Chooser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTags", "AnimationCore", "AnimGraphRuntime", "BlendStack", "TraceLog", "RewindDebuggerRuntimeInterface", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-176"></a>

## ChooserEditor

Plugins/Chooser/Source/ChooserEditor/ChooserEditor.Build.cs, строка 7 · method

```
ChooserEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] {"Chooser"})
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "Engine", "AssetTools", "AssetDefinition", "UnrealEd", "EditorWidgets", "ToolWidgets", "ToolMenus", "SlateCore", "Slate", "PropertyEditor", "InputCore", "EditorStyle", "PropertyEditor", "BlueprintGraph", "GraphEditor", "GameplayTags", "GameplayTagsEditor", "KismetCompiler", "BlendStack", "TraceAnalysis", "TraceLog", "TraceServices", "TraceInsights", "RewindDebuggerInterface", "GameplayInsights", "Persona", "DeveloperSettings", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-177"></a>

## ChooserUncooked

Plugins/Chooser/Source/ChooserUncooked/ChooserUncooked.Build.cs, строка 7 · method

```
ChooserUncooked(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] {"Chooser"})
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AssetTools", "UnrealEd", "AssetDefinition", "GameplayTags", "BlueprintGraph", "KismetCompiler", "AnimGraph", "AnimGraphRuntime", "BlendStackEditor", "BlendStack" // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-178"></a>

## ProxyTable

Plugins/Chooser/Source/ProxyTable/ProxyTable.Build.cs, строка 7 · method

```
ProxyTable(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Chooser" // ... add other public dependencies that you statically link with here ... } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-179"></a>

## ProxyTableEditor

Plugins/Chooser/Source/ProxyTableEditor/ProxyTableEditor.Build.cs, строка 7 · method

```
ProxyTableEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AssetTools", "AssetDefinition", "Chooser", "ChooserEditor", "ProxyTable", "UnrealEd", "EditorWidgets", "ToolWidgets", "ToolMenus", "SlateCore", "Slate", "PropertyEditor", "InputCore", "EditorStyle", "PropertyEditor", "BlueprintGraph", "GraphEditor", "GameplayTags", "GameplayTagsEditor", "StructUtilsEditor", "BlendStack" // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-180"></a>

## ProxyTableUncooked

Plugins/Chooser/Source/ProxyTableUncooked/ProxyTableUncooked.Build.cs, строка 7 · method

```
ProxyTableUncooked(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] {"ProxyTable"})
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chooser", "Engine", "AssetTools", "UnrealEd", "AssetDefinition", "GameplayTags", "BlueprintGraph", "KismetCompiler" // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-181"></a>

## CmdLinkServer

Plugins/CmdLinkServer/Source/CmdLinkServer/CmdLinkServer.Build.cs, строка 7 · method

```
CmdLinkServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "UnrealEd", })
```

<a id="sym-182"></a>

## Composite

Plugins/Compositing/Composite/Source/Composite/Composite.Build.cs, строка 7 · method

```
Composite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
11 Записывает в bTreatAsEngineModule значение true
12 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "CompositeCore", "OpenColorIO", "MediaAssets", "GameplayTags", } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "RenderCore", "Renderer", "RHI", "CameraCalibrationCore", "MediaProfile", "MediaFrameworkUtilities", "ConcertSyncCore", "VPRoles", "MovieScene", "LevelSequence", } )
44 Если Target.bBuildEditor
46   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LevelEditor", "Sequencer", "UnrealEd", "Slate", "SlateCore", "SourceControl", "GeometryCore", "ModelingComponentsEditorOnly", "CQTest", } )
```

<a id="sym-183"></a>

## CompositeEditor

Plugins/Compositing/Composite/Source/CompositeEditor/CompositeEditor.Build.cs, строка 7 · method

```
CompositeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Composite" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AppFramework", "ColorGradingEditor", "CompositeCore", "ConcertSyncClient", "ContentBrowserData", "CoreUObject", "DetailCustomizations", "EditorWidgets", "EditorScriptingUtilities", "Engine", "InputCore", "LevelEditor", "LevelSequence", "MediaAssets", "MediaFrameworkUtilities", "MediaProfileEditor", "MovieScene", "MovieSceneTracks", "MovieSceneTools", "ObjectMixerEditor", "Projects", "PropertyEditor", "UnrealEd", "SceneOutliner", "Sequencer", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "WorkspaceMenuStructure", } )
```

<a id="sym-184"></a>

## CompositeCore

Plugins/Compositing/CompositeCore/Source/CompositeCore/CompositeCore.Build.cs, строка 7 · method

```
CompositeCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
11 Записывает в bTreatAsEngineModule значение true
12 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "DeveloperSettings", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "RenderCore", "Renderer", "RHI", } )
34 Если Target.bBuildEditor
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "SettingsEditor", "Slate", "SlateCore", "SourceControl", } )
```

<a id="sym-185"></a>

## Composure

Plugins/Compositing/Composure/Source/Composure/Composure.Build.cs, строка 9 · method

```
Composure(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–63

```
11 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Engine", } )
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "CinematicCamera", "Core", "CoreUObject", "Engine", "LensComponent", "MediaIOCore", "MovieScene", "MovieSceneTracks", "OpenColorIO", "TimeManagement", } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // Removed dependency, until the MediaFrameworkUtilities plugin is available for all platforms //"MediaFrameworkUtilities", "ImageWriteQueue", "MediaAssets", "MovieSceneCapture", "RHI", } )
47 Если Target.bBuildEditor == true
49   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorLayerUtilities", "EditorFramework", "Slate", "SlateCore", "UnrealEd", } )
62 Вызывает PrivateIncludePaths.Add(Path.Combine(GetModuleDirectory("ComposureLayersEditor"), "Public"))
```

<a id="sym-186"></a>

## ComposureEditor

Plugins/Compositing/Composure/Source/ComposureEditor/ComposureEditor.Build.cs, строка 7 · method

```
ComposureEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Composure", "Layers", "EditorWidgets", "MovieScene", "MovieSceneTracks", "MovieSceneTools", "Sequencer", "Slate", "SlateCore", "TimeManagement", "DesktopWidgets", "EditorFramework", "UnrealEd" })
```

<a id="sym-187"></a>

## ComposureLayersEditor

Plugins/Compositing/Composure/Source/ComposureLayersEditor/ComposureLayersEditor.Build.cs, строка 7 · method

```
ComposureLayersEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "SceneOutliner", "WorkspaceMenuStructure", "Composure", "ClassViewer", "DetailCustomizations", "PropertyEditor", "BlueprintMaterialTextureNodes", "AppFramework", "LevelEditor", "ContentBrowser", "MediaIOCore", "RHI", "RenderCore" } )
34 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", } )
```

<a id="sym-188"></a>

## LensDistortion

Plugins/Compositing/LensDistortion/Source/LensDistortion/LensDistortion.Build.cs, строка 7 · method

```
LensDistortion(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", } )
```

<a id="sym-189"></a>

## OpenCVLensCalibration

Plugins/Compositing/OpenCVLensDistortion/Source/OpenCVLensCalibration/OpenCVLensCalibration.Build.cs, строка 7 · method

```
OpenCVLensCalibration(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "OpenCVHelper", "OpenCV", "OpenCVLensDistortion", } )
```

<a id="sym-190"></a>

## OpenCVLensDistortion

Plugins/Compositing/OpenCVLensDistortion/Source/OpenCVLensDistortion/OpenCVLensDistortion.Build.cs, строка 7 · method

```
OpenCVLensDistortion(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "OpenCVHelper", "OpenCV", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "RenderCore", "RHI", "Projects", } )
```

<a id="sym-191"></a>

## OpenColorIO

Plugins/Compositing/OpenColorIO/Source/OpenColorIO/OpenColorIO.Build.cs, строка 11 · method

```
OpenColorIO(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–54

```
13 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "RHI", "RenderCore", "Renderer", "ImageCore", "Slate", "SlateCore", })
30 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "DeveloperSettings", "OpenColorIOWrapper" })
39 Если Target.bBuildWithEditorOnlyData
41   Вызывает PrivateDependencyModuleNames.Add("DerivedDataCache")
44 Если Target.bBuildEditor == true
46   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TargetPlatform", "EditorFramework", "UnrealEd" })
```

<a id="sym-192"></a>

## OpenColorIOEditor

Plugins/Compositing/OpenColorIO/Source/OpenColorIOEditor/OpenColorIOEditor.Build.cs, строка 7 · method

```
OpenColorIOEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "DesktopWidgets", "EditorFramework", "Engine", "ImageCore", "InputCore", "LevelEditor", "OpenColorIOWrapper", "OpenColorIO", "Projects", "PropertyEditor", "Renderer", "RenderCore", "RHI", "Settings", "Slate", "SlateCore", "ToolMenus", "UnrealEd", })
34 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
38 Вызывает PrivateIncludePaths.AddRange( new string[] { })
```

<a id="sym-193"></a>

## OodleNetworkHandlerComponent

Plugins/Compression/OodleNetwork/Source/OodleNetworkHandlerComponent.Build.cs, строка 22 · method

```
OodleNetworkHandlerComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 22–120

```
24 Записывает в ShortName значение "OodleNetworkPlugin"
26 Вызывает PublicIncludePaths.Add(IncludeDirectory)
28 Вызывает PublicDependencyModuleNames.Add("PacketHandler")
29 Вызывает PublicDependencyModuleNames.Add("Core")
30 Вызывает PublicDependencyModuleNames.Add("CoreUObject")
31 Вызывает PublicDependencyModuleNames.Add("NetCore")
32 Вызывает PublicDependencyModuleNames.Add("Engine")
33 Вызывает PublicDependencyModuleNames.Add("Analytics")
36 Вызывает RuntimeDependencies.Add("$(ProjectDir)/Content/Oodle/...", StagedFileType.UFS)
38 Объявляет — string ReleaseLib = null;
39 Объявляет — string DebugLib = null;
40 Объявляет — string PlatformDir = Target.Platform.ToString();
42 Объявляет — bool bAllowDebugLibrary = false;
43 Объявляет — bool bUseDebugLibrary = bAllowDebugLibrary && Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT;
45 Объявляет — bool bSkipLibrarySetup = false;
47 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
49   Если Target.Architecture == UnrealArch.Arm64
51     Записывает в ReleaseLib значение "oo2net_winuwparm64.lib"
52     Записывает в DebugLib значение "oo2net_winuwparm64_debug.lib"
53     Записывает в PlatformDir значение "WinArm64"
56   Иначе
57     Записывает в ReleaseLib значение "oo2net_win64.lib"
58     Записывает в DebugLib значение "oo2net_win64_debug.lib"
59     Записывает в PlatformDir значение "Win64"
62 Иначе
62   Если Target.Platform == UnrealTargetPlatform.Mac
64     Записывает в ReleaseLib значение "liboo2netmac64.a"
65     Записывает в DebugLib значение "liboo2netmac64_dbg.a"
67   Иначе
67     Если Target.Platform == UnrealTargetPlatform.Linux
69       Записывает в ReleaseLib значение "liboo2netlinux64.a"
70       Записывает в DebugLib значение "liboo2netlinux64_dbg.a"
72     Иначе
72       Если Target.Platform == UnrealTargetPlatform.LinuxArm64
74         Записывает в ReleaseLib значение "liboo2netlinuxarm64.a"
75         Записывает в DebugLib значение "liboo2netlinuxarm64_dbg.a"
77       Иначе
77         Если Target.Platform == UnrealTargetPlatform.Android
80           Записывает в bSkipLibrarySetup значение true
81           Объявляет — string dbg = bUseDebugLibrary ? "_dbg" : "";
83           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, "arm64-v8a/liboo2netandroid" + dbg + ".a"))
84           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, "armeabi-v7a/liboo2netandroid" + dbg + ".a"))
85           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, "x86/liboo2netandroid" + dbg + ".a"))
86           Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, "x86_64/liboo2netandroid" + dbg + ".a"))
88         Иначе
88           Если Target.Platform == UnrealTargetPlatform.IOS
90             Объявляет — string LibExt = (Target.Architecture == UnrealArch.IOSSimulator) ? ".sim.a" : ".a";
92             Записывает в ReleaseLib значение "liboo2netios" + LibExt
93             Записывает в DebugLib значение "liboo2netios_dbg" + LibExt
95           Иначе
95             Если Target.Platform == UnrealTargetPlatform.TVOS
97               Записывает в ReleaseLib значение "liboo2nettvos.a"
98               Записывает в DebugLib значение "liboo2nettvos_dbg.a"
101             Иначе
103               Записывает в ReleaseLib значение ReleaseLibraryName
104               Записывает в DebugLib значение DebugLibraryName
106               Записывает в PlatformDir значение ""
109 Если !bSkipLibrarySetup
112   Объявляет — string LibraryToLink = bUseDebugLibrary ? DebugLib : ReleaseLib;
113   Если LibraryToLink == null
115     Выбрасывает исключение — throw new BuildException("Platform {0} doesn't have OodleData libraries properly set up.", Target.Platform);
118   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirectory, PlatformDir, LibraryToLink))
```

<a id="sym-194"></a>

## DataflowEditor

Plugins/Dataflow/Source/DataflowEditor/DataflowEditor.Build.cs, строка 8 · method

```
DataflowEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–110

```
10 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(GetModuleDirectory("GeometryCacheEd"), "Private"), Path.Combine(GetModuleDirectory("SkeletalMeshModelingTools"), "Private") } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TedsOutliner", "SkeletalMeshModelingTools", "ContentBrowser", } )
26 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "SkeletonEditor" } )
33 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "ApplicationCore", "AssetDefinition", "AssetTools", "AssetRegistry", "BaseCharacterFXEditor", "BlueprintGraph", "Chaos", "Core", "CoreUObject", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin", "DataflowNodes", "DataflowSimulation", "DetailCustomizations", "DeveloperSettings", "DynamicMesh", "Engine", "EditorFramework", "EditorInteractiveToolsFramework", "EditorStyle", "EditorSubsystem", "GeometryCache", "GeometryCore", "GeometryCollectionEngine", "GeometryFramework", "GraphEditor", "InputCore", "ImageCore", "InteractiveToolsFramework", "LevelEditor", "MeshDescription", "MeshConversion", "MeshModelingTools", "MeshModelingToolsEditorOnly", "MeshModelingToolsEditorOnlyExp", "MeshModelingToolsExp", "ModelingComponentsEditorOnly", "ModelingComponents", "ModelingToolsEditorMode", "PlanarCut", "Projects", "PropertyEditor", "RenderCore", "RHI", "SceneOutliner", "TedsOutliner", "SharedSettingsWidgets", "SkeletonEditor", "Slate", "SlateCore", "StaticMeshDescription", "ToolMenus", "ToolWidgets", "TypedElementRuntime", "TypedElementFramework", "UnrealEd", "WorkspaceMenuStructure", "XmlParser", "EditorWidgets", "KismetWidgets", // SScrubControlPanel "AnimGraph", "ChaosCaching", // UAnimSingleNodeInstance "StructUtilsEditor", "MessageLog", "AppFramework", "SkeletalMeshDescription", "SequencerWidgets", "TimeManagement", "GeometryCacheEd", "WidgetRegistration", } )
```

<a id="sym-195"></a>

## DataflowEnginePlugin

Plugins/Dataflow/Source/DataflowEnginePlugin/DataflowEnginePlugin.Build.cs, строка 7 · method

```
DataflowEnginePlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в bTreatAsEngineModule значение true
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "GeometryFramework" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // NOTE: UVEditorTools is a separate module so that it doesn't rely on the editor. // So, do not add editor dependencies here. "Engine", "RenderCore", "RHI", "DataflowCore", "DataflowEngine", "Chaos", "GeometryCore", "DynamicMesh" } )
```

<a id="sym-196"></a>

## DataflowNodes

Plugins/Dataflow/Source/DataflowNodes/DataflowNodes.Build.cs, строка 7 · method

```
DataflowNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin", "Engine", "MeshConversion", "MeshDescription", "SkeletalMeshDescription", "GeometryCore" } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DynamicMesh", "GeometryFramework", "ImageCore", "InputCore", "ModelingComponents", "Slate", "SlateCore", "StaticMeshDescription", } )
41 Если Target.Type == TargetType.Editor
43   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SkeletalMeshUtilitiesCommon", "PropertyEditor", } )
```

<a id="sym-197"></a>

## DataflowVolumeCore

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeCore/DataflowVolumeCore.Build.cs, строка 7 · method

```
DataflowVolumeCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
10 Записывает в bUseRTTI значение true
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DynamicMesh", "MeshConversion", "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin", "GeometryCollectionEngine", "GeometryCore", "Voronoi", "GeometryFramework", "MeshDescription", "StaticMeshDescription", "PlanarCut", "Engine", "DataflowEditor" } )
42 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelTBB", "OpenVDB" )
```

<a id="sym-198"></a>

## DataflowVolumeNodes

Plugins/DataflowVolumetricPlugin/Source/DataflowVolumeNodes/DataflowVolumeNodes.Build.cs, строка 7 · method

```
DataflowVolumeNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DynamicMesh", "MeshConversion", "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin", "GeometryCollectionEngine", "GeometryCore", "Voronoi", "GeometryFramework", "MeshDescription", "StaticMeshDescription", "PlanarCut", "Engine", "DataflowEditor", "DataflowVolumeCore" } )
```

<a id="sym-199"></a>

## DerivedDataBuildController

Plugins/DerivedDataBuildController/Source/DerivedDataBuildController.Build.cs, строка 8 · method

```
DerivedDataBuildController(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 8–16

```
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "DerivedDataCache", "DistributedBuildInterface", })
```

<a id="sym-200"></a>

## AnimationSharing

Plugins/Developer/AnimationSharing/Source/AnimationSharing/AnimationSharing.Build.cs, строка 7 · method

```
AnimationSharing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SignificanceManager" } )
20 Если Target.Type == TargetType.Editor
22   Вызывает PrivateDependencyModuleNames.Add("TargetPlatform")
25 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-201"></a>

## AnimationSharingEd

Plugins/Developer/AnimationSharing/Source/AnimationSharingEd/AnimationSharingEd.Build.cs, строка 7 · method

```
AnimationSharingEd(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "UnrealEd", "AssetTools", "AnimationSharing", "Slate", "SlateCore", "PropertyEditor", } )
24 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-202"></a>

## BlankPlugin

Plugins/Developer/BlankPlugin/Source/BlankPlugin/BlankPlugin.Build.cs, строка 7 · method

```
BlankPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
15 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
36 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-203"></a>

## CLionSourceCodeAccess

Plugins/Developer/CLionSourceCodeAccess/Source/CLionSourceCodeAccess/CLionSourceCodeAccess.Build.cs, строка 7 · method

```
CLionSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в bRequiresPlatformSDK значение true
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SourceCodeAccess", "DesktopPlatform", "Json" } )
20 Если Target.bBuildEditor
22   Вызывает PrivateDependencyModuleNames.Add("HotReload")
25 Записывает в ShortName значение "CLionSCA"
```

<a id="sym-204"></a>

## CodeLiteSourceCodeAccess

Plugins/Developer/CodeLiteSourceCodeAccess/Source/CodeLiteSourceCodeAccess/CodeLiteSourceCodeAccess.Build.cs, строка 7 · method

```
CodeLiteSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SourceCodeAccess", "DesktopPlatform", "Projects", } )
19 Если Target.bBuildEditor
21   Вызывает PrivateDependencyModuleNames.Add("HotReload")
24 Записывает в ShortName значение "CLiteSCA"
```

<a id="sym-205"></a>

## DisasterRecoveryClient

Plugins/Developer/Concert/ConcertApp/DisasterRecoveryClient/Source/DisasterRecoveryClient/DisasterRecoveryClient.Build.cs, строка 7 · method

```
DisasterRecoveryClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertClient", "ConcertSyncClient", "ConcertSyncCore", "ConcertSharedSlate", "ConcertTransport", "DesktopPlatform", "Json", "EditorFramework", "UnrealEd", "EditorStyle", "InputCore", "Serialization", "Slate", "SlateCore", "ToolWidgets", } )
40 Если Target.bBuildEditor
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", "DirectoryWatcher", } )
```

<a id="sym-206"></a>

## MultiUserClient

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClient/MultiUserClient.Build.cs, строка 7 · method

```
MultiUserClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–67

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // Engine "ApplicationCore", "ContentBrowser", "Core", "DesktopPlatform", "EditorStyle", "Engine", "FileSandboxUI", "InputCore", "JsonUtilities", "MessageLog", "Projects", "Slate", "SlateCore", "SourceControl", "ToolMenus", "ToolWidgets", // Concert "Concert", "ConcertClient", "ConcertClientSharedSlate", "ConcertReplicationScripting", "ConcertSharedSlate", "ConcertSyncClient", "ConcertSyncCore", "ConcertTransport", } )
50 Если Target.bBuildEditor
52   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "MultiUserReplicationEditor", "PropertyEditor", "Settings", "Sequencer", "ToolMenus", "UnrealEd", "WorldBrowser", "WorkspaceMenuStructure", } )
```

<a id="sym-207"></a>

## MultiUserClientLibrary

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserClientLibrary/MultiUserClientLibrary.Build.cs, строка 7 · method

```
MultiUserClientLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // Engine "Core", "CoreUObject", "Engine", // Concert "ConcertReplicationScripting", } )
22 Если Target.Type == TargetType.Editor || Target.Type == TargetType.Program
24   Вызывает PrivateDefinitions.Add("WITH_CONCERT=1")
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertClient", "ConcertSyncCore", "ConcertTransport", "MultiUserClient" } )
37   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Concert", "ConcertSyncCore", "ConcertSyncClient" } )
47 Иначе
48   Вызывает PrivateDefinitions.Add("WITH_CONCERT=0")
49   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertTransport" } )
```

<a id="sym-208"></a>

## MultiUserReplicationEditor

Plugins/Developer/Concert/ConcertApp/MultiUserClient/Source/MultiUserReplicationEditor/MultiUserReplicationEditor.Build.cs, строка 7 · method

```
MultiUserReplicationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в ShortName значение "MURepEditor"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // Engine "Core", "CoreUObject", "Engine", // Concert "ConcertClientSharedSlate", "ConcertSharedSlate", "ConcertSyncCore" } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // Engine "AssetDefinition", "AssetRegistry", "InputCore", "Projects", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", // Concert "Concert", "ConcertClient", "ConcertSharedSlate", "ConcertTransport" } )
```

<a id="sym-209"></a>

## MultiUserServer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/MultiUserServer.build.cs, строка 9 · method

```
MultiUserServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–47

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "Concert", "ConcertServer", "ConcertSharedSlate", "ConcertSyncCore", "ConcertTransport", "EngineSettings", "InputCore", "Messaging", "OutputLog", "Projects", "Slate", "SlateCore", "StandaloneRenderer", "ToolWidgets", "ToolMenus", "WorkspaceMenuStructure" // Needed for OutputLog module to work correctly } )
36 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "ConcertSyncServer", } )
42 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "ConcertSyncServer" })
```

<a id="sym-210"></a>

## ConcertInsightsClient

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/ConcertInsightsClient.Build.cs, строка 7 · method

```
ConcertInsightsClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertInsightsCore", "ConcertSharedSlate", "ConcertSyncClient", "CoreUObject", "EditorTraceUtilities", "Engine", "Slate", "SlateCore", "ToolMenus", } )
33 Записывает в ShortName значение "CrtInEd"
```

<a id="sym-211"></a>

## ConcertInsightsCore

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/ConcertInsightsCore.Build.cs, строка 7 · method

```
ConcertInsightsCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertTransport", "CoreUObject", "Slate", "SlateCore", "TraceLog", } )
30 Записывает в ShortName значение "CrtInC"
```

<a id="sym-212"></a>

## ConcertInsightsServer

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/ConcertInsightsServer.Build.cs, строка 7 · method

```
ConcertInsightsServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertInsightsCore", "ConcertSyncServer", "CoreUObject", "Slate", "SlateCore", "ToolMenus", } )
30 Записывает в ShortName значение "CrtInS"
```

<a id="sym-213"></a>

## ConcertInsightsVisualizer

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/ConcertInsightsVisualizer.Build.cs, строка 7 · method

```
ConcertInsightsVisualizer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Projects", "Slate", "SlateCore", "TraceAnalysis", "TraceInsights", "TraceServices" })
29 Записывает в ShortName значение "CrtInV"
```

<a id="sym-214"></a>

## Concert

Plugins/Developer/Concert/ConcertMain/Source/Concert/Concert.Build.cs, строка 7 · method

```
Concert(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // FH: Can we do without at some point? "ConcertTransport", "Serialization" } )
19 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "ConcertTransport" } )
```

<a id="sym-215"></a>

## ConcertClient

Plugins/Developer/Concert/ConcertMain/Source/ConcertClient/ConcertClient.Build.cs, строка 7 · method

```
ConcertClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // FH: Can we do without at some point? "ConcertTransport", "Serialization", "Concert" } )
20 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "ConcertTransport", "Concert", "GameplayTags", } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GameplayTags", "Engine" } )
```

<a id="sym-216"></a>

## ConcertServer

Plugins/Developer/Concert/ConcertMain/Source/ConcertServer/ConcertServer.Build.cs, строка 7 · method

```
ConcertServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // FH: Can we do without at some point? "ConcertTransport", "Serialization", "Concert" } )
20 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "ConcertTransport" } )
```

<a id="sym-217"></a>

## ConcertTransport

Plugins/Developer/Concert/ConcertMain/Source/ConcertTransport/ConcertTransport.Build.cs, строка 7 · method

```
ConcertTransport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MessagingCommon", "TraceLog", } )
```

<a id="sym-218"></a>

## ConcertReplicationScripting

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScripting/ConcertReplicationScripting.Build.cs, строка 7 · method

```
ConcertReplicationScripting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // Engine "Core", "CoreUObject", "Engine", // Concert "ConcertSyncCore" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // Concert "ConcertTransport", // For LogConcert } )
31 Записывает в ShortName значение "CS"
```

<a id="sym-219"></a>

## ConcertReplicationScriptingEditor

Plugins/Developer/Concert/ConcertScripting/ConcertReplicationScripting/Source/ConcertReplicationScriptingEditor/ConcertReplicationScriptingEditor.build.cs, строка 7 · method

```
ConcertReplicationScriptingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // Engine "Core", "CoreUObject", "Engine", "Slate", "SlateCore", // Concert "ConcertReplicationScripting", "ConcertSyncCore" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // Engine "InputCore", "Slate", "SlateCore", "PropertyEditor", "UnrealEd", // Concert "ConcertTransport", // For LogConcert "ConcertSharedSlate" } )
42 Записывает в ShortName значение "CSE"
```

<a id="sym-220"></a>

## ConcertSyncClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/ConcertSyncClient.Build.cs, строка 7 · method

```
ConcertSyncClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–73

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Concert", "ConcertClient", "ConcertSyncCore" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "ConcertTransport", "FileSandboxCore", "HeadMountedDisplay", "InputCore", "JsonUtilities", "LevelSequence", "MovieScene", "RenderCore", "TimeManagement", "SlateCore", "Slate", "SourceControl", "Serialization", "TraceLog" } )
42 Если Target.bBuildEditor
44   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DirectoryWatcher", } )
51   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "DirectoryWatcher", } )
58   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "EditorStyle", "EngineSettings", "LevelEditor", "Sequencer", "UnrealEd", "TypedElementRuntime", "TypedElementFramework", "ViewportInteraction", "VREditor", } )
```

<a id="sym-221"></a>

## ConcertSyncCore

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/ConcertSyncCore.Build.cs, строка 7 · method

```
ConcertSyncCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Concert", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertTransport", "Json", "SQLiteCore", "TraceLog" } )
28 Если Target.bCompileAgainstEngine
30   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", } )
```

<a id="sym-222"></a>

## ConcertSyncServer

Plugins/Developer/Concert/ConcertSync/ConcertSyncServer/Source/ConcertSyncServer/ConcertSyncServer.Build.cs, строка 7 · method

```
ConcertSyncServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
10 Записывает в ShortName значение "CncrtSyncSvr"
13 Записывает в IWYUSupport значение IWYUSupport.None
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Concert", "ConcertSyncCore", "ConcertServer" } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertTransport", "Serialization", "JsonUtilities" } )
```

<a id="sym-223"></a>

## ConcertSyncTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncTest/Source/ConcertSyncTest/ConcertSyncTest.Build.cs, строка 9 · method

```
ConcertSyncTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–39

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertClientSharedSlate", "ConcertSharedSlate", "ConcertTransport", "ConcertSyncCore", "ConcertSyncClient", "ConcertSyncServer", "Engine" } )
33 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(GetModuleDirectory("Core"), "Tests"), } )
```

<a id="sym-224"></a>

## ConcertClientSharedSlate

Plugins/Developer/Concert/ConcertUI/ConcertClientSharedSlate/Source/ConcertClientSharedSlate/ConcertClientSharedSlate.Build.cs, строка 7 · method

```
ConcertClientSharedSlate(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // Engine "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "EditorStyle", // Concert "ConcertSharedSlate", "ConcertSyncClient", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // Engine "AssetDefinition", "AssetRegistry", "EditorWidgets", "InputCore", "Projects", "Slate", "SlateCore", "SubobjectDataInterface", "ToolMenus", "ToolWidgets", "UnrealEd", // Concert "Concert", "ConcertClient", "ConcertSyncCore", "ConcertTransport", // For LogConcert } )
50 Записывает в ShortName значение "ConClShrSlt"
```

<a id="sym-225"></a>

## ConcertSharedSlate

Plugins/Developer/Concert/ConcertUI/ConcertSharedSlate/Source/ConcertSharedSlate/ConcertSharedSlate.Build.cs, строка 7 · method

```
ConcertSharedSlate(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в ShortName значение "ConShrSlate"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertSyncCore", "Core", "CoreUObject", "Slate", "UndoHistory", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertTransport", "ConcertSyncCore", "InputCore", "Json", "Projects", "SlateCore", "ToolMenus", "ToolWidgets" } )
37 Если Target.bBuildEditor
39   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine" // In editor builds, we want to display actors using their label. See DisplayUtils::GetObjectDisplayString } )
```

<a id="sym-226"></a>

## DirectoryPlaceholder

Plugins/Developer/DirectoryPlaceholder/Source/DirectoryPlaceholder/DirectoryPlaceholder.build.cs, строка 7 · method

```
DirectoryPlaceholder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ContentBrowser", "ContentBrowserData", "Core", "CoreUObject", "DeveloperSettings", "Engine", "Projects", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-227"></a>

## DumpGPUServices

Plugins/Developer/DumpGPUServices/Source/DumpGPUServices/DumpGPUServices.Build.cs, строка 9 · method

```
DumpGPUServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–45

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "Json", "HTTP", } )
27 Если Target.Type == TargetType.Editor
29   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", } )
39 Объявляет — ConfigHierarchy Config = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, null, Target.Platform);
40 Объявляет — string EngineDefaultUploadURLPattern = "";
41 Если Config.GetString("Rendering.DumpGPUServices", "EngineDefaultUploadURLPattern", out EngineDefaultUploadURLPattern)
43   Вызывает PrivateDefinitions.Add("DUMPGPU_SERVICES_DEFAULT_URL_PATTERN=\"" + EngineDefaultUploadURLPattern + "\"")
```

<a id="sym-228"></a>

## FieldNotificationTrace

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTrace/FieldNotificationTrace.Build.cs, строка 9 · method

```
FieldNotificationTrace(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "FieldNotification", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TraceLog", })
26 Если Target.bBuildEditor
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GameplayInsights", })
```

<a id="sym-229"></a>

## FieldNotificationTraceEditor

Plugins/Developer/FieldNotificationTrace/Source/FieldNotificationTraceEditor/FieldNotificationTraceEditor.Build.cs, строка 9 · method

```
FieldNotificationTraceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–33

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "FieldNotification", "FieldNotificationTrace", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GameplayInsights", "RewindDebuggerInterface", "RewindDebuggerRuntimeInterface", "Slate", "SlateCore", "TraceAnalysis", "TraceLog", "TraceServices", })
```

<a id="sym-230"></a>

## GPUReshape

Plugins/Developer/GPUReshape/Source/GPUReshape/GPUReshape.Build.cs, строка 13 · method

```
GPUReshape(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–54

```
15 Вызывает PublicDependencyModuleNames.AddAll( "InputDevice", "RenderCore" )
20 Вызывает PrivateDependencyModuleNames.AddAll( "Core", "CoreUObject", "Engine", "InputCore", "Projects", "RHI", "Json" )
30 Объявляет — string[] SourcePaths = [ "Source/Services/Loader/Include", "Source/Backends/DX12/Layer/Include", "Source/Backends/Vulkan/Layer/Include" ];
36 Вызывает PrivateIncludePaths.AddRange(SourcePaths.Select(Path => DirectoryReference.Combine( Unreal.RootDirectory, "Engine", "Source", "ThirdParty", "GPUReshape", "Source", Path ).FullName))
40 Если Target.bBuildEditor
42   Вызывает DynamicallyLoadedModuleNames.Add("LevelEditor")
44   Вызывает PrivateDependencyModuleNames.AddAll( "Slate", "SlateCore", "EditorFramework", "UnrealEd", "MainFrame", "GameProjectGeneration", "ToolMenus" )
```

<a id="sym-231"></a>

## GitSourceControl

Plugins/Developer/GitSourceControl/Source/GitSourceControl/GitSourceControl.Build.cs, строка 7 · method

```
GitSourceControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "SlateCore", "InputCore", "DesktopWidgets", "SourceControl", } )
22 Если Target.bBuildEditor == true
25   Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
26   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
27   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
30 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-232"></a>

## KDevelopSourceCodeAccess

Plugins/Developer/KDevelopSourceCodeAccess/Source/KDevelopSourceCodeAccess/KDevelopSourceCodeAccess.Build.cs, строка 7 · method

```
KDevelopSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SourceCodeAccess", "DesktopPlatform", } )
18 Если Target.bBuildEditor
20   Вызывает PrivateDependencyModuleNames.Add("HotReload")
23 Записывает в ShortName значение "KDevSCA"
```

<a id="sym-233"></a>

## N10XSourceCodeAccess

Plugins/Developer/N10XSourceCodeAccess/Source/N10XSourceCodeAccess/N10XSourceCodeAccess.Build.cs, строка 10 · method

```
N10XSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–30

```
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SourceCodeAccess", "DesktopPlatform", "Projects" } )
22 Если Target.bBuildEditor
24   Вызывает PrivateDependencyModuleNames.Add("HotReload")
27 Записывает в bBuildLocallyWithSNDBS значение true
29 Записывает в ShortName значение "10XSCA"
```

<a id="sym-234"></a>

## NamingTokens

Plugins/Developer/NamingTokens/Source/NamingTokens/NamingTokens.Build.cs, строка 7 · method

```
NamingTokens(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject" } )
26 Если Target.Type == TargetType.Editor
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd" } )
```

<a id="sym-235"></a>

## NamingTokensEditor

Plugins/Developer/NamingTokens/Source/NamingTokensEditor/NamingTokensEditor.Build.cs, строка 7 · method

```
NamingTokensEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "NamingTokens", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "BlueprintGraph", "Blutility", "CoreUObject", "EditorToolEvents", "Engine", "EngineAssetDefinitions", "InputCore", "Slate", "SlateCore", "Projects", "UnrealEd", } )
```

<a id="sym-236"></a>

## NamingTokensUI

Plugins/Developer/NamingTokens/Source/NamingTokensUI/NamingTokensUI.Build.cs, строка 7 · method

```
NamingTokensUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NamingTokens", "UMG" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "InputCore", "Slate", "SlateCore" } )
31 Если Target.Type == TargetType.Editor
33   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "UnrealEd", } )
```

<a id="sym-237"></a>

## NamingTokensUncookedOnly

Plugins/Developer/NamingTokens/Source/NamingTokensUncookedOnly/NamingTokensUncookedOnly.Build.cs, строка 7 · method

```
NamingTokensUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Blutility", "Core", "CoreUObject", "Engine", "NamingTokens", "UnrealEd", } )
```

<a id="sym-238"></a>

## NullSourceCodeAccess

Plugins/Developer/NullSourceCodeAccess/Source/NullSourceCodeAccess/NullSourceCodeAccess.Build.cs, строка 7 · method

```
NullSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "DesktopPlatform", "SourceCodeAccess" } )
18 Записывает в ShortName значение "NullSCA"
```

<a id="sym-239"></a>

## OneSkyLocalizationService

Plugins/Developer/OneSkyLocalizationService/Source/OneSkyLocalizationService/OneSkyLocalizationService.Build.cs, строка 7 · method

```
OneSkyLocalizationService(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "LocalizationService", "Json", "HTTP", "Serialization", "Localization", "LocalizationCommandletExecution", "MainFrame", } )
```

<a id="sym-240"></a>

## PerforceSourceControl

Plugins/Developer/PerforceSourceControl/Source/PerforceSourceControl/PerforceSourceControl.Build.cs, строка 7 · method

```
PerforceSourceControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в IWYUSupport значение IWYUSupport.KeepAsIsForNow
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SourceControl", "TypedElementFramework", } )
21 Если Target.bUsesSlate
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "Slate", "SlateCore" } )
32 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Perforce")
34 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac
36   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
37   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
40 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-241"></a>

## PixWinPlugin

Plugins/Developer/PixWinPlugin/Source/PixWinPlugin/PixWinPlugin.Build.cs, строка 10 · method

```
PixWinPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–45

```
12 Вызывает PublicDependencyModuleNames.AddAll( "InputDevice", "RenderCore" )
17 Вызывает PrivateDependencyModuleNames.AddAll( "Core", "CoreUObject", "Engine", "InputCore", "Projects", "RHI" )
26 Если Target.Configuration != UnrealTargetConfiguration.Shipping
28   Вызывает PrivateDependencyModuleNames.Add("WinPixEventRuntime")
31 Если Target.bBuildEditor == true
33   Вызывает DynamicallyLoadedModuleNames.Add("LevelEditor")
35   Вызывает PrivateDependencyModuleNames.AddAll( "Slate" , "SlateCore" , "EditorFramework" , "UnrealEd" , "MainFrame" , "GameProjectGeneration" , "ToolMenus" )
```

<a id="sym-242"></a>

## PlasticSourceControl

Plugins/Developer/PlasticSourceControl/Source/PlasticSourceControl/PlasticSourceControl.Build.cs, строка 7 · method

```
PlasticSourceControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "UnrealEd", "LevelEditor", "DesktopPlatform", "SourceControl", "SourceControlWindows", "XmlParser", "Projects", "AssetRegistry", "DeveloperSettings", "ToolMenus", "ContentBrowser", } )
32 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-243"></a>

## PluginUtils

Plugins/Developer/PluginUtils/Source/PluginUtils/PluginUtils.Build.cs, строка 7 · method

```
PluginUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Projects", "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "CoreUObject", "DesktopPlatform", "EditorScriptingUtilities", "Engine", "GameProjectGeneration", "GameplayTags", "SourceControl", "SubobjectDataInterface", "UnrealEd" } )
32 Если Target.bBuildEditor && Target.bCompilePython
34   Вызывает PrivateDependencyModuleNames.Add("PythonScriptPlugin")
35   Вызывает PublicDefinitions.Add("COMPILE_PYTHON=1")
38 Иначе
39   Вызывает PublicDefinitions.Add("COMPILE_PYTHON=0")
```

<a id="sym-244"></a>

## CommonLaunchExtensions

Plugins/Developer/ProjectLauncher/Source/CommonLaunchExtensions/CommonLaunchExtensions.Build.cs, строка 7 · method

```
CommonLaunchExtensions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–68

```
9 Вызывает PrivateDependencyModuleNames.AddRange( [ "Core", "CoreUObject", "Json", "Slate", "SlateCore", "Sockets", "TraceLog", "Projects", "ProjectLauncher", "DeveloperSettings", "ToolWidgets", "Zen", "HTTP", "InputCore", ])
27 Если Target.bBuildEditor
29   Вызывает PrivateDependencyModuleNames.AddRange( [ "UnrealEd", "Engine" ])
36 Если Target.Platform == UnrealTargetPlatform.Win64
38   Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Win64/crashpad_handler.exe")
39   Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Win64/zen.exe")
41   Если System.IO.Directory.Exists(System.IO.Path.Combine(EngineDirectory, "Binaries", "Win64", "zen.pdb"))
43     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Win64/zen.pdb")
46   Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Win64/zenserver.exe")
48   Если System.IO.Directory.Exists(System.IO.Path.Combine(EngineDirectory, "Binaries", "Win64", "zenserver.pdb"))
50     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Win64/zenserver.pdb")
53   Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/DotNET/OidcToken/win-x64/OidcToken.exe")
55 Иначе
55   Если Target.Platform == UnrealTargetPlatform.Linux
57     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Linux/zen")
58     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Linux/zenserver")
59     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/DotNET/OidcToken/linux-x64/OidcToken")
61   Иначе
61     Если Target.Platform == UnrealTargetPlatform.Mac
63       Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Mac/crashpad_handler")
64       Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Mac/zen")
65       Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/Mac/zenserver")
66       Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/DotNET/OidcToken/osx-x64/OidcToken")
```

<a id="sym-245"></a>

## ProjectLauncher

Plugins/Developer/ProjectLauncher/Source/ProjectLauncher/ProjectLauncher.Build.cs, строка 7 · method

```
ProjectLauncher(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PrivateDependencyModuleNames.AddRange( [ "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "ApplicationCore", "InputCore", "WorkspaceMenuStructure", "ToolWidgets", "TargetDeviceServices", "Projects", "DeveloperToolSettings", "Zen", "Json", ])
26 Вызывает PublicDependencyModuleNames.AddRange( [ "Slate", "SlateCore", "LauncherServices", ])
33 Если Target.bCompileAgainstEditor
35   Вызывает PrivateDependencyModuleNames.AddRange( [ "Engine", "AssetRegistry", ])
```

<a id="sym-246"></a>

## PropertyAccessNode

Plugins/Developer/PropertyAccessNode/Source/PropertyAccessNode/PropertyAccessNode.Build.cs, строка 7 · method

```
PropertyAccessNode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "GraphEditor", "BlueprintGraph", "Engine", "UnrealEd", "SlateCore", "InputCore", "KismetWidgets", "KismetCompiler", "PropertyAccessEditor", "AnimGraph", } )
```

<a id="sym-247"></a>

## RenderDocPlugin

Plugins/Developer/RenderDocPlugin/Source/RenderDocPlugin/RenderDocPlugin.Build.cs, строка 9 · method

```
RenderDocPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–53

```
11 Вызывает PrivateIncludePathModuleNames.AddRange([ "VulkanRHI", ])
15 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
17   Вызывает PrivateIncludePathModuleNames.AddRange([ "D3D11RHI", "D3D12RHI" ])
23 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" , "CoreUObject" , "Engine" , "InputCore" , "DesktopPlatform" , "Projects" , "RenderCore" , "InputDevice" , "RHI" // RHI module: required for accessing the UE flag GUsingNullRHI. , "DeveloperSettings" })
37 Если Target.bBuildEditor == true
39   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "LevelEditor" })
40   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Slate" , "SlateCore" , "EditorFramework" , "UnrealEd" , "MainFrame" , "GameProjectGeneration" , "ToolMenus" })
52 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "RenderDoc")
```

<a id="sym-248"></a>

## RiderSourceCodeAccess

Plugins/Developer/RiderSourceCodeAccess/Source/RiderSourceCodeAccess/RiderSourceCodeAccess.Build.cs, строка 7 · method

```
RiderSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
10 Вызывает PrivateDependencyModuleNames.AddRange( new [] { "Core", "SourceCodeAccess", "DesktopPlatform", "Projects", "Json", "Projects", "Slate", "SlateCore" } )
24 Если Target.Type == TargetType.Editor
26   Ветка препроцессора — #if UE_5_0_OR_LATER
27     Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
29   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
30   Вызывает PrivateDependencyModuleNames.Add("GameProjectGeneration")
```

<a id="sym-249"></a>

## FileSandboxCore

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxCore/FileSandboxCore.Build.cs, строка 7 · method

```
FileSandboxCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "FileUtilities", "Json", "JsonUtilities", "RenderCore", "SourceControl", })
27 Если Target.bUsesSlate
29   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "SlateCore" // Needed for source control proxy returning SNullWidget::NullWidget })
35 Если Target.bBuildEditor
38   Вызывает PrivateDefinitions.Add("UE_SANDBOX_WITH_DIRECTORY_WATCHER=1")
39   Вызывает PrivateDependencyModuleNames.Add("DirectoryWatcher")
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "EngineSettings", "UnrealEd" } )
51 Иначе
52   Вызывает PrivateDefinitions.Add("UE_SANDBOX_WITH_DIRECTORY_WATCHER=0")
```

<a id="sym-250"></a>

## FileSandboxUI

Plugins/Developer/Sandbox/FileSandbox/Source/FileSandboxUI/FileSandboxUI.Build.cs, строка 7 · method

```
FileSandboxUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "FileSandboxCore", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "SlateCore", "ToolWidgets" } )
```

<a id="sym-251"></a>

## SandboxedEditing

Plugins/Developer/Sandbox/SandboxedEditing/Source/SandboxedEditing/SandboxedEditing.Build.cs, строка 7 · method

```
SandboxedEditing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "ContentBrowser", "DesktopPlatform", "Engine", "FileSandboxCore", "FileSandboxUI", "FileUtilities", "InputCore", "NamingTokens", "Slate", "SlateCore", "SourceControl", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", } )
```

<a id="sym-252"></a>

## ShaderAudit

Plugins/Developer/ShaderToolkit/Source/ShaderAudit/ShaderAudit.Build.cs, строка 7 · method

```
ShaderAudit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ShaderAuditCore", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "ContentBrowser", "Core", "CoreUObject", "DesktopPlatform", "Engine", "EditorSubsystem", "InputCore", "MaterialValidation", "RenderCore", "RHI", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "TreeMap", "UnrealEd", "WorkspaceMenuStructure", } )
```

<a id="sym-253"></a>

## ShaderAuditCore

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/ShaderAuditCore.Build.cs, строка 7 · method

```
ShaderAuditCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "DesktopPlatform", "InputCore", "RenderCore", "RHI", "Slate", "SlateCore", "ToolWidgets", "TreeMap", "xxhash", } )
```

<a id="sym-254"></a>

## SubversionSourceControl

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/SubversionSourceControl.Build.cs, строка 8 · method

```
SubversionSourceControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "SlateCore", "SourceControl", "XmlParser", } )
20 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac
23   Перебор — foreach (string FilePath in Directory.EnumerateFiles(Target.UEThirdPartyBinariesDirectory + "svn/" + Target.Platform.ToString() + "/", "*", SearchOption.AllDirectories))
25     Вызывает RuntimeDependencies.Add(FilePath)
29 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-255"></a>

## SourceFilteringCore

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/SourceFilteringCore.Build.cs, строка 7 · method

```
SourceFilteringCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-256"></a>

## SourceFilteringEditor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/SourceFilteringEditor.Build.cs, строка 7 · method

```
SourceFilteringEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "InputCore", "TraceServices", "TraceInsights", "TraceAnalysis", "WorkspaceMenuStructure", "SourceFilteringCore", "PropertyPath", "GameplayInsights" } )
26 Если Target.bCompileAgainstEngine
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "SourceFilteringTrace" } )
36 Если Target.bBuildEditor
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", } )
```

<a id="sym-257"></a>

## SourceFilteringTrace

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringTrace/SourceFilteringTrace.Build.cs, строка 7 · method

```
SourceFilteringTrace(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TraceLog", "Engine", "SourceFilteringCore", "PropertyPath", "AssetRegistry", "DeveloperSettings" } )
22 Если Target.Type == TargetType.Editor
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd" } )
```

<a id="sym-258"></a>

## UObjectPlugin

Plugins/Developer/UObjectPlugin/Source/UObjectPlugin/UObjectPlugin.Build.cs, строка 7 · method

```
UObjectPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // ... add other public dependencies that you statically link with here ... } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
31 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-259"></a>

## VisualStudioCodeSourceCodeAccess

Plugins/Developer/VisualStudioCodeSourceCodeAccess/Source/VisualStudioCodeSourceCodeAccess/VisualStudioCodeSourceCodeAccess.Build.cs, строка 9 · method

```
VisualStudioCodeSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–66

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SourceCodeAccess", "DesktopPlatform", "Projects", } )
23 Если Target.bBuildEditor
25   Вызывает PrivateDependencyModuleNames.Add("HotReload")
28 Объявляет — bool bHasVisualStudioDTE = false;
29 Защищённый блок — try
33   Объявляет — string DTEKey = null;
34   Выбор ветви — switch (Target.WindowsPlatform.ToolChain)
35     Операция — { case WindowsCompiler.VisualStudio2022: DTEKey = "VisualStudio.DTE.17.0"; break; default: throw new Exception("Unknown visual studio version when mapping to DTEKey: " + Target.WindowsPlatform.ToolChain.ToString()); }
43   Если OperatingSystem.IsWindows()
45     Записывает в bHasVisualStudioDTE значение RegistryKey.OpenBaseKey(RegistryHive.ClassesRoot, RegistryView.Registry32).OpenSubKey(DTEKey) != null
49   Обработчик исключения — catch
51     Записывает в bHasVisualStudioDTE значение false
54 Если bHasVisualStudioDTE
56   Вызывает PublicDefinitions.Add("VSACCESSOR_HAS_DTE=1")
59 Иначе
60   Вызывает PublicDefinitions.Add("VSACCESSOR_HAS_DTE=0")
63 Записывает в bBuildLocallyWithSNDBS значение true
65 Записывает в ShortName значение "VSCSCA"
```

<a id="sym-260"></a>

## VisualStudioSetup

Plugins/Developer/VisualStudioSourceCodeAccess/Source/ThirdParty/VisualStudioSetup/VisualStudioSetup.Build.cs, строка 8 · method

```
VisualStudioSetup(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–17

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64
14   Вызывает PublicSystemIncludePaths.Add("$(ModuleDir)/include")
15   Вызывает PublicAdditionalLibraries.Add("$(ModuleDir)/v141/x64/Microsoft.VisualStudio.Setup.Configuration.Native.lib")
```

<a id="sym-261"></a>

## VisualStudioSourceCodeAccess

Plugins/Developer/VisualStudioSourceCodeAccess/Source/VisualStudioSourceCodeAccess/VisualStudioSourceCodeAccess.Build.cs, строка 9 · method

```
VisualStudioSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Записывает в IWYUSupport значение IWYUSupport.None
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SourceCodeAccess", "DesktopPlatform", "Projects", "Json", "VisualStudioSetup", "VisualStudioDTE" } )
27 Если Target.bBuildEditor
29   Вызывает PrivateDependencyModuleNames.Add("HotReload")
32 Записывает в bBuildLocallyWithSNDBS значение true
34 Записывает в ShortName значение "VSSCA"
```

<a id="sym-262"></a>

## XCodeSourceCodeAccess

Plugins/Developer/XCodeSourceCodeAccess/Source/XCodeSourceCodeAccess/XCodeSourceCodeAccess.Build.cs, строка 7 · method

```
XCodeSourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SourceCodeAccess", "DesktopPlatform" } )
20 Записывает в ShortName значение "XCodeSCA"
```

<a id="sym-263"></a>

## XcodeGPUDebuggerPlugin

Plugins/Developer/XcodeGPUDebuggerPlugin/Source/XcodeGPUDebuggerPlugin/XcodeGPUDebuggerPlugin.Build.cs, строка 9 · method

```
XcodeGPUDebuggerPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–45

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { })
14 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" , "CoreUObject" , "Engine" , "InputCore" , "DesktopPlatform" , "Projects" , "RenderCore" , "InputDevice" , "RHI" , "DeveloperSettings" , "MetalRHI" })
29 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
30 Вызывает PublicWeakFrameworks.Add("Metal")
32 Если Target.bBuildEditor == true
34   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "LevelEditor" })
35   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Slate" , "SlateCore" , "UnrealEd" , "MainFrame" , "GameProjectGeneration" , "ToolMenus" })
```

<a id="sym-264"></a>

## DiscoveryBeaconReceiver

Plugins/DiscoveryBeaconReceiver/Source/DiscoveryBeaconReceiver/DiscoveryBeaconReceiver.build.cs, строка 7 · method

```
DiscoveryBeaconReceiver(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Serialization" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Networking", "Sockets" } )
```

<a id="sym-265"></a>

## AssetManagerEditor

Plugins/Editor/AssetManagerEditor/Source/AssetManagerEditor/AssetManagerEditor.Build.cs, строка 7 · method

```
AssetManagerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "StatsViewer", } )
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "TargetPlatform", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CookMetadata", "Slate", "SlateCore", "ApplicationCore", "InputCore", "EditorFramework", "UnrealEd", "AssetRegistry", "Json", "CollectionManager", "ContentBrowser", "ContentBrowserData", "ContentBrowserAssetDataSource", "WorkspaceMenuStructure", "AssetDefinition", "AssetTools", "PropertyEditor", "GraphEditor", "BlueprintGraph", "KismetCompiler", "LevelEditor", "SandboxFile", "EditorWidgets", "TreeMap", "ToolMenus", "ToolWidgets", "TraceInsightsCore", "SourceControl", "SourceControlWindows", "UncontrolledChangelists", "Projects", "StatusBar", } )
63 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-266"></a>

## AssetReferenceRestrictions

Plugins/Editor/AssetReferenceRestrictions/Source/AssetReferenceRestrictions/AssetReferenceRestrictions.Build.cs, строка 7 · method

```
AssetReferenceRestrictions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "DeveloperToolSettings", "Engine", "EditorSubsystem", "UnrealEd", "EditorFramework", "Projects", "DataValidation", "Json" } )
```

<a id="sym-267"></a>

## AssetRegistryExport

Plugins/Editor/AssetRegistryExport/Source/AssetRegistryExport.Build.cs, строка 7 · method

```
AssetRegistryExport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SQLiteCore", "AssetRegistry", } )
```

<a id="sym-268"></a>

## AssetSearch

Plugins/Editor/AssetSearch/Source/AssetSearch.Build.cs, строка 7 · method

```
AssetSearch(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "StudioTelemetry" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SQLiteCore", "InputCore", "Slate", "SlateCore", "GameplayTags", "WorkspaceMenuStructure", "EditorFramework", "UnrealEd", "AssetRegistry", "JsonUtilities", "Projects", "PropertyPath", "UMG", "UMGEditor", "BlueprintGraph", "DeveloperSettings" } )
41 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", "MaterialEditor" } )
```

<a id="sym-269"></a>

## BlueprintHeaderView

Plugins/Editor/BlueprintHeaderView/Source/BlueprintHeaderView/BlueprintHeaderView.Build.cs, строка 7 · method

```
BlueprintHeaderView(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorStyle", "UnrealEd", "BlueprintGraph", "ApplicationCore", "DeveloperSettings", "WorkspaceMenuStructure", "ToolMenus", "AssetTools", } )
```

<a id="sym-270"></a>

## BlueprintMaterialTextureNodes

Plugins/Editor/BlueprintMaterialTextureNodes/Source/BlueprintMaterialTextureNodes/BlueprintMaterialTextureNodes.Build.cs, строка 8 · method

```
BlueprintMaterialTextureNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Engine", })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "ImageCore", "RHI", "UnrealEd", })
```

<a id="sym-271"></a>

## ChangelistReview

Plugins/Editor/ChangelistReview/Source/ChangelistReview.Build.cs, строка 7 · method

```
ChangelistReview(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "CoreUObject", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", "EditorFramework", "UnrealEd", "Kismet", "EditorStyle", "ToolMenus", "SourceControl", "InputCore", "HTTP", "Json" } )
34 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Perforce")
36 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac
38   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
39   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
```

<a id="sym-272"></a>

## ColorGradingEditor

Plugins/Editor/ColorGrading/Source/ColorGradingEditor/ColorGradingEditor.build.cs, строка 8 · method

```
ColorGradingEditor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–40

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AdvancedWidgets", "SceneOutliner", "ObjectMixerEditor" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AppFramework", "Core", "CoreUObject", "CinematicCamera", "DetailCustomizations", "EditorStyle", "Engine", "InputCore", "LevelEditor", "PropertyEditor", "PropertyPath", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-273"></a>

## ConsoleVariablesEditor

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditor/ConsoleVariablesEditor.build.cs, строка 8 · method

```
ConsoleVariablesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–51

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "OutputLog" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "CoreUObject", "Concert", "ConcertSharedSlate", "ConcertSyncClient", "ConcertSyncCore", "ConcertTransport", "ConsoleVariablesEditorRuntime", "ContentBrowser", "Engine", "EditorStyle", "EditorWidgets", "InputCore", "Kismet", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure" } )
```

<a id="sym-274"></a>

## ConsoleVariablesEditorRuntime

Plugins/Editor/ConsoleVariablesEditor/Source/ConsoleVariablesEditorRuntime/ConsoleVariablesEditorRuntime.build.cs, строка 8 · method

```
ConsoleVariablesEditorRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "MovieSceneTracks", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "SlateCore" } )
```

<a id="sym-275"></a>

## ContentBrowserAliasDataSource

Plugins/Editor/ContentBrowser/ContentBrowserAliasDataSource/Source/ContentBrowserAliasDataSource/ContentBrowserAliasDataSource.Build.cs, строка 7 · method

```
ContentBrowserAliasDataSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в ShortName значение "CBADS"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Core", "CoreUObject", "ContentBrowserAssetDataSource", "ContentBrowserData" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "Engine" } )
31 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-276"></a>

## ContentBrowserAssetDataSource

Plugins/Editor/ContentBrowser/ContentBrowserAssetDataSource/Source/ContentBrowserAssetDataSource/ContentBrowserAssetDataSource.Build.cs, строка 7 · method

```
ContentBrowserAssetDataSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в ShortName значение "CBAssetDataSource"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ContentBrowserData", } )
19 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ApplicationCore", "AssetRegistry", "AssetTools", "CollectionManager", "ContentBrowser", "Engine", "EditorFramework", "UnrealEd", "EditorWidgets", "Projects", "ToolMenus", "ToolWidgets", "Slate", "SlateCore", "InputCore", "Json", "SourceControl", "SourceControlWindows", } )
53 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-277"></a>

## ContentBrowserClassDataSource

Plugins/Editor/ContentBrowser/ContentBrowserClassDataSource/Source/ContentBrowserClassDataSource/ContentBrowserClassDataSource.Build.cs, строка 7 · method

```
ContentBrowserClassDataSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в ShortName значение "CBClassDataSource"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ContentBrowserData", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "CollectionManager", "UnrealEd", "Projects", "GameProjectGeneration", "ToolMenus", "Slate", "SlateCore", } )
```

<a id="sym-278"></a>

## ContentBrowserFileDataSource

Plugins/Editor/ContentBrowser/ContentBrowserFileDataSource/Source/ContentBrowserFileDataSource/ContentBrowserFileDataSource.Build.cs, строка 7 · method

```
ContentBrowserFileDataSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в ShortName значение "CBFileDataSource"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ContentBrowserData", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "Slate", "SlateCore", "SourceControl", "SourceControlWindows", "ToolMenus", "UnrealEd", "UncontrolledChangelists", } )
33 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DirectoryWatcher", } )
40 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "DirectoryWatcher", } )
```

<a id="sym-279"></a>

## CryptoKeys

Plugins/Editor/CryptoKeys/Source/CryptoKeys/CryptoKeys.Build.cs, строка 7 · method

```
CryptoKeys(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ApplicationCore", "Engine", "EditorFramework", "UnrealEd", "CryptoKeysOpenSSL", "Slate", "SlateCore", "GameProjectGeneration", "DeveloperToolSettings" })
```

<a id="sym-280"></a>

## CryptoKeysOpenSSL

Plugins/Editor/CryptoKeys/Source/CryptoKeysOpenSSL/CryptoKeysOpenSSL.Build.cs, строка 7 · method

```
CryptoKeysOpenSSL(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PrivateIncludePathModuleNames.Add("CryptoKeys")
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "OpenSSL" } )
25 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
```

<a id="sym-281"></a>

## CurveEditorTools

Plugins/Editor/CurveEditorTools/Source/CurveEditorTools/CurveEditorTools.Build.cs, строка 7 · method

```
CurveEditorTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CurveEditor", "Engine", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "SlateCore", "Slate", "SequencerWidgets", "EditorFramework", "UnrealEd", "CoreUObject", "AudioMixer", "SignalProcessing", "EditorStyle", "TweeningUtils", "TweeningUtilsEditor", } )
```

<a id="sym-282"></a>

## DataValidation

Plugins/Editor/DataValidation/Source/DataValidation/DataValidation.Build.cs, строка 7 · method

```
DataValidation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "TargetPlatform", "EditorSubsystem", "DeveloperSettings" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "AssetRegistry", "Json", "CollectionManager", "ContentBrowser", "WorkspaceMenuStructure", "AssetTools", "PropertyEditor", "GraphEditor", "LevelEditor", "BlueprintGraph", "KismetCompiler", "SandboxFile", "Blutility", "ToolMenus", "TypedElementRuntime", "SourceControl", "UncontrolledChangelists", "RHI", "EditorToolEvents", "TelemetryUtils", } )
```

<a id="sym-283"></a>

## DisplayClusterLaunchEditor

Plugins/Editor/DisplayClusterLaunch/Source/DisplayClusterLaunchEditor/DisplayClusterLaunchEditor.build.cs, строка 8 · method

```
DisplayClusterLaunchEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–55

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "OutputLog", "PlacementMode" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "Concert", "ConcertClient", "ConcertTransport", "CoreUObject", "ConcertSyncClient", "ConsoleVariablesEditor", "ConsoleVariablesEditorRuntime", "ContentBrowser", "DisplayCluster", "DisplayClusterConfiguration", "Engine", "EditorStyle", "EditorWidgets", "InputCore", "Kismet", "Messaging", "MultiUserClient", "Networking", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UdpMessaging", "UnrealEd", "WorkspaceMenuStructure" } )
```

<a id="sym-284"></a>

## EditorDebugTools

Plugins/Editor/EditorDebugTools/Source/EditorDebugTools/EditorDebugTools.Build.cs, строка 7 · method

```
EditorDebugTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "InputCore", "CoreUObject", "Engine", "Slate", "SlateCore", "SourceCodeAccess", "WorkspaceMenuStructure", "AppFramework", } )
33 Если Target.Configuration != UnrealTargetConfiguration.Shipping
35   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SlateReflector", } )
41   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "SlateReflector", } )
```

<a id="sym-285"></a>

## EditorScriptingUtilities

Plugins/Editor/EditorScriptingUtilities/Source/EditorScriptingUtilities/EditorScriptingUtilities.Build.cs, строка 8 · method

```
EditorScriptingUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Core", "CoreUObject", "Engine", "StaticMeshEditor", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "MainFrame", "MeshDescription", "RawMesh", "Slate", "SlateCore", "StaticMeshDescription", "EditorFramework", "UnrealEd", "SkeletalMeshUtilitiesCommon", "LevelEditor", "SkeletalMeshEditor", "PhysicsCore", "PhysicsUtilities", } )
```

<a id="sym-286"></a>

## EditorSysConfigAssistant

Plugins/Editor/EditorSysConfigAssistant/Source/EditorSysConfigAssistant/EditorSysConfigAssistant.Build.cs, строка 7 · method

```
EditorSysConfigAssistant(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UnrealEd", "InputCore", "InteractiveToolsFramework", // ... add other public dependencies that you statically link with here ... } )
39 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "ToolWidgets", "WorkspaceMenuStructure", "EditorSubsystem", // ... add private dependencies that you statically link with here ... } )
55 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-287"></a>

## EngineAssetDefinitions

Plugins/Editor/EngineAssetDefinitions/Source/EngineAssetDefinitions.Build.cs, строка 7 · method

```
EngineAssetDefinitions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–85

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "SkeletalMeshEditor", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "ContentBrowser", "ContentBrowserData", "JsonObjectGraph", "AssetDefinition", "UnrealEd", "ToolMenus", "CoreUObject", "RHI", "Engine", "AssetRegistry", "AssetTools", "SlateCore", "InputCore", "Slate", "Kismet", "DesktopPlatform", "Foliage", "Landscape", "MaterialEditor", "PhysicsCore", "Kismet", "GameProjectGeneration", "AnimationBlueprintEditor", "ToolWidgets", "SourceControl", "Blutility", "UMGEditor", "ToolWidgets", "BlueprintGraph" } )
59 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "VirtualTexturingEditor", "CurveAssetEditor", "StaticMeshEditor", "TextureEditor", "MaterialEditor", "PhysicsAssetEditor", "FontEditor", "DataTableEditor", "CurveTableEditor", } )
73 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "VirtualTexturingEditor", "CurveAssetEditor", "StaticMeshEditor", "TextureEditor", "PhysicsAssetEditor", "FontEditor", "DataTableEditor", "CurveTableEditor", } )
```

<a id="sym-288"></a>

## FacialAnimation

Plugins/Editor/FacialAnimation/Source/FacialAnimation/FacialAnimation.Build.cs, строка 7 · method

```
FacialAnimation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "AudioExtensions", "AudioMixer" } )
```

<a id="sym-289"></a>

## FacialAnimationEditor

Plugins/Editor/FacialAnimation/Source/FacialAnimationEditor/FacialAnimationEditor.Build.cs, строка 7 · method

```
FacialAnimationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "FacialAnimation", "SlateCore", "Slate", "EditorFramework", "UnrealEd", "AudioEditor", "WorkspaceMenuStructure", "DesktopPlatform", "PropertyEditor", "TargetPlatform", "Persona", } )
```

<a id="sym-290"></a>

## GameplayTagsEditor

Plugins/Editor/GameplayTagsEditor/Source/GameplayTagsEditor/GameplayTagsEditor.Build.cs, строка 7 · method

```
GameplayTagsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–62

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", } )
15 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AssetTools", "AssetRegistry", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... "ApplicationCore", "Core", "CoreUObject", "Engine", "ApplicationCore", "AssetDefinition", "AssetTools", "AssetRegistry", "GameplayTags", "InputCore", "Slate", "SlateCore", "EditorStyle", "BlueprintGraph", "KismetCompiler", "GraphEditor", "ContentBrowser", "ContentBrowserData", "MainFrame", "EditorFramework", "UnrealEd", "SourceControl", "ToolMenus", "SettingsEditor", "ToolWidgets", "EditorWidgets", } )
56 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "PropertyEditor", "Settings" } )
```

<a id="sym-291"></a>

## BspMode

Plugins/Editor/GeometryMode/Source/BspMode/BspMode.Build.cs, строка 7 · method

```
BspMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", } )
21 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PropertyEditor", "PlacementMode", } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "PlacementMode", } )
```

<a id="sym-292"></a>

## GeometryMode

Plugins/Editor/GeometryMode/Source/GeometryMode/GeometryMode.Build.cs, строка 7 · method

```
GeometryMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BSPUtils", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "RenderCore", "LevelEditor", "NavigationSystem", "EditorSubsystem", "Projects", } )
28 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PropertyEditor", } )
```

<a id="sym-293"></a>

## TextureAlignMode

Plugins/Editor/GeometryMode/Source/TextureAlignMode/TextureAlignMode.Build.cs, строка 7 · method

```
TextureAlignMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "Engine", "GeometryMode", "SlateCore", "UnrealEd", "GeometryMode", } )
```

<a id="sym-294"></a>

## IntroTutorials

Plugins/Editor/GuidedTutorials/Source/IntroTutorials/IntroTutorials.Build.cs, строка 7 · method

```
IntroTutorials(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–62

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // @todo Mac: for some reason CoreUObject and Engine are needed to link in debug on Mac "InputCore", "Slate", "SlateCore", "Documentation", "GraphEditor", "BlueprintGraph", "MessageLog", "ApplicationCore" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "EditorFramework", "UnrealEd", "Kismet", "PlacementMode", "SlateCore", "Settings", "PropertyEditor", "DesktopPlatform", "AssetTools", "SourceCodeAccess", "ContentBrowser", "LevelEditor", "AssetRegistry", "Analytics", "ToolMenus", "GameProjectGeneration", } )
47 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MainFrame", "TargetPlatform", "TargetDeviceServices", "LauncherServices", } )
56 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "LauncherServices", } )
```

<a id="sym-295"></a>

## ImageWidgets

Plugins/Editor/ImageWidgets/Source/ImageWidgets/ImageWidgets.Build.cs, строка 10 · method

```
ImageWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–43

```
12 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( [ "Core", "Slate", "SlateCore", "UnrealEd" ] )
23 Вызывает PrivateDependencyModuleNames.AddRange( [ "ApplicationCore", "CoreUObject", "Engine", "InputCore" ] )
32 Объявляет — bool bBuildColorViewerSample = ForceBuildColorViewerSample || Target.Configuration == UnrealTargetConfiguration.Debug;
33 Если bBuildColorViewerSample
35   Вызывает PrivateDependencyModuleNames.AddRange( [ "Projects", "WorkspaceMenuStructure" ] )
42 Вызывает PublicDefinitions.Add(bBuildColorViewerSample ? "IMAGE_WIDGETS_BUILD_COLOR_VIEWER_SAMPLE=1" : "IMAGE_WIDGETS_BUILD_COLOR_VIEWER_SAMPLE=0")
```

<a id="sym-296"></a>

## LandscapePatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/LandscapePatch.Build.cs, строка 7 · method

```
LandscapePatch(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Landscape", "Engine", } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "RHI", "Projects", // IPluginManager "Renderer", } )
46 Если Target.bBuildEditor
48   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // These are for some fix-up operations to transition patches to a newer // system and delete some old actors (triggered by user). "LevelEditor", "TypedElementRuntime", "UnrealEd", // FScopedTransaction } )
```

<a id="sym-297"></a>

## LandscapePatchEditorOnly

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/LandscapePatchEditorOnly.Build.cs, строка 7 · method

```
LandscapePatchEditorOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "LandscapePatch", "Projects", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-298"></a>

## LiveUpdateForSlate

Plugins/Editor/LiveUpdateForSlate/Source/LiveUpdateForSlate/LiveUpdateForSlate.Build.cs, строка 7 · method

```
LiveUpdateForSlate(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "MainFrame", "Settings", "SettingsEditor", "Slate", "SlateCore", "UnrealEd", } )
32 Если Target.bWithLiveCoding
34   Вызывает PrivateDependencyModuleNames.Add("LiveCoding")
```

<a id="sym-299"></a>

## PortableObjectFileDataSource

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/PortableObjectFileDataSource.Build.cs, строка 7 · method

```
PortableObjectFileDataSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в ShortName значение "POFileDataSource"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowserFileDataSource", "Localization", } )
```

<a id="sym-300"></a>

## MacGraphicsSwitching

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/MacGraphicsSwitching.Build.cs, строка 7 · method

```
MacGraphicsSwitching(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "LevelEditor", "Slate" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyEditor", "SlateCore", "EditorFramework", "UnrealEd" } )
33 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "Settings", "SettingsEditor" } )
42 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MainFrame", "Settings", "SettingsEditor" } )
```

<a id="sym-301"></a>

## MaterialAnalyzer

Plugins/Editor/MaterialAnalyzer/Source/MaterialAnalyzer.Build.cs, строка 7 · method

```
MaterialAnalyzer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "WorkspaceMenuStructure" } )
14 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "PropertyEditor", "DesktopPlatform", "ToolWidgets", })
28 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetManagerEditor" })
```

<a id="sym-302"></a>

## MaterialAssetWizard

Plugins/Editor/MaterialAssetWizard/Source/MaterialAssetWizard/MaterialAssetWizard.Build.cs, строка 7 · method

```
MaterialAssetWizard(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UserAssetTagsEditor", "UnrealEd" // ... add other public dependencies that you statically link with here ... } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "MaterialEditor" // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-303"></a>

## MaterialValidation

Plugins/Editor/MaterialValidation/Source/MaterialValidation.Build.cs, строка 7 · method

```
MaterialValidation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetDefinition", "Core", "CoreUObject", "DataValidation", "DeveloperSettings", "Engine", "Projects", "PropertyEditor", "InputCore", "MaterialEditor", "RHI", "Slate", "SlateCore", "SourceControl", "UnrealEd", })
```

<a id="sym-304"></a>

## MeshLODToolset

Plugins/Editor/MeshLODToolset/Source/MeshLODToolset/MeshLODToolset.Build.cs, строка 7 · method

```
MeshLODToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–67

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", "GeometryCore", "DynamicMesh", "MeshConversion", "MeshConversionEngineTypes", "MeshDescription", "StaticMeshDescription", "ModelingComponents", "ModelingComponentsEditorOnly", "MeshModelingToolsExp", "GeometryFlowCore", "GeometryFlowMeshProcessing", "GeometryFlowMeshProcessingEditor", // ... add other public dependencies that you statically link with here ... } )
46 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RenderCore", "UnrealEd", "EditorScriptingUtilities", "Slate", "SlateCore", "AssetDefinition" // ... add private dependencies that you statically link with here ... } )
61 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-305"></a>

## MobileLauncherProfileWizard

Plugins/Editor/MobileLauncherProfileWizard/Source/MobileLauncherProfileWizard/MobileLauncherProfileWizard.Build.cs, строка 7 · method

```
MobileLauncherProfileWizard(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LauncherServices", "CoreUObject", "TargetPlatform", "DesktopPlatform", "Json", "Slate", "SlateCore", "InputCore", "AppFramework", "Projects", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-306"></a>

## ModelViewViewModelPreview

Plugins/Editor/ModelViewViewModelPreview/Source/ModelViewViewModelPreview/ModelViewViewModelPreview.Build.cs, строка 7 · method

```
ModelViewViewModelPreview(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "UMGWidgetPreview", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedWidgets", "ApplicationCore", "Core", "CoreUObject", "DesktopPlatform", "FieldNotification", "Json", "InputCore", "MessageLog", "ModelViewViewModel", "ModelViewViewModelBlueprint", "Projects", "Slate", "SlateCore", "UMG", "UMGWidgetPreview", })
```

<a id="sym-307"></a>

## ModelingToolsEditorMode

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/ModelingToolsEditorMode.Build.cs, строка 7 · method

```
ModelingToolsEditorMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "RHI", "Slate", "SlateCore", "Engine", "InputCore", "EditorFramework", "UnrealEd", "ContentBrowserData", "StatusBar", "Projects", "TypedElementRuntime", "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "GeometryFramework", "GeometryCore", "GeometryProcessingInterfaces", "DynamicMesh", "ModelingComponents", "ModelingComponentsEditorOnly", "MeshModelingTools", "MeshModelingToolsExp", "MeshModelingToolsEditorOnly", "MeshModelingToolsEditorOnlyExp", "MeshLODToolset", "ToolWidgets", "EditorWidgets", "ModelingEditorUI", "WidgetRegistration", "DeveloperSettings", "PropertyEditor", "ToolMenus", "EditorConfig", "ToolPresetAsset", "ToolPresetEditor", "EditorConfig", "StylusInput", // ... add private dependencies that you statically link with here ... } )
63 Вызывает PublicDefinitions.Add("WITH_PROXYLOD=" + (Target.Platform == UnrealTargetPlatform.Win64 ? '1' : '0'))
64 Вызывает PrivateDefinitions.Add("ENABLE_STYLUS_SUPPORT=" + (Target.Platform == UnrealTargetPlatform.Win64 ? '1' : '0'))
```

<a id="sym-308"></a>

## LightMixer

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/LightMixer.build.cs, строка 8 · method

```
LightMixer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "OutputLog", "ObjectMixerEditor", "PropertyEditor" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "CoreUObject", "ContentBrowser", "Engine", "EditorStyle", "EditorWidgets", "InputCore", "Kismet", "Projects", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure" } )
```

<a id="sym-309"></a>

## ObjectMixerEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/ObjectMixerEditor.build.cs, строка 8 · method

```
ObjectMixerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–63

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "OutputLog", "PropertyEditor", "SceneOutliner" } )
22 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "PlacementMode", } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AdvancedWidgets", "ApplicationCore", "AssetRegistry", "AssetTools", "CoreUObject", "ContentBrowser", "DeveloperSettings", "Engine", "EditorConfig", "EditorStyle", "EditorWidgets", "EngineAssetDefinitions", "InputCore", "Kismet", "LevelEditor", "LevelSequence", "Projects", "Sequencer", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "TypedElementFramework", "TypedElementRuntime", "UMG", "UnrealEd", "WorkspaceMenuStructure", "SourceControl", } )
```

<a id="sym-310"></a>

## PluginBrowser

Plugins/Editor/PluginBrowser/Source/PluginBrowser/PluginBrowser.Build.cs, строка 7 · method

```
PluginBrowser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "UnrealEd" } )
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // @todo Mac: for some reason CoreUObject and Engine are needed to link in debug on Mac "InputCore", "Engine", "Slate", "SlateCore", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PluginUtils", "Projects", "EditorFramework", "UnrealEd", "PropertyEditor", "SharedSettingsWidgets", "DirectoryWatcher", "GameProjectGeneration", "MainFrame", "UATHelper", "AssetTools", "Json", "ToolWidgets", "ToolMenus", "EditorWidgets", "ContentBrowser", "ContentBrowserData", } )
48 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DesktopPlatform", } )
```

<a id="sym-311"></a>

## PLUGIN_NAME

Plugins/Editor/PluginBrowser/Templates/Advanced/Source/PLUGIN_NAME/PLUGIN_NAME.Build.cs, строка 7 · method

```
PLUGIN_NAME(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
51 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-312"></a>

## PLUGIN_NAME

Plugins/Editor/PluginBrowser/Templates/Basic/Source/PLUGIN_NAME/PLUGIN_NAME.Build.cs, строка 7 · method

```
PLUGIN_NAME(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
51 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-313"></a>

## PLUGIN_NAME

Plugins/Editor/PluginBrowser/Templates/Blank/Source/PLUGIN_NAME/PLUGIN_NAME.Build.cs, строка 7 · method

```
PLUGIN_NAME(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
46 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-314"></a>

## PLUGIN_NAME

Plugins/Editor/PluginBrowser/Templates/BlueprintLibrary/Source/PLUGIN_NAME/PLUGIN_NAME.Build.cs, строка 7 · method

```
PLUGIN_NAME(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
46 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-315"></a>

## PLUGIN_NAME

Plugins/Editor/PluginBrowser/Templates/EditorMode/Source/PLUGIN_NAME/PLUGIN_NAME.Build.cs, строка 7 · method

```
PLUGIN_NAME(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–59

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "EditorStyle", "UnrealEd", "LevelEditor", "InteractiveToolsFramework", "EditorInteractiveToolsFramework" // ... add private dependencies that you statically link with here ... } )
53 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-316"></a>

## PLUGIN_NAME

Plugins/Editor/PluginBrowser/Templates/ThirdPartyLibrary/Source/PLUGIN_NAME/PLUGIN_NAME.Build.cs, строка 7 · method

```
PLUGIN_NAME(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PLUGIN_NAMELibrary", "Projects" // ... add other public dependencies that you statically link with here ... } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
44 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-317"></a>

## PLUGIN_NAMELibrary

Plugins/Editor/PluginBrowser/Templates/ThirdPartyLibrary/Source/ThirdParty/PLUGIN_NAMELibrary/PLUGIN_NAMELibrary.Build.cs, строка 8 · method

```
PLUGIN_NAMELibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Записывает в Type значение ModuleType.External
11 Вызывает PublicSystemIncludePaths.Add("$(ModuleDir)/Public")
13 Если Target.Platform == UnrealTargetPlatform.Win64
16   Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "x64", "Release", "ExampleLibrary.lib"))
19   Вызывает PublicDelayLoadDLLs.Add("ExampleLibrary.dll")
22   Вызывает RuntimeDependencies.Add("$(PluginDir)/Binaries/ThirdParty/PLUGIN_NAMELibrary/Win64/ExampleLibrary.dll")
24 Иначе
24   Если Target.Platform == UnrealTargetPlatform.Mac
26     Вызывает PublicDelayLoadDLLs.Add(Path.Combine(ModuleDirectory, "Mac", "Release", "libExampleLibrary.dylib"))
27     Вызывает RuntimeDependencies.Add("$(PluginDir)/Source/ThirdParty/PLUGIN_NAMELibrary/Mac/Release/libExampleLibrary.dylib")
29   Иначе
29     Если Target.Platform == UnrealTargetPlatform.Linux
31       Объявляет — string ExampleSoPath = Path.Combine("$(PluginDir)", "Binaries", "ThirdParty", "PLUGIN_NAMELibrary", "Linux", "x86_64-unknown-linux-gnu", "libExampleLibrary.so");
32       Вызывает PublicAdditionalLibraries.Add(ExampleSoPath)
33       Вызывает PublicDelayLoadDLLs.Add(ExampleSoPath)
34       Вызывает RuntimeDependencies.Add(ExampleSoPath)
```

<a id="sym-318"></a>

## ProxyLODMeshReduction

Plugins/Editor/ProxyLODPlugin/Source/ProxyLOD/ProxyLODMeshReduction.Build.cs, строка 7 · method

```
ProxyLODMeshReduction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
9 Записывает в bEnableExceptions значение true
10 Записывает в bDisableAutoRTFMInstrumentation значение true
13 Записывает в bUseRTTI значение true
15 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
21 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
27 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TraceLog", "Core", "CoreUObject", "Engine", "InputCore", "UnrealEd", "RawMesh", "MeshDescription", "StaticMeshDescription", "MeshUtilities", "MaterialUtilities", "PropertyEditor", "SlateCore", "Slate", "RenderCore", "RHI", "QuadricMeshReduction" // ... add other public dependencies that you statically link with here ... } )
51 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", // ... add private dependencies that you statically link with here ... } )
59 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelTBB", "UVAtlas", "DirectXMesh", "OpenVDB" )
```

<a id="sym-319"></a>

## DirectXMesh

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/DirectXMesh.Build.cs, строка 12 · method

```
DirectXMesh(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–76

```
15 Записывает в Type значение ModuleType.External
18 Записывает в CppCompileWarningSettings.UndefinedIdentifierWarningLevel значение WarningLevel.Off
19 Записывает в bUseRTTI значение true
22 Объявляет — bool bDebugPaths = true;
26 Если Target.Platform == UnrealTargetPlatform.Win64
28   Объявляет — string HeaderDir = ModuleDirectory + "/DirectXMeshCode";
31   Если bDebugPaths
33     Если !Directory.Exists(HeaderDir)
35       Объявляет — string Err = string.Format("UVAtlas SDK not found in {0}", HeaderDir);
36       Вызывает System.Console.WriteLine(Err)
37       Выбрасывает исключение — throw new BuildException(Err);
41   Вызывает PublicSystemIncludePaths.Add(HeaderDir)
44   Объявляет — string LibDirName = ModuleDirectory + "/Deploy/";
45   Обновляет LibDirName операцией += с "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName() + "/lib/" + Target.Architecture.WindowsLibDir + "/"
47   Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
49   Если bDebug
51     Обновляет LibDirName операцией += с "Debug/"
54   Иначе
55     Обновляет LibDirName операцией += с "Release/"
58   Если bDebugPaths
61     Если !File.Exists(LibDirName + "DirectXMesh.lib")
63       Объявляет — string Err = string.Format("DirectXMesh.lib not found in {0}", LibDirName);
64       Вызывает System.Console.WriteLine(Err)
65       Выбрасывает исключение — throw new BuildException(Err);
68   Вызывает PublicAdditionalLibraries.Add(LibDirName + "DirectXMesh.lib")
71 Иначе
72   Объявляет — string Err = "Wrong build env!";
73   Вызывает System.Console.WriteLine(Err)
74   Выбрасывает исключение — throw new BuildException(Err);
```

<a id="sym-320"></a>

## UVAtlas

Plugins/Editor/ProxyLODPlugin/Source/ThirdParty/UVAtlas.Build.cs, строка 12 · method

```
UVAtlas(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–76

```
15 Записывает в Type значение ModuleType.External
18 Записывает в CppCompileWarningSettings.UndefinedIdentifierWarningLevel значение WarningLevel.Off
19 Записывает в bUseRTTI значение true
22 Объявляет — bool bDebugPaths = true;
26 Если Target.Platform == UnrealTargetPlatform.Win64
28   Объявляет — string UVAtlasHeaderDir = ModuleDirectory + "/UVAtlasCode/UVAtlas/inc";
31   Если bDebugPaths
33     Если !Directory.Exists(UVAtlasHeaderDir)
35       Объявляет — string Err = string.Format("UVAtlas SDK not found in {0}", UVAtlasHeaderDir);
36       Вызывает System.Console.WriteLine(Err)
37       Выбрасывает исключение — throw new BuildException(Err);
41   Вызывает PublicSystemIncludePaths.Add(UVAtlasHeaderDir)
44   Объявляет — string LibDirName = ModuleDirectory + "/Deploy/";
45   Обновляет LibDirName операцией += с "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName() + "/lib/" + Target.Architecture.WindowsLibDir + "/"
47   Объявляет — bool bDebug = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT);
49   Если bDebug
51     Обновляет LibDirName операцией += с "Debug/"
54   Иначе
55     Обновляет LibDirName операцией += с "Release/"
58   Если bDebugPaths
61     Если !File.Exists(LibDirName + "UVAtlas.lib")
63       Объявляет — string Err = string.Format("UVAtlas.lib not found in {0}", LibDirName);
64       Вызывает System.Console.WriteLine(Err)
65       Выбрасывает исключение — throw new BuildException(Err);
68   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibDirName, "UVAtlas.lib"))
71 Иначе
72   Объявляет — string Err = "Wrong build env!";
73   Вызывает System.Console.WriteLine(Err)
74   Выбрасывает исключение — throw new BuildException(Err);
```

<a id="sym-321"></a>

## SampleToolsEditorMode

Plugins/Editor/SampleToolsEditorMode/Source/SampleToolsEditorMode.Build.cs, строка 7 · method

```
SampleToolsEditorMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { //"ContentBrowser" // ... add public include paths required here ... } )
19 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "ContentBrowser", "LevelEditor", "InteractiveToolsFramework", "EditorInteractiveToolsFramework" // ... add private dependencies that you statically link with here ... } )
54 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-322"></a>

## ScriptableToolsEditorMode

Plugins/Editor/ScriptableToolsEditorMode/Source/ScriptableToolsEditorMode/ScriptableToolsEditorMode.Build.cs, строка 7 · method

```
ScriptableToolsEditorMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–89

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Slate", "SlateCore", "Engine", "InputCore", "UnrealEd", "EditorFramework", "ToolWidgets", "EditorWidgets", "DeveloperSettings", "PropertyEditor", "StatusBar", "Projects", "Core", "PhysicsCore", "RenderCore", "GeometryCore", "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "ScriptableToolsFramework", "EditorScriptableToolsFramework", "ModelingComponentsEditorOnly", "ModelingComponents", "WidgetRegistration" } )
62 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "AssetRegistry", "KismetWidgets" } )
72 Если Target.bBuildDeveloperTools
74   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ToolWidgets" } )
82 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-323"></a>

## SequencerAnimTools

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/SequencerAnimTools.Build.cs, строка 7 · method

```
SequencerAnimTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "SlateCore", "ControlRig", "ControlRigEditor" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Constraints", "Engine", "InputCore", "UnrealEd", "LevelEditor", "EditorFramework", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", "MovieScene", "MovieSceneTracks", "MovieSceneTools", "Sequencer", "LevelSequence", "LevelSequenceEditor", } )
```

<a id="sym-324"></a>

## SpeedTreeImporter

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/SpeedTreeImporter.Build.cs, строка 7 · method

```
SpeedTreeImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "MainFrame", "MeshDescription", "StaticMeshDescription" } )
26 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SpeedTree")
28 Если Target.bUseHeaderUnitsForPch
30   Записывает в PCHUsage значение PCHUsageMode.NoPCHs
```

<a id="sym-325"></a>

## StaticMeshEditorModeling

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/StaticMeshEditorModeling.Build.cs, строка 7 · method

```
StaticMeshEditorModeling(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–62

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "CoreUObject", "EditorInteractiveToolsFramework", "EditorFramework", "InteractiveToolsFramework", "MeshLODToolset", "ModelingComponentsEditorOnly", "ModelingToolsEditorMode", "Slate", "SlateCore", "StaticMeshEditor", "MeshModelingToolsExp", "ToolMenus", "UnrealEd", } )
55 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-326"></a>

## StylusInput

Plugins/Editor/StylusInput/Source/StylusInput/StylusInput.Build.cs, строка 7 · method

```
StylusInput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( [ "Core", "CoreUObject", "EditorSubsystem", "Engine", "Slate", "UnrealEd", ] )
20 Вызывает PrivateDependencyModuleNames.AddRange( [ "SlateCore", ] )
```

<a id="sym-327"></a>

## StylusInputDebugWidget

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/StylusInputDebugWidget.Build.cs, строка 7 · method

```
StylusInputDebugWidget(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateDependencyModuleNames.AddRange( [ "Core", "Engine", "Slate", "SlateCore", "StylusInput", "UnrealEd", "WorkspaceMenuStructure" ] )
```

<a id="sym-328"></a>

## StylusInputMac

Plugins/Editor/StylusInput/Source/StylusInputMac/StylusInputMac.Build.cs, строка 7 · method

```
StylusInputMac(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( [ "Core", "Slate", "SlateCore", "StylusInput" ] )
20 Вызывает PublicFrameworks.AddRange( [ "IOKit", "CoreFoundation", "Foundation" ] )
```

<a id="sym-329"></a>

## StylusInputRealTimeStylus

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/StylusInputRealTimeStylus.Build.cs, строка 7 · method

```
StylusInputRealTimeStylus(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( [ "Core", "Slate", "SlateCore", "StylusInput" ] )
```

<a id="sym-330"></a>

## StylusInputWintab

Plugins/Editor/StylusInput/Source/StylusInputWintab/StylusInputWintab.Build.cs, строка 7 · method

```
StylusInputWintab(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( [ "Core", "ApplicationCore", "Slate", "SlateCore", "StylusInput", "Wintab" ] )
```

<a id="sym-331"></a>

## UMGWidgetPreview

Plugins/Editor/UMGWidgetPreview/Source/UMGWidgetPreview/UMGWidgetPreview.Build.cs, строка 7 · method

```
UMGWidgetPreview(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "AssetDefinition", "BlueprintGraph", "ContentBrowser", "Core", "CoreUObject", "DataValidation", "EditorSubsystem", "Engine", "FieldNotification", "InputCore", "MessageLog", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "UMG", "UMGEditor", "UnrealEd", })
```

<a id="sym-332"></a>

## UVEditor

Plugins/Editor/UVEditor/Source/UVEditor/UVEditor.Build.cs, строка 7 · method

```
UVEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–79

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "UnrealEd", "InputCore", "InteractiveToolsFramework", "MeshModelingToolsExp", "GeometryProcessingInterfaces" // For supporting launching the UVEditor directly from Modeling Tools or elsewhere // ... add other public dependencies that you statically link with here ... } )
41 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "AdvancedPreviewScene", "ContentBrowser", "DynamicMesh", "EditorFramework", // FEditorModeInfo "EditorInteractiveToolsFramework", "EditorSubsystem", "GeometryCore", "LevelEditor", "ModelingComponentsEditorOnly", // Static/skeletal mesh tool targets "ModelingComponents", "ModelingEditorUI", "StatusBar", "ToolMenus", "ToolWidgets", "UVEditorTools", "UVEditorToolsEditorOnly", "WorkspaceMenuStructure", "TextureUtilitiesCommon", "GeometryAlgorithms" // ... add private dependencies that you statically link with here ... } )
73 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-333"></a>

## UVEditorTools

Plugins/Editor/UVEditor/Source/UVEditorTools/UVEditorTools.Build.cs, строка 7 · method

```
UVEditorTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–66

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InteractiveToolsFramework", // ... add other public dependencies that you statically link with here ... } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // NOTE: UVEditorTools is a separate module so that it doesn't rely on the editor. // So, do not add editor dependencies here. "Engine", "SlateCore", "RenderCore", "RHI", "DynamicMesh", "GeometryCore", "InputCore", // EKey "GeometryAlgorithms", "ModelingComponents", "ModelingOperators", "TextureUtilitiesCommon" // ... add private dependencies that you statically link with here ... } )
60 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-334"></a>

## UVEditorToolsEditorOnly

Plugins/Editor/UVEditor/Source/UVEditorToolsEditorOnly/UVEditorToolsEditorOnly.Build.cs, строка 7 · method

```
UVEditorToolsEditorOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–90

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", // ... add other public dependencies that you statically link with here ... } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // NOTE: UVEditorTools is a separate module so that it doesn't rely on the editor. // So, do not add editor dependencies here. "CoreUObject", "Engine", "Slate", "SlateCore", "UnrealEd", "MeshModelingTools", "MeshModelingToolsExp", "DynamicMesh", "GeometryCore", "ModelingComponents", "ModelingOperators", "ModelingOperatorsEditorOnly", "MeshModelingToolsEditorOnly", "UVEditorTools", "ToolWidgets", "EditorWidgets", "ModelingEditorUI", "PropertyEditor", "MeshDescription", "StaticMeshDescription", "MeshConversion", "GeometryAlgorithms", // required for constrained Delaunay triangulation "MeshUtilitiesCommon", // required by uvlayoutop // ... add private dependencies that you statically link with here ... } )
72 Объявляет — bool bWithProxyLOD = Target.Platform == UnrealTargetPlatform.Win64;
73 Вызывает PrivateDefinitions.Add("WITH_PROXYLOD=" + (bWithProxyLOD ? '1' : '0'))
74 Если bWithProxyLOD
76   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ProxyLODMeshReduction", // currently Win64-only } )
84 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-335"></a>

## WaveformEditor

Plugins/Editor/WaveformEditor/Source/WaveformEditor/WaveformEditor.build.cs, строка 10 · method

```
WaveformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–49

```
12 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AudioExtensions", "AudioSynesthesiaCore", "AudioWidgets", "Core", "CoreUObject", "ContentBrowser", "DeveloperSettings", "EditorScriptingUtilities", "EditorStyle", "Engine", "InputCore", "SignalProcessing", "Slate", "SlateCore", "ToolMenus", "UnrealEd", "WaveformEditorWidgets", "WaveformTransformations", "WaveformTransformationsWidgets" } )
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AudioEditor", "ClassViewer", "PropertyEditor", } )
```

<a id="sym-336"></a>

## WaveformEditorWidgets

Plugins/Editor/WaveformEditor/Source/WaveformEditorWidgets/WaveformEditorWidgets.build.cs, строка 10 · method

```
WaveformEditorWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–33

```
12 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AudioWidgets", "ContentBrowser", "Core", "CoreUObject", "DeveloperSettings", "EditorStyle", "Engine", "InputCore", "SignalProcessing", "Slate", "SlateCore", "ToolMenus", "UMG", "WaveformTransformationsWidgets", } )
```

<a id="sym-337"></a>

## WaveformTransformations

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/WaveformTransformations.build.cs, строка 9 · method

```
WaveformTransformations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AudioSynesthesiaCore", "Core", "CoreUObject", "Engine", "InputCore", "PropertyEditor", "SignalProcessing", "UnrealEd" } )
```

<a id="sym-338"></a>

## WaveformTransformationsWidgets

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/WaveformTransformationsWidgets.build.cs, строка 9 · method

```
WaveformTransformationsWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AudioWidgets", "ContentBrowser", "Core", "CoreUObject", "DeveloperSettings", "EditorStyle", "Engine", "InputCore", "PropertyEditor", "Slate", "SignalProcessing", "SlateCore", "ToolMenus", "UnrealEd", "UMG", "WaveformTransformations", } )
```

<a id="sym-339"></a>

## WorldPartitionHLODUtilities

Plugins/Editor/WorldPartitionHLODUtilities/Source/WorldPartitionHLODUtilities.Build.cs, строка 7 · method

```
WorldPartitionHLODUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–62

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
13 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Public/WorldPartition/HLOD/Builders"))
14 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Public/WorldPartition/HLOD/Utilities"))
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "ImageWrapper", "ImageWriteQueue", "Json", "JsonUtilities", "MaterialBaking", "MaterialUtilities", "MeshDescription", "MeshMergeUtilities", "RenderCore", "RHI", "ScreenShotComparison", "ScreenShotComparisonTools", "Slate", "SlateCore", "StaticMeshDescription", "WorldPartitionEditor" } )
47 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GeometryProcessingInterfaces" } )
54 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MeshUtilities", "MeshReductionInterface", "GeometryProcessingInterfaces", } )
```

<a id="sym-340"></a>

## EnhancedInput

Plugins/EnhancedInput/Source/EnhancedInput/EnhancedInput.Build.cs, строка 7 · method

```
EnhancedInput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "DeveloperSettings", "GameplayTags", } )
```

<a id="sym-341"></a>

## InputBlueprintNodes

Plugins/EnhancedInput/Source/InputBlueprintNodes/InputBlueprintNodes.Build.cs, строка 7 · method

```
InputBlueprintNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "InputEditor", })
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "Engine", "EnhancedInput", "GraphEditor", "InputCore", "KismetCompiler", "PropertyEditor", "Slate", "SlateCore", "UnrealEd", "UMGEditor", "UMG", "DataValidation" } )
```

<a id="sym-342"></a>

## InputEditor

Plugins/EnhancedInput/Source/InputEditor/InputEditor.Build.cs, строка 7 · method

```
InputEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EnhancedInput", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ApplicationCore", "BlueprintGraph", "Core", "CoreUObject", "DetailCustomizations", "Engine", "GraphEditor", "InputCore", "KismetCompiler", "PropertyEditor", "SharedSettingsWidgets", "Slate", "SlateCore", "UnrealEd", "AssetTools", "DeveloperSettings", "EditorSubsystem", "ToolMenus", "ContentBrowser", "SourceControl", "GameplayTags", } )
```

<a id="sym-343"></a>

## AxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/AxFImporter.Build.cs, строка 16 · method

```
AxFImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 16–119

```
18 Записывает в bLegalToDistributeObjectCode значение true
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "Core", "RenderCore", "ImageCore", "CoreUObject", "Engine", "MessageLog", "EditorFramework", "UnrealEd", "Slate", "SlateCore", "MainFrame", "InputCore", "MaterialEditor", "Projects" } )
41 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
47 Объявляет — string AfxSdkVersion = "1.8.1";
49 Если Target.Platform == UnrealTargetPlatform.Win64
51   Объявляет — string AxFDllName = $"AxFDecoding.{AfxSdkVersion}.dll";
53   Вызывает PublicDelayLoadDLLs.Add(AxFDllName)
54   Объявляет — string ModulePath = Path.Combine(EngineDirectory, "Plugins/Enterprise/AxFImporter/Binaries/ThirdParty/AxF", Target.Platform.ToString(), AxFDllName);
55   Если !File.Exists(ModulePath)
57     Объявляет — string Err = string.Format("AxF Decoding dll '{0}' not found.", ModulePath);
58     Вызывает System.Console.WriteLine(Err)
59     Выбрасывает исключение — throw new BuildException(Err);
61   Вызывает RuntimeDependencies.Add(ModulePath)
64 Если Directory.Exists(ThirdPartyPath)
68   Объявляет — string[] Libs = { $"AxF-Decoding-SDK-{AfxSdkVersion}" };
69   Объявляет — string[] StaticLibNames = { "AxFDecoding" };
71   Перебор — foreach (string Lib in Libs)
73     Объявляет — string IncludePath = Path.Combine(ThirdPartyPath, Lib, "include");
74     Если Directory.Exists(IncludePath)
76       Вызывает PublicSystemIncludePaths.Add(IncludePath)
79     Иначе
80       Завершает вызов без значения
84   Вызывает PrivateDefinitions.Add("USE_AXFSDK")
85   Вызывает PrivateDefinitions.Add($"AFX_SDK_VERSION=\"{AfxSdkVersion}\"")
87   Объявляет — string TargetPlatform = "Windows.x64";
88   Объявляет — string TargetExtension = "lib";
89   Если Target.Platform == UnrealTargetPlatform.Win64
91     Вызывает PublicDefinitions.Add("MI_PLATFORM_WINDOWS")
93   Иначе
93     Если Target.Platform == UnrealTargetPlatform.Linux
95       Записывает в TargetPlatform значение "Linux.x64"
96       Записывает в TargetExtension значение "so"
98     Иначе
98       Если Target.Platform == UnrealTargetPlatform.Mac
100         Записывает в TargetPlatform значение "MacOSX.x64"
101         Записывает в TargetExtension значение "dylib"
105   Цикл — for (int i = 0; i < Libs.Length; ++i)
107     Объявляет — string LibName = StaticLibNames[i];
108     Если LibName == ""
110       Переходит к следующей итерации — continue;
113     Обновляет LibName операцией += с "." + TargetExtension
115     Объявляет — string LibPath = Path.Combine(ThirdPartyPath, Libs[i], TargetPlatform, "lib", LibName);
116     Вызывает PublicAdditionalLibraries.Add(LibPath)
```

<a id="sym-344"></a>

## DataprepCore

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/DataprepCore.Build.cs, строка 7 · method

```
DataprepCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "BlueprintGraph", "Core", "CoreUObject", "DatasmithContent", "EditorFramework", "EditorScriptingUtilities", "EditorStyle", "EditorWidgets", "Engine", "GraphEditor", "InputCore", "InterchangeCore", "InterchangeEngine", "InterchangeFactoryNodes", "KismetCompiler", "LevelSequence", "MeshDescription", "MessageLog", "PropertyEditor", "RenderCore", "RHI", "Slate", "SlateCore", "StaticMeshDescription", "UnrealEd", "VariantManagerContent", } )
```

<a id="sym-345"></a>

## DataprepEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/DataprepEditor.Build.cs, строка 7 · method

```
DataprepEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "ApplicationCore", "AssetRegistry", "AssetDefinition", "AssetTools", "BlueprintGraph", "Blutility", "Core", "CoreUObject", "ContentBrowser", "DataprepCore", "DesktopPlatform", "EditorFramework", "EditorStyle", "EditorWidgets", "EditorWidgets", "Engine", "GraphEditor", "InputCore", "Kismet", "KismetCompiler", "KismetWidgets", "Landscape", "MainFrame", "MeshDescription", "MeshUtilities", "MeshUtilitiesCommon", "MessageLog", "Projects", "PropertyEditor", "RHI", "SceneOutliner", "Slate", "SlateCore", "StatsViewer", "ToolMenus", "ToolWidgets", "UnrealEd", "SubobjectEditor", "SubobjectDataInterface", "RenderCore", } )
56 Вызывает PrivateIncludePaths.AddRange( new string[] { "DataprepCore/Private/Shared", })
```

<a id="sym-346"></a>

## DataprepEditorScriptingUtilities

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/DataprepEditorScriptingUtilities.Build.cs, строка 7 · method

```
DataprepEditorScriptingUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataprepCore", "Engine", // Temporary "DataprepEditor", } )
```

<a id="sym-347"></a>

## DataprepLibraries

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/DataprepLibraries.Build.cs, строка 7 · method

```
DataprepLibraries(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "DataprepCore", "DataprepEditor", "DatasmithContent", "DerivedDataCache", "EditorFramework", "EditorScriptingUtilities", "Engine", "GraphEditor", "InputCore", "KismetCompiler", "LevelSequence", "MeshDescription", "Slate", "SlateCore", "StaticMeshDescription", "ToolMenus", "UnrealEd", "PhysicsCore", "StaticMeshEditor" } )
37 Вызывает PrivateIncludePaths.AddRange( new string[] { "DataprepCore/Private/Shared", } )
```

<a id="sym-348"></a>

## DatasmithC4DTranslator

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/DatasmithC4DTranslator.Build.cs, строка 9 · method

```
DatasmithC4DTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–75

```
11 Записывает в bRequiresPlatformSDK значение true
12 Записывает в bLegalToDistributeObjectCode значение true
13 Записывает в bUseUnity значение false
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "Core", "CoreUObject", "DatasmithCore", "Engine", "MeshDescription", "StaticMeshDescription", "Imath", } )
29 Если Target.Type == TargetType.Editor
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DatasmithExporter", "Slate", "SlateCore", "EditorStyle", } )
42 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DatasmithContent", "DatasmithTranslator" } )
52 Если !(Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture == UnrealArch.Arm64)
55   Объявляет — string MelangeSDKLocation = Path.Combine(EngineDirectory, "Restricted/NotForLicensees/Source/ThirdParty/Enterprise/Melange/20.004_RBMelange20.0_259890");
58   Если !Directory.Exists(MelangeSDKLocation)
60     Записывает в MelangeSDKLocation значение System.Environment.GetEnvironmentVariable("Melange_SDK")
64   Если Directory.Exists(MelangeSDKLocation)
66     Вызывает PublicDefinitions.Add("_MELANGE_SDK_")
67     Вызывает PrivateDependencyModuleNames.Add("MelangeSDK")
71 Если Target.WindowsPlatform.Compiler == WindowsCompiler.Clang
73   Вызывает PublicDefinitions.Add("WITH_CLANG_COMPILER")
```

<a id="sym-349"></a>

## CADInterfaces

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/CADInterfaces.Build.cs, строка 9 · method

```
CADInterfaces(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–44

```
11 Записывает в bEnableExceptions значение true
12 Записывает в bLegalToDistributeObjectCode значение true
13 Записывает в bUseUnity значение false
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CADKernel", "CADLibrary", "CADTools", "DatasmithCore", "Json", } )
28 Объявляет — bool bHasTechSoft = System.Type.GetType("TechSoft") != null;
30 Если Target.Platform == UnrealTargetPlatform.Win64 && bHasTechSoft
32   Вызывает PublicDependencyModuleNames.Add("TechSoft")
36 Иначе
36   Если Target.Platform == UnrealTargetPlatform.Linux
38     Объявляет — string TechSoftPath = Path.Combine(EngineDirectory, "Restricted/NotForLicensees/Source/ThirdParty/Enterprise/TechSoft/TechSoft.Build.cs");
39     Если File.Exists(TechSoftPath)
41       Вызывает PublicDependencyModuleNames.Add("TechSoft")
```

<a id="sym-350"></a>

## CADKernelSurface

Plugins/Enterprise/DatasmithCADImporter/Source/CADKernelSurface/CADKernelSurface.Build.cs, строка 9 · method

```
CADKernelSurface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CADKernel", "CADLibrary", "CADTools", "CoreUObject", "DatasmithContent", "DatasmithCore", "DatasmithTranslator", "Engine", "MeshDescription", "ParametricSurface", "StaticMeshDescription", } )
```

<a id="sym-351"></a>

## CADLibrary

Plugins/Enterprise/DatasmithCADImporter/Source/CADLibrary/CADLibrary.Build.cs, строка 9 · method

```
CADLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–27

```
11 Записывает в bLegalToDistributeObjectCode значение true
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CADTools", "CADKernel", "DatasmithCore", "DynamicMesh", "MeshConversion", "MeshDescription", "GeometryCore", "StaticMeshDescription" } )
```

<a id="sym-352"></a>

## CADTools

Plugins/Enterprise/DatasmithCADImporter/Source/CADTools/CADTools.Build.cs, строка 9 · method

```
CADTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–24

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DatasmithCore" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-353"></a>

## DatasmithCADTranslator

Plugins/Enterprise/DatasmithCADImporter/Source/DatasmithCADTranslator/DatasmithCADTranslator.Build.cs, строка 9 · method

```
DatasmithCADTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–36

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CADKernelSurface", "CADInterfaces", "CADLibrary", "CADTools", "DatasmithCore", "DatasmithContent", "DatasmithDispatcher", "DatasmithTranslator", "Engine", "MeshDescription", "ParametricSurface", "Sockets", } )
```

<a id="sym-354"></a>

## DatasmithDispatcher

Plugins/Enterprise/DatasmithCADImporter/Source/DatasmithDispatcher/DatasmithDispatcher.Build.cs, строка 9 · method

```
DatasmithDispatcher(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Sockets", "CADInterfaces", "CADTools", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-355"></a>

## DatasmithOpenNurbsTranslator

Plugins/Enterprise/DatasmithCADImporter/Source/DatasmithOpenNurbsTranslator/DatasmithOpenNurbsTranslator.Build.cs, строка 10 · method

```
DatasmithOpenNurbsTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–54

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CADInterfaces", "CADKernel", "CADKernelSurface", "CADLibrary", "CADTools", "DatasmithCore", "DatasmithContent", "DatasmithTranslator", "Engine", "MeshDescription", "ParametricSurface", "StaticMeshDescription", } )
38 Если System.Type.GetType("OpenNurbs6") != null
40   Вызывает PrivateDependencyModuleNames.Add("OpenNurbs6")
43 Если Target.Type == TargetType.Editor
45   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", "UnrealEd", } )
```

<a id="sym-356"></a>

## DatasmithPLMXMLTranslator

Plugins/Enterprise/DatasmithCADImporter/Source/DatasmithPLMXMLTranslator/DatasmithPLMXMLTranslator.Build.cs, строка 11 · method

```
DatasmithPLMXMLTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–51

```
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CADInterfaces", "CADKernelSurface", "CADLibrary", "CADTools", "DatasmithCADTranslator", // for DatasmithMeshBuilder "DatasmithContent", "DatasmithCore", "DatasmithDispatcher", "DatasmithTranslator", "Engine", "MeshDescription", "ParametricSurface", "XmlParser", } )
41 Если Target.bBuildEditor == true
43   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", "UnrealEd", } )
```

<a id="sym-357"></a>

## DatasmithWireTranslator

Plugins/Enterprise/DatasmithCADImporter/Source/DatasmithWireTranslator/DatasmithWireTranslator.Build.cs, строка 8 · method

```
DatasmithWireTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DatasmithContent", "DatasmithTranslator", "ParametricSurface", } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", "UnrealEd", } )
```

<a id="sym-358"></a>

## ParametricSurface

Plugins/Enterprise/DatasmithCADImporter/Source/ParametricSurface/ParametricSurface.Build.cs, строка 9 · method

```
ParametricSurface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CADInterfaces", "CADKernel", "CADLibrary", "CADTools", "DatasmithContent", "DatasmithTranslator", "Engine", "Json", "MeshDescription", "StaticMeshDescription", } )
```

<a id="sym-359"></a>

## ParametricSurfaceExtension

Plugins/Enterprise/DatasmithCADImporter/Source/ParametricSurfaceExtension/ParametricSurfaceExtension.Build.cs, строка 9 · method

```
ParametricSurfaceExtension(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–49

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "CADLibrary", "DatasmithContent", "Engine", "MeshDescription", "ParametricSurface", "PhysicsCore", "StaticMeshDescription", } )
32 Если Target.bBuildEditor
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowser", "DataprepCore", "DatasmithImporter", "EditorFramework", "Slate", "SlateCore", "StaticMeshEditor", "ToolMenus", "UnrealEd", } )
```

<a id="sym-360"></a>

## WireInterfaceBase

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 8 · method

```
WireInterfaceBase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–65

```
11 Записывает в bUseUnity значение false
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CADInterfaces", "CADKernel", "CADKernelSurface", "CADLibrary", "CADTools", "DatasmithContent", "DatasmithCore", "DatasmithTranslator", "DatasmithWireTranslator", "Engine", "MeshDescription", "GeometryCore", "ParametricSurface", "StaticMeshDescription", } )
43 Если Target.bBuildEditor == true
45   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", "UnrealEd", } )
54 Вызывает PublicDefinitions.Add(GetAliasDefinition())
55 Вызывает PublicDefinitions.Add($"UE_DATASMITHWIRETRANSLATOR_NAMESPACE={GetAliasDefinition()}Namespace")
56 Вызывает PublicDefinitions.Add($"UE_DATASMITHWIRETRANSLATOR_MODULE_NAME={GetType().Name}")
57 Вызывает PublicDefinitions.Add($"UE_OPENMODEL_MAJOR_VERSION={GetMajorVersion()}")
58 Вызывает PublicDefinitions.Add($"UE_OPENMODEL_MINOR_VERSION={GetMinorVersion()}")
59 Вызывает PublicDefinitions.Add("WIRE_THINFACE_ENABLED=0")
61 Если System.Type.GetType(GetAliasVersion()) != null
63   Вызывает PrivateDependencyModuleNames.Add(GetAliasVersion())
```

<a id="sym-361"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 67 · method

```
GetAliasVersion()
```

Явное объявление · строки 67–67

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-362"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 68 · method

```
GetAliasDefinition()
```

Явное объявление · строки 68–68

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-363"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 69 · method

```
GetMajorVersion()
```

Явное объявление · строки 69–69

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-364"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 70 · method

```
GetMinorVersion()
```

Явное объявление · строки 70–70

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-365"></a>

## WireInterface2020

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 76 · method

```
WireInterface2020(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 76–80

```
79 Вызывает PublicDefinitions.Add("IS_MAIN_MODULE")
```

<a id="sym-366"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 82 · method

```
GetAliasVersion()
```

AST · строки 82–85

```
84 Возвращает "OpenModel2020"
```

<a id="sym-367"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 87 · method

```
GetAliasDefinition()
```

AST · строки 87–90

```
89 Возвращает "OPEN_MODEL_2020"
```

<a id="sym-368"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 92 · method

```
GetMajorVersion()
```

AST · строки 92–95

```
94 Возвращает 2020
```

<a id="sym-369"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2020.Build.cs, строка 97 · method

```
GetMinorVersion()
```

AST · строки 97–100

```
99 Возвращает 0
```

<a id="sym-370"></a>

## WireInterface2021_3

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2021_3.Build.cs, строка 8 · method

```
WireInterface2021_3(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-371"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2021_3.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2021_3"
```

<a id="sym-372"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2021_3.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2021_3"
```

<a id="sym-373"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2021_3.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2021
```

<a id="sym-374"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2021_3.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 3
```

<a id="sym-375"></a>

## WireInterface2022

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022.Build.cs, строка 8 · method

```
WireInterface2022(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-376"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2022"
```

<a id="sym-377"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2022"
```

<a id="sym-378"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2022
```

<a id="sym-379"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 0
```

<a id="sym-380"></a>

## WireInterface2022_1

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_1.Build.cs, строка 8 · method

```
WireInterface2022_1(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-381"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_1.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2022_1"
```

<a id="sym-382"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_1.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2022_1"
```

<a id="sym-383"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_1.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2022
```

<a id="sym-384"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_1.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 1
```

<a id="sym-385"></a>

## WireInterface2022_2

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_2.Build.cs, строка 8 · method

```
WireInterface2022_2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-386"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_2.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2022_2"
```

<a id="sym-387"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_2.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2022_2"
```

<a id="sym-388"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_2.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2022
```

<a id="sym-389"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2022_2.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 2
```

<a id="sym-390"></a>

## WireInterface2023_0

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_0.Build.cs, строка 8 · method

```
WireInterface2023_0(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-391"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_0.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2023_0"
```

<a id="sym-392"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_0.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2023_0"
```

<a id="sym-393"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_0.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2023
```

<a id="sym-394"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_0.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 0
```

<a id="sym-395"></a>

## WireInterface2023_1

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_1.Build.cs, строка 8 · method

```
WireInterface2023_1(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-396"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_1.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2023_1"
```

<a id="sym-397"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_1.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2023_1"
```

<a id="sym-398"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_1.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2023
```

<a id="sym-399"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2023_1.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 1
```

<a id="sym-400"></a>

## WireInterface2024_1

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2024_1.Build.cs, строка 8 · method

```
WireInterface2024_1(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-401"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2024_1.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2024_1"
```

<a id="sym-402"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2024_1.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2024_1"
```

<a id="sym-403"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2024_1.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2024
```

<a id="sym-404"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2024_1.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 1
```

<a id="sym-405"></a>

## WireInterface2025_0

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2025_0.Build.cs, строка 8 · method

```
WireInterface2025_0(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-406"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2025_0.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2025_0"
```

<a id="sym-407"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2025_0.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2025_0"
```

<a id="sym-408"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2025_0.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2025
```

<a id="sym-409"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2025_0.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 0
```

<a id="sym-410"></a>

## WireInterface2026_0

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2026_0.Build.cs, строка 8 · method

```
WireInterface2026_0(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Пустое тело функции.
```

<a id="sym-411"></a>

## GetAliasVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2026_0.Build.cs, строка 13 · method

```
GetAliasVersion()
```

AST · строки 13–16

```
15 Возвращает "OpenModel2026_0"
```

<a id="sym-412"></a>

## GetAliasDefinition

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2026_0.Build.cs, строка 18 · method

```
GetAliasDefinition()
```

AST · строки 18–21

```
20 Возвращает "OPEN_MODEL_2026_0"
```

<a id="sym-413"></a>

## GetMajorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2026_0.Build.cs, строка 23 · method

```
GetMajorVersion()
```

AST · строки 23–26

```
25 Возвращает 2026
```

<a id="sym-414"></a>

## GetMinorVersion

Plugins/Enterprise/DatasmithCADImporter/Source/WireInterface/WireInterface2026_0.Build.cs, строка 28 · method

```
GetMinorVersion()
```

AST · строки 28–31

```
30 Возвращает 0
```

<a id="sym-415"></a>

## DatasmithContent

Plugins/Enterprise/DatasmithContent/Source/DatasmithContent/DatasmithContent.Build.cs, строка 7 · method

```
DatasmithContent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "Engine", "RenderCore", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Landscape", "LevelSequence", "MeshDescription", "Projects", "StaticMeshDescription", "VariantManagerContent", } )
33 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MainFrame", } )
39 Если Target.Type == TargetType.Editor
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd" } )
```

<a id="sym-416"></a>

## DatasmithContentEditor

Plugins/Enterprise/DatasmithContent/Source/DatasmithContentEditor/DatasmithContentEditor.Build.cs, строка 7 · method

```
DatasmithContentEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ContentBrowser", "Core", "CoreUObject", "DatasmithContent", "DesktopPlatform", "EditorFramework", "Engine", "Projects", "UnrealEd", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "PropertyEditor", "SlateCore", "Slate", "ToolMenus", "DetailCustomizations", } )
```

<a id="sym-417"></a>

## DatasmithDeltaGenTranslator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithDeltaGenTranslator/DatasmithDeltaGenTranslator.Build.cs, строка 11 · method

```
DatasmithDeltaGenTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–41

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DatasmithCore", "EditorFramework", "Engine", "FBX", "LevelSequence", "MeshDescription", "StaticMeshDescription", "UnrealEd", "XmlParser", } )
30 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DatasmithContent", "DatasmithTranslator", "DatasmithFBXTranslator" } )
40 Вызывает PrivateDefinitions.Add("WITH_DELTAGEN_DEBUG_CODE=1")
```

<a id="sym-418"></a>

## DatasmithFBXTranslator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithFBXTranslator/DatasmithFBXTranslator.Build.cs, строка 8 · method

```
DatasmithFBXTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–34

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DatasmithCore", "EditorFramework", "Engine", "LevelSequence", "MeshDescription", "StaticMeshDescription", "UnrealEd", // For UnFbx } )
24 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX" )
27 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DatasmithContent", "DatasmithTranslator" } )
```

<a id="sym-419"></a>

## DatasmithVREDTranslator

Plugins/Enterprise/DatasmithFBXImporter/Source/DatasmithVREDTranslator/DatasmithVREDTranslator.Build.cs, строка 11 · method

```
DatasmithVREDTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–40

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DatasmithCore", "EditorFramework", "Engine", "FBX", "LevelSequence", "MeshDescription", "UnrealEd", "XmlParser", } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DatasmithContent", "DatasmithFBXTranslator", "DatasmithTranslator", } )
39 Вызывает PrivateDefinitions.Add("WITH_VRED_DEBUG_CODE=1")
```

<a id="sym-420"></a>

## DatasmithExternalSource

Plugins/Enterprise/DatasmithImporter/Source/DatasmithExternalSource/DatasmithExternalSource.Build.cs, строка 7 · method

```
DatasmithExternalSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DirectLinkExtension", "ExternalSource", "DatasmithNativeTranslator", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DatasmithCore", "DatasmithTranslator", "Projects", } )
28 Если Target.Type == TargetType.Editor
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "DirectLinkExtensionEditor", "Slate", "UnrealEd", } )
```

<a id="sym-421"></a>

## DatasmithImporter

Plugins/Enterprise/DatasmithImporter/Source/DatasmithImporter/DatasmithImporter.Build.cs, строка 7 · method

```
DatasmithImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–74

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "ApplicationCore", "CinematicCamera", "ContentBrowser", "Core", "CoreUObject", "DesktopPlatform", "DirectLinkExtension", "EditorFramework", "EditorStyle", "EditorScriptingUtilities", "Engine", "Foliage", "FreeImage", "HTTP", "InputCore", "InterchangeCore", "InterchangeEngine", "InterchangeFactoryNodes", "InterchangeNodes", "Json", "Kismet", "Landscape", "LandscapeEditor", "LandscapeEditorUtilities", "LevelSequence", "MainFrame", "MaterialEditor", "MeshDescription", "MeshUtilities", "MeshUtilitiesCommon", "MessageLog", "MovieScene", "MovieSceneTracks", "PropertyEditor", "RenderCore", "RHI", "RawMesh", "Slate", "SlateCore", "SourceControl", "StaticMeshDescription", "ToolMenus", "UnrealEd", "VariantManager", "VariantManagerContent", } )
62 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DataprepCore", "DatasmithContent", "DatasmithCore", "DatasmithTranslator", "DatasmithContentEditor", "DirectLinkExtensionEditor", "ExternalSource", } )
```

<a id="sym-422"></a>

## DatasmithNativeTranslator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithNativeTranslator/DatasmithNativeTranslator.Build.cs, строка 7 · method

```
DatasmithNativeTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "DatasmithCore", "DatasmithTranslator", "MeshDescription", "RawMesh", "StaticMeshDescription", } )
```

<a id="sym-423"></a>

## DatasmithTranslator

Plugins/Enterprise/DatasmithImporter/Source/DatasmithTranslator/DatasmithTranslator.Build.cs, строка 7 · method

```
DatasmithTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DatasmithCore", "DatasmithContent", "XmlParser", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "MeshDescription", "RawMesh", "StaticMeshDescription", } )
```

<a id="sym-424"></a>

## DirectLinkExtension

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtension/DirectLinkExtension.Build.cs, строка 8 · method

```
DirectLinkExtension(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "InputCore", "UdpMessaging", // required for DirectLink networking } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DirectLink", "ExternalSource", } )
31 Если Target.Type == TargetType.Editor
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", } )
```

<a id="sym-425"></a>

## DirectLinkExtensionEditor

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkExtensionEditor/DirectLinkExtensionEditor.Build.cs, строка 8 · method

```
DirectLinkExtensionEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–47

```
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "InputCore", } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ContentBrowser", "Core", "CoreUObject", "DirectLink", "DirectLinkExtension", "ExternalSource", } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowserData", "EditorStyle", "EditorWidgets", "MainFrame", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-426"></a>

## DirectLinkTest

Plugins/Enterprise/DatasmithImporter/Source/DirectLinkTest/DirectLinkTest.Build.cs, строка 7 · method

```
DirectLinkTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
10 Вызывает PublicDependencyModuleNames.AddRange(new string[]{ "Core", "DatasmithCore", "DatasmithTranslator", "DirectLink", })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[]{ "CoreUObject", "Engine", })
```

<a id="sym-427"></a>

## ExternalSource

Plugins/Enterprise/DatasmithImporter/Source/ExternalSource/ExternalSource.build.cs, строка 7 · method

```
ExternalSource(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DatasmithTranslator", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DatasmithCore", } )
25 Если Target.Type == TargetType.Editor
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "UnrealEd", } )
```

<a id="sym-428"></a>

## GLTFExporter

Plugins/Enterprise/GLTFExporter/Source/GLTFExporter/GLTFExporter.Build.cs, строка 7 · method

```
GLTFExporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–92

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
20 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux || Target.Platform == UnrealTargetPlatform.Mac
22   Вызывает PublicDefinitions.Add("GLTF_EXPORT_ENABLE=1")
24   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "InterchangeImport", } )
32 Иначе
33   Вызывает PublicDefinitions.Add("GLTF_EXPORT_ENABLE=0")
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "RenderCore", "RHI", "ImageWrapper", "LevelSequence", "MovieScene", "MovieSceneTracks", "VariantManagerContent", "Projects", "EngineSettings", "Analytics", "Landscape", "InterchangeEngine", "InterchangeCore", "InterchangeFactoryNodes", "SkeletalMeshDescription" } )
58 Если Target.bBuildEditor
61   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MaterialBaking", } )
68   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "MessageLog", "Slate", "SlateCore", "MainFrame", "InputCore", "EditorStyle", "PropertyEditor", "ToolMenus", "ToolWidgets", "ContentBrowser", "MaterialUtilities", "MeshMergeUtilities", "MeshDescription", "StaticMeshDescription", "MeshMergeUtilities", } )
91 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-429"></a>

## LidarPointCloudEditor

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudEditor/LidarPointCloudEditor.Build.cs, строка 7 · method

```
LidarPointCloudEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "CoreUObject", "ContentBrowser", "ToolMenus", "Engine", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "KismetWidgets", "PropertyEditor", "ApplicationCore", "InputCore", "MainFrame", "LidarPointCloudRuntime", "Projects", "UMG", "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "AdvancedPreviewScene", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", "StatusBar", "MeshDescription", "StaticMeshDescription" } )
```

<a id="sym-430"></a>

## LidarPointCloudRuntime

Plugins/Enterprise/LidarPointCloud/Source/LidarPointCloudRuntime/LidarPointCloudRuntime.Build.cs, строка 9 · method

```
LidarPointCloudRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–82

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "Core", "Engine", "RenderCore", "Projects", "RHI", "InputCore", "GeometryCore", "MeshConversion", "MeshDescription", "StaticMeshDescription" } )
32 Если Target.bBuildEditor
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "PropertyEditor", "ContentBrowser", "AssetRegistry" } )
47 Объявляет — bool bSupportLibE57 = true;
50 Объявляет — bool bSupportLasZip = true;
52 Если Target.Platform == UnrealTargetPlatform.Win64
54   Если bSupportLasZip
56     Вызывает RuntimeDependencies.Add(Path.Combine(PluginDirectory, "Source", "ThirdParty", "LasZip", "Win64", "laszip.dll"))
59   Если bSupportLibE57
61     Вызывает RuntimeDependencies.Add(Path.Combine(PluginDirectory, "Source", "ThirdParty", "LibE57", "Win64", "xerces-c_3_2.dll"))
62     Вызывает RuntimeDependencies.Add(Path.Combine(PluginDirectory, "Source", "ThirdParty", "LibE57", "Win64", "E57UE4.dll"))
65 Иначе
65   Если Target.Platform == UnrealTargetPlatform.Mac
67     Если bSupportLasZip
69       Вызывает RuntimeDependencies.Add(Path.Combine(PluginDirectory, "Source", "ThirdParty", "LasZip", "Mac", "laszip.dylib"))
72     Записывает в bSupportLibE57 значение false
75   Иначе
76     Записывает в bSupportLasZip значение false
77     Записывает в bSupportLibE57 значение false
80 Вызывает AppendStringToPublicDefinition("LASZIPSUPPORTED", bSupportLasZip ? "1" : "0")
81 Вызывает AppendStringToPublicDefinition("LIBE57SUPPORTED", bSupportLibE57 ? "1" : "0")
```

<a id="sym-431"></a>

## MDLImporter

Plugins/Enterprise/MDLImporter/Source/MDLImporter/MDLImporter.Build.cs, строка 18 · method

```
MDLImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 18–135

```
20 Записывает в bLegalToDistributeObjectCode значение true
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "AssetTools", "Core", "RenderCore", "RHI", "ImageCore", "CoreUObject", "Engine", "MessageLog", "EditorFramework", "UnrealEd", "Slate", "SlateCore", "MainFrame", "InputCore", "MaterialEditor", "Projects" } )
45 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
51 Объявляет — List<string> RuntimeModuleNames = new List<string>();
52 Объявляет — string BinaryLibraryFolder = Path.Combine(EngineDirectory, "Plugins/Enterprise/MDLImporter/Binaries/ThirdParty/MDL", Target.Platform.ToString());
54 Если Target.Platform == UnrealTargetPlatform.Win64
56   Вызывает RuntimeModuleNames.Add("dds.dll")
57   Вызывает RuntimeModuleNames.Add("libmdl_sdk.dll")
58   Вызывает RuntimeModuleNames.Add("mdl_distiller.dll")
59   Вызывает RuntimeModuleNames.Add("nv_freeimage.dll")
61   Перебор — foreach (string RuntimeModuleName in RuntimeModuleNames)
63     Объявляет — string ModulePath = Path.Combine(BinaryLibraryFolder, RuntimeModuleName);
64     Если !File.Exists(ModulePath)
66       Объявляет — string Err = string.Format("MDL SDK module '{0}' not found.", ModulePath);
67       Вызывает System.Console.WriteLine(Err)
68       Выбрасывает исключение — throw new BuildException(Err);
71     Вызывает PublicDelayLoadDLLs.Add(RuntimeModuleName)
72     Вызывает RuntimeDependencies.Add(ModulePath)
76   Если Target.bSupportEditAndContinue && Target.WindowsPlatform.Compiler.IsMSVC()
78     Вызывает PrivateDefinitions.Add("MDL_MSVC_EDITCONTINUE_WORKAROUND=1")
81 Иначе
81   Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
83     Вызывает RuntimeModuleNames.Add("dds.so")
84     Вызывает RuntimeModuleNames.Add("libmdl_sdk.so")
85     Вызывает RuntimeModuleNames.Add("mdl_distiller.so")
86     Вызывает RuntimeModuleNames.Add("nv_freeimage.so")
88     Перебор — foreach (string RuntimeModuleName in RuntimeModuleNames)
90       Объявляет — string ModulePath = Path.Combine(BinaryLibraryFolder, RuntimeModuleName);
91       Если !File.Exists(ModulePath)
93         Объявляет — string Err = string.Format("MDL SDK module '{0}' not found.", ModulePath);
94         Вызывает System.Console.WriteLine(Err)
95         Выбрасывает исключение — throw new BuildException(Err);
98       Вызывает PublicDelayLoadDLLs.Add(ModulePath)
99       Вызывает RuntimeDependencies.Add(ModulePath)
103 Если Directory.Exists(ThirdPartyPath)
106   Объявляет — string[] Libs = { "mdl-sdk-349500.8766a"};
107   Перебор — foreach (string Lib in Libs)
109     Объявляет — string IncludePath = Path.Combine(ThirdPartyPath, Lib, "include");
110     Если Directory.Exists(IncludePath)
112       Вызывает PublicSystemIncludePaths.Add(IncludePath)
115     Иначе
116       Завершает вызов без значения
120   Вызывает PrivateDefinitions.Add("USE_MDLSDK")
122   Если Target.Platform == UnrealTargetPlatform.Win64
124     Вызывает PublicDefinitions.Add("MI_PLATFORM_WINDOWS")
126   Иначе
126     Если Target.Platform == UnrealTargetPlatform.Linux
128       Вызывает PublicDefinitions.Add("MI_PLATFORM_LINUX")
130     Иначе
130       Если Target.Platform == UnrealTargetPlatform.Mac
132         Вызывает PublicDefinitions.Add("MI_PLATFORM_MACOSX")
```

<a id="sym-432"></a>

## VariantManager

Plugins/Enterprise/VariantManager/Source/VariantManager/VariantManager.Build.cs, строка 7 · method

```
VariantManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EditorFramework", "UnrealEd", "PropertyPath", // For how we handle captured properties "VariantManagerContent" // Data classes are in here } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", // For color pickers (for color and linear color properties) "AssetTools", "BlueprintGraph", // For function director "DesktopPlatform", "EditorStyle", // For FontAwesome glyphs "EditorWidgets", "GraphEditor", // For DragDropOp, might be removed later "InputCore", // For ListView keyboard control "Projects", // So that we can use the IPluginManager, required for our custom style "PropertyEditor", // For functions that create the property widgets "CinematicCamera", // So we can check the CineCamera structs exist "ContentBrowser", "SceneOutliner", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "VariantManagerContentEditor", "WorkspaceMenuStructure", } )
```

<a id="sym-433"></a>

## VariantManagerContent

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContent/VariantManagerContent.Build.cs, строка 7 · method

```
VariantManagerContent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "RHI", } )
31 Если Target.bBuildWithEditorOnlyData
33   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "BlueprintGraph" } )
```

<a id="sym-434"></a>

## VariantManagerContentEditor

Plugins/Enterprise/VariantManagerContent/Source/VariantManagerContentEditor/VariantManagerContentEditor.Build.cs, строка 7 · method

```
VariantManagerContentEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ContentBrowser", "Core", "CoreUObject", "EditorFramework", "Engine", "ToolMenus", "UnrealEd", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", // For ListView keyboard control "Projects", "Slate", "SlateCore", "VariantManagerContent", "WorkspaceMenuStructure", } )
```

<a id="sym-435"></a>

## AIAssistant

Plugins/Experimental/AIAssistant/Source/AIAssistant/AIAssistant.Build.cs, строка 7 · method

```
AIAssistant(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–85

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в IWYUSupport значение IWYUSupport.Full
12 Записывает в bUseUnity значение true
15 Вызывает PublicDefinitions.Add("WITH_AIASSISTANT_EPIC_INTERNAL=1")
18 Вызывает PublicIncludePaths.AddRange( new string[] { ModuleDirectory + "/Public", } )
25 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
31 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ToolsetRegistry", } )
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "CoreUObject", "Engine", "DeveloperSettings", "Json", "JsonUtilities", "JsonUtilitiesEditor", "EditorSubsystem", "HTTP", "EditorScriptingUtilities", "Kismet", "KismetCompiler", "BlueprintGraph", "GraphEditor", "PropertyEditor", "UMG", "ContentBrowser", "AssetRegistry", "LevelEditor", "StatusBar", // For Python execution - "PythonScriptPlugin", // For Slate input - "Slate", "SlateCore", // For clipboard actions - "ApplicationCore", // For web browser - "WebBrowser" } )
80 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-436"></a>

## AMFCodecs

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/AMFCodecs.Build.cs, строка 9 · method

```
AMFCodecs(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–46

```
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
19 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
23 Вызывает PrivateIncludePaths.AddRange(new string[] { // ... add other private include paths required here ... })
27 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVCodecsCore", "Amf" })
33 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core" })
38 Вызывает PrivateDependencyModuleNames.Add("Vulkan")
39 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
41 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
43   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
44   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
```

<a id="sym-437"></a>

## AMFCodecsRHI

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecsRHI/AMFCodecsRHI.Build.cs, строка 9 · method

```
AMFCodecsRHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–43

```
11 Записывает в bLegacyPublicIncludePaths значение false
12 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVCodecsCore", "AMFCodecs", "Amf", "RHI", "VulkanRHI" })
23 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "CoreUObject", })
29 Вызывает PrivateDependencyModuleNames.Add("Vulkan")
30 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
32 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
34   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "D3D11RHI", "D3D12RHI", })
40   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
41   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
```

<a id="sym-438"></a>

## AVCodecsCore

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/AVCodecsCore.Build.cs, строка 10 · method

```
AVCodecsCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–87

```
12 Записывает в bRequiresPlatformSDK значение true
15 Записывает в bLegacyPublicIncludePaths значение false
16 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
18 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
22 Вызывает PrivateIncludePaths.AddRange(new string[] { })
25 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", })
29 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", // ... add other public dependencies that you statically link with here ... })
34 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { // ... add any modules that your module loads dynamically here ... })
38 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
40   Вызывает PublicIncludePathModuleNames.Add("Vulkan")
41   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
43   Вызывает PublicDefinitions.Add("AVCODECS_USE_VULKAN=1")
46 Иначе
47   Вызывает PublicDefinitions.Add("AVCODECS_USE_VULKAN=0")
50 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
52   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
54   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
55   Вызывает PublicDelayLoadDLLs.Add("mfuuid.dll")
56   Вызывает PublicDelayLoadDLLs.Add("Mfreadwrite.dll")
58   Вызывает PublicDefinitions.Add("AVCODECS_USE_D3D=1")
61 Иначе
62   Вызывает PublicDefinitions.Add("AVCODECS_USE_D3D=0")
65 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
67   Вызывает PublicFrameworks.AddRange(new string[]{ "AVFoundation", "VideoToolbox" })
72   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "MetalRHI", })
76   Вызывает PublicWeakFrameworks.Add("Metal")
77   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
79   Вызывает PublicDefinitions.Add("AVCODECS_USE_METAL=1")
82 Иначе
83   Вызывает PublicDefinitions.Add("AVCODECS_USE_METAL=0")
86 Вызывает PublicDefinitions.Add("DEBUG_DUMP_TO_DISK=0")
```

<a id="sym-439"></a>

## AVCodecsCoreRHI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCoreRHI/AVCodecsCoreRHI.Build.cs, строка 9 · method

```
AVCodecsCoreRHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–63

```
11 Записывает в bRequiresPlatformSDK значение true
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVCodecsCore", "RHI", "RHICore", })
22 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "CoreUObject" })
28 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
30   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Vulkan", "VulkanRHI" })
35   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
38 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
40   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "D3D11RHI", "D3D12RHI", })
46   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
47   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
50 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
52   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MetalRHI", })
56   Вызывает PublicFrameworks.AddRange(new string[]{ "AVFoundation", "VideoToolbox" })
61   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
```

<a id="sym-440"></a>

## LibVpxCodecs

Plugins/Experimental/AVCodecs/LibVpxCodecs/Source/LibVpxCodecs/LibVpxCodecs.Build.cs, строка 9 · method

```
LibVpxCodecs(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–37

```
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
19 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
23 Вызывает PrivateIncludePaths.AddRange(new string[] { // ... add other private include paths required here ... })
27 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "LibVpx" })
32 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "AVCodecsCore" })
```

<a id="sym-441"></a>

## NVCodecs

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecs/NVCodecs.Build.cs, строка 9 · method

```
NVCodecs(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–46

```
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVCodecsCore", "CUDA" })
21 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core" })
27 Вызывает PublicIncludePaths.Add(Path.Join(ModuleDirectory, "Kernels", "Public"))
38 Вызывает PrivateDependencyModuleNames.Add("Vulkan")
39 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
41 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
43   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
44   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
```

<a id="sym-442"></a>

## NVCodecsRHI

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVCodecsRHI/NVCodecsRHI.Build.cs, строка 9 · method

```
NVCodecsRHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–23

```
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "AVCodecsCore", "RHI", "NVDEC", "NVENC", })
```

<a id="sym-443"></a>

## NVDEC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVDEC/NVDEC.Build.cs, строка 9 · method

```
NVDEC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVCodecsCore", "VulkanRHI", "CUDA", "NVCodecs" })
23 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "RHI", "nvDecode" })
30 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
31 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
33   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
```

<a id="sym-444"></a>

## NVENC

Plugins/Experimental/AVCodecs/NVCodecs/Source/NVENC/NVENC.Build.cs, строка 9 · method

```
NVENC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVCodecsCore", "VulkanRHI", })
21 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "RHI", "nvEncode", "NVCodecs", "CUDA", })
30 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
31 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
33   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
```

<a id="sym-445"></a>

## VTCodecs

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecs/VTCodecs.build.cs, строка 9 · method

```
VTCodecs(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–48

```
11 Записывает в bRequiresPlatformSDK значение true
14 Записывает в bLegacyPublicIncludePaths значение false
15 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
21 Вызывает PublicIncludePaths.AddRange(new string[] { // ... add public include paths required here ... })
25 Вызывает PrivateIncludePaths.AddRange(new string[] { // ... add other private include paths required here ... })
29 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVCodecsCore", "RHI", "MetalRHI" })
36 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "RHI", })
42 Вызывает PublicFrameworks.AddRange(new string[]{ "AVFoundation", "VideoToolbox" })
47 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
```

<a id="sym-446"></a>

## VTCodecsRHI

Plugins/Experimental/AVCodecs/VTCodecs/Source/VTCodecsRHI/VTCodecsRHI.build.cs, строка 9 · method

```
VTCodecsRHI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–33

```
11 Записывает в bRequiresPlatformSDK значение true
12 Записывает в bLegacyPublicIncludePaths значение false
13 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "AVCodecsCore", "RHI", "VTCodecs" })
23 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", "CoreUObject", })
29 Вызывает PublicFrameworks.AddRange(new string[]{ "AVFoundation", "VideoToolbox" })
```

<a id="sym-447"></a>

## WMFCodecs

Plugins/Experimental/AVCodecs/WMFCodecs/Source/WMFCodecs/WMFCodecs.Build.cs, строка 9 · method

```
WMFCodecs(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–30

```
11 Записывает в bLegacyPublicIncludePaths значение false
12 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "AVCodecsCore", })
19 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "RenderCore", "Core", })
24 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
26   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
27   Вызывает PublicDelayLoadDLLs.Add("mfuuid.dll")
28   Вызывает PublicDelayLoadDLLs.Add("mfreadwrite.dll")
```

<a id="sym-448"></a>

## AbilitySystemGameFeatureActions

Plugins/Experimental/AbilitySystemGameFeatureActions/Source/AbilitySystemGameFeatureActions/AbilitySystemGameFeatureActions.Build.cs, строка 7 · method

```
AbilitySystemGameFeatureActions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в ShortName значение "AbilitySysGFAs"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "ModularGameplay", "DataRegistry" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GameFeatures", "GameplayAbilities", } )
```

<a id="sym-449"></a>

## ActorPalette

Plugins/Experimental/ActorPalette/Source/ActorPalette/ActorPalette.Build.cs, строка 7 · method

```
ActorPalette(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "InputCore", "UnrealEd", "ToolMenus", "CoreUObject", "Engine", "Slate", "SlateCore", "ContentBrowser", "WorkspaceMenuStructure", "DeveloperSettings" } )
```

<a id="sym-450"></a>

## AdvancedRenamer

Plugins/Experimental/AdvancedRenamer/Source/AdvancedRenamer/AdvancedRenamer.Build.cs, строка 7 · method

```
AdvancedRenamer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowser", "CoreUObject", "Engine", "InputCore", "LevelEditor", "Projects", "Slate", "SlateCore", "ToolMenus", "UMG", "UnrealEd" } )
```

<a id="sym-451"></a>

## AnimToTexture

Plugins/Experimental/AnimToTexture/Source/AnimToTexture/AnimToTexture.Build.cs, строка 7 · method

```
AnimToTexture(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... "MeshDescription", } )
47 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-452"></a>

## AnimToTextureEditor

Plugins/Experimental/AnimToTexture/Source/AnimToTextureEditor/AnimToTextureEditor.Build.cs, строка 7 · method

```
AnimToTextureEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–63

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "MaterialEditor", "MessageLog" // ... add other public dependencies that you statically link with here ... } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "ContentBrowser", "CoreUObject", "Engine", "Slate", "SlateCore", "AnimToTexture", "RawMesh", "MeshDescription", //"SkeletalMeshDescription", "StaticMeshDescription", "ToolMenus", "UnrealEd", } )
57 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-453"></a>

## AnimDatabase

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabase/AnimDatabase.Build.cs, строка 7 · method

```
AnimDatabase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Learning", // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "CoreUObject", "Engine", "Json", "JsonUtilities", "DrawDebugLibrary", "RigVM" // ... add private dependencies that you statically link with here ... } )
49 Если Target.bBuildEditor
51   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
54 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-454"></a>

## AnimDatabaseEditor

Plugins/Experimental/Animation/AnimDatabase/Source/AnimDatabaseEditor/AnimDatabaseEditor.Build.cs, строка 7 · method

```
AnimDatabaseEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–76

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AnimDatabase", "Learning", // ... add other public dependencies that you statically link with here ... } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "LevelEditor", "DetailCustomizations", "EditorStyle", "Projects", "AssetDefinition", "EditorWidgets", "PropertyEditor", "KismetWidgets", "SequencerWidgets", "AdvancedPreviewScene", "GraphEditor", "ClassViewer", "RenderCore", "BlueprintGraph", "Learning", "Json", "JsonUtilities", "Blutility", "TimeManagement", "DrawDebugLibrary", } )
70 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-455"></a>

## AnimGen

Plugins/Experimental/Animation/AnimGen/Source/AnimGen/AnimGen.Build.cs, строка 7 · method

```
AnimGen(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Learning", "AnimDatabase", "UAF", "UAFAnimGraph", "UAFPoseSearch", // ... add other public dependencies that you statically link with here ... } )
39 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "NetCore", "CoreUObject", "Engine", "Slate", "SlateCore", "Projects", "NNE", "NNERuntimeBasicCpu", "DrawDebugLibrary", "RigVM", "PoseSearch" // ... add private dependencies that you statically link with here ... } )
59 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-456"></a>

## AnimGenEditor

Plugins/Experimental/Animation/AnimGen/Source/AnimGenEditor/AnimGenEditor.Build.cs, строка 7 · method

```
AnimGenEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–84

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AnimDatabase", "AnimDatabaseEditor", "AnimGen", "Learning", "LearningTraining", "AnimGraph", // ... add other public dependencies that you statically link with here ... } )
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "LevelEditor", "DetailCustomizations", "EditorStyle", "Projects", "AssetDefinition", "EditorWidgets", "PropertyEditor", "KismetWidgets", "SequencerWidgets", "ToolWidgets", "AdvancedPreviewScene", "GraphEditor", "ClassViewer", "RenderCore", "BlueprintGraph", "Learning", "LearningTraining", "Json", "JsonUtilities", "NNE", "NNERuntimeBasicCpu", "Blutility", "DrawDebugLibrary", "PythonScriptPlugin", } )
78 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-457"></a>

## AnimationLayering

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayering/AnimationLayering.Build.cs, строка 7 · method

```
AnimationLayering(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AnimationCore", "AnimGraphRuntime", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "PoseSearch", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-458"></a>

## AnimationLayeringUncookedOnly

Plugins/Experimental/Animation/AnimationLayering/Source/AnimationLayeringUncookedOnly/AnimationLayeringUncookedOnly.Build.cs, строка 7 · method

```
AnimationLayeringUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraph", "AnimGraphRuntime", "AnimationLayering", "Core", "ToolMenus", "AnimationModifierLibrary", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "PropertyEditor", } )
35 Если Target.bBuildEditor == true
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "EditorFramework", "Kismet", "UnrealEd", } )
```

<a id="sym-459"></a>

## ContextualAnimation

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimation/ContextualAnimation.Build.cs, строка 7 · method

```
ContextualAnimation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NetCore", "GameplayTags", "MotionWarping", "IKRig" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore" } )
```

<a id="sym-460"></a>

## ContextualAnimationEditor

Plugins/Experimental/Animation/ContextualAnimation/Source/ContextualAnimationEditor/ContextualAnimationEditor.Build.cs, строка 7 · method

```
ContextualAnimationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–56

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AIModule", "NavigationSystem", "ContextualAnimation", "MotionWarping", "GameplayTags" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "LevelEditor", "DetailCustomizations", "EditorStyle", "Projects", "AssetTools", "EditorWidgets", "PropertyEditor", "KismetWidgets", "AdvancedPreviewScene", "GraphEditor", "SequencerWidgets", "MovieScene", "SequencerCore", "Sequencer", "MovieSceneTracks", "MovieSceneTools", "ClassViewer", "Persona", "RenderCore", "BlueprintGraph", "AnimGraph" } )
```

<a id="sym-461"></a>

## CurveExpressionEditor

Plugins/Experimental/Animation/CurveExpression/Source/Editor/CurveExpressionEditor.Build.cs, строка 8 · method

```
CurveExpressionEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–24

```
10 Вызывает PrivateDependencyModuleNames.AddAll( "AnimGraph", "AssetDefinition", "BlueprintGraph", "Core", "CoreUObject", "CurveExpression", "Engine", "Kismet", "KismetCompiler", "Slate", "SlateCore", "UnrealEd" )
```

<a id="sym-462"></a>

## CurveExpression

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/CurveExpression.Build.cs, строка 7 · method

```
CurveExpression(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-463"></a>

## DirectMeshControl

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/DirectMeshControl.Build.cs, строка 7 · method

```
DirectMeshControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "ModelingComponents" })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "Core", "CoreUObject", "DeveloperSettings", "DynamicMesh", "EditorInteractiveToolsFramework", "EditorSubsystem", "Engine", "GeometryCore", "GeometryFramework", "InputCore", "InteractiveToolsFramework", "MeshConversion", "MeshDescription", "MeshModelingToolsEditorOnly", "ModelingToolsEditorMode", "OptimusCore", "Persona", "RenderCore", "SkeletalMeshDescription", "SkeletalMeshModelingTools", "SkeletalMeshUtilitiesCommon", "Slate", "SlateCore", "StaticMeshDescription", "UnrealEd" } )
```

<a id="sym-464"></a>

## DirectMeshControlRig

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/DirectMeshControlRig.Build.cs, строка 7 · method

```
DirectMeshControlRig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DirectMeshControl", "AnimationCore", "ControlRig", "ComputeFramework", "Core", "CoreUObject", "DynamicMesh", "Engine", "GeometryCore", "MeshConversion", "OptimusCore", "RigVM" } )
```

<a id="sym-465"></a>

## HierarchyTableEditor

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/HierarchyTableEditor.Build.cs, строка 8 · method

```
HierarchyTableEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Записывает в ShortName значение "HTEd"
12 Вызывает PrivateDependencyModuleNames.AddAll( "AssetDefinition", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "HierarchyTableRuntime", "ToolMenus", "ToolWidgets" )
```

<a id="sym-466"></a>

## HierarchyTableRuntime

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/HierarchyTableRuntime.Build.cs, строка 7 · method

```
HierarchyTableRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в ShortName значение "HTRun"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-467"></a>

## HierarchyTableAnimationEditor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/HierarchyTableAnimationEditor.Build.cs, строка 8 · method

```
HierarchyTableAnimationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в ShortName значение "HTAnimEd"
12 Вызывает PrivateDependencyModuleNames.AddAll( "AssetDefinition", "Core", "CoreUObject", "Engine", "EditorWidgets", "InputCore", "Slate", "SlateCore", "UnrealEd", "HierarchyTableRuntime", "HierarchyTableEditor", "HierarchyTableAnimationRuntime", "ToolMenus", "PropertyEditor", "Persona" )
```

<a id="sym-468"></a>

## HierarchyTableAnimationRuntime

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/HierarchyTableAnimationRuntime.Build.cs, строка 7 · method

```
HierarchyTableAnimationRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в ShortName значение "HTAnimRun"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "HierarchyTableRuntime" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-469"></a>

## HierarchyTableAnimationUncookedOnly

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/HierarchyTableAnimationUncookedOnly.Build.cs, строка 8 · method

```
HierarchyTableAnimationUncookedOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–47

```
10 Записывает в ShortName значение "HTAnimUncook"
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraph", "AnimGraphRuntime", "AnimationBlueprintLibrary", "ToolMenus" })
22 Вызывает PrivateDependencyModuleNames.AddAll( "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "HierarchyTableRuntime", "HierarchyTableEditor", "HierarchyTableAnimationRuntime" )
35 Если Target.bBuildEditor == true
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "EditorFramework", "Kismet", "UnrealEd", } )
```

<a id="sym-470"></a>

## Locomotor

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Locomotor.Build.cs, строка 7 · method

```
Locomotor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RigVM", "ControlRig", // ... add other public dependencies that you statically link with here ... } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-471"></a>

## DetailPoseModel

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/DetailPoseModel.Build.cs, строка 7 · method

```
DetailPoseModel(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–59

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "CoreUObject", "Engine", "GeometryCache", "OptimusCore", "Projects", "RenderCore", "RHI", "MLDeformerFramework", "NNE", "NNERuntimeBasicCpu", "NeuralMorphModel" } )
53 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-472"></a>

## DetailPoseModelEditor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/DetailPoseModelEditor.Build.cs, строка 9 · method

```
DetailPoseModelEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–45

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "UnrealEd", "CoreUObject", "Engine", "Slate", "SlateCore", "Projects", "MLDeformerFramework", "MLDeformerFrameworkEditor", "DetailPoseModel", "NeuralMorphModel", "NeuralMorphModelEditor", "PropertyEditor", "ToolWidgets", "DeveloperSettings", "GeometryCache" } )
40 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-473"></a>

## MotionTrajectory

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/MotionTrajectory.Build.cs, строка 7 · method

```
MotionTrajectory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimGraphRuntime", "PoseSearch" } )
```

<a id="sym-474"></a>

## BodyIntersectIKOp

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/BodyIntersectIKOp.Build.cs, строка 10 · method

```
BodyIntersectIKOp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–58

```
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
15 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
22 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "Renderer", "IKRig" } )
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-475"></a>

## PreviewPropOp

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/PreviewPropOp.Build.cs, строка 10 · method

```
PreviewPropOp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–58

```
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
15 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
22 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "Renderer", "IKRig" } )
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-476"></a>

## RelativeBodyAnimInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimInfo/RelativeBodyAnimInfo.Build.cs, строка 10 · method

```
RelativeBodyAnimInfo(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–53

```
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
15 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
22 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore" } )
47 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-477"></a>

## RelativeBodyAnimUtils

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeBodyAnimUtils/RelativeBodyAnimUtils.Build.cs, строка 10 · method

```
RelativeBodyAnimUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–64

```
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
15 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
22 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", "GeometryCore", "DynamicMesh", "IKRig", "IKRigEditor", "MeshConversion", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "AnimationModifiers", "AnimationBlueprintLibrary", "RelativeBodyAnimInfo" } )
58 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-478"></a>

## RelativeIKOp

Plugins/Experimental/Animation/RelativeIKOp/Source/RelativeIKOp/RelativeIKOp.Build.cs, строка 10 · method

```
RelativeIKOp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–64

```
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
15 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
22 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", "GeometryCore", "DynamicMesh", "MeshConversion", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "Renderer", "IKRig", "RelativeBodyAnimInfo", "BodyIntersectIKOp", "Eigen" } )
58 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-479"></a>

## RigMapper

Plugins/Experimental/Animation/RigMapper/Source/RigMapper/RigMapper.Build.cs, строка 7 · method

```
RigMapper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ControlRig", "AnimationCore", "Json" })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { })
```

<a id="sym-480"></a>

## RigMapperDeveloper

Plugins/Experimental/Animation/RigMapper/Source/RigMapperDeveloper/RigMapperDeveloper.Build.cs, строка 7 · method

```
RigMapperDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ControlRig", "AnimationCore", "Json", "RigMapper" })
```

<a id="sym-481"></a>

## RigMapperEditor

Plugins/Experimental/Animation/RigMapper/Source/RigMapperEditor/RigMapperEditor.Build.cs, строка 7 · method

```
RigMapperEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorSubsystem", "UnrealEd", "GraphEditor", "Engine", "RigMapper" })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AnimGraph", "BlueprintGraph", "ControlRig", "ControlRigDeveloper", "LevelSequence", "MovieScene", "MovieSceneTracks", "TargetPlatform", "AssetTools", "Slate", "SlateCore", "ToolMenus", "ContentBrowser", "MessageLog", "InputCore", "Sequencer" })
```

<a id="sym-482"></a>

## RigMapperOp

Plugins/Experimental/Animation/RigMapperOp/Source/RigMapperOp/RigMapperOp.Build.cs, строка 10 · method

```
RigMapperOp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–55

```
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
15 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
22 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AnimationCore", "IKRig", "RigMapper" } )
49 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-483"></a>

## Scribble

Plugins/Experimental/Animation/Scribble/Source/Scribble/Scribble.Build.cs, строка 7 · method

```
Scribble(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в NumIncludedBytesPerUnityCPPOverride значение 688128
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "Engine", } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", } )
```

<a id="sym-484"></a>

## ScribbleEditor

Plugins/Experimental/Animation/Scribble/Source/ScribbleEditor/ScribbleEditor.Build.cs, строка 7 · method

```
ScribbleEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MainFrame", "AppFramework", "GraphEditor", "Scribble" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "InputCore", "Engine", "EditorFramework", "UnrealEd", "EditorStyle", "EditorWidgets", "ApplicationCore", "PropertyEditor", } )
```

<a id="sym-485"></a>

## SkeletalMeshMorphTargetEditingTools

Plugins/Experimental/Animation/SkeletalMeshMorphTargetEditingTools/Source/SkeletalMeshMorphTargetEditingTools/SkeletalMeshMorphTargetEditingTools.Build.cs, строка 7 · method

```
SkeletalMeshMorphTargetEditingTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–76

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... "ModelingToolsEditorMode", "SkeletalMeshModelingTools", "MeshModelingToolsEditorOnly", "MeshModelingToolsEditorOnlyExp" } )
38 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "ModelingComponents", "MeshConversion", "MeshModelingTools", "MeshModelingToolsEditorOnly", "InteractiveToolsFramework", "SkeletalMeshUtilitiesCommon", "DynamicMesh", "GeometryCore", "SkeletalMeshModifiers", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "ModelingComponentsEditorOnly", "UnrealEd", "Persona", "GeometryFramework", "SkeletalMeshEditor" // ... add private dependencies that you statically link with here ... } )
68 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
75 Записывает в ShortName значение "SKMMorphTools"
```

<a id="sym-486"></a>

## TrajectoryTools

Plugins/Experimental/Animation/TrajectoryTools/Source/TrajectoryTools/TrajectoryTools.Build.cs, строка 7 · method

```
TrajectoryTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–70

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", // Trace-related dependencies "TraceLog", "TraceAnalysis", "TraceServices", "TraceInsights", "GameplayInsights", "RewindDebugger", // UI "PropertyEditor", "Slate", "SlateCore", "RewindDebuggerInterface", "UnrealEd", "InputCore", "ToolMenus", "ToolWidgets", "EditorWidgets", // ... add private dependencies that you statically link with here ... } )
64 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-487"></a>

## AsyncMessageSystem

Plugins/Experimental/AsyncMessageSystem/Source/AsyncMessageSystem/AsyncMessageSystem.build.cs, строка 7 · method

```
AsyncMessageSystem(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "GameplayTags", } )
```

<a id="sym-488"></a>

## AsyncMessageSystemTests

Plugins/Experimental/AsyncMessageSystemTests/Source/AsyncMessageSystemTests/AsyncMessageSystemTests.build.cs, строка 7 · method

```
AsyncMessageSystemTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AsyncMessageSystem", "Core", "CoreUObject", "Engine", "GameplayTags", "RuntimeTests", } )
```

<a id="sym-489"></a>

## AudioProperties

Plugins/Experimental/AudioProperties/Source/AudioProperties/AudioProperties.build.cs, строка 10 · method

```
AudioProperties(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–23

```
12 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AssetRegistry", "Core", "CoreUObject", "TargetPlatform" } )
```

<a id="sym-490"></a>

## AudioPropertiesEditor

Plugins/Experimental/AudioProperties/Source/AudioPropertiesEditor/AudioPropertiesEditor.build.cs, строка 10 · method

```
AudioPropertiesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–41

```
12 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AudioProperties", "AssetDefinition", "ContentBrowser", "Core", "CoreUObject", "Engine", "InputCore", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "StructUtilsEditor", "UnrealEd" } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AudioEditor" } )
```

<a id="sym-491"></a>

## AutomationUtils

Plugins/Experimental/AutomationUtils/Source/AutomationUtils/AutomationUtils.Build.cs, строка 7 · method

```
AutomationUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "RHI", "RenderCore" } )
```

<a id="sym-492"></a>

## AutomationUtilsEditor

Plugins/Experimental/AutomationUtils/Source/AutomationUtilsEditor/AutomationUtilsEditor.Build.cs, строка 7 · method

```
AutomationUtilsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationMessages", "Core", "CoreUObject", "Engine", "Json", "JsonUtilities", "ScreenShotComparisonTools", } )
```

<a id="sym-493"></a>

## AvalancheDisplayCluster

Plugins/Experimental/AvalancheDisplayCluster/Source/AvalancheDisplayCluster/AvalancheDisplayCluster.Build.cs, строка 7 · method

```
AvalancheDisplayCluster(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheMedia", "DisplayCluster", "Engine" } )
```

<a id="sym-494"></a>

## AvalancheSequenceNavigator

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/AvalancheSequenceNavigator.Build.cs, строка 7 · method

```
AvalancheSequenceNavigator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Avalanche", "AvalancheEditorCore", "AvalancheSequence", "AvalancheSequencer", "CoreUObject", "Engine", "MovieScene", "SequenceNavigator", "Sequencer", "SequencerCore", "Slate", "SlateCore", "ToolMenus", "UnrealEd" })
```

<a id="sym-495"></a>

## BackChannel

Plugins/Experimental/BackChannel/Source/BackChannel/BackChannel.Build.cs, строка 7 · method

```
BackChannel( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "Sockets", "Networking" } )
```

<a id="sym-496"></a>

## BlueprintSnapNodes

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/BlueprintSnapNodes.Build.cs, строка 7 · method

```
BlueprintSnapNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorStyle", "GraphEditor", "BlueprintGraph", "EditorFramework", "UnrealEd" // ... add private dependencies that you statically link with here ... } )
36 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-497"></a>

## BlueprintStats

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/BlueprintStats.Build.cs, строка 7 · method

```
BlueprintStats(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EditorFramework", "UnrealEd", "GraphEditor", "BlueprintGraph", "MessageLog" } )
```

<a id="sym-498"></a>

## Buoyancy

Plugins/Experimental/Buoyancy/Source/Runtime/Buoyancy.Build.cs, строка 7 · method

```
Buoyancy(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Water", "ChaosUserDataPT", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ChaosCore", "Chaos", "PhysicsCore", "DeveloperSettings", } )
```

<a id="sym-499"></a>

## ChaosCaching

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/ChaosCaching.Build.cs, строка 7 · method

```
ChaosCaching(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EngineSettings", "RenderCore", "RHI", "GeometryCollectionEngine", "ChaosSolverEngine", "MovieScene", "MovieSceneTracks", "LevelSequence", })
25 Если Target.bBuildEditor
28   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "UnrealEd", "SlateCore", "Slate" })
37 Вызывает SetupModulePhysicsSupport(Target)
38 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-500"></a>

## ChaosCachingEditor

Plugins/Experimental/ChaosCaching/Source/ChaosCachingEditor/ChaosCachingEditor.Build.cs, строка 7 · method

```
ChaosCachingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "InputCore", "Engine", "UnrealEd", "PropertyEditor", "BlueprintGraph", "ToolMenus", "PhysicsCore", "ChaosCaching", "GeometryCollectionEngine", "LevelEditor", "LevelSequence", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "SequencerCore", "Sequencer", "TimeManagement", "EditorFramework", "TakesCore", "TakeRecorder", "SceneOutliner", "TakeTrackRecorders", })
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition" })
46 Вызывает SetupModulePhysicsSupport(Target)
47 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-501"></a>

## ChaosCachingUSD

Plugins/Experimental/ChaosCachingUSD/Source/ChaosCachingUSD/ChaosCachingUSD.build.cs, строка 11 · method

```
ChaosCachingUSD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–35

```
13 Записывает в bUseRTTI значение true
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "RHI", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealUSDWrapper", "USDClasses", "USDUtilities", } )
34 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-502"></a>

## ChaosDataflowSolver

Plugins/Experimental/ChaosDataflowSolver/Source/ChaosDataflowSolver/ChaosDataflowSolver.Build.cs, строка 7 · method

```
ChaosDataflowSolver(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–56

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DataflowCore", "DataflowEngine", "DataflowSimulation", "RigidPhysics", } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "Landscape", } )
46 Вызывает SetupModulePhysicsSupport(Target)
47 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
50 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-503"></a>

## FractureEditor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/FractureEditor.Build.cs, строка 8 · method

```
FractureEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–60

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Voronoi", "InteractiveToolsFramework", "EditorInteractiveToolsFramework" // ... add other public dependencies that you statically link with here ... } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "EditorScriptingUtilities", "ToolMenus", "UnrealEd", "LevelEditor", "GeometryCollectionEngine", "GeometryCollectionEditor", "ModelingComponents", "ModelingOperators", "PropertyEditor", "GeometryCore", "DataflowEngine", "DataflowEditor", "DynamicMesh", "MeshDescription", "StaticMeshDescription", "PlanarCut", "Chaos", "ToolWidgets", "DeveloperSettings", "FractureEngine", "ContentBrowserData", "GeometryFramework", "DataflowCore", "PhysicsCore" // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-504"></a>

## ChaosFlesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFlesh/ChaosFlesh.Build.cs, строка 8 · method

```
ChaosFlesh(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chaos", "InputCore", } )
20 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-505"></a>

## ChaosFleshDeprecatedNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshDeprecatedNodes/ChaosFleshDeprecatedNodes.Build.cs, строка 7 · method

```
ChaosFleshDeprecatedNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "ChaosFlesh", "ChaosFleshEngine", "Engine", "GeometryAlgorithms", "GeometryCore", "MeshConversion", "MeshConversionEngineTypes", "MeshDescription", "TetMeshing", "ChaosFleshNodes" } )
```

<a id="sym-506"></a>

## ChaosFleshEditor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEditor/ChaosFleshEditor.Build.cs, строка 9 · method

```
ChaosFleshEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–102

```
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
23 Вызывает SetupModulePhysicsSupport(Target)
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "AssetDefinition", "AssetRegistry", "AssetTools", "ChaosCaching", "ChaosCachingUSD", "ChaosFlesh", "ChaosFleshEngine", "ChaosFleshNodes", "Core", "CoreUObject", "DataflowCore", "DataflowEditor", "DataflowEngine", "DataflowEnginePlugin", "DataflowEditor", "DataflowSimulation", "EditorStyle", "Engine", "EditorFramework", "EditorStyle", "GeometryCore", "GraphEditor", "InputCore", "LevelEditor", "MeshConversion", "MeshDescription", "Slate", "GeometryCache", "Projects", "PropertyEditor", "RHI", "RawMesh", "RenderCore", "SceneOutliner", "SkeletonEditor", "Slate", "SlateCore", "StaticMeshDescription", "ToolMenus", "UnrealEd", } )
71 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealUSDWrapper", "USDClasses", "USDUtilities", "ModelingComponents" } )
80 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
87 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
89 Объявляет — bool bIsUsdSdkEnabled = UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this);
93 Если bIsUsdSdkEnabled && (Target.Type == TargetType.Editor && Target.Platform == UnrealTargetPlatform.Win64)
95   Записывает в bUseRTTI значение true
96   Вызывает PublicDefinitions.Add("DO_USD_CACHING=1")
99 Иначе
100   Вызывает PublicDefinitions.Add("DO_USD_CACHING=0")
```

<a id="sym-507"></a>

## ChaosFleshEngine

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/ChaosFleshEngine.Build.cs, строка 9 · method

```
ChaosFleshEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–98

```
11 Вызывает SetupModulePhysicsSupport(Target)
13 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
19 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ProceduralMeshComponent", "DataflowCore", "DataflowEngine", "DataflowSimulation", // ... add other public dependencies that you statically link with here ... } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ClothingSystemRuntimeCommon", "ComputeFramework", "CoreUObject", "Chaos", "ChaosCaching", "ChaosFlesh", "DataflowCore", "DataflowEngine", "DataflowSimulation", "Engine", "FieldSystemEngine", "NetCore", "OptimusCore", "Projects", "RenderCore", "RHI", "Renderer", } )
60 Если Target.Platform == UnrealTargetPlatform.Win64
62   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ChaosCachingUSD", "UnrealUSDWrapper", "USDClasses", "USDUtilities", })
72 Иначе
73   Вызывает PrivateDefinitions.Add("USE_USD_SDK=0")
76 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
83 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
85 Объявляет — bool bIsUsdSdkEnabled = UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this);
89 Если bIsUsdSdkEnabled && (Target.Type == TargetType.Editor && Target.Platform == UnrealTargetPlatform.Win64)
91   Записывает в bUseRTTI значение true
92   Вызывает PublicDefinitions.Add("DO_USD_CACHING=1")
95 Иначе
96   Вызывает PublicDefinitions.Add("DO_USD_CACHING=0")
```

<a id="sym-508"></a>

## ChaosFleshNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/ChaosFleshNodes.Build.cs, строка 7 · method

```
ChaosFleshNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] {"ChaosCaching"})
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "DataflowSimulation", "ChaosFlesh", "ChaosFleshEngine", "Engine", "GeometryAlgorithms", "GeometryCollectionEngine", "GeometryCore", "GeometryFramework", "MeshConversion", "MeshConversionEngineTypes", "MeshDescription", "TetMeshing", "SkeletalMeshDescription", } )
```

<a id="sym-509"></a>

## ChaosModularVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/ChaosModularVehicle.Build.cs, строка 7 · method

```
ChaosModularVehicle(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chaos", "Engine", "ChaosVehiclesCore" } )
20 Вызывает SetupModulePhysicsSupport(Target)
21 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-510"></a>

## ChaosModularVehicleEditor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/ChaosModularVehicleEditor.Build.cs, строка 7 · method

```
ChaosModularVehicleEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает SetupModulePhysicsSupport(Target)
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chaos", "Engine", "EditorFramework", "UnrealEd", "PropertyEditor", "AnimGraphRuntime", "AnimGraph", "BlueprintGraph", "ToolMenus", "AnimGraphRuntime", "ChaosModularVehicleEngine", "NetCore" } )
31 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
32 Вызывает SetupIrisSupport(Target)
```

<a id="sym-511"></a>

## ChaosModularVehicleEngine

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/ChaosModularVehicleEngine.Build.cs, строка 7 · method

```
ChaosModularVehicleEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает SetupModulePhysicsSupport(Target)
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Chaos", "Engine", "RenderCore", "RHI", "EnhancedInput", "AnimGraphRuntime", "Renderer", "ChaosVehiclesCore", "ChaosModularVehicle", "NetCore", "GeometryCollectionEngine", "ChaosSolverEngine" } )
31 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
32 Вызывает SetupIrisSupport(Target)
```

<a id="sym-512"></a>

## ChaosMover

Plugins/Experimental/ChaosMover/Source/ChaosMover/ChaosMover.Build.cs, строка 7 · method

```
ChaosMover(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GameplayTags", "InputCore", "NetCore", "Mover", "Water" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "Engine", "MotionWarping" } )
31 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-513"></a>

## ChaosNiagara

Plugins/Experimental/ChaosNiagara/Source/ChaosNiagara/ChaosNiagara.Build.cs, строка 8 · method

```
ChaosNiagara(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Вызывает PrivateIncludePaths.AddRange(new string[] { })
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Projects", "Slate", "SlateCore", "RenderCore", "Chaos", "PhysicsCore", } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "NiagaraCore", "Niagara", "NiagaraShader", "CoreUObject", "VectorVM", "RHI", "NiagaraVertexFactories", "ChaosSolverEngine", "GeometryCollectionEngine", "FieldSystemEngine" } )
43 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-514"></a>

## ChaosRigidAssetEditor

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEditor/ChaosRigidAssetEditor.Build.cs, строка 7 · method

```
ChaosRigidAssetEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "UnrealEd", "SlateCore", "Slate", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin", "DataflowEditor", "ChaosRigidAssetEngine", "ChaosRigidAssetNodes", "PhysicsAssetEditor" } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", } )
37 Записывает в bAllowUETypesInNamespaces значение true
39 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-515"></a>

## ChaosRigidAssetEngine

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetEngine/ChaosRigidAssetEngine.Build.cs, строка 7 · method

```
ChaosRigidAssetEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", } )
30 Записывает в bAllowUETypesInNamespaces значение true
32 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-516"></a>

## ChaosRigidAssetNodes

Plugins/Experimental/ChaosRigidAsset/Source/ChaosRigidAssetNodes/ChaosRigidAssetNodes.Build.cs, строка 7 · method

```
ChaosRigidAssetNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin", "GeometryCore", "DynamicMesh", "ChaosRigidAssetEngine" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", } )
32 Вызывает SetupModulePhysicsSupport(Target)
34 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-517"></a>

## ChaosRigidPhysicsAsync

Plugins/Experimental/ChaosRigidPhysicsAsync/Source/ChaosRigidPhysicsAsync/ChaosRigidPhysicsAsync.Build.cs, строка 10 · method

```
ChaosRigidPhysicsAsync(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–26

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigidPhysics", } )
21 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-518"></a>

## ChaosSolverEditor

Plugins/Experimental/ChaosSolverPlugin/Source/ChaosSolverEditor/ChaosSolverEditor.Build.cs, строка 7 · method

```
ChaosSolverEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "Engine", "EditorFramework", "UnrealEd", "PropertyEditor", "RenderCore", "RHI", "ChaosSolverEngine", "RawMesh", "AssetTools", "AssetRegistry", "ToolMenus", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "EditorStyle", } )
38 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-519"></a>

## ChaosUserDataPT

Plugins/Experimental/ChaosUserDataPT/Source/ChaosUserDataPT/ChaosUserDataPT.Build.cs, строка 10 · method

```
ChaosUserDataPT(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–21

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
19 Вызывает SetupModulePhysicsSupport(Target)
20 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-520"></a>

## ChaosVehicles

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehicles/ChaosVehicles.Build.cs, строка 7 · method

```
ChaosVehicles(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EngineSettings", "RenderCore", "AnimGraphRuntime", "RHI", "ChaosVehiclesCore", "ChaosVehiclesEngine" } )
24 Вызывает SetupModulePhysicsSupport(Target)
25 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-521"></a>

## ChaosVehiclesEditor

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/ChaosVehiclesEditor.Build.cs, строка 7 · method

```
ChaosVehiclesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "Engine", "EditorFramework", "UnrealEd", "PropertyEditor", "AnimGraphRuntime", "AnimGraph", "BlueprintGraph", "ToolMenus", "PhysicsCore", "ChaosVehiclesCore", "ChaosVehiclesEngine", "ChaosVehicles" } )
31 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-522"></a>

## CharacterAI

Plugins/Experimental/CharacterAI/Source/CharacterAI/CharacterAI.Build.cs, строка 7 · method

```
CharacterAI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "AIModule", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "Renderer", } )
27 Если Target.bBuildEditor == true
31   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-523"></a>

## BaseCharacterFXEditor

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/BaseCharacterFXEditor.Build.cs, строка 7 · method

```
BaseCharacterFXEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–72

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в ShortName значение "BCFXEd"
12 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
19 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "Core", "InputCore", "InteractiveToolsFramework", "EditorStyle", "Slate", "SlateCore", "CoreUObject", "Engine", "Projects", "AdvancedPreviewScene", "ContentBrowser", "DynamicMesh", "EditorFramework", "EditorInteractiveToolsFramework", "ModelingComponents", "EditorSubsystem", "GeometryCore", "GeometryFramework", "LevelEditor", "StatusBar", "ToolMenus", "ToolWidgets", "WorkspaceMenuStructure", // ... add private dependencies that you statically link with here ... } )
66 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-524"></a>

## ExampleCharacterFXEditor

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/ExampleCharacterFXEditor.Build.cs, строка 7 · method

```
ExampleCharacterFXEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–73

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Записывает в ShortName значение "ExDefEd"
14 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
21 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
28 Вызывает PublicDependencyModuleNames.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BaseCharacterFXEditor", "Core", "CoreUObject", "ContentBrowser", "DynamicMesh", "EditorFramework", "EditorInteractiveToolsFramework", "EditorStyle", "EditorSubsystem", "Engine", "GeometryCore", "GeometryFramework", "InputCore", "InteractiveToolsFramework", "MeshModelingToolsEditorOnly", "MeshModelingToolsEditorOnlyExp", "ModelingComponentsEditorOnly", "ModelingComponents", "Projects", "Slate", "SlateCore", "ToolMenus", "UnrealEd", // ... add private dependencies that you statically link with here ... } )
67 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-525"></a>

## CineCameraRigs

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/CineCameraRigs.Build.cs, строка 7 · method

```
CineCameraRigs(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–67

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CinematicCamera", "AnimationCore", "Constraints" // ... add other public dependencies that you statically link with here ... } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "LevelSequence", "MovieScene", "MovieSceneTracks", "Slate", "SlateCore", "ConcertSyncCore", // ... add private dependencies that you statically link with here ... } )
53 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
60 Если Target.bBuildEditor == true
62   Вызывает PrivateDependencyModuleNames.Add("LevelSequenceEditor")
63   Вызывает PrivateDependencyModuleNames.Add("SequencerScriptingEditor")
64   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-526"></a>

## CineCameraRigsEditor

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/CineCameraRigsEditor.Build.cs, строка 7 · method

```
CineCameraRigsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "ComponentVisualizers", "DetailCustomizations", "Engine", "PlacementMode", "SlateCore", "Slate", "UnrealEd", "CineCameraRigs", "PropertyEditor", "InputCore", })
28 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
33 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
```

<a id="sym-527"></a>

## CineCameraSceneCapture

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/CineCameraSceneCapture.Build.cs, строка 7 · method

```
CineCameraSceneCapture(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "CinematicCamera", "RenderCore", "Renderer", } )
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "OpenColorIO", } )
```

<a id="sym-528"></a>

## CinematicSequenceNavigator

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/CinematicSequenceNavigator.Build.cs, строка 7 · method

```
CinematicSequenceNavigator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CineAssemblyTools", "CoreUObject", "Engine", "MovieScene", "SequenceNavigator", "Sequencer", "SequencerCore", "Slate", "SlateCore", "ToolMenus", "UnrealEd" })
```

<a id="sym-529"></a>

## CodeEditor

Plugins/Experimental/CodeEditor/Source/CodeEditor/CodeEditor.Build.cs, строка 7 · method

```
CodeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "AssetTools", "EditorFramework", "UnrealEd", "PropertyEditor", "Kismet", // for FWorkflowCentricApplication "InputCore", "DirectoryWatcher", "LevelEditor", "Engine", "ToolMenus", } )
```

<a id="sym-530"></a>

## CodeView

Plugins/Experimental/CodeView/Source/CodeView/CodeView.Build.cs, строка 7 · method

```
CodeView(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Slate", "InputCore", "Core", "CoreUObject", "Engine", "EditorFramework", "UnrealEd", "PropertyEditor", "DesktopPlatform", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DetailCustomizations", "SlateCore", "SourceCodeAccess" } )
```

<a id="sym-531"></a>

## ColorCorrectRegions

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/ColorCorrectRegions.Build.cs, строка 8 · method

```
ColorCorrectRegions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–46

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DisplayClusterLightCardExtender" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RHI", "Renderer", "Projects", "RenderCore", } )
30 Если Target.Type == TargetType.Editor
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
33   Вызывает PrivateDependencyModuleNames.Add("EditorWidgets")
34   Вызывает PrivateDependencyModuleNames.Add("Slate")
35   Вызывает PrivateDependencyModuleNames.Add("SlateCore")
39   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertSyncClient", } )
```

<a id="sym-532"></a>

## ColorCorrectRegionsEditor

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegionsEditor/ColorCorrectRegionsEditor.Build.cs, строка 7 · method

```
ColorCorrectRegionsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorPickerMode", "Core", "CoreUObject", "Engine", "LevelEditor", "Projects", "UnrealEd", "Slate", "SlateCore", "ColorCorrectRegions", "ColorGradingEditor", "PlacementMode", "SceneOutliner", "ObjectMixerEditor", "ToolMenus", "TypedElementRuntime" } )
```

<a id="sym-533"></a>

## CommonConversationEditor

Plugins/Experimental/CommonConversation/Source/CommonConversationEditor/CommonConversationEditor.Build.cs, строка 7 · method

```
CommonConversationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "CommonConversationRuntime", "CommonConversationGraph", "AIGraph", "UnrealEd", "GraphEditor", "PropertyEditor", "Kismet", "InputCore", "ApplicationCore", // ... add private dependencies that you statically link with here ... } )
39 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-534"></a>

## CommonConversationGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationGraph/CommonConversationGraph.Build.cs, строка 7 · method

```
CommonConversationGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "CoreUObject", "Engine", "Slate", "SlateCore", "CommonConversationRuntime", "GraphEditor", "AIGraph", "AIModule", "UnrealEd", "KismetWidgets", "ToolMenus", "PropertyEditor", "GameplayTags" // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-535"></a>

## CommonConversationRuntime

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/CommonConversationRuntime.Build.cs, строка 7 · method

```
CommonConversationRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "GameplayTags", "DeveloperSettings" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Slate", "SlateCore", "Projects", "AIModule", "NetCore", "GameFeatures" // ... add private dependencies that you statically link with here ... } )
35 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-536"></a>

## ControlFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/ControlFlows.Build.cs, строка 7 · method

```
ControlFlows(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-537"></a>

## ControlRigDynamics

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/ControlRigDynamics.Build.cs, строка 7 · method

```
ControlRigDynamics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PhysicsControl" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ControlRig", "CoreUObject", "Engine", "RigVM" } )
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RigVMDeveloper", "ControlRigDeveloper", "Slate", "SlateCore", "EditorStyle", } )
```

<a id="sym-538"></a>

## ControlRigDynamicsEditor

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamicsEditor/ControlRigDynamicsEditor.Build.cs, строка 7 · method

```
ControlRigDynamicsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ControlRig", "ControlRigDynamics", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "ToolMenus", "WorkspaceMenuStructure", } )
```

<a id="sym-539"></a>

## ControlRigPhysics

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysics/ControlRigPhysics.Build.cs, строка 7 · method

```
ControlRigPhysics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PhysicsControl" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ControlRig", "Core", "CoreUObject", "Engine", "RigVM" } )
30 Вызывает SetupModulePhysicsSupport(Target)
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RigVMDeveloper", "ControlRigDeveloper", "Slate", "SlateCore", "EditorStyle", } )
```

<a id="sym-540"></a>

## ControlRigPhysicsEditor

Plugins/Experimental/ControlRigPhysics/Source/ControlRigPhysicsEditor/ControlRigPhysicsEditor.Build.cs, строка 7 · method

```
ControlRigPhysicsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ControlRig", "ControlRigPhysics", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "ToolMenus", "WorkspaceMenuStructure", } )
```

<a id="sym-541"></a>

## DaySequence

Plugins/Experimental/DaySequence/Source/DaySequence/DaySequence.Build.cs, строка 7 · method

```
DaySequence(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MovieScene", "MovieSceneTracks", "LevelSequence", "UniversalObjectLocator" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "CoreUObject", "Engine", "DeveloperSettings", } )
31 Вызывает SetupIrisSupport(Target)
```

<a id="sym-542"></a>

## DaySequenceEditor

Plugins/Experimental/DaySequence/Source/DaySequenceEditor/DaySequenceEditor.Build.cs, строка 7 · method

```
DaySequenceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–63

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "ClassViewer", "Projects", "InputCore", "EditorFramework", "EditorStyle", "UnrealEd", "EditorWidgets", "EditorSubsystem", "ToolMenus", "CoreUObject", "Engine", "Slate", "SlateCore", "WorkspaceMenuStructure", "SubobjectEditor", "DaySequence", "ToolWidgets", "LevelSequence", "LevelSequenceEditor", "Sequencer", "SequencerScripting", "MovieSceneCaptureDialog", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "SceneOutliner", "ViewportInteraction", "VREditor" // ... add private dependencies that you statically link with here ... } )
56 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... "PropertyEditor" } )
```

<a id="sym-543"></a>

## DefaultInstallBundleManager

Plugins/Experimental/DefaultInstallBundleManager/Source/DefaultInstallBundleManager.Build.cs, строка 9 · method

```
DefaultInstallBundleManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–30

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "InstallBundleManager", "PatchCheck", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnalyticsET", "ApplicationCore", "Core", "Json", "PakFile", "RenderCore", "IoStoreOnDemandCore", "PlatformDLC", } )
```

<a id="sym-544"></a>

## DrawDebugLibrary

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/DrawDebugLibrary.Build.cs, строка 7 · method

```
DrawDebugLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RigVM", // ... add private dependencies that you statically link with here ... } )
45 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
52 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-545"></a>

## DynamicMaterialMediaStreamBridge

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/DynamicMaterialMediaStreamBridge.Build.cs, строка 7 · method

```
DynamicMaterialMediaStreamBridge(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "DynamicMaterial" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaStream" } )
28 Если Target.Type == TargetRules.TargetType.Editor
30   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "SlateCore" })
36 Записывает в ShortName значение "DMMSBridge"
```

<a id="sym-546"></a>

## DynamicMaterialMediaStreamBridgeEditor

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/DynamicMaterialMediaStreamBridgeEditor.Build.cs, строка 7 · method

```
DynamicMaterialMediaStreamBridgeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DynamicMaterial", "Engine" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DynamicMaterialEditor", "DynamicMaterialMediaStreamBridge", "MediaStream", "MediaStreamEditor", "Slate", "SlateCore", "ToolMenus", "UnrealEd" } )
35 Записывает в ShortName значение "DMMSBridgeEditor"
```

<a id="sym-547"></a>

## DynamicWind

Plugins/Experimental/DynamicWind/Source/DynamicWind/DynamicWind.Build.cs, строка 10 · method

```
DynamicWind(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–69

```
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(GetModuleDirectory("Renderer"), "Private"), Path.Combine(PluginDirectory, "Shaders") } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "CoreUObject", "Engine", "SlateCore", "Slate", "RenderCore", "Renderer", "RHICore", "RHI", "RHI", "SlateCore", "Foliage" } )
48 Если Target.bBuildEditor
50   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DerivedDataCache", "ImageCore", "MeshBuilder", "MeshBuilderCommon", "MeshDescription", "MeshUtilities", "MeshUtilitiesCommon", "NaniteUtilities", "RawMesh", "StaticMeshDescription", } )
66   Вызывает PrivateIncludePathModuleNames.Add("NaniteBuilder")
67   Вызывает DynamicallyLoadedModuleNames.Add("NaniteBuilder")
```

<a id="sym-548"></a>

## DynamicWindEditor

Plugins/Experimental/DynamicWind/Source/DynamicWindEditor/DynamicWindEditor.Build.cs, строка 10 · method

```
DynamicWindEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–59

```
12 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(GetModuleDirectory("Renderer"), "Private"), Path.Combine(PluginDirectory, "Shaders") } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "Core", "CoreUObject", "EditorFramework", "EditorStyle", "Engine", "PropertyEditor", "RHI", "Slate", "Slate", "SlateCore", "TargetPlatform", "UnrealEd", "SourceControl", "MeshDescription", "ImageCore", "StaticMeshDescription", "SkeletalMeshDescription", "Json", "JsonUtilities" } )
46 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorSubsystem", "DynamicWind", } )
54 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", } )
```

<a id="sym-549"></a>

## TedsCore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/TedsCore.Build.cs, строка 7 · method

```
TedsCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] {})
17   Вызывает PrivateIncludePaths.AddRange(new string[] {})
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EditorSubsystem", "MassCore", "MassEntity", "MassEntityEditor", "TypedElementFramework", "SlateCore", "Slate", "UnrealEd" })
35   Вызывает PrivateDependencyModuleNames.AddRange(new string[] {})
36   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] {})
41 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-550"></a>

## TedsUI

Plugins/Experimental/EditorDataStorage/Source/TedsUI/TedsUI.Build.cs, строка 7 · method

```
TedsUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] {})
17   Вызывает PrivateIncludePaths.AddRange(new string[] {})
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "ToolMenus", "TypedElementFramework", "TedsCore" })
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ToolWidgets", "AppFramework", "InputCore" })
40   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] {})
```

<a id="sym-551"></a>

## TedsActorCompatibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/TedsActorCompatibility.Build.cs, строка 7 · method

```
TedsActorCompatibility(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] { })
17   Вызывает PrivateIncludePaths.AddRange(new string[] { })
19   Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
20   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "TypedElementFramework", "UnrealEd", "TedsQueryStack", "WorkspaceMenuStructure", "TedsTableViewer", "SlateCore", "Slate", "LevelInstanceEditor", "TedsEditorCompatibility" })
37   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { })
```

<a id="sym-552"></a>

## TedsAlerts

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/TedsAlerts.build.cs, строка 8 · method

```
TedsAlerts(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Записывает в ShortName значение "TedsAlerts"
15 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
17 Если Target.bBuildEditor
19   Вызывает PublicIncludePaths.AddRange(new string[] { })
20   Вызывает PrivateIncludePaths.AddRange(new string[] { })
22   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "ToolWidgets", "TypedElementFramework" })
34   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Projects", })
```

<a id="sym-553"></a>

## TedsAssetData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/TedsAssetData.build.cs, строка 8 · method

```
TedsAssetData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–49

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Записывает в ShortName значение "TEDSAssetD"
15 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
17 Если Target.bBuildEditor
19   Вызывает PublicIncludePaths.AddRange(new string[] { })
20   Вызывает PrivateIncludePaths.AddRange(new string[] { })
22   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "AssetDefinition", "AssetRegistry", "ContentBrowserData", "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "TedsAlerts", "TedsTableViewer", "ToolWidgets", "TypedElementFramework", "UnrealEd", })
41   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Projects", "ContentBrowser" })
```

<a id="sym-554"></a>

## TedsContentBrowser

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/TedsContentBrowser.Build.cs, строка 7 · method

```
TedsContentBrowser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] {})
17   Вызывает PrivateIncludePaths.AddRange(new string[] {})
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" })
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TypedElementFramework", "SlateCore", "Slate", "TedsTableViewer", "ContentBrowser", "ContentBrowserData", "InputCore", "TedsAlerts", "TedsAssetData", "ToolWidgets", "TedsQueryStack" })
42   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] {})
```

<a id="sym-555"></a>

## TedsDebugger

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsDebugger/TedsDebugger.Build.cs, строка 7 · method

```
TedsDebugger(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] {})
17   Вызывает PrivateIncludePaths.AddRange(new string[] {})
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" })
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TedsOutliner", "WorkspaceMenuStructure", "TypedElementFramework", "SceneOutliner", "SlateCore", "Slate", "InputCore", "EditorWidgets", "ToolWidgets", "TedsTableViewer", "TedsQueryStack", "ApplicationCore" })
43   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] {})
```

<a id="sym-556"></a>

## TedsEditorCompatibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEditorCompatibility/TedsEditorCompatibility.Build.cs, строка 7 · method

```
TedsEditorCompatibility(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] { })
17   Вызывает PrivateIncludePaths.AddRange(new string[] { })
19   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "TypedElementFramework", "SlateCore", "Slate", })
31   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { })
```

<a id="sym-557"></a>

## TedsEverythingPicker

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsEverythingPicker/TedsEverythingPicker.Build.cs, строка 7 · method

```
TedsEverythingPicker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Если Target.bBuildEditor
14   Вызывает PublicIncludePaths.AddRange(new string[] {})
15   Вызывает PrivateIncludePaths.AddRange(new string[] {})
17   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TypedElementFramework", })
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "TedsQueryStack", "TedsTableViewer", "TedsTypeInfo", })
```

<a id="sym-558"></a>

## TedsOperations

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOperations/TedsOperations.build.cs, строка 8 · method

```
TedsOperations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–43

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Записывает в ShortName значение "TEDSOperations"
15 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
17 Если Target.bBuildEditor
19   Вызывает PublicIncludePaths.AddRange(new string[] { })
20   Вызывает PrivateIncludePaths.AddRange(new string[] { })
22   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "TypedElementFramework", "UnrealEd", })
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "SceneOutliner", "Slate", "TedsQueryStack", "TypedElementRuntime", })
```

<a id="sym-559"></a>

## TedsOutliner

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsOutliner/TedsOutliner.Build.cs, строка 7 · method

```
TedsOutliner(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] {})
17   Вызывает PrivateIncludePaths.AddRange(new string[] {})
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorConfig", "EditorFramework", "EditorWidgets", "Engine", "SceneOutliner", "Slate", "SlateCore", "TedsTableViewer", "TypedElementFramework", "TypedElementRuntime" })
35   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", "UnrealEd", // FEditorUndoClient used by SSceneOutliner "ToolMenus", "ApplicationCore", "TedsAlerts", "TedsTableViewer", "ToolWidgets", "InputCore", "LevelEditor", "TedsQueryStack", "TedsActorCompatibility", "TedsAssetData", "TedsOperations", "LevelInstanceEditor", "TedsEditorCompatibility", "TedsEverythingPicker" })
56   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] {})
```

<a id="sym-560"></a>

## TedsPropertyEditor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsPropertyEditor/TedsPropertyEditor.Build.cs, строка 7 · method

```
TedsPropertyEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] {})
17   Вызывает PrivateIncludePaths.AddRange(new string[] {})
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SceneOutliner", "Slate", "SlateCore", "TypedElementFramework", "TedsOutliner", "UnrealEd", // For EditorUndoClient })
33   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] {})
```

<a id="sym-561"></a>

## TedsQueryStack

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsQueryStack/TedsQueryStack.Build.cs, строка 7 · method

```
TedsQueryStack(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] {})
17   Вызывает PrivateIncludePaths.AddRange(new string[] {})
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TypedElementFramework", })
27   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] {})
```

<a id="sym-562"></a>

## TedsRevisionControl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsRevisionControl/TedsRevisionControl.Build.cs, строка 7 · method

```
TedsRevisionControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] {})
17   Вызывает PrivateIncludePaths.AddRange(new string[] {})
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SourceControl", "TypedElementFramework", })
29   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "TedsActorCompatibility", "SourceControlViewport", })
35   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] {})
```

<a id="sym-563"></a>

## TedsSettings

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsSettings/TedsSettings.Build.cs, строка 7 · method

```
TedsSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Если Target.bBuildEditor
16   Вызывает PublicIncludePaths.AddRange(new string[] { })
17   Вызывает PrivateIncludePaths.AddRange(new string[] { })
19   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "Settings", "SettingsEditor", "Slate", "SlateCore", "UnrealEd", })
33   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorSubsystem", "TypedElementFramework", })
```

<a id="sym-564"></a>

## TedsTableViewer

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTableViewer/TedsTableViewer.Build.cs, строка 7 · method

```
TedsTableViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Если Target.bBuildEditor
14   Вызывает PublicIncludePaths.AddRange(new string[] {})
15   Вызывает PrivateIncludePaths.AddRange(new string[] {})
17   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TedsQueryStack", "TypedElementFramework", "TedsOperations", })
25   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorWidgets", "Engine", "InputCore", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "WorkspaceMenuStructure", })
```

<a id="sym-565"></a>

## TedsTypeInfo

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypeInfo/TedsTypeInfo.build.cs, строка 8 · method

```
TedsTypeInfo(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Записывает в ShortName значение "TEDSTypeInfo"
15 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
17 Если Target.bBuildEditor
19   Вызывает PublicIncludePaths.AddRange(new string[] { })
20   Вызывает PrivateIncludePaths.AddRange(new string[] { })
22   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ClassViewer", "Core", "CoreUObject", "Engine", "TypedElementFramework", "UnrealEd", "TedsAlerts", })
34   Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
```

<a id="sym-566"></a>

## TedsTypedElementBridge

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsTypedElementBridge/TedsTypedElementBridge.Build.cs, строка 7 · method

```
TedsTypedElementBridge(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Если Target.bBuildEditor
14   Вызывает PublicIncludePaths.AddRange(new string[] {})
15   Вызывает PrivateIncludePaths.AddRange(new string[] {})
17   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TypedElementFramework", "TedsQueryStack" })
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "WorkspaceMenuStructure", "ToolWidgets", "TedsActorCompatibility" })
```

<a id="sym-567"></a>

## UnifiedFavorites

Plugins/Experimental/EditorDataStorageFeatures/Source/UnifiedFavorites/UnifiedFavorites.Build.cs, строка 7 · method

```
UnifiedFavorites(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Если Target.bBuildEditor
14   Вызывает PublicIncludePaths.AddRange(new string[] {})
15   Вызывает PrivateIncludePaths.AddRange(new string[] {})
17   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "Engine", "SceneOutliner", "Slate", "SlateCore", "TypedElementFramework", "TypedElementRuntime" })
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", "ToolMenus", "ApplicationCore", "InputCore", "TedsQueryStack", "TedsActorCompatibility", "TedsOperations", "LevelEditor", "LevelInstanceEditor", "TedsOutliner", "ToolWidgets", "TedsTableViewer", "ContentBrowser", "TedsAssetData" })
```

<a id="sym-568"></a>

## CrashDiagnostics

Plugins/Experimental/EditorPerformance/Source/CrashDiagnostics/CrashDiagnostics.Build.cs, строка 7 · method

```
CrashDiagnostics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TypedElementFramework", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "CrashReportCore", "InputCore", "Slate", "SlateCore", "TedsQueryStack", "TedsTableViewer", "ToolMenus", "ToolWidgets", "UnrealEd", "XmlParser", } )
```

<a id="sym-569"></a>

## EditorPerformance

Plugins/Experimental/EditorPerformance/Source/EditorPerformance/EditorPerformance.Build.cs, строка 7 · method

```
EditorPerformance(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CrashDiagnostics", "Engine", "Slate", "ApplicationCore", "SlateCore", "InputCore", "EditorFramework", "EditorWidgets", "UnrealEd", "ToolMenus", "OutputLog", "EditorSubsystem", "WorkspaceMenuStructure", "MessageLog", "ToolWidgets", "DerivedDataCache", "Virtualization", "StudioTelemetry", "StallLogSubsystem", "TypedElementFramework" })
37 Вызывает PrivateIncludePathModuleNames.AddRange ( new string[] { "WorkspaceMenuStructure", } )
45 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-570"></a>

## StallLogSubsystem

Plugins/Experimental/EditorPerformance/Source/StallLogSubsystem/StallLogSubsystem.Build.cs, строка 9 · method

```
StallLogSubsystem(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–37

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "Engine", "EditorSubsystem", "InputCore", "MessageLog", "SlateCore", "Slate", "ToolMenus", "WorkspaceMenuStructure" } )
36 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-571"></a>

## EditorTRSGizmo

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmo/EditorTRSGizmo.Build.cs, строка 7 · method

```
EditorTRSGizmo(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DeveloperSettings", "EditorInteractiveToolsFramework", "GeometryCore" })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimationCore", "CoreUObject", "EditorFramework", "Engine", "InputCore", "InteractiveToolsFramework", "RenderCore", "Slate", "SlateCore", "TypedElementFramework", "TypedElementRuntime", "UnrealEd" })
```

<a id="sym-572"></a>

## EditorTRSGizmoSettings

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoSettings/EditorTRSGizmoSettings.Build.cs, строка 7 · method

```
EditorTRSGizmoSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "EditorInteractiveToolsFramework", "Engine", "InputCore", "InteractiveToolsFramework", "Json", "JsonUtilities", "PropertyEditor", "Slate", "SlateCore", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", } )
```

<a id="sym-573"></a>

## EditorTRSGizmoTests

Plugins/Experimental/EditorTRSGizmo/Source/EditorTRSGizmoTests/EditorTRSGizmoTests.Build.cs, строка 7 · method

```
EditorTRSGizmoTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationDriver", "Core", "CoreUObject", "CQTest", "EditorInteractiveToolsFramework", "Engine", "InputCore", "InteractiveToolsFramework", "Json", "MessageLog", "Networking", "Slate", "SlateCore", "TypedElementFramework", "TypedElementRuntime", "UnrealEd", "WebSockets", } )
```

<a id="sym-574"></a>

## EditorTelemetry

Plugins/Experimental/EditorTelemetry/Source/EditorTelemetry.Build.cs, строка 7 · method

```
EditorTelemetry(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Analytics", "TelemetryUtils", "AssetRegistry", "Engine", "UnrealEd", "HTTP", "Json", "StudioTelemetry", "DerivedDataCache", "Zen", "ContentBrowser", "ContentBrowserData", } )
33 Вызывает PrivateIncludePathModuleNames.AddRange([ "DataValidation" ])
```

<a id="sym-575"></a>

## DataprepGeometryOperations

Plugins/Experimental/Enterprise/DataprepGeometryOperations/Source/DataprepGeometryOperations.Build.cs, строка 7 · method

```
DataprepGeometryOperations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
9 Записывает в ShortName значение "DataprepGO"
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataprepCore", "DataprepLibraries", "DynamicMesh", "EditorScriptingUtilities", "Engine", "GeometryCore", "MeshConversion", "MeshDescription", "MeshMergeUtilities", "MeshModelingTools", "MeshModelingToolsExp", "MeshUtilitiesCommon", "ModelingOperators", "ModelingOperatorsEditorOnly", "MeshReductionInterface", "StaticMeshDescription", "UnrealEd", } )
36 Объявляет — bool bWithProxyLOD = Target.Platform == UnrealTargetPlatform.Win64;
37 Вызывает PrivateDefinitions.Add("WITH_PROXYLOD=" + (bWithProxyLOD ? '1' : '0'))
38 Если bWithProxyLOD
41   Записывает в bUseRTTI значение true
43   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ProxyLODMeshReduction", } )
```

<a id="sym-576"></a>

## DatasmithInterchange

Plugins/Experimental/Enterprise/DatasmithInterchange/Source/DatasmithInterchange/DatasmithInterchange.Build.cs, строка 6 · method

```
DatasmithInterchange(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–63

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DatasmithContent", "DatasmithCore", "DatasmithTranslator", "Engine", "ExternalSource", "InterchangeEngine", "InterchangeNodes", "InterchangeCommonParser", "InterchangeFactoryNodes", "InterchangeImport", "InterchangePipelines", "MeshDescription", "StaticMeshDescription" } )
29 Если Target.bBuildEditor
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DatasmithImporter", "DesktopPlatform", "InputCore", "InterchangeEditorPipelines", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
47 Если Target.LinkType != TargetLinkType.Monolithic
49   Вызывает PrivateDefinitions.Add("NO_MONOLITHIC_BUILD")
50   Вызывает PrivateDependencyModuleNames.Add("CADTools")
51   Вызывает PrivateDependencyModuleNames.Add("ParametricSurface")
54 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InterchangeCore", "InterchangeImport", } )
```

<a id="sym-577"></a>

## DatasmithRuntime

Plugins/Experimental/Enterprise/DatasmithRuntime/Source/DatasmithRuntime.Build.cs, строка 9 · method

```
DatasmithRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–62

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DatasmithContent", "DatasmithCore", "DatasmithNativeTranslator", "DatasmithTranslator", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "DirectLink", "Engine", "IESFile", "FreeImage", "Landscape", "LevelSequence", "MeshDescription", "MeshUtilitiesCommon", "RawMesh", "RHI", "PhysicsCore", "RenderCore", "SlateCore", "StaticMeshDescription", } )
44 Если Target.Type == TargetType.Editor
46   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "DeveloperToolSettings", "MessageLog", "UnrealEd", } )
57 Объявляет — string DirectLog = System.Environment.GetEnvironmentVariable("DIRECTLINK_LOG");
58 Если DirectLog != null
60   Вызывает PublicDefinitions.Add("DIRECTLINK_LOG")
```

<a id="sym-578"></a>

## EvaluationNotifiesEditor

Plugins/Experimental/EvaluationNotifies/Source/Editor/EvaluationNotifiesEditor.Build.cs, строка 7 · method

```
EvaluationNotifiesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "EvaluationNotifiesRuntime", "AnimGraph", "AnimGraphRuntime", "AnimationModifiers", "AnimationBlueprintLibrary", "Core", "CoreUObject", "Engine", })
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", })
29 Если Target.bBuildEditor == true
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "EditorFramework", "Kismet", "UnrealEd", } )
```

<a id="sym-579"></a>

## EvaluationNotifiesRuntime

Plugins/Experimental/EvaluationNotifies/Source/Runtime/EvaluationNotifiesRuntime.Build.cs, строка 9 · method

```
EvaluationNotifiesRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDirectory,"Source/ThirdParty/AHEasing/AHEasing-1.3.2"))
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimationCore", "AnimGraphRuntime", "Core", "CoreUObject", "Engine", "AnimationWarpingRuntime", "RigVM", "UAF", "UAFAnimGraph", })
```

<a id="sym-580"></a>

## FastGeoStreaming

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreaming/FastGeoStreaming.Build.cs, строка 7 · method

```
FastGeoStreaming(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
15 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(EngineDirectory, "Source/Runtime/Engine/Internal"))
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NavigationSystem", "Chaos", "PhysicsCore", "RenderCore", "RHI", "TraceLog" } )
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-581"></a>

## FastGeoStreamingEditor

Plugins/Experimental/FastGeoStreaming/Source/FastGeoStreamingEditor/FastGeoStreamingEditor.Build.cs, строка 6 · method

```
FastGeoStreamingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–22

```
8 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetTools", "Core", "CoreUObject", "Engine", "FastGeoStreaming", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-582"></a>

## FieldSystemEditor

Plugins/Experimental/FieldSystemPlugin/Source/FieldSyStemEditor/FieldSystemEditor.Build.cs, строка 7 · method

```
FieldSystemEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "Engine", "EditorFramework", "UnrealEd", "PropertyEditor", "RenderCore", "RHI", "Chaos", "FieldSystemEngine", "RawMesh", "AssetTools", "AssetRegistry", "ToolMenus", } )
31 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-583"></a>

## FloatingProperties

Plugins/Experimental/FloatingProperties/Source/FloatingProperties/FloatingProperties.Build.cs, строка 7 · method

```
FloatingProperties(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DeveloperSettings" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "CoreUObject", "EditorFramework", "Engine", "InputCore", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "UnrealEd" } )
```

<a id="sym-584"></a>

## FractureEngine

Plugins/Experimental/Fracture/Source/FractureEngine/FractureEngine.Build.cs, строка 7 · method

```
FractureEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataflowCore", "PlanarCut", "GeometryCore", "DynamicMesh", "Voronoi", "MeshUtilitiesCommon", // for FDisjointSet } )
22 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-585"></a>

## FullBodyIK

Plugins/Experimental/FullBodyIK/Source/FullBodyIK/FullBodyIK.Build.cs, строка 7 · method

```
FullBodyIK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... "Eigen", "RigVM", "ControlRig" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "AnimationCore", // ... add private dependencies that you statically link with here ... } )
36 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-586"></a>

## PBIK

Plugins/Experimental/FullBodyIK/Source/PBIK/PBIK.Build.cs, строка 7 · method

```
PBIK(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RigVM", "ControlRig", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", } )
27 Если Target.bBuildEditor == true
29   Вызывает PublicDependencyModuleNames.Add("ControlRigDeveloper")
30   Вызывает PublicDependencyModuleNames.Add("ControlRigEditor")
32   Вызывает PrivateDependencyModuleNames.Add("Engine")
33   Вызывает PrivateDependencyModuleNames.Add("AssetTools")
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
35   Вызывает PrivateDependencyModuleNames.Add("RigVMDeveloper")
36   Вызывает PrivateDependencyModuleNames.Add("RigVMEditor")
```

<a id="sym-587"></a>

## GPULightmass

Plugins/Experimental/GPULightmass/Source/GPULightmass/GPULightmass.Build.cs, строка 7 · method

```
GPULightmass(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Shaders" } )
16 Вызывает PrivateIncludePaths.AddRange( new string[] { System.IO.Path.Combine(GetModuleDirectory("Renderer"), "Private"), } )
23 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Landscape", "RenderCore", "Renderer", "RHI", "Projects", "EditorFramework", "UnrealEd", "SlateCore", "Slate", "IntelOIDN", } )
49 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-588"></a>

## GPULightmassEditor

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/GPULightmassEditor.Build.cs, строка 7 · method

```
GPULightmassEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Landscape", "RenderCore", "Renderer", "RHI", "Projects", "UnrealEd", "SlateCore", "Slate", "GPULightmass", "WorkspaceMenuStructure", "EditorStyle", "ToolMenus", "ToolWidgets", })
```

<a id="sym-589"></a>

## GameplayBehaviorsEditorModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/GameplayBehaviorsEditorModule.Build.cs, строка 7 · method

```
GameplayBehaviorsEditorModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayBehaviorsModule", "SlateCore" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BehaviorTreeEditor" } )
```

<a id="sym-590"></a>

## GameplayBehaviorsModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/GameplayBehaviorsModule.Build.cs, строка 7 · method

```
GameplayBehaviorsModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "GameplayTasks", "GameplayTags", "GameplayAbilities", } )
```

<a id="sym-591"></a>

## GameplayBehaviorsTestSuite

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsTestSuite/GameplayBehaviorsTestSuite.Build.cs, строка 9 · method

```
GameplayBehaviorsTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–32

```
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "GameplayBehaviorsModule", "AITestSuite", } )
27 Если Target.bBuildEditor == true
29   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
30   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-592"></a>

## GameplayGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/GameplayGraph.Build.cs, строка 7 · method

```
GameplayGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
```

<a id="sym-593"></a>

## TargetingSystem

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/TargetingSystem.Build.cs, строка 8 · method

```
TargetingSystem(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTasks", "GameplayAbilities", "GameplayTags", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings" } )
```

<a id="sym-594"></a>

## Gauntlet

Plugins/Experimental/Gauntlet/Source/Gauntlet/Gauntlet.Build.cs, строка 7 · method

```
Gauntlet(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" })
16 Если Target.bCompileAgainstEditor
18   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
24 Вызывает PublicIncludePaths.AddRange( new string[] { } )
```

<a id="sym-595"></a>

## GeometryCacheAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/GeometryCacheAbcFile.Build.cs, строка 7 · method

```
GeometryCacheAbcFile(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AlembicLibrary", "Core", "CoreUObject", "Engine", "GeometryCache", "RenderCore", "RHI" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "GeometryCacheStreamer", "PropertyEditor", "Slate", "SlateCore", "UnrealEd" } )
32 Если Target.bBuildWithEditorOnlyData
34   Вызывает PrivateDependencyModuleNames.Add("DerivedDataCache")
```

<a id="sym-596"></a>

## GeometryCacheLevelSequenceBaker

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/GeometryCacheLevelSequenceBaker.Build.cs, строка 7 · method

```
GeometryCacheLevelSequenceBaker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–62

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "Sequencer", "SequencerCore", "GeometryCache", "LevelSequence", "LevelSequenceEditor", "UnrealEd", "MovieScene", "InputCore", "MeshDescription", "StaticMeshDescription", // ... add private dependencies that you statically link with here ... } )
56 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-597"></a>

## GeometryCollectionDepNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/GeometryCollectionDepNodes.Build.cs, строка 7 · method

```
GeometryCollectionDepNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin", "GeometryCollectionEngine", "GeometryCollectionNodes", "Engine" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-598"></a>

## GeometryCollectionEditor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/GeometryCollectionEditor.Build.cs, строка 7 · method

```
GeometryCollectionEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "Slate", "SlateCore", "Engine", "EditorFramework", "UnrealEd", "PropertyEditor", "RenderCore", "RHI", "GeometryCollectionEngine", "RawMesh", "AssetTools", "AssetRegistry", "SceneOutliner", "EditorStyle", "ToolMenus", "Chaos", "MeshDescription", "StaticMeshDescription", "LevelEditor", "InputCore", "GraphEditor", "DataflowCore", "DataflowEngine", "DataflowEditor", } )
42 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowser", "EditorScriptingUtilities", "DynamicMesh", "FractureEngine", "GeometryCore", "GeometryFramework", "MeshModelingTools", "ModelingComponentsEditorOnly", "ModelingComponents", "ModelingToolsEditorMode", "GeometryCollectionNodes", "DataflowMedialSkeleton" } )
59 Вызывает PrivateDefinitions.Add("CHAOS_INCLUDE_LEVEL_1=1")
```

<a id="sym-599"></a>

## GeometryCollectionNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/GeometryCollectionNodes.Build.cs, строка 7 · method

```
GeometryCollectionNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "DataflowEnginePlugin", "DataflowNodes", "GeometryCollectionEngine", "GeometryCore", "GeometryDataflowNodes", "Voronoi", "GeometryFramework", "MeshDescription", "StaticMeshDescription", "PlanarCut", "Engine", "DataflowMedialSkeleton" } )
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DynamicMesh", "MeshConversion", "MeshConversionEngineTypes", "FractureEngine", "GeometryAlgorithms", "SkeletalMeshDescription" } )
45 Если Target.bCompileAgainstEditor
47   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DataflowEditor", "UnrealEd", "SkeletalMeshUtilitiesCommon", // for skeletal mesh conversion "ModelingComponentsEditorOnly", // for FSubdividePoly (OpenSubdiv) } )
```

<a id="sym-600"></a>

## GeometryCollectionSequencer

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/GeometryCollectionSequencer.Build.cs, строка 7 · method

```
GeometryCollectionSequencer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Sequencer", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "Core", "CoreUObject", "Engine", "LevelSequence", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "RHI", "SequencerCore", "Sequencer", "Slate", "SlateCore", "TimeManagement", "EditorFramework", "UnrealEd", "GeometryCollectionTracks", "Chaos", "GeometryCollectionEngine", } )
```

<a id="sym-601"></a>

## GeometryCollectionTracks

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/GeometryCollectionTracks.Build.cs, строка 7 · method

```
GeometryCollectionTracks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "Chaos", "GeometryCollectionEngine", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimGraphRuntime", "TimeManagement", } )
31 Вызывает PublicIncludePathModuleNames.Add("TargetPlatform")
33 Если Target.bBuildEditor
35   Вызывает PublicIncludePathModuleNames.Add("GeometryCollectionSequencer")
36   Вызывает DynamicallyLoadedModuleNames.Add("GeometryCollectionSequencer")
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", } )
```

<a id="sym-602"></a>

## DataflowMedialSkeleton

Plugins/Experimental/GeometryDataflow/Source/DataflowMedialSkeleton/DataflowMedialSkeleton.Build.cs, строка 7 · method

```
DataflowMedialSkeleton(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "GeometryAlgorithms" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-603"></a>

## GeometryDataflowNodes

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/GeometryDataflowNodes.Build.cs, строка 7 · method

```
GeometryDataflowNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataflowCore", "DataflowEngine", "GeometryCore", "GeometryFramework" // for UDynamicMesh } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DynamicMesh" } )
```

<a id="sym-604"></a>

## GeometryFlowCore

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/GeometryFlowCore.Build.cs, строка 7 · method

```
GeometryFlowCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryCore" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", //"Engine" } )
27 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-605"></a>

## GeometryFlowMeshProcessing

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/GeometryFlowMeshProcessing.Build.cs, строка 7 · method

```
GeometryFlowMeshProcessing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryCore", "GeometryAlgorithms", "DynamicMesh", "GeometryFlowCore", } )
37 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", } )
45 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-606"></a>

## GeometryFlowMeshProcessingEditor

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessingEditor/GeometryFlowMeshProcessingEditor.Build.cs, строка 7 · method

```
GeometryFlowMeshProcessingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в ShortName значение "GeoFlowMeshProcEditor"
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
19 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryCore", "GeometryAlgorithms", "DynamicMesh", "GeometryFlowCore", "GeometryFlowMeshProcessing" } )
39 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ModelingOperatorsEditorOnly" } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-607"></a>

## GizmoSettings

Plugins/Experimental/GizmoFramework/Source/GizmoSettings/GizmoSettings.Build.cs, строка 7 · method

```
GizmoSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "EditorInteractiveToolsFramework" } )
```

<a id="sym-608"></a>

## GlobalConfigurationData

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationData/GlobalConfigurationData.Build.cs, строка 7 · method

```
GlobalConfigurationData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "GlobalConfigurationDataCore" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", })
```

<a id="sym-609"></a>

## GlobalConfigurationDataCore

Plugins/Experimental/GlobalConfigurationData/Source/GlobalConfigurationDataCore/GlobalConfigurationDataCore.Build.cs, строка 7 · method

```
GlobalConfigurationDataCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "JsonUtilities", })
```

<a id="sym-610"></a>

## HairCardGeneratorDataflow

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorDataflow/HairCardGeneratorDataflow.Build.cs, строка 7 · method

```
HairCardGeneratorDataflow(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateIncludePaths.AddRange(new string[] { System.IO.Path.Combine(GetModuleDirectory("HairCardGeneratorEditor"), "Private"), })
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "DataflowEditor", "DataflowEnginePlugin", "HairStrandsCore", "HairStrandsDataflow", "HairStrandsEditor", "HairCardGeneratorEditor", "HairCardGeneratorFramework", "Engine", "GeometryCore", "PlanarCut", "GeometryFramework" } )
```

<a id="sym-611"></a>

## HairCardGeneratorEditor

Plugins/Experimental/HairCardGenerator/Source/HairCardGeneratorEditor/HairCardGeneratorEditor.Build.cs, строка 7 · method

```
HairCardGeneratorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "HairCardGeneratorFramework", // ... add other public dependencies that you statically link with here ... } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HairStrandsCore", // for FHairDescription "MeshDescription", "StaticMeshDescription", "AssetRegistry", "UnrealEd", "Slate", "SlateCore", "EditorStyle", "MainFrame", "ApplicationCore", "InputCore", "ToolWidgets", "Eigen", "Json", "JsonUtilities", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-612"></a>

## HairModelingToolset

Plugins/Experimental/HairModelingToolset/Source/HairModelingToolset/HairModelingToolset.Build.cs, строка 7 · method

```
HairModelingToolset(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–83

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Eigen", "InteractiveToolsFramework", "GeometryCore", "GeometryFramework", "GeometryAlgorithms", "DynamicMesh", "MeshConversion", "MeshDescription", "StaticMeshDescription", "ModelingComponents", "ModelingOperators", "ModelingOperatorsEditorOnly", "MeshModelingTools", "MeshModelingToolsExp", "HairStrandsCore", "ModelingToolsEditorMode" // ... add other public dependencies that you statically link with here ... } )
51 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "InputCore", "PhysicsCore", "RenderCore", "RHI", "Niagara", "ApplicationCore", "Slate", "SlateCore", "UnrealEd", "EditorFramework", "ContentBrowser", "LevelEditor", "StatusBar", "Projects" // ... add private dependencies that you statically link with here ... } )
77 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-613"></a>

## HairStrandsMutable

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutable/HairStrandsMutable.Build.cs, строка 7 · method

```
HairStrandsMutable(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PrivateIncludePaths.Add(ModuleDirectory + "/Private")
10 Вызывает PublicIncludePaths.Add(ModuleDirectory + "/Public")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "CustomizableObject", "HairStrandsCore", })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Niagara" })
```

<a id="sym-614"></a>

## HairStrandsMutableEditor

Plugins/Experimental/HairStrandsMutable/Source/HairStrandsMutableEditor/HairStrandsMutableEditor.Build.cs, строка 7 · method

```
HairStrandsMutableEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateIncludePaths.Add(ModuleDirectory + "/Private")
10 Вызывает PublicIncludePaths.Add(ModuleDirectory + "/Public")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "CustomizableObjectEditor", "MutableTools", "MutableRuntime" })
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HairStrandsMutable", "HairStrandsCore", })
```

<a id="sym-615"></a>

## HttpInsights

Plugins/Experimental/HttpInsights/Source/HttpInsights.Build.cs, строка 7 · method

```
HttpInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "InputCore", "ToolMenus", "ToolWidgets", "TraceAnalysis", "TraceServices", "TraceInsights", "TraceInsightsCore", })
```

<a id="sym-616"></a>

## ImagePlate

Plugins/Experimental/ImagePlate/Source/ImagePlate/ImagePlate.Build.cs, строка 7 · method

```
ImagePlate(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ImageCore", "ImageWrapper", "MediaAssets", "RenderCore", "RHI", "TimeManagement", "SlateCore", } )
31 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
```

<a id="sym-617"></a>

## ImagePlateEditor

Plugins/Experimental/ImagePlate/Source/ImagePlateEditor/ImagePlateEditor.Build.cs, строка 7 · method

```
ImagePlateEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "ImagePlate", "Settings", "SlateCore", "UnrealEd", } )
```

<a id="sym-618"></a>

## InEditorDocumentation

Plugins/Experimental/InEditorDocumentation/Source/InEditorDocumentation/InEditorDocumentation.Build.cs, строка 7 · method

```
InEditorDocumentation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "InputCore", "EditorFramework", "UnrealEd", "CoreUObject", "Engine", "Slate", "SlateCore", "Blutility", "UMG", "WebBrowser", "ToolMenus", "HTTP", "Json", "JsonUtilities", "LevelEditor", // ... add private dependencies that you statically link with here ... } )
58 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-619"></a>

## InlineMaterialInstanceEditor

Plugins/Experimental/InlineMaterialInstance/Source/InlineMaterialInstanceEditor/InlineMaterialInstanceEditor.Build.cs, строка 7 · method

```
InlineMaterialInstanceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Landscape", "PropertyEditor", "MaterialEditor", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-620"></a>

## InstanceDataObjectFixupTool

Plugins/Experimental/InstanceDataObjectFixupTool/Source/InstanceDataObjectFixupTool.Build.cs, строка 7 · method

```
InstanceDataObjectFixupTool(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "CoreUObject", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", "PropertyEditor", "WorkspaceMenuStructure", "UnrealEd", "TedsAlerts", "TypedElementFramework", "Json", "TedsTypeInfo", "TedsQueryStack", "TedsTableViewer", "InputCore", "ToolWidgets", "TedsOutliner", "SceneOutliner", "EditorWidgets", } )
```

<a id="sym-621"></a>

## InteractableInterface

Plugins/Experimental/InteractionInterface/Source/InteractableInterface/InteractableInterface.build.cs, строка 7 · method

```
InteractableInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTags", "GameplayAbilities", "GameplayTasks" } )
```

<a id="sym-622"></a>

## InterchangeAxFAssets

Plugins/Experimental/InterchangeAxF/Assets/Source/Assets/InterchangeAxFAssets.Build.cs, строка 7 · method

```
InterchangeAxFAssets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "RenderCore" } )
```

<a id="sym-623"></a>

## InterchangeAxF

Plugins/Experimental/InterchangeAxF/Runtime/Source/InterchangeAxF/InterchangeAxF.Build.cs, строка 7 · method

```
InterchangeAxF(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "UnrealEd", "MaterialEditor", "InterchangeCore", "InterchangeEngine", "InterchangeImport", "InterchangeNodes", "InterchangeFactoryNodes", "InterchangePipelines", "InterchangeAxFAssets", "Json" } )
```

<a id="sym-624"></a>

## Iris

Plugins/Experimental/Iris/Source/Iris/Iris.Build.cs, строка 7 · method

```
Iris(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает SetupIrisSupport(Target)
```

<a id="sym-625"></a>

## JWT

Plugins/Experimental/JWT/Source/JWT/JWT.Build.cs, строка 7 · method

```
JWT(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Json", "PlatformCrypto", "PlatformCryptoContext" } )
```

<a id="sym-626"></a>

## LandmassEditor

Plugins/Experimental/Landmass/Source/Editor/LandmassEditor.Build.cs, строка 7 · method

```
LandmassEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "Landscape", "Engine", "LevelEditor", "UnrealEd" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-627"></a>

## Landmass

Plugins/Experimental/Landmass/Source/Runtime/Landmass.Build.cs, строка 7 · method

```
Landmass(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-628"></a>

## LearningAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/LearningAgents.Build.cs, строка 7 · method

```
LearningAgents(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Learning", "NNERuntimeBasicCpu", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "NNE", "Json", "JsonUtilities", })
```

<a id="sym-629"></a>

## LearningAgentsReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/LearningAgentsReplay.Build.cs, строка 7 · method

```
LearningAgentsReplay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "NetworkReplayStreaming" // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
47 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-630"></a>

## LearningAgentsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/LearningAgentsTraining.Build.cs, строка 7 · method

```
LearningAgentsTraining(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "Core", "GameplayTags", "NavigationSystem", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Json", "JsonUtilities", "Learning", "LearningAgents", "LearningTraining", "Projects", })
33 Если Target.bBuildEditor
35   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-631"></a>

## LearningAgentsTrainingEditor

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/LearningAgentsTrainingEditor.Build.cs, строка 7 · method

```
LearningAgentsTrainingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { })
15 Вызывает PrivateIncludePaths.AddRange( new string[] { })
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Learning", "LearningAgents", "LearningTraining", "LearningAgentsTraining", "Slate", "SlateCore", "EditorStyle", "PropertyEditor", "UnrealEd", "UMG" })
42 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { })
```

<a id="sym-632"></a>

## Learning

Plugins/Experimental/LearningCore/Source/Learning/Learning.Build.cs, строка 7 · method

```
Learning(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Eigen" )
15 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
22 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
38 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Json", "JsonUtilities", "NNE", "NNERuntimeBasicCpu", // ... add private dependencies that you statically link with here ... } )
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
59 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-633"></a>

## LearningTraining

Plugins/Experimental/LearningCore/Source/LearningTraining/LearningTraining.Build.cs, строка 7 · method

```
LearningTraining(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–56

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Learning", "Projects", "Json", "JsonUtilities", "Sockets", "Networking", // ... add private dependencies that you statically link with here ... } )
50 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-634"></a>

## LevelSequenceNavigatorBridge

Plugins/Experimental/LevelSequenceNavigatorBridge/Source/LevelSequenceNavigatorBridge/LevelSequenceNavigatorBridge.Build.cs, строка 7 · method

```
LevelSequenceNavigatorBridge(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange(new string[] { })
15 Вызывает PrivateIncludePaths.AddRange(new string[] { })
19 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" })
23 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "LevelSequence", "MovieScene", "SequenceNavigator", "Sequencer", "SequencerCore", "Slate", "SlateCore" })
35 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { })
```

<a id="sym-635"></a>

## LiveLinkControlRig

Plugins/Experimental/LiveLinkControlRig/Source/LiveLinkControlRig/LiveLinkControlRig.build.cs, строка 7 · method

```
LiveLinkControlRig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LiveLinkInterface", })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "Media", "Projects", "SlateCore", "Slate", "RigVM", "ControlRig", })
```

<a id="sym-636"></a>

## LiveLinkFaceImporter

Plugins/Experimental/LiveLinkFaceImporter/Source/LiveLinkFaceImporter/LiveLinkFaceImporter.Build.cs, строка 7 · method

```
LiveLinkFaceImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "LiveLink" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "UnrealEd", "LevelSequence", "MovieScene", "MovieSceneTracks", "LiveLink", "LiveLinkInterface", "LiveLinkMovieScene" } )
```

<a id="sym-637"></a>

## LiveLinkOpenVR

Plugins/Experimental/LiveLinkOpenVR/Source/LiveLinkOpenVR/LiveLinkOpenVR.Build.cs, строка 7 · method

```
LiveLinkOpenVR(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "LiveLinkInterface", "Projects", "Slate", "SlateCore", "OpenVR", })
```

<a id="sym-638"></a>

## OpenVR

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVR.Build.cs, строка 9 · method

```
OpenVR(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–56

```
12 Объявляет — string OpenVRVersion = "v1_5_17";
13 Записывает в Type значение ModuleType.External
15 Объявляет — string SdkBase = Path.Combine(ModuleDirectory, "OpenVR" + OpenVRVersion);
16 Если !Directory.Exists(SdkBase)
18   Объявляет — string Err = string.Format("OpenVR SDK not found in {0}", SdkBase);
19   Вызывает Console.WriteLine(Err)
20   Выбрасывает исключение — throw new BuildException(Err);
23 Объявляет — string BinariesPath = Path.Combine(SdkBase, "bin");
24 Объявляет — string HeadersPath = Path.Combine(SdkBase, "headers");
25 Объявляет — string LibrariesPath = Path.Combine(SdkBase, "lib");
27 Вызывает PublicSystemIncludePaths.Add(HeadersPath)
29 Если Target.Platform == UnrealTargetPlatform.Win64
31   Записывает в BinariesPath значение Path.Combine(BinariesPath, "win64")
32   Записывает в LibrariesPath значение Path.Combine(LibrariesPath, "win64")
34   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibrariesPath, "openvr_api.lib"))
35   Вызывает PublicDelayLoadDLLs.Add("openvr_api.dll")
36   Вызывает RuntimeDependencies.Add(Path.Combine(BinariesPath, "openvr_api.dll"))
38 Иначе
38   Если Target.Platform == UnrealTargetPlatform.Mac
40     Объявляет — string DylibPath = Path.Combine(BinariesPath, "osx32", "libopenvr_api.dylib");
41     Вызывает PublicDelayLoadDLLs.Add(DylibPath)
42     Вызывает RuntimeDependencies.Add(DylibPath)
44   Иначе
44     Если Target.Platform == UnrealTargetPlatform.Linux && Target.Architecture == UnrealArch.X64
46       Записывает в LibrariesPath значение Path.Combine(LibrariesPath, "linux64")
47       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibrariesPath, "libopenvr_api.so"))
49       Объявляет — string DylibDir = Path.Combine(BinariesPath, "linux64");
50       Вызывает PrivateRuntimeLibraryPaths.Add(DylibDir)
52       Объявляет — string DylibPath = Path.Combine(DylibDir, "libopenvr_api.so");
53       Вызывает PublicDelayLoadDLLs.Add(DylibPath)
54       Вызывает RuntimeDependencies.Add(DylibPath)
```

<a id="sym-639"></a>

## _GetRecommendedRenderTargetSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 19 · method

```
_GetRecommendedRenderTargetSize(ref uint pnWidth, ref uint pnHeight)
```

Явное объявление · строки 19–19

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-640"></a>

## _GetProjectionMatrix

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 24 · method

```
_GetProjectionMatrix(EVREye eEye, float fNearZ, float fFarZ)
```

Явное объявление · строки 24–24

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-641"></a>

## _GetProjectionRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 29 · method

```
_GetProjectionRaw(EVREye eEye, ref float pfLeft, ref float pfRight, ref float pfTop, ref float pfBottom)
```

Явное объявление · строки 29–29

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-642"></a>

## _ComputeDistortion

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 34 · method

```
_ComputeDistortion(EVREye eEye, float fU, float fV, ref DistortionCoordinates_t pDistortionCoordinates)
```

Явное объявление · строки 34–34

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-643"></a>

## _GetEyeToHeadTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 39 · method

```
_GetEyeToHeadTransform(EVREye eEye)
```

Явное объявление · строки 39–39

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-644"></a>

## _GetTimeSinceLastVsync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 44 · method

```
_GetTimeSinceLastVsync(ref float pfSecondsSinceLastVsync, ref ulong pulFrameCounter)
```

Явное объявление · строки 44–44

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-645"></a>

## _GetD3D9AdapterIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 49 · method

```
_GetD3D9AdapterIndex()
```

Явное объявление · строки 49–49

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-646"></a>

## _GetDXGIOutputInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 54 · method

```
_GetDXGIOutputInfo(ref int pnAdapterIndex)
```

Явное объявление · строки 54–54

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-647"></a>

## _GetOutputDevice

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 59 · method

```
_GetOutputDevice(ref ulong pnDevice, ETextureType textureType, IntPtr pInstance)
```

Явное объявление · строки 59–59

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-648"></a>

## _IsDisplayOnDesktop

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 64 · method

```
_IsDisplayOnDesktop()
```

Явное объявление · строки 64–64

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-649"></a>

## _SetDisplayVisibility

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 69 · method

```
_SetDisplayVisibility(bool bIsVisibleOnDesktop)
```

Явное объявление · строки 69–69

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-650"></a>

## _GetDeviceToAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 74 · method

```
_GetDeviceToAbsoluteTrackingPose(ETrackingUniverseOrigin eOrigin, float fPredictedSecondsToPhotonsFromNow, [In, Out] TrackedDevicePose_t[] pTrackedDevicePoseArray, uint unTrackedDevicePoseArrayCount)
```

Явное объявление · строки 74–74

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-651"></a>

## _ResetSeatedZeroPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 79 · method

```
_ResetSeatedZeroPose()
```

Явное объявление · строки 79–79

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-652"></a>

## _GetSeatedZeroPoseToStandingAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 84 · method

```
_GetSeatedZeroPoseToStandingAbsoluteTrackingPose()
```

Явное объявление · строки 84–84

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-653"></a>

## _GetRawZeroPoseToStandingAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 89 · method

```
_GetRawZeroPoseToStandingAbsoluteTrackingPose()
```

Явное объявление · строки 89–89

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-654"></a>

## _GetSortedTrackedDeviceIndicesOfClass

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 94 · method

```
_GetSortedTrackedDeviceIndicesOfClass(ETrackedDeviceClass eTrackedDeviceClass, [In, Out] uint[] punTrackedDeviceIndexArray, uint unTrackedDeviceIndexArrayCount, uint unRelativeToTrackedDeviceIndex)
```

Явное объявление · строки 94–94

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-655"></a>

## _GetTrackedDeviceActivityLevel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 99 · method

```
_GetTrackedDeviceActivityLevel(uint unDeviceId)
```

Явное объявление · строки 99–99

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-656"></a>

## _ApplyTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 104 · method

```
_ApplyTransform(ref TrackedDevicePose_t pOutputPose, ref TrackedDevicePose_t pTrackedDevicePose, ref HmdMatrix34_t pTransform)
```

Явное объявление · строки 104–104

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-657"></a>

## _GetTrackedDeviceIndexForControllerRole

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 109 · method

```
_GetTrackedDeviceIndexForControllerRole(ETrackedControllerRole unDeviceType)
```

Явное объявление · строки 109–109

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-658"></a>

## _GetControllerRoleForTrackedDeviceIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 114 · method

```
_GetControllerRoleForTrackedDeviceIndex(uint unDeviceIndex)
```

Явное объявление · строки 114–114

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-659"></a>

## _GetTrackedDeviceClass

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 119 · method

```
_GetTrackedDeviceClass(uint unDeviceIndex)
```

Явное объявление · строки 119–119

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-660"></a>

## _IsTrackedDeviceConnected

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 124 · method

```
_IsTrackedDeviceConnected(uint unDeviceIndex)
```

Явное объявление · строки 124–124

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-661"></a>

## _GetBoolTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 129 · method

```
_GetBoolTrackedDeviceProperty(uint unDeviceIndex, ETrackedDeviceProperty prop, ref ETrackedPropertyError pError)
```

Явное объявление · строки 129–129

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-662"></a>

## _GetFloatTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 134 · method

```
_GetFloatTrackedDeviceProperty(uint unDeviceIndex, ETrackedDeviceProperty prop, ref ETrackedPropertyError pError)
```

Явное объявление · строки 134–134

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-663"></a>

## _GetInt32TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 139 · method

```
_GetInt32TrackedDeviceProperty(uint unDeviceIndex, ETrackedDeviceProperty prop, ref ETrackedPropertyError pError)
```

Явное объявление · строки 139–139

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-664"></a>

## _GetUint64TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 144 · method

```
_GetUint64TrackedDeviceProperty(uint unDeviceIndex, ETrackedDeviceProperty prop, ref ETrackedPropertyError pError)
```

Явное объявление · строки 144–144

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-665"></a>

## _GetMatrix34TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 149 · method

```
_GetMatrix34TrackedDeviceProperty(uint unDeviceIndex, ETrackedDeviceProperty prop, ref ETrackedPropertyError pError)
```

Явное объявление · строки 149–149

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-666"></a>

## _GetArrayTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 154 · method

```
_GetArrayTrackedDeviceProperty(uint unDeviceIndex, ETrackedDeviceProperty prop, uint propType, IntPtr pBuffer, uint unBufferSize, ref ETrackedPropertyError pError)
```

Явное объявление · строки 154–154

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-667"></a>

## _GetStringTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 159 · method

```
_GetStringTrackedDeviceProperty(uint unDeviceIndex, ETrackedDeviceProperty prop, System.Text.StringBuilder pchValue, uint unBufferSize, ref ETrackedPropertyError pError)
```

Явное объявление · строки 159–159

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-668"></a>

## _GetPropErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 164 · method

```
_GetPropErrorNameFromEnum(ETrackedPropertyError error)
```

Явное объявление · строки 164–164

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-669"></a>

## _PollNextEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 169 · method

```
_PollNextEvent(ref VREvent_t pEvent, uint uncbVREvent)
```

Явное объявление · строки 169–169

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-670"></a>

## _PollNextEventWithPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 174 · method

```
_PollNextEventWithPose(ETrackingUniverseOrigin eOrigin, ref VREvent_t pEvent, uint uncbVREvent, ref TrackedDevicePose_t pTrackedDevicePose)
```

Явное объявление · строки 174–174

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-671"></a>

## _GetEventTypeNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 179 · method

```
_GetEventTypeNameFromEnum(EVREventType eType)
```

Явное объявление · строки 179–179

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-672"></a>

## _GetHiddenAreaMesh

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 184 · method

```
_GetHiddenAreaMesh(EVREye eEye, EHiddenAreaMeshType type)
```

Явное объявление · строки 184–184

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-673"></a>

## _GetControllerState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 189 · method

```
_GetControllerState(uint unControllerDeviceIndex, ref VRControllerState_t pControllerState, uint unControllerStateSize)
```

Явное объявление · строки 189–189

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-674"></a>

## _GetControllerStateWithPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 194 · method

```
_GetControllerStateWithPose(ETrackingUniverseOrigin eOrigin, uint unControllerDeviceIndex, ref VRControllerState_t pControllerState, uint unControllerStateSize, ref TrackedDevicePose_t pTrackedDevicePose)
```

Явное объявление · строки 194–194

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-675"></a>

## _TriggerHapticPulse

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 199 · method

```
_TriggerHapticPulse(uint unControllerDeviceIndex, uint unAxisId, ushort usDurationMicroSec)
```

Явное объявление · строки 199–199

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-676"></a>

## _GetButtonIdNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 204 · method

```
_GetButtonIdNameFromEnum(EVRButtonId eButtonId)
```

Явное объявление · строки 204–204

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-677"></a>

## _GetControllerAxisTypeNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 209 · method

```
_GetControllerAxisTypeNameFromEnum(EVRControllerAxisType eAxisType)
```

Явное объявление · строки 209–209

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-678"></a>

## _IsInputAvailable

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 214 · method

```
_IsInputAvailable()
```

Явное объявление · строки 214–214

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-679"></a>

## _IsSteamVRDrawingControllers

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 219 · method

```
_IsSteamVRDrawingControllers()
```

Явное объявление · строки 219–219

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-680"></a>

## _ShouldApplicationPause

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 224 · method

```
_ShouldApplicationPause()
```

Явное объявление · строки 224–224

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-681"></a>

## _ShouldApplicationReduceRenderingWork

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 229 · method

```
_ShouldApplicationReduceRenderingWork()
```

Явное объявление · строки 229–229

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-682"></a>

## _PerformFirmwareUpdate

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 234 · method

```
_PerformFirmwareUpdate(uint unDeviceIndex)
```

Явное объявление · строки 234–234

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-683"></a>

## _AcknowledgeQuit_Exiting

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 239 · method

```
_AcknowledgeQuit_Exiting()
```

Явное объявление · строки 239–239

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-684"></a>

## _AcknowledgeQuit_UserPrompt

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 244 · method

```
_AcknowledgeQuit_UserPrompt()
```

Явное объявление · строки 244–244

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-685"></a>

## _GetWindowBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 254 · method

```
_GetWindowBounds(ref int pnX, ref int pnY, ref uint pnWidth, ref uint pnHeight)
```

Явное объявление · строки 254–254

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-686"></a>

## _GetEyeOutputViewport

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 259 · method

```
_GetEyeOutputViewport(EVREye eEye, ref uint pnX, ref uint pnY, ref uint pnWidth, ref uint pnHeight)
```

Явное объявление · строки 259–259

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-687"></a>

## _GetDXGIOutputInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 264 · method

```
_GetDXGIOutputInfo(ref int pnAdapterIndex, ref int pnAdapterOutputIndex)
```

Явное объявление · строки 264–264

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-688"></a>

## _GetCameraErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 274 · method

```
_GetCameraErrorNameFromEnum(EVRTrackedCameraError eCameraError)
```

Явное объявление · строки 274–274

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-689"></a>

## _HasCamera

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 279 · method

```
_HasCamera(uint nDeviceIndex, ref bool pHasCamera)
```

Явное объявление · строки 279–279

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-690"></a>

## _GetCameraFrameSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 284 · method

```
_GetCameraFrameSize(uint nDeviceIndex, EVRTrackedCameraFrameType eFrameType, ref uint pnWidth, ref uint pnHeight, ref uint pnFrameBufferSize)
```

Явное объявление · строки 284–284

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-691"></a>

## _GetCameraIntrinsics

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 289 · method

```
_GetCameraIntrinsics(uint nDeviceIndex, uint nCameraIndex, EVRTrackedCameraFrameType eFrameType, ref HmdVector2_t pFocalLength, ref HmdVector2_t pCenter)
```

Явное объявление · строки 289–289

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-692"></a>

## _GetCameraProjection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 294 · method

```
_GetCameraProjection(uint nDeviceIndex, uint nCameraIndex, EVRTrackedCameraFrameType eFrameType, float flZNear, float flZFar, ref HmdMatrix44_t pProjection)
```

Явное объявление · строки 294–294

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-693"></a>

## _AcquireVideoStreamingService

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 299 · method

```
_AcquireVideoStreamingService(uint nDeviceIndex, ref ulong pHandle)
```

Явное объявление · строки 299–299

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-694"></a>

## _ReleaseVideoStreamingService

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 304 · method

```
_ReleaseVideoStreamingService(ulong hTrackedCamera)
```

Явное объявление · строки 304–304

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-695"></a>

## _GetVideoStreamFrameBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 309 · method

```
_GetVideoStreamFrameBuffer(ulong hTrackedCamera, EVRTrackedCameraFrameType eFrameType, IntPtr pFrameBuffer, uint nFrameBufferSize, ref CameraVideoStreamFrameHeader_t pFrameHeader, uint nFrameHeaderSize)
```

Явное объявление · строки 309–309

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-696"></a>

## _GetVideoStreamTextureSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 314 · method

```
_GetVideoStreamTextureSize(uint nDeviceIndex, EVRTrackedCameraFrameType eFrameType, ref VRTextureBounds_t pTextureBounds, ref uint pnWidth, ref uint pnHeight)
```

Явное объявление · строки 314–314

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-697"></a>

## _GetVideoStreamTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 319 · method

```
_GetVideoStreamTextureD3D11(ulong hTrackedCamera, EVRTrackedCameraFrameType eFrameType, IntPtr pD3D11DeviceOrResource, ref IntPtr ppD3D11ShaderResourceView, ref CameraVideoStreamFrameHeader_t pFrameHeader, uint nFrameHeaderSize)
```

Явное объявление · строки 319–319

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-698"></a>

## _GetVideoStreamTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 324 · method

```
_GetVideoStreamTextureGL(ulong hTrackedCamera, EVRTrackedCameraFrameType eFrameType, ref uint pglTextureId, ref CameraVideoStreamFrameHeader_t pFrameHeader, uint nFrameHeaderSize)
```

Явное объявление · строки 324–324

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-699"></a>

## _ReleaseVideoStreamTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 329 · method

```
_ReleaseVideoStreamTextureGL(ulong hTrackedCamera, uint glTextureId)
```

Явное объявление · строки 329–329

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-700"></a>

## _AddApplicationManifest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 339 · method

```
_AddApplicationManifest(string pchApplicationManifestFullPath, bool bTemporary)
```

Явное объявление · строки 339–339

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-701"></a>

## _RemoveApplicationManifest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 344 · method

```
_RemoveApplicationManifest(string pchApplicationManifestFullPath)
```

Явное объявление · строки 344–344

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-702"></a>

## _IsApplicationInstalled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 349 · method

```
_IsApplicationInstalled(string pchAppKey)
```

Явное объявление · строки 349–349

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-703"></a>

## _GetApplicationCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 354 · method

```
_GetApplicationCount()
```

Явное объявление · строки 354–354

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-704"></a>

## _GetApplicationKeyByIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 359 · method

```
_GetApplicationKeyByIndex(uint unApplicationIndex, System.Text.StringBuilder pchAppKeyBuffer, uint unAppKeyBufferLen)
```

Явное объявление · строки 359–359

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-705"></a>

## _GetApplicationKeyByProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 364 · method

```
_GetApplicationKeyByProcessId(uint unProcessId, System.Text.StringBuilder pchAppKeyBuffer, uint unAppKeyBufferLen)
```

Явное объявление · строки 364–364

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-706"></a>

## _LaunchApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 369 · method

```
_LaunchApplication(string pchAppKey)
```

Явное объявление · строки 369–369

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-707"></a>

## _LaunchTemplateApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 374 · method

```
_LaunchTemplateApplication(string pchTemplateAppKey, string pchNewAppKey, [In, Out] AppOverrideKeys_t[] pKeys, uint unKeys)
```

Явное объявление · строки 374–374

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-708"></a>

## _LaunchApplicationFromMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 379 · method

```
_LaunchApplicationFromMimeType(string pchMimeType, string pchArgs)
```

Явное объявление · строки 379–379

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-709"></a>

## _LaunchDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 384 · method

```
_LaunchDashboardOverlay(string pchAppKey)
```

Явное объявление · строки 384–384

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-710"></a>

## _CancelApplicationLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 389 · method

```
_CancelApplicationLaunch(string pchAppKey)
```

Явное объявление · строки 389–389

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-711"></a>

## _IdentifyApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 394 · method

```
_IdentifyApplication(uint unProcessId, string pchAppKey)
```

Явное объявление · строки 394–394

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-712"></a>

## _GetApplicationProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 399 · method

```
_GetApplicationProcessId(string pchAppKey)
```

Явное объявление · строки 399–399

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-713"></a>

## _GetApplicationsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 404 · method

```
_GetApplicationsErrorNameFromEnum(EVRApplicationError error)
```

Явное объявление · строки 404–404

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-714"></a>

## _GetApplicationPropertyString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 409 · method

```
_GetApplicationPropertyString(string pchAppKey, EVRApplicationProperty eProperty, System.Text.StringBuilder pchPropertyValueBuffer, uint unPropertyValueBufferLen, ref EVRApplicationError peError)
```

Явное объявление · строки 409–409

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-715"></a>

## _GetApplicationPropertyBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 414 · method

```
_GetApplicationPropertyBool(string pchAppKey, EVRApplicationProperty eProperty, ref EVRApplicationError peError)
```

Явное объявление · строки 414–414

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-716"></a>

## _GetApplicationPropertyUint64

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 419 · method

```
_GetApplicationPropertyUint64(string pchAppKey, EVRApplicationProperty eProperty, ref EVRApplicationError peError)
```

Явное объявление · строки 419–419

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-717"></a>

## _SetApplicationAutoLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 424 · method

```
_SetApplicationAutoLaunch(string pchAppKey, bool bAutoLaunch)
```

Явное объявление · строки 424–424

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-718"></a>

## _GetApplicationAutoLaunch

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 429 · method

```
_GetApplicationAutoLaunch(string pchAppKey)
```

Явное объявление · строки 429–429

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-719"></a>

## _SetDefaultApplicationForMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 434 · method

```
_SetDefaultApplicationForMimeType(string pchAppKey, string pchMimeType)
```

Явное объявление · строки 434–434

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-720"></a>

## _GetDefaultApplicationForMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 439 · method

```
_GetDefaultApplicationForMimeType(string pchMimeType, System.Text.StringBuilder pchAppKeyBuffer, uint unAppKeyBufferLen)
```

Явное объявление · строки 439–439

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-721"></a>

## _GetApplicationSupportedMimeTypes

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 444 · method

```
_GetApplicationSupportedMimeTypes(string pchAppKey, System.Text.StringBuilder pchMimeTypesBuffer, uint unMimeTypesBuffer)
```

Явное объявление · строки 444–444

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-722"></a>

## _GetApplicationsThatSupportMimeType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 449 · method

```
_GetApplicationsThatSupportMimeType(string pchMimeType, System.Text.StringBuilder pchAppKeysThatSupportBuffer, uint unAppKeysThatSupportBuffer)
```

Явное объявление · строки 449–449

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-723"></a>

## _GetApplicationLaunchArguments

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 454 · method

```
_GetApplicationLaunchArguments(uint unHandle, System.Text.StringBuilder pchArgs, uint unArgs)
```

Явное объявление · строки 454–454

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-724"></a>

## _GetStartingApplication

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 459 · method

```
_GetStartingApplication(System.Text.StringBuilder pchAppKeyBuffer, uint unAppKeyBufferLen)
```

Явное объявление · строки 459–459

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-725"></a>

## _GetTransitionState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 464 · method

```
_GetTransitionState()
```

Явное объявление · строки 464–464

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-726"></a>

## _PerformApplicationPrelaunchCheck

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 469 · method

```
_PerformApplicationPrelaunchCheck(string pchAppKey)
```

Явное объявление · строки 469–469

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-727"></a>

## _GetApplicationsTransitionStateNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 474 · method

```
_GetApplicationsTransitionStateNameFromEnum(EVRApplicationTransitionState state)
```

Явное объявление · строки 474–474

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-728"></a>

## _IsQuitUserPromptRequested

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 479 · method

```
_IsQuitUserPromptRequested()
```

Явное объявление · строки 479–479

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-729"></a>

## _LaunchInternalProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 484 · method

```
_LaunchInternalProcess(string pchBinaryPath, string pchArguments, string pchWorkingDirectory)
```

Явное объявление · строки 484–484

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-730"></a>

## _GetCurrentSceneProcessId

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 489 · method

```
_GetCurrentSceneProcessId()
```

Явное объявление · строки 489–489

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-731"></a>

## _GetCalibrationState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 499 · method

```
_GetCalibrationState()
```

Явное объявление · строки 499–499

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-732"></a>

## _GetPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 504 · method

```
_GetPlayAreaSize(ref float pSizeX, ref float pSizeZ)
```

Явное объявление · строки 504–504

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-733"></a>

## _GetPlayAreaRect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 509 · method

```
_GetPlayAreaRect(ref HmdQuad_t rect)
```

Явное объявление · строки 509–509

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-734"></a>

## _ReloadInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 514 · method

```
_ReloadInfo()
```

Явное объявление · строки 514–514

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-735"></a>

## _SetSceneColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 519 · method

```
_SetSceneColor(HmdColor_t color)
```

Явное объявление · строки 519–519

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-736"></a>

## _GetBoundsColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 524 · method

```
_GetBoundsColor(ref HmdColor_t pOutputColorArray, int nNumOutputColors, float flCollisionBoundsFadeDistance, ref HmdColor_t pOutputCameraColor)
```

Явное объявление · строки 524–524

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-737"></a>

## _AreBoundsVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 529 · method

```
_AreBoundsVisible()
```

Явное объявление · строки 529–529

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-738"></a>

## _ForceBoundsVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 534 · method

```
_ForceBoundsVisible(bool bForce)
```

Явное объявление · строки 534–534

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-739"></a>

## _CommitWorkingCopy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 544 · method

```
_CommitWorkingCopy(EChaperoneConfigFile configFile)
```

Явное объявление · строки 544–544

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-740"></a>

## _RevertWorkingCopy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 549 · method

```
_RevertWorkingCopy()
```

Явное объявление · строки 549–549

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-741"></a>

## _GetWorkingPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 554 · method

```
_GetWorkingPlayAreaSize(ref float pSizeX, ref float pSizeZ)
```

Явное объявление · строки 554–554

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-742"></a>

## _GetWorkingPlayAreaRect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 559 · method

```
_GetWorkingPlayAreaRect(ref HmdQuad_t rect)
```

Явное объявление · строки 559–559

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-743"></a>

## _GetWorkingCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 564 · method

```
_GetWorkingCollisionBoundsInfo([In, Out] HmdQuad_t[] pQuadsBuffer, ref uint punQuadsCount)
```

Явное объявление · строки 564–564

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-744"></a>

## _GetLiveCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 569 · method

```
_GetLiveCollisionBoundsInfo([In, Out] HmdQuad_t[] pQuadsBuffer, ref uint punQuadsCount)
```

Явное объявление · строки 569–569

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-745"></a>

## _GetWorkingSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 574 · method

```
_GetWorkingSeatedZeroPoseToRawTrackingPose(ref HmdMatrix34_t pmatSeatedZeroPoseToRawTrackingPose)
```

Явное объявление · строки 574–574

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-746"></a>

## _GetWorkingStandingZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 579 · method

```
_GetWorkingStandingZeroPoseToRawTrackingPose(ref HmdMatrix34_t pmatStandingZeroPoseToRawTrackingPose)
```

Явное объявление · строки 579–579

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-747"></a>

## _SetWorkingPlayAreaSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 584 · method

```
_SetWorkingPlayAreaSize(float sizeX, float sizeZ)
```

Явное объявление · строки 584–584

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-748"></a>

## _SetWorkingCollisionBoundsInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 589 · method

```
_SetWorkingCollisionBoundsInfo([In, Out] HmdQuad_t[] pQuadsBuffer, uint unQuadsCount)
```

Явное объявление · строки 589–589

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-749"></a>

## _SetWorkingPerimeter

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 594 · method

```
_SetWorkingPerimeter([In, Out] HmdVector2_t[] pPointBuffer, uint unPointCount)
```

Явное объявление · строки 594–594

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-750"></a>

## _SetWorkingSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 599 · method

```
_SetWorkingSeatedZeroPoseToRawTrackingPose(ref HmdMatrix34_t pMatSeatedZeroPoseToRawTrackingPose)
```

Явное объявление · строки 599–599

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-751"></a>

## _SetWorkingStandingZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 604 · method

```
_SetWorkingStandingZeroPoseToRawTrackingPose(ref HmdMatrix34_t pMatStandingZeroPoseToRawTrackingPose)
```

Явное объявление · строки 604–604

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-752"></a>

## _ReloadFromDisk

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 609 · method

```
_ReloadFromDisk(EChaperoneConfigFile configFile)
```

Явное объявление · строки 609–609

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-753"></a>

## _GetLiveSeatedZeroPoseToRawTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 614 · method

```
_GetLiveSeatedZeroPoseToRawTrackingPose(ref HmdMatrix34_t pmatSeatedZeroPoseToRawTrackingPose)
```

Явное объявление · строки 614–614

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-754"></a>

## _ExportLiveToBuffer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 619 · method

```
_ExportLiveToBuffer(System.Text.StringBuilder pBuffer, ref uint pnBufferLength)
```

Явное объявление · строки 619–619

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-755"></a>

## _ImportFromBufferToWorking

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 624 · method

```
_ImportFromBufferToWorking(string pBuffer, uint nImportFlags)
```

Явное объявление · строки 624–624

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-756"></a>

## _ShowWorkingSetPreview

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 629 · method

```
_ShowWorkingSetPreview()
```

Явное объявление · строки 629–629

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-757"></a>

## _HideWorkingSetPreview

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 634 · method

```
_HideWorkingSetPreview()
```

Явное объявление · строки 634–634

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-758"></a>

## _RoomSetupStarting

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 639 · method

```
_RoomSetupStarting()
```

Явное объявление · строки 639–639

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-759"></a>

## _SetTrackingSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 649 · method

```
_SetTrackingSpace(ETrackingUniverseOrigin eOrigin)
```

Явное объявление · строки 649–649

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-760"></a>

## _GetTrackingSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 654 · method

```
_GetTrackingSpace()
```

Явное объявление · строки 654–654

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-761"></a>

## _WaitGetPoses

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 659 · method

```
_WaitGetPoses([In, Out] TrackedDevicePose_t[] pRenderPoseArray, uint unRenderPoseArrayCount, [In, Out] TrackedDevicePose_t[] pGamePoseArray, uint unGamePoseArrayCount)
```

Явное объявление · строки 659–659

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-762"></a>

## _GetLastPoses

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 664 · method

```
_GetLastPoses([In, Out] TrackedDevicePose_t[] pRenderPoseArray, uint unRenderPoseArrayCount, [In, Out] TrackedDevicePose_t[] pGamePoseArray, uint unGamePoseArrayCount)
```

Явное объявление · строки 664–664

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-763"></a>

## _GetLastPoseForTrackedDeviceIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 669 · method

```
_GetLastPoseForTrackedDeviceIndex(uint unDeviceIndex, ref TrackedDevicePose_t pOutputPose, ref TrackedDevicePose_t pOutputGamePose)
```

Явное объявление · строки 669–669

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-764"></a>

## _Submit

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 674 · method

```
_Submit(EVREye eEye, ref Texture_t pTexture, ref VRTextureBounds_t pBounds, EVRSubmitFlags nSubmitFlags)
```

Явное объявление · строки 674–674

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-765"></a>

## _ClearLastSubmittedFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 679 · method

```
_ClearLastSubmittedFrame()
```

Явное объявление · строки 679–679

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-766"></a>

## _PostPresentHandoff

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 684 · method

```
_PostPresentHandoff()
```

Явное объявление · строки 684–684

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-767"></a>

## _GetFrameTiming

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 689 · method

```
_GetFrameTiming(ref Compositor_FrameTiming pTiming, uint unFramesAgo)
```

Явное объявление · строки 689–689

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-768"></a>

## _GetFrameTimings

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 694 · method

```
_GetFrameTimings([In, Out] Compositor_FrameTiming[] pTiming, uint nFrames)
```

Явное объявление · строки 694–694

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-769"></a>

## _GetFrameTimeRemaining

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 699 · method

```
_GetFrameTimeRemaining()
```

Явное объявление · строки 699–699

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-770"></a>

## _GetCumulativeStats

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 704 · method

```
_GetCumulativeStats(ref Compositor_CumulativeStats pStats, uint nStatsSizeInBytes)
```

Явное объявление · строки 704–704

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-771"></a>

## _FadeToColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 709 · method

```
_FadeToColor(float fSeconds, float fRed, float fGreen, float fBlue, float fAlpha, bool bBackground)
```

Явное объявление · строки 709–709

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-772"></a>

## _GetCurrentFadeColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 714 · method

```
_GetCurrentFadeColor(bool bBackground)
```

Явное объявление · строки 714–714

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-773"></a>

## _FadeGrid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 719 · method

```
_FadeGrid(float fSeconds, bool bFadeIn)
```

Явное объявление · строки 719–719

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-774"></a>

## _GetCurrentGridAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 724 · method

```
_GetCurrentGridAlpha()
```

Явное объявление · строки 724–724

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-775"></a>

## _SetSkyboxOverride

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 729 · method

```
_SetSkyboxOverride([In, Out] Texture_t[] pTextures, uint unTextureCount)
```

Явное объявление · строки 729–729

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-776"></a>

## _ClearSkyboxOverride

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 734 · method

```
_ClearSkyboxOverride()
```

Явное объявление · строки 734–734

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-777"></a>

## _CompositorBringToFront

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 739 · method

```
_CompositorBringToFront()
```

Явное объявление · строки 739–739

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-778"></a>

## _CompositorGoToBack

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 744 · method

```
_CompositorGoToBack()
```

Явное объявление · строки 744–744

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-779"></a>

## _CompositorQuit

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 749 · method

```
_CompositorQuit()
```

Явное объявление · строки 749–749

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-780"></a>

## _IsFullscreen

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 754 · method

```
_IsFullscreen()
```

Явное объявление · строки 754–754

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-781"></a>

## _GetCurrentSceneFocusProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 759 · method

```
_GetCurrentSceneFocusProcess()
```

Явное объявление · строки 759–759

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-782"></a>

## _GetLastFrameRenderer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 764 · method

```
_GetLastFrameRenderer()
```

Явное объявление · строки 764–764

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-783"></a>

## _CanRenderScene

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 769 · method

```
_CanRenderScene()
```

Явное объявление · строки 769–769

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-784"></a>

## _ShowMirrorWindow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 774 · method

```
_ShowMirrorWindow()
```

Явное объявление · строки 774–774

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-785"></a>

## _HideMirrorWindow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 779 · method

```
_HideMirrorWindow()
```

Явное объявление · строки 779–779

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-786"></a>

## _IsMirrorWindowVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 784 · method

```
_IsMirrorWindowVisible()
```

Явное объявление · строки 784–784

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-787"></a>

## _CompositorDumpImages

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 789 · method

```
_CompositorDumpImages()
```

Явное объявление · строки 789–789

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-788"></a>

## _ShouldAppRenderWithLowResources

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 794 · method

```
_ShouldAppRenderWithLowResources()
```

Явное объявление · строки 794–794

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-789"></a>

## _ForceInterleavedReprojectionOn

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 799 · method

```
_ForceInterleavedReprojectionOn(bool bOverride)
```

Явное объявление · строки 799–799

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-790"></a>

## _ForceReconnectProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 804 · method

```
_ForceReconnectProcess()
```

Явное объявление · строки 804–804

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-791"></a>

## _SuspendRendering

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 809 · method

```
_SuspendRendering(bool bSuspend)
```

Явное объявление · строки 809–809

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-792"></a>

## _GetMirrorTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 814 · method

```
_GetMirrorTextureD3D11(EVREye eEye, IntPtr pD3D11DeviceOrResource, ref IntPtr ppD3D11ShaderResourceView)
```

Явное объявление · строки 814–814

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-793"></a>

## _ReleaseMirrorTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 819 · method

```
_ReleaseMirrorTextureD3D11(IntPtr pD3D11ShaderResourceView)
```

Явное объявление · строки 819–819

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-794"></a>

## _GetMirrorTextureGL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 824 · method

```
_GetMirrorTextureGL(EVREye eEye, ref uint pglTextureId, IntPtr pglSharedTextureHandle)
```

Явное объявление · строки 824–824

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-795"></a>

## _ReleaseSharedGLTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 829 · method

```
_ReleaseSharedGLTexture(uint glTextureId, IntPtr glSharedTextureHandle)
```

Явное объявление · строки 829–829

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-796"></a>

## _LockGLSharedTextureForAccess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 834 · method

```
_LockGLSharedTextureForAccess(IntPtr glSharedTextureHandle)
```

Явное объявление · строки 834–834

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-797"></a>

## _UnlockGLSharedTextureForAccess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 839 · method

```
_UnlockGLSharedTextureForAccess(IntPtr glSharedTextureHandle)
```

Явное объявление · строки 839–839

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-798"></a>

## _GetVulkanInstanceExtensionsRequired

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 844 · method

```
_GetVulkanInstanceExtensionsRequired(System.Text.StringBuilder pchValue, uint unBufferSize)
```

Явное объявление · строки 844–844

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-799"></a>

## _GetVulkanDeviceExtensionsRequired

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 849 · method

```
_GetVulkanDeviceExtensionsRequired(IntPtr pPhysicalDevice, System.Text.StringBuilder pchValue, uint unBufferSize)
```

Явное объявление · строки 849–849

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-800"></a>

## _SetExplicitTimingMode

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 854 · method

```
_SetExplicitTimingMode(EVRCompositorTimingMode eTimingMode)
```

Явное объявление · строки 854–854

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-801"></a>

## _SubmitExplicitTimingData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 859 · method

```
_SubmitExplicitTimingData()
```

Явное объявление · строки 859–859

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-802"></a>

## _IsMotionSmoothingEnabled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 864 · method

```
_IsMotionSmoothingEnabled()
```

Явное объявление · строки 864–864

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-803"></a>

## _IsMotionSmoothingSupported

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 869 · method

```
_IsMotionSmoothingSupported()
```

Явное объявление · строки 869–869

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-804"></a>

## _IsCurrentSceneFocusAppLoading

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 874 · method

```
_IsCurrentSceneFocusAppLoading()
```

Явное объявление · строки 874–874

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-805"></a>

## _FindOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 884 · method

```
_FindOverlay(string pchOverlayKey, ref ulong pOverlayHandle)
```

Явное объявление · строки 884–884

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-806"></a>

## _CreateOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 889 · method

```
_CreateOverlay(string pchOverlayKey, string pchOverlayName, ref ulong pOverlayHandle)
```

Явное объявление · строки 889–889

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-807"></a>

## _DestroyOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 894 · method

```
_DestroyOverlay(ulong ulOverlayHandle)
```

Явное объявление · строки 894–894

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-808"></a>

## _SetHighQualityOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 899 · method

```
_SetHighQualityOverlay(ulong ulOverlayHandle)
```

Явное объявление · строки 899–899

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-809"></a>

## _GetHighQualityOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 904 · method

```
_GetHighQualityOverlay()
```

Явное объявление · строки 904–904

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-810"></a>

## _GetOverlayKey

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 909 · method

```
_GetOverlayKey(ulong ulOverlayHandle, System.Text.StringBuilder pchValue, uint unBufferSize, ref EVROverlayError pError)
```

Явное объявление · строки 909–909

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-811"></a>

## _GetOverlayName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 914 · method

```
_GetOverlayName(ulong ulOverlayHandle, System.Text.StringBuilder pchValue, uint unBufferSize, ref EVROverlayError pError)
```

Явное объявление · строки 914–914

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-812"></a>

## _SetOverlayName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 919 · method

```
_SetOverlayName(ulong ulOverlayHandle, string pchName)
```

Явное объявление · строки 919–919

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-813"></a>

## _GetOverlayImageData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 924 · method

```
_GetOverlayImageData(ulong ulOverlayHandle, IntPtr pvBuffer, uint unBufferSize, ref uint punWidth, ref uint punHeight)
```

Явное объявление · строки 924–924

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-814"></a>

## _GetOverlayErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 929 · method

```
_GetOverlayErrorNameFromEnum(EVROverlayError error)
```

Явное объявление · строки 929–929

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-815"></a>

## _SetOverlayRenderingPid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 934 · method

```
_SetOverlayRenderingPid(ulong ulOverlayHandle, uint unPID)
```

Явное объявление · строки 934–934

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-816"></a>

## _GetOverlayRenderingPid

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 939 · method

```
_GetOverlayRenderingPid(ulong ulOverlayHandle)
```

Явное объявление · строки 939–939

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-817"></a>

## _SetOverlayFlag

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 944 · method

```
_SetOverlayFlag(ulong ulOverlayHandle, VROverlayFlags eOverlayFlag, bool bEnabled)
```

Явное объявление · строки 944–944

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-818"></a>

## _GetOverlayFlag

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 949 · method

```
_GetOverlayFlag(ulong ulOverlayHandle, VROverlayFlags eOverlayFlag, ref bool pbEnabled)
```

Явное объявление · строки 949–949

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-819"></a>

## _SetOverlayColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 954 · method

```
_SetOverlayColor(ulong ulOverlayHandle, float fRed, float fGreen, float fBlue)
```

Явное объявление · строки 954–954

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-820"></a>

## _GetOverlayColor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 959 · method

```
_GetOverlayColor(ulong ulOverlayHandle, ref float pfRed, ref float pfGreen, ref float pfBlue)
```

Явное объявление · строки 959–959

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-821"></a>

## _SetOverlayAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 964 · method

```
_SetOverlayAlpha(ulong ulOverlayHandle, float fAlpha)
```

Явное объявление · строки 964–964

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-822"></a>

## _GetOverlayAlpha

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 969 · method

```
_GetOverlayAlpha(ulong ulOverlayHandle, ref float pfAlpha)
```

Явное объявление · строки 969–969

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-823"></a>

## _SetOverlayTexelAspect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 974 · method

```
_SetOverlayTexelAspect(ulong ulOverlayHandle, float fTexelAspect)
```

Явное объявление · строки 974–974

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-824"></a>

## _GetOverlayTexelAspect

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 979 · method

```
_GetOverlayTexelAspect(ulong ulOverlayHandle, ref float pfTexelAspect)
```

Явное объявление · строки 979–979

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-825"></a>

## _SetOverlaySortOrder

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 984 · method

```
_SetOverlaySortOrder(ulong ulOverlayHandle, uint unSortOrder)
```

Явное объявление · строки 984–984

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-826"></a>

## _GetOverlaySortOrder

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 989 · method

```
_GetOverlaySortOrder(ulong ulOverlayHandle, ref uint punSortOrder)
```

Явное объявление · строки 989–989

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-827"></a>

## _SetOverlayWidthInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 994 · method

```
_SetOverlayWidthInMeters(ulong ulOverlayHandle, float fWidthInMeters)
```

Явное объявление · строки 994–994

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-828"></a>

## _GetOverlayWidthInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 999 · method

```
_GetOverlayWidthInMeters(ulong ulOverlayHandle, ref float pfWidthInMeters)
```

Явное объявление · строки 999–999

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-829"></a>

## _SetOverlayAutoCurveDistanceRangeInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1004 · method

```
_SetOverlayAutoCurveDistanceRangeInMeters(ulong ulOverlayHandle, float fMinDistanceInMeters, float fMaxDistanceInMeters)
```

Явное объявление · строки 1004–1004

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-830"></a>

## _GetOverlayAutoCurveDistanceRangeInMeters

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1009 · method

```
_GetOverlayAutoCurveDistanceRangeInMeters(ulong ulOverlayHandle, ref float pfMinDistanceInMeters, ref float pfMaxDistanceInMeters)
```

Явное объявление · строки 1009–1009

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-831"></a>

## _SetOverlayTextureColorSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1014 · method

```
_SetOverlayTextureColorSpace(ulong ulOverlayHandle, EColorSpace eTextureColorSpace)
```

Явное объявление · строки 1014–1014

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-832"></a>

## _GetOverlayTextureColorSpace

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1019 · method

```
_GetOverlayTextureColorSpace(ulong ulOverlayHandle, ref EColorSpace peTextureColorSpace)
```

Явное объявление · строки 1019–1019

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-833"></a>

## _SetOverlayTextureBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1024 · method

```
_SetOverlayTextureBounds(ulong ulOverlayHandle, ref VRTextureBounds_t pOverlayTextureBounds)
```

Явное объявление · строки 1024–1024

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-834"></a>

## _GetOverlayTextureBounds

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1029 · method

```
_GetOverlayTextureBounds(ulong ulOverlayHandle, ref VRTextureBounds_t pOverlayTextureBounds)
```

Явное объявление · строки 1029–1029

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-835"></a>

## _GetOverlayRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1034 · method

```
_GetOverlayRenderModel(ulong ulOverlayHandle, System.Text.StringBuilder pchValue, uint unBufferSize, ref HmdColor_t pColor, ref EVROverlayError pError)
```

Явное объявление · строки 1034–1034

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-836"></a>

## _SetOverlayRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1039 · method

```
_SetOverlayRenderModel(ulong ulOverlayHandle, string pchRenderModel, ref HmdColor_t pColor)
```

Явное объявление · строки 1039–1039

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-837"></a>

## _GetOverlayTransformType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1044 · method

```
_GetOverlayTransformType(ulong ulOverlayHandle, ref VROverlayTransformType peTransformType)
```

Явное объявление · строки 1044–1044

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-838"></a>

## _SetOverlayTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1049 · method

```
_SetOverlayTransformAbsolute(ulong ulOverlayHandle, ETrackingUniverseOrigin eTrackingOrigin, ref HmdMatrix34_t pmatTrackingOriginToOverlayTransform)
```

Явное объявление · строки 1049–1049

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-839"></a>

## _GetOverlayTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1054 · method

```
_GetOverlayTransformAbsolute(ulong ulOverlayHandle, ref ETrackingUniverseOrigin peTrackingOrigin, ref HmdMatrix34_t pmatTrackingOriginToOverlayTransform)
```

Явное объявление · строки 1054–1054

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-840"></a>

## _SetOverlayTransformTrackedDeviceRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1059 · method

```
_SetOverlayTransformTrackedDeviceRelative(ulong ulOverlayHandle, uint unTrackedDevice, ref HmdMatrix34_t pmatTrackedDeviceToOverlayTransform)
```

Явное объявление · строки 1059–1059

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-841"></a>

## _GetOverlayTransformTrackedDeviceRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1064 · method

```
_GetOverlayTransformTrackedDeviceRelative(ulong ulOverlayHandle, ref uint punTrackedDevice, ref HmdMatrix34_t pmatTrackedDeviceToOverlayTransform)
```

Явное объявление · строки 1064–1064

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-842"></a>

## _SetOverlayTransformTrackedDeviceComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1069 · method

```
_SetOverlayTransformTrackedDeviceComponent(ulong ulOverlayHandle, uint unDeviceIndex, string pchComponentName)
```

Явное объявление · строки 1069–1069

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-843"></a>

## _GetOverlayTransformTrackedDeviceComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1074 · method

```
_GetOverlayTransformTrackedDeviceComponent(ulong ulOverlayHandle, ref uint punDeviceIndex, System.Text.StringBuilder pchComponentName, uint unComponentNameSize)
```

Явное объявление · строки 1074–1074

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-844"></a>

## _GetOverlayTransformOverlayRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1079 · method

```
_GetOverlayTransformOverlayRelative(ulong ulOverlayHandle, ref ulong ulOverlayHandleParent, ref HmdMatrix34_t pmatParentOverlayToOverlayTransform)
```

Явное объявление · строки 1079–1079

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-845"></a>

## _SetOverlayTransformOverlayRelative

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1084 · method

```
_SetOverlayTransformOverlayRelative(ulong ulOverlayHandle, ulong ulOverlayHandleParent, ref HmdMatrix34_t pmatParentOverlayToOverlayTransform)
```

Явное объявление · строки 1084–1084

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-846"></a>

## _ShowOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1089 · method

```
_ShowOverlay(ulong ulOverlayHandle)
```

Явное объявление · строки 1089–1089

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-847"></a>

## _HideOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1094 · method

```
_HideOverlay(ulong ulOverlayHandle)
```

Явное объявление · строки 1094–1094

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-848"></a>

## _IsOverlayVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1099 · method

```
_IsOverlayVisible(ulong ulOverlayHandle)
```

Явное объявление · строки 1099–1099

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-849"></a>

## _GetTransformForOverlayCoordinates

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1104 · method

```
_GetTransformForOverlayCoordinates(ulong ulOverlayHandle, ETrackingUniverseOrigin eTrackingOrigin, HmdVector2_t coordinatesInOverlay, ref HmdMatrix34_t pmatTransform)
```

Явное объявление · строки 1104–1104

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-850"></a>

## _PollNextOverlayEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1109 · method

```
_PollNextOverlayEvent(ulong ulOverlayHandle, ref VREvent_t pEvent, uint uncbVREvent)
```

Явное объявление · строки 1109–1109

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-851"></a>

## _GetOverlayInputMethod

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1114 · method

```
_GetOverlayInputMethod(ulong ulOverlayHandle, ref VROverlayInputMethod peInputMethod)
```

Явное объявление · строки 1114–1114

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-852"></a>

## _SetOverlayInputMethod

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1119 · method

```
_SetOverlayInputMethod(ulong ulOverlayHandle, VROverlayInputMethod eInputMethod)
```

Явное объявление · строки 1119–1119

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-853"></a>

## _GetOverlayMouseScale

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1124 · method

```
_GetOverlayMouseScale(ulong ulOverlayHandle, ref HmdVector2_t pvecMouseScale)
```

Явное объявление · строки 1124–1124

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-854"></a>

## _SetOverlayMouseScale

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1129 · method

```
_SetOverlayMouseScale(ulong ulOverlayHandle, ref HmdVector2_t pvecMouseScale)
```

Явное объявление · строки 1129–1129

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-855"></a>

## _ComputeOverlayIntersection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1134 · method

```
_ComputeOverlayIntersection(ulong ulOverlayHandle, ref VROverlayIntersectionParams_t pParams, ref VROverlayIntersectionResults_t pResults)
```

Явное объявление · строки 1134–1134

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-856"></a>

## _IsHoverTargetOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1139 · method

```
_IsHoverTargetOverlay(ulong ulOverlayHandle)
```

Явное объявление · строки 1139–1139

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-857"></a>

## _GetGamepadFocusOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1144 · method

```
_GetGamepadFocusOverlay()
```

Явное объявление · строки 1144–1144

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-858"></a>

## _SetGamepadFocusOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1149 · method

```
_SetGamepadFocusOverlay(ulong ulNewFocusOverlay)
```

Явное объявление · строки 1149–1149

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-859"></a>

## _SetOverlayNeighbor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1154 · method

```
_SetOverlayNeighbor(EOverlayDirection eDirection, ulong ulFrom, ulong ulTo)
```

Явное объявление · строки 1154–1154

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-860"></a>

## _MoveGamepadFocusToNeighbor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1159 · method

```
_MoveGamepadFocusToNeighbor(EOverlayDirection eDirection, ulong ulFrom)
```

Явное объявление · строки 1159–1159

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-861"></a>

## _SetOverlayDualAnalogTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1164 · method

```
_SetOverlayDualAnalogTransform(ulong ulOverlay, EDualAnalogWhich eWhich, ref HmdVector2_t pvCenter, float fRadius)
```

Явное объявление · строки 1164–1164

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-862"></a>

## _GetOverlayDualAnalogTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1169 · method

```
_GetOverlayDualAnalogTransform(ulong ulOverlay, EDualAnalogWhich eWhich, ref HmdVector2_t pvCenter, ref float pfRadius)
```

Явное объявление · строки 1169–1169

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-863"></a>

## _SetOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1174 · method

```
_SetOverlayTexture(ulong ulOverlayHandle, ref Texture_t pTexture)
```

Явное объявление · строки 1174–1174

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-864"></a>

## _ClearOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1179 · method

```
_ClearOverlayTexture(ulong ulOverlayHandle)
```

Явное объявление · строки 1179–1179

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-865"></a>

## _SetOverlayRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1184 · method

```
_SetOverlayRaw(ulong ulOverlayHandle, IntPtr pvBuffer, uint unWidth, uint unHeight, uint unDepth)
```

Явное объявление · строки 1184–1184

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-866"></a>

## _SetOverlayFromFile

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1189 · method

```
_SetOverlayFromFile(ulong ulOverlayHandle, string pchFilePath)
```

Явное объявление · строки 1189–1189

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-867"></a>

## _GetOverlayTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1194 · method

```
_GetOverlayTexture(ulong ulOverlayHandle, ref IntPtr pNativeTextureHandle, IntPtr pNativeTextureRef, ref uint pWidth, ref uint pHeight, ref uint pNativeFormat, ref ETextureType pAPIType, ref EColorSpace pColorSpace, ref VRTextureBounds_t pTextureBounds)
```

Явное объявление · строки 1194–1194

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-868"></a>

## _ReleaseNativeOverlayHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1199 · method

```
_ReleaseNativeOverlayHandle(ulong ulOverlayHandle, IntPtr pNativeTextureHandle)
```

Явное объявление · строки 1199–1199

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-869"></a>

## _GetOverlayTextureSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1204 · method

```
_GetOverlayTextureSize(ulong ulOverlayHandle, ref uint pWidth, ref uint pHeight)
```

Явное объявление · строки 1204–1204

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-870"></a>

## _CreateDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1209 · method

```
_CreateDashboardOverlay(string pchOverlayKey, string pchOverlayFriendlyName, ref ulong pMainHandle, ref ulong pThumbnailHandle)
```

Явное объявление · строки 1209–1209

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-871"></a>

## _IsDashboardVisible

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1214 · method

```
_IsDashboardVisible()
```

Явное объявление · строки 1214–1214

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-872"></a>

## _IsActiveDashboardOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1219 · method

```
_IsActiveDashboardOverlay(ulong ulOverlayHandle)
```

Явное объявление · строки 1219–1219

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-873"></a>

## _SetDashboardOverlaySceneProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1224 · method

```
_SetDashboardOverlaySceneProcess(ulong ulOverlayHandle, uint unProcessId)
```

Явное объявление · строки 1224–1224

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-874"></a>

## _GetDashboardOverlaySceneProcess

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1229 · method

```
_GetDashboardOverlaySceneProcess(ulong ulOverlayHandle, ref uint punProcessId)
```

Явное объявление · строки 1229–1229

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-875"></a>

## _ShowDashboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1234 · method

```
_ShowDashboard(string pchOverlayToShow)
```

Явное объявление · строки 1234–1234

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-876"></a>

## _GetPrimaryDashboardDevice

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1239 · method

```
_GetPrimaryDashboardDevice()
```

Явное объявление · строки 1239–1239

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-877"></a>

## _ShowKeyboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1244 · method

```
_ShowKeyboard(int eInputMode, int eLineInputMode, string pchDescription, uint unCharMax, string pchExistingText, bool bUseMinimalMode, ulong uUserValue)
```

Явное объявление · строки 1244–1244

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-878"></a>

## _ShowKeyboardForOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1249 · method

```
_ShowKeyboardForOverlay(ulong ulOverlayHandle, int eInputMode, int eLineInputMode, string pchDescription, uint unCharMax, string pchExistingText, bool bUseMinimalMode, ulong uUserValue)
```

Явное объявление · строки 1249–1249

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-879"></a>

## _GetKeyboardText

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1254 · method

```
_GetKeyboardText(System.Text.StringBuilder pchText, uint cchText)
```

Явное объявление · строки 1254–1254

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-880"></a>

## _HideKeyboard

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1259 · method

```
_HideKeyboard()
```

Явное объявление · строки 1259–1259

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-881"></a>

## _SetKeyboardTransformAbsolute

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1264 · method

```
_SetKeyboardTransformAbsolute(ETrackingUniverseOrigin eTrackingOrigin, ref HmdMatrix34_t pmatTrackingOriginToKeyboardTransform)
```

Явное объявление · строки 1264–1264

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-882"></a>

## _SetKeyboardPositionForOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1269 · method

```
_SetKeyboardPositionForOverlay(ulong ulOverlayHandle, HmdRect2_t avoidRect)
```

Явное объявление · строки 1269–1269

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-883"></a>

## _SetOverlayIntersectionMask

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1274 · method

```
_SetOverlayIntersectionMask(ulong ulOverlayHandle, ref VROverlayIntersectionMaskPrimitive_t pMaskPrimitives, uint unNumMaskPrimitives, uint unPrimitiveSize)
```

Явное объявление · строки 1274–1274

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-884"></a>

## _GetOverlayFlags

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1279 · method

```
_GetOverlayFlags(ulong ulOverlayHandle, ref uint pFlags)
```

Явное объявление · строки 1279–1279

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-885"></a>

## _ShowMessageOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1284 · method

```
_ShowMessageOverlay(string pchText, string pchCaption, string pchButton0Text, string pchButton1Text, string pchButton2Text, string pchButton3Text)
```

Явное объявление · строки 1284–1284

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-886"></a>

## _CloseMessageOverlay

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1289 · method

```
_CloseMessageOverlay()
```

Явное объявление · строки 1289–1289

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-887"></a>

## _LoadRenderModel_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1299 · method

```
_LoadRenderModel_Async(string pchRenderModelName, ref IntPtr ppRenderModel)
```

Явное объявление · строки 1299–1299

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-888"></a>

## _FreeRenderModel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1304 · method

```
_FreeRenderModel(IntPtr pRenderModel)
```

Явное объявление · строки 1304–1304

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-889"></a>

## _LoadTexture_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1309 · method

```
_LoadTexture_Async(int textureId, ref IntPtr ppTexture)
```

Явное объявление · строки 1309–1309

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-890"></a>

## _FreeTexture

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1314 · method

```
_FreeTexture(IntPtr pTexture)
```

Явное объявление · строки 1314–1314

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-891"></a>

## _LoadTextureD3D11_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1319 · method

```
_LoadTextureD3D11_Async(int textureId, IntPtr pD3D11Device, ref IntPtr ppD3D11Texture2D)
```

Явное объявление · строки 1319–1319

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-892"></a>

## _LoadIntoTextureD3D11_Async

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1324 · method

```
_LoadIntoTextureD3D11_Async(int textureId, IntPtr pDstTexture)
```

Явное объявление · строки 1324–1324

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-893"></a>

## _FreeTextureD3D11

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1329 · method

```
_FreeTextureD3D11(IntPtr pD3D11Texture2D)
```

Явное объявление · строки 1329–1329

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-894"></a>

## _GetRenderModelName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1334 · method

```
_GetRenderModelName(uint unRenderModelIndex, System.Text.StringBuilder pchRenderModelName, uint unRenderModelNameLen)
```

Явное объявление · строки 1334–1334

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-895"></a>

## _GetRenderModelCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1339 · method

```
_GetRenderModelCount()
```

Явное объявление · строки 1339–1339

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-896"></a>

## _GetComponentCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1344 · method

```
_GetComponentCount(string pchRenderModelName)
```

Явное объявление · строки 1344–1344

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-897"></a>

## _GetComponentName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1349 · method

```
_GetComponentName(string pchRenderModelName, uint unComponentIndex, System.Text.StringBuilder pchComponentName, uint unComponentNameLen)
```

Явное объявление · строки 1349–1349

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-898"></a>

## _GetComponentButtonMask

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1354 · method

```
_GetComponentButtonMask(string pchRenderModelName, string pchComponentName)
```

Явное объявление · строки 1354–1354

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-899"></a>

## _GetComponentRenderModelName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1359 · method

```
_GetComponentRenderModelName(string pchRenderModelName, string pchComponentName, System.Text.StringBuilder pchComponentRenderModelName, uint unComponentRenderModelNameLen)
```

Явное объявление · строки 1359–1359

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-900"></a>

## _GetComponentStateForDevicePath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1364 · method

```
_GetComponentStateForDevicePath(string pchRenderModelName, string pchComponentName, ulong devicePath, ref RenderModel_ControllerMode_State_t pState, ref RenderModel_ComponentState_t pComponentState)
```

Явное объявление · строки 1364–1364

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-901"></a>

## _GetComponentState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1369 · method

```
_GetComponentState(string pchRenderModelName, string pchComponentName, ref VRControllerState_t pControllerState, ref RenderModel_ControllerMode_State_t pState, ref RenderModel_ComponentState_t pComponentState)
```

Явное объявление · строки 1369–1369

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-902"></a>

## _RenderModelHasComponent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1374 · method

```
_RenderModelHasComponent(string pchRenderModelName, string pchComponentName)
```

Явное объявление · строки 1374–1374

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-903"></a>

## _GetRenderModelThumbnailURL

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1379 · method

```
_GetRenderModelThumbnailURL(string pchRenderModelName, System.Text.StringBuilder pchThumbnailURL, uint unThumbnailURLLen, ref EVRRenderModelError peError)
```

Явное объявление · строки 1379–1379

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-904"></a>

## _GetRenderModelOriginalPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1384 · method

```
_GetRenderModelOriginalPath(string pchRenderModelName, System.Text.StringBuilder pchOriginalPath, uint unOriginalPathLen, ref EVRRenderModelError peError)
```

Явное объявление · строки 1384–1384

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-905"></a>

## _GetRenderModelErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1389 · method

```
_GetRenderModelErrorNameFromEnum(EVRRenderModelError error)
```

Явное объявление · строки 1389–1389

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-906"></a>

## _CreateNotification

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1399 · method

```
_CreateNotification(ulong ulOverlayHandle, ulong ulUserValue, EVRNotificationType type, string pchText, EVRNotificationStyle style, ref NotificationBitmap_t pImage, ref uint pNotificationId)
```

Явное объявление · строки 1399–1399

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-907"></a>

## _RemoveNotification

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1404 · method

```
_RemoveNotification(uint notificationId)
```

Явное объявление · строки 1404–1404

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-908"></a>

## _GetSettingsErrorNameFromEnum

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1414 · method

```
_GetSettingsErrorNameFromEnum(EVRSettingsError eError)
```

Явное объявление · строки 1414–1414

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-909"></a>

## _Sync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1419 · method

```
_Sync(bool bForce, ref EVRSettingsError peError)
```

Явное объявление · строки 1419–1419

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-910"></a>

## _SetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1424 · method

```
_SetBool(string pchSection, string pchSettingsKey, bool bValue, ref EVRSettingsError peError)
```

Явное объявление · строки 1424–1424

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-911"></a>

## _SetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1429 · method

```
_SetInt32(string pchSection, string pchSettingsKey, int nValue, ref EVRSettingsError peError)
```

Явное объявление · строки 1429–1429

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-912"></a>

## _SetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1434 · method

```
_SetFloat(string pchSection, string pchSettingsKey, float flValue, ref EVRSettingsError peError)
```

Явное объявление · строки 1434–1434

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-913"></a>

## _SetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1439 · method

```
_SetString(string pchSection, string pchSettingsKey, string pchValue, ref EVRSettingsError peError)
```

Явное объявление · строки 1439–1439

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-914"></a>

## _GetBool

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1444 · method

```
_GetBool(string pchSection, string pchSettingsKey, ref EVRSettingsError peError)
```

Явное объявление · строки 1444–1444

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-915"></a>

## _GetInt32

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1449 · method

```
_GetInt32(string pchSection, string pchSettingsKey, ref EVRSettingsError peError)
```

Явное объявление · строки 1449–1449

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-916"></a>

## _GetFloat

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1454 · method

```
_GetFloat(string pchSection, string pchSettingsKey, ref EVRSettingsError peError)
```

Явное объявление · строки 1454–1454

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-917"></a>

## _GetString

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1459 · method

```
_GetString(string pchSection, string pchSettingsKey, System.Text.StringBuilder pchValue, uint unValueLen, ref EVRSettingsError peError)
```

Явное объявление · строки 1459–1459

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-918"></a>

## _RemoveSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1464 · method

```
_RemoveSection(string pchSection, ref EVRSettingsError peError)
```

Явное объявление · строки 1464–1464

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-919"></a>

## _RemoveKeyInSection

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1469 · method

```
_RemoveKeyInSection(string pchSection, string pchSettingsKey, ref EVRSettingsError peError)
```

Явное объявление · строки 1469–1469

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-920"></a>

## _RequestScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1479 · method

```
_RequestScreenshot(ref uint pOutScreenshotHandle, EVRScreenshotType type, string pchPreviewFilename, string pchVRFilename)
```

Явное объявление · строки 1479–1479

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-921"></a>

## _HookScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1484 · method

```
_HookScreenshot([In, Out] EVRScreenshotType[] pSupportedTypes, int numTypes)
```

Явное объявление · строки 1484–1484

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-922"></a>

## _GetScreenshotPropertyType

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1489 · method

```
_GetScreenshotPropertyType(uint screenshotHandle, ref EVRScreenshotError pError)
```

Явное объявление · строки 1489–1489

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-923"></a>

## _GetScreenshotPropertyFilename

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1494 · method

```
_GetScreenshotPropertyFilename(uint screenshotHandle, EVRScreenshotPropertyFilenames filenameType, System.Text.StringBuilder pchFilename, uint cchFilename, ref EVRScreenshotError pError)
```

Явное объявление · строки 1494–1494

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-924"></a>

## _UpdateScreenshotProgress

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1499 · method

```
_UpdateScreenshotProgress(uint screenshotHandle, float flProgress)
```

Явное объявление · строки 1499–1499

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-925"></a>

## _TakeStereoScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1504 · method

```
_TakeStereoScreenshot(ref uint pOutScreenshotHandle, string pchPreviewFilename, string pchVRFilename)
```

Явное объявление · строки 1504–1504

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-926"></a>

## _SubmitScreenshot

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1509 · method

```
_SubmitScreenshot(uint screenshotHandle, EVRScreenshotType type, string pchSourcePreviewFilename, string pchSourceVRFilename)
```

Явное объявление · строки 1509–1509

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-927"></a>

## _LoadSharedResource

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1519 · method

```
_LoadSharedResource(string pchResourceName, string pchBuffer, uint unBufferLen)
```

Явное объявление · строки 1519–1519

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-928"></a>

## _GetResourceFullPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1524 · method

```
_GetResourceFullPath(string pchResourceName, string pchResourceTypeDirectory, System.Text.StringBuilder pchPathBuffer, uint unBufferLen)
```

Явное объявление · строки 1524–1524

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-929"></a>

## _GetDriverCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1534 · method

```
_GetDriverCount()
```

Явное объявление · строки 1534–1534

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-930"></a>

## _GetDriverName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1539 · method

```
_GetDriverName(uint nDriver, System.Text.StringBuilder pchValue, uint unBufferSize)
```

Явное объявление · строки 1539–1539

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-931"></a>

## _GetDriverHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1544 · method

```
_GetDriverHandle(string pchDriverName)
```

Явное объявление · строки 1544–1544

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-932"></a>

## _IsEnabled

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1549 · method

```
_IsEnabled(uint nDriver)
```

Явное объявление · строки 1549–1549

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-933"></a>

## _SetActionManifestPath

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1559 · method

```
_SetActionManifestPath(string pchActionManifestPath)
```

Явное объявление · строки 1559–1559

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-934"></a>

## _GetActionSetHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1564 · method

```
_GetActionSetHandle(string pchActionSetName, ref ulong pHandle)
```

Явное объявление · строки 1564–1564

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-935"></a>

## _GetActionHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1569 · method

```
_GetActionHandle(string pchActionName, ref ulong pHandle)
```

Явное объявление · строки 1569–1569

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-936"></a>

## _GetInputSourceHandle

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1574 · method

```
_GetInputSourceHandle(string pchInputSourcePath, ref ulong pHandle)
```

Явное объявление · строки 1574–1574

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-937"></a>

## _UpdateActionState

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1579 · method

```
_UpdateActionState([In, Out] VRActiveActionSet_t[] pSets, uint unSizeOfVRSelectedActionSet_t, uint unSetCount)
```

Явное объявление · строки 1579–1579

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-938"></a>

## _GetDigitalActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1584 · method

```
_GetDigitalActionData(ulong action, ref InputDigitalActionData_t pActionData, uint unActionDataSize, ulong ulRestrictToDevice)
```

Явное объявление · строки 1584–1584

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-939"></a>

## _GetAnalogActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1589 · method

```
_GetAnalogActionData(ulong action, ref InputAnalogActionData_t pActionData, uint unActionDataSize, ulong ulRestrictToDevice)
```

Явное объявление · строки 1589–1589

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-940"></a>

## _GetPoseActionDataRelativeToNow

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1594 · method

```
_GetPoseActionDataRelativeToNow(ulong action, ETrackingUniverseOrigin eOrigin, float fPredictedSecondsFromNow, ref InputPoseActionData_t pActionData, uint unActionDataSize, ulong ulRestrictToDevice)
```

Явное объявление · строки 1594–1594

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-941"></a>

## _GetPoseActionDataForNextFrame

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1599 · method

```
_GetPoseActionDataForNextFrame(ulong action, ETrackingUniverseOrigin eOrigin, ref InputPoseActionData_t pActionData, uint unActionDataSize, ulong ulRestrictToDevice)
```

Явное объявление · строки 1599–1599

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-942"></a>

## _GetSkeletalActionData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1604 · method

```
_GetSkeletalActionData(ulong action, ref InputSkeletalActionData_t pActionData, uint unActionDataSize)
```

Явное объявление · строки 1604–1604

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-943"></a>

## _GetBoneCount

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1609 · method

```
_GetBoneCount(ulong action, ref uint pBoneCount)
```

Явное объявление · строки 1609–1609

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-944"></a>

## _GetBoneHierarchy

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1614 · method

```
_GetBoneHierarchy(ulong action, [In, Out] int[] pParentIndices, uint unIndexArayCount)
```

Явное объявление · строки 1614–1614

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-945"></a>

## _GetBoneName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1619 · method

```
_GetBoneName(ulong action, int nBoneIndex, System.Text.StringBuilder pchBoneName, uint unNameBufferSize)
```

Явное объявление · строки 1619–1619

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-946"></a>

## _GetSkeletalReferenceTransforms

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1624 · method

```
_GetSkeletalReferenceTransforms(ulong action, EVRSkeletalTransformSpace eTransformSpace, EVRSkeletalReferencePose eReferencePose, [In, Out] VRBoneTransform_t[] pTransformArray, uint unTransformArrayCount)
```

Явное объявление · строки 1624–1624

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-947"></a>

## _GetSkeletalTrackingLevel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1629 · method

```
_GetSkeletalTrackingLevel(ulong action, ref EVRSkeletalTrackingLevel pSkeletalTrackingLevel)
```

Явное объявление · строки 1629–1629

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-948"></a>

## _GetSkeletalBoneData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1634 · method

```
_GetSkeletalBoneData(ulong action, EVRSkeletalTransformSpace eTransformSpace, EVRSkeletalMotionRange eMotionRange, [In, Out] VRBoneTransform_t[] pTransformArray, uint unTransformArrayCount)
```

Явное объявление · строки 1634–1634

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-949"></a>

## _GetSkeletalSummaryData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1639 · method

```
_GetSkeletalSummaryData(ulong action, EVRSummaryType eSummaryType, ref VRSkeletalSummaryData_t pSkeletalSummaryData)
```

Явное объявление · строки 1639–1639

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-950"></a>

## _GetSkeletalBoneDataCompressed

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1644 · method

```
_GetSkeletalBoneDataCompressed(ulong action, EVRSkeletalMotionRange eMotionRange, IntPtr pvCompressedData, uint unCompressedSize, ref uint punRequiredCompressedSize)
```

Явное объявление · строки 1644–1644

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-951"></a>

## _DecompressSkeletalBoneData

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1649 · method

```
_DecompressSkeletalBoneData(IntPtr pvCompressedBuffer, uint unCompressedBufferSize, EVRSkeletalTransformSpace eTransformSpace, [In, Out] VRBoneTransform_t[] pTransformArray, uint unTransformArrayCount)
```

Явное объявление · строки 1649–1649

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-952"></a>

## _TriggerHapticVibrationAction

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1654 · method

```
_TriggerHapticVibrationAction(ulong action, float fStartSecondsFromNow, float fDurationSeconds, float fFrequency, float fAmplitude, ulong ulRestrictToDevice)
```

Явное объявление · строки 1654–1654

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-953"></a>

## _GetActionOrigins

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1659 · method

```
_GetActionOrigins(ulong actionSetHandle, ulong digitalActionHandle, [In, Out] ulong[] originsOut, uint originOutCount)
```

Явное объявление · строки 1659–1659

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-954"></a>

## _GetOriginLocalizedName

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1664 · method

```
_GetOriginLocalizedName(ulong origin, System.Text.StringBuilder pchNameArray, uint unNameArraySize, int unStringSectionsToInclude)
```

Явное объявление · строки 1664–1664

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-955"></a>

## _GetOriginTrackedDeviceInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1669 · method

```
_GetOriginTrackedDeviceInfo(ulong origin, ref InputOriginInfo_t pOriginInfo, uint unOriginInfoSize)
```

Явное объявление · строки 1669–1669

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-956"></a>

## _GetActionBindingInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1674 · method

```
_GetActionBindingInfo(ulong action, ref InputBindingInfo_t pOriginInfo, uint unBindingInfoSize, uint unBindingInfoCount, ref uint punReturnedBindingInfoCount)
```

Явное объявление · строки 1674–1674

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-957"></a>

## _ShowActionOrigins

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1679 · method

```
_ShowActionOrigins(ulong actionSetHandle, ulong ulActionHandle)
```

Явное объявление · строки 1679–1679

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-958"></a>

## _ShowBindingsForActionSet

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1684 · method

```
_ShowBindingsForActionSet([In, Out] VRActiveActionSet_t[] pSets, uint unSizeOfVRSelectedActionSet_t, uint unSetCount, ulong originToHighlight)
```

Явное объявление · строки 1684–1684

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-959"></a>

## _IsUsingLegacyInput

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1689 · method

```
_IsUsingLegacyInput()
```

Явное объявление · строки 1689–1689

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-960"></a>

## _Open

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1699 · method

```
_Open(string pchPath, EIOBufferMode mode, uint unElementSize, uint unElements, ref ulong pulBuffer)
```

Явное объявление · строки 1699–1699

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-961"></a>

## _Close

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1704 · method

```
_Close(ulong ulBuffer)
```

Явное объявление · строки 1704–1704

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-962"></a>

## _Read

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1709 · method

```
_Read(ulong ulBuffer, IntPtr pDst, uint unBytes, ref uint punRead)
```

Явное объявление · строки 1709–1709

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-963"></a>

## _Write

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1714 · method

```
_Write(ulong ulBuffer, IntPtr pSrc, uint unBytes)
```

Явное объявление · строки 1714–1714

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-964"></a>

## _PropertyContainer

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1719 · method

```
_PropertyContainer(ulong ulBuffer)
```

Явное объявление · строки 1719–1719

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-965"></a>

## _HasReaders

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1724 · method

```
_HasReaders(ulong ulBuffer)
```

Явное объявление · строки 1724–1724

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-966"></a>

## _CreateSpatialAnchorFromDescriptor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1734 · method

```
_CreateSpatialAnchorFromDescriptor(string pchDescriptor, ref uint pHandleOut)
```

Явное объявление · строки 1734–1734

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-967"></a>

## _CreateSpatialAnchorFromPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1739 · method

```
_CreateSpatialAnchorFromPose(uint unDeviceIndex, ETrackingUniverseOrigin eOrigin, ref SpatialAnchorPose_t pPose, ref uint pHandleOut)
```

Явное объявление · строки 1739–1739

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-968"></a>

## _GetSpatialAnchorPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1744 · method

```
_GetSpatialAnchorPose(uint unHandle, ETrackingUniverseOrigin eOrigin, ref SpatialAnchorPose_t pPoseOut)
```

Явное объявление · строки 1744–1744

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-969"></a>

## _GetSpatialAnchorDescriptor

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1749 · method

```
_GetSpatialAnchorDescriptor(uint unHandle, System.Text.StringBuilder pchDescriptorOut, ref uint punDescriptorBufferLenInOut)
```

Явное объявление · строки 1749–1749

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-970"></a>

## _EmitVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1759 · method

```
_EmitVrProfilerEvent(string pchMessage)
```

Явное объявление · строки 1759–1759

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-971"></a>

## _BeginVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1764 · method

```
_BeginVrProfilerEvent(ref ulong pHandleOut)
```

Явное объявление · строки 1764–1764

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-972"></a>

## _FinishVrProfilerEvent

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1769 · method

```
_FinishVrProfilerEvent(ulong hHandle, string pchMessage)
```

Явное объявление · строки 1769–1769

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-973"></a>

## _DriverDebugRequest

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1774 · method

```
_DriverDebugRequest(uint unDeviceIndex, string pchRequest, System.Text.StringBuilder pchResponseBuffer, uint unResponseBufferSize)
```

Явное объявление · строки 1774–1774

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-974"></a>

## CVRSystem

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1784 · method

```
CVRSystem(IntPtr pInterface)
```

Границы Ctags · строки 1784–1787

```
1786 Записывает в FnTable значение (IVRSystem)Marshal.PtrToStructure(pInterface, typeof(IVRSystem))
```

<a id="sym-975"></a>

## GetRecommendedRenderTargetSize

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1788 · method

```
GetRecommendedRenderTargetSize(ref uint pnWidth,ref uint pnHeight)
```

AST · строки 1788–1793

```
1790 Записывает в pnWidth значение 0
1791 Записывает в pnHeight значение 0
1792 Вызывает FnTable.GetRecommendedRenderTargetSize(ref pnWidth,ref pnHeight)
```

<a id="sym-976"></a>

## GetProjectionMatrix

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1794 · method

```
GetProjectionMatrix(EVREye eEye,float fNearZ,float fFarZ)
```

AST · строки 1794–1798

```
1796 Объявляет — HmdMatrix44_t result = FnTable.GetProjectionMatrix(eEye,fNearZ,fFarZ);
1797 Возвращает result
```

<a id="sym-977"></a>

## GetProjectionRaw

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1799 · method

```
GetProjectionRaw(EVREye eEye,ref float pfLeft,ref float pfRight,ref float pfTop,ref float pfBottom)
```

AST · строки 1799–1806

```
1801 Записывает в pfLeft значение 0
1802 Записывает в pfRight значение 0
1803 Записывает в pfTop значение 0
1804 Записывает в pfBottom значение 0
1805 Вызывает FnTable.GetProjectionRaw(eEye,ref pfLeft,ref pfRight,ref pfTop,ref pfBottom)
```

<a id="sym-978"></a>

## ComputeDistortion

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1807 · method

```
ComputeDistortion(EVREye eEye,float fU,float fV,ref DistortionCoordinates_t pDistortionCoordinates)
```

AST · строки 1807–1811

```
1809 Объявляет — bool result = FnTable.ComputeDistortion(eEye,fU,fV,ref pDistortionCoordinates);
1810 Возвращает result
```

<a id="sym-979"></a>

## GetEyeToHeadTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1812 · method

```
GetEyeToHeadTransform(EVREye eEye)
```

AST · строки 1812–1816

```
1814 Объявляет — HmdMatrix34_t result = FnTable.GetEyeToHeadTransform(eEye);
1815 Возвращает result
```

<a id="sym-980"></a>

## GetTimeSinceLastVsync

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1817 · method

```
GetTimeSinceLastVsync(ref float pfSecondsSinceLastVsync,ref ulong pulFrameCounter)
```

AST · строки 1817–1823

```
1819 Записывает в pfSecondsSinceLastVsync значение 0
1820 Записывает в pulFrameCounter значение 0
1821 Объявляет — bool result = FnTable.GetTimeSinceLastVsync(ref pfSecondsSinceLastVsync,ref pulFrameCounter);
1822 Возвращает result
```

<a id="sym-981"></a>

## GetD3D9AdapterIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1824 · method

```
GetD3D9AdapterIndex()
```

AST · строки 1824–1828

```
1826 Объявляет — int result = FnTable.GetD3D9AdapterIndex();
1827 Возвращает result
```

<a id="sym-982"></a>

## GetDXGIOutputInfo

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1829 · method

```
GetDXGIOutputInfo(ref int pnAdapterIndex)
```

AST · строки 1829–1833

```
1831 Записывает в pnAdapterIndex значение 0
1832 Вызывает FnTable.GetDXGIOutputInfo(ref pnAdapterIndex)
```

<a id="sym-983"></a>

## GetOutputDevice

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1834 · method

```
GetOutputDevice(ref ulong pnDevice,ETextureType textureType,IntPtr pInstance)
```

AST · строки 1834–1838

```
1836 Записывает в pnDevice значение 0
1837 Вызывает FnTable.GetOutputDevice(ref pnDevice,textureType,pInstance)
```

<a id="sym-984"></a>

## IsDisplayOnDesktop

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1839 · method

```
IsDisplayOnDesktop()
```

AST · строки 1839–1843

```
1841 Объявляет — bool result = FnTable.IsDisplayOnDesktop();
1842 Возвращает result
```

<a id="sym-985"></a>

## SetDisplayVisibility

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1844 · method

```
SetDisplayVisibility(bool bIsVisibleOnDesktop)
```

AST · строки 1844–1848

```
1846 Объявляет — bool result = FnTable.SetDisplayVisibility(bIsVisibleOnDesktop);
1847 Возвращает result
```

<a id="sym-986"></a>

## GetDeviceToAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1849 · method

```
GetDeviceToAbsoluteTrackingPose(ETrackingUniverseOrigin eOrigin,float fPredictedSecondsToPhotonsFromNow,TrackedDevicePose_t [] pTrackedDevicePoseArray)
```

AST · строки 1849–1852

```
1851 Вызывает FnTable.GetDeviceToAbsoluteTrackingPose(eOrigin,fPredictedSecondsToPhotonsFromNow,pTrackedDevicePoseArray,(uint) pTrackedDevicePoseArray.Length)
```

<a id="sym-987"></a>

## ResetSeatedZeroPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1853 · method

```
ResetSeatedZeroPose()
```

AST · строки 1853–1856

```
1855 Вызывает FnTable.ResetSeatedZeroPose()
```

<a id="sym-988"></a>

## GetSeatedZeroPoseToStandingAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1857 · method

```
GetSeatedZeroPoseToStandingAbsoluteTrackingPose()
```

AST · строки 1857–1861

```
1859 Объявляет — HmdMatrix34_t result = FnTable.GetSeatedZeroPoseToStandingAbsoluteTrackingPose();
1860 Возвращает result
```

<a id="sym-989"></a>

## GetRawZeroPoseToStandingAbsoluteTrackingPose

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1862 · method

```
GetRawZeroPoseToStandingAbsoluteTrackingPose()
```

AST · строки 1862–1866

```
1864 Объявляет — HmdMatrix34_t result = FnTable.GetRawZeroPoseToStandingAbsoluteTrackingPose();
1865 Возвращает result
```

<a id="sym-990"></a>

## GetSortedTrackedDeviceIndicesOfClass

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1867 · method

```
GetSortedTrackedDeviceIndicesOfClass(ETrackedDeviceClass eTrackedDeviceClass,uint [] punTrackedDeviceIndexArray,uint unRelativeToTrackedDeviceIndex)
```

AST · строки 1867–1871

```
1869 Объявляет — uint result = FnTable.GetSortedTrackedDeviceIndicesOfClass(eTrackedDeviceClass,punTrackedDeviceIndexArray,(uint) punTrackedDeviceIndexArray.Length,unRelativeToTrackedDeviceIndex);
1870 Возвращает result
```

<a id="sym-991"></a>

## GetTrackedDeviceActivityLevel

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1872 · method

```
GetTrackedDeviceActivityLevel(uint unDeviceId)
```

AST · строки 1872–1876

```
1874 Объявляет — EDeviceActivityLevel result = FnTable.GetTrackedDeviceActivityLevel(unDeviceId);
1875 Возвращает result
```

<a id="sym-992"></a>

## ApplyTransform

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1877 · method

```
ApplyTransform(ref TrackedDevicePose_t pOutputPose,ref TrackedDevicePose_t pTrackedDevicePose,ref HmdMatrix34_t pTransform)
```

AST · строки 1877–1880

```
1879 Вызывает FnTable.ApplyTransform(ref pOutputPose,ref pTrackedDevicePose,ref pTransform)
```

<a id="sym-993"></a>

## GetTrackedDeviceIndexForControllerRole

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1881 · method

```
GetTrackedDeviceIndexForControllerRole(ETrackedControllerRole unDeviceType)
```

AST · строки 1881–1885

```
1883 Объявляет — uint result = FnTable.GetTrackedDeviceIndexForControllerRole(unDeviceType);
1884 Возвращает result
```

<a id="sym-994"></a>

## GetControllerRoleForTrackedDeviceIndex

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1886 · method

```
GetControllerRoleForTrackedDeviceIndex(uint unDeviceIndex)
```

AST · строки 1886–1890

```
1888 Объявляет — ETrackedControllerRole result = FnTable.GetControllerRoleForTrackedDeviceIndex(unDeviceIndex);
1889 Возвращает result
```

<a id="sym-995"></a>

## GetTrackedDeviceClass

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1891 · method

```
GetTrackedDeviceClass(uint unDeviceIndex)
```

AST · строки 1891–1895

```
1893 Объявляет — ETrackedDeviceClass result = FnTable.GetTrackedDeviceClass(unDeviceIndex);
1894 Возвращает result
```

<a id="sym-996"></a>

## IsTrackedDeviceConnected

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1896 · method

```
IsTrackedDeviceConnected(uint unDeviceIndex)
```

AST · строки 1896–1900

```
1898 Объявляет — bool result = FnTable.IsTrackedDeviceConnected(unDeviceIndex);
1899 Возвращает result
```

<a id="sym-997"></a>

## GetBoolTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1901 · method

```
GetBoolTrackedDeviceProperty(uint unDeviceIndex,ETrackedDeviceProperty prop,ref ETrackedPropertyError pError)
```

AST · строки 1901–1905

```
1903 Объявляет — bool result = FnTable.GetBoolTrackedDeviceProperty(unDeviceIndex,prop,ref pError);
1904 Возвращает result
```

<a id="sym-998"></a>

## GetFloatTrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1906 · method

```
GetFloatTrackedDeviceProperty(uint unDeviceIndex,ETrackedDeviceProperty prop,ref ETrackedPropertyError pError)
```

AST · строки 1906–1910

```
1908 Объявляет — float result = FnTable.GetFloatTrackedDeviceProperty(unDeviceIndex,prop,ref pError);
1909 Возвращает result
```

<a id="sym-999"></a>

## GetInt32TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1911 · method

```
GetInt32TrackedDeviceProperty(uint unDeviceIndex,ETrackedDeviceProperty prop,ref ETrackedPropertyError pError)
```

AST · строки 1911–1915

```
1913 Объявляет — int result = FnTable.GetInt32TrackedDeviceProperty(unDeviceIndex,prop,ref pError);
1914 Возвращает result
```

<a id="sym-1000"></a>

## GetUint64TrackedDeviceProperty

Plugins/Experimental/LiveLinkOpenVR/Source/ThirdParty/OpenVR/OpenVRv1_5_17/headers/openvr_api.cs, строка 1916 · method

```
GetUint64TrackedDeviceProperty(uint unDeviceIndex,ETrackedDeviceProperty prop,ref ETrackedPropertyError pError)
```

AST · строки 1916–1920

```
1918 Объявляет — ulong result = FnTable.GetUint64TrackedDeviceProperty(unDeviceIndex,prop,ref pError);
1919 Возвращает result
```

