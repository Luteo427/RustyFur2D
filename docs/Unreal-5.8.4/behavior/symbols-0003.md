# Записи 2001–3000

[По модулям](README.md) · [Предыдущий том](symbols-0002.md) · [Следующий том](symbols-0004.md)

<a id="sym-2001"></a>

## SocketSubsystemSteamIP

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/SocketSubsystemSteamIP.Build.cs, строка 9 · method

```
SocketSubsystemSteamIP(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Вызывает PrivateDefinitions.Add("SOCKETSUBSYSTEMSTEAMIP_MODULE=1")
12 Записывает в Type значение ModuleType.CPlusPlus
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "NetCore", "Sockets", "OnlineSubsystemUtils" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreOnline", "SteamShared", "CoreUObject" } )
33 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Steamworks")
```

<a id="sym-2002"></a>

## EOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/EOSVoiceChat.Build.cs, строка 32 · method

```
EOSVoiceChat(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 32–73

```
34 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
36 Если DisableInMonolithic
38   Объявляет — bool bIsMonolithic = Target.LinkType == TargetLinkType.Monolithic;
39   Объявляет — bool bIsUniqueBuildEnv = Target.BuildEnvironment == TargetBuildEnvironment.Unique;
40   Если bIsMonolithic || bIsUniqueBuildEnv
42     Вызывает PublicDefinitions.Add("WITH_EOSVOICECHAT=0")
46 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Json", "VoiceChat" } )
54 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "EOSShared", "EOSSDK" } )
64 Если Target.Platform == UnrealTargetPlatform.IOS
66   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore" } )
```

<a id="sym-2003"></a>

## VoiceChat

Plugins/Online/VoiceChat/VoiceChat/Source/VoiceChat.Build.cs, строка 9 · method

```
VoiceChat(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–21

```
11 Записывает в CppCompileWarningSettings.ModuleIncludePathWarningLevel значение WarningLevel.Off
13 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Public"))
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
```

<a id="sym-2004"></a>

## WebAuth

Plugins/Online/WebAuth/Source/WebAuth.Build.cs, строка 8 · method

```
WebAuth(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Записывает в bRequiresPlatformSDK значение true
12 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
14 Записывает в bRequiresPlatformSDK значение true
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
22 Вызывает PublicDefinitions.Add("WITH_WEBAUTH=1")
24 Если Target.Platform == UnrealTargetPlatform.IOS
26   Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
27   Вызывает PublicFrameworks.Add("AuthenticationServices")
30 Если Target.Platform == UnrealTargetPlatform.Android
32   Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
33   Вызывает PrivateDependencyModuleNames.Add("Launch")
35   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
36   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "WebAuth_UPL.xml"))
```

<a id="sym-2005"></a>

## PCG

Plugins/PCG/Source/PCG/PCG.Build.cs, строка 7 · method

```
PCG(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "Core", "CoreUObject", "DeveloperSettings", "Engine", "Foliage", "GeometryAlgorithms", "GeometryCore", "GeometryFramework", "Landscape", "PhysicsCore", "Projects", "RenderCore", "RHI", })
29 Вызывает SetupModulePhysicsSupport(Target)
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PCGCompute", "Renderer", "Voronoi", "Json" })
40 Если Target.bBuildEditor == true
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "Settings", "SourceControl", "InteractiveToolsFramework", "DataHierarchyEditor" })
```

<a id="sym-2006"></a>

## PCGCompute

Plugins/PCG/Source/PCGCompute/PCGCompute.Build.cs, строка 9 · method

```
PCGCompute(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Projects", "RHI", "RenderCore", "Renderer", })
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", })
30 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(GetModuleDirectory("Renderer"), "Private"), })
```

<a id="sym-2007"></a>

## PCGEditor

Plugins/PCG/Source/PCGEditor/PCGEditor.Build.cs, строка 7 · method

```
PCGEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–89

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "Engine", "CoreUObject", "PlacementMode", "PCG", "StructUtilsEditor", "DataHierarchyEditor" })
24 Если Target.WithAutomationTests
26   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "LevelEditor" })
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "AppFramework", "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "BlueprintGraph", "ClassViewer", "ComponentVisualizers", "ContentBrowser", "ContentBrowserData", "DesktopWidgets", "DetailCustomizations", "DeveloperSettings", "EditorFramework", "EditorScriptingUtilities", "EditorStyle", "EditorSubsystem", "EditorWidgets", "GameProjectGeneration", "GraphEditor", "InputCore", "InteractiveToolsFramework", "Kismet", "KismetWidgets", "LevelEditor", "PropertyEditor", "RHI", "RenderCore", "SceneOutliner", "ScriptableEditorWidgets", "Slate", "SlateCore", "SourceControl", "StatusBar", "SubobjectEditor", "SubobjectDataInterface", "ToolMenus", "ToolWidgets", "TypedElementFramework", "TypedElementRuntime", "UnrealEd", "WidgetRegistration", "ModelingComponents", "ModelingComponentsEditorOnly", "Landscape", "GeometryCore", "GeometryFramework" })
88 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-2008"></a>

## PCGExternalDataInterop

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInterop/PCGExternalDataInterop.Build.cs, строка 7 · method

```
PCGExternalDataInterop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "PCG" })
20 Если Target.bBuildEditor == true
22   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "AlembicLib", "AlembicLibrary" } )
```

<a id="sym-2009"></a>

## PCGExternalDataInteropEditor

Plugins/PCGInterops/PCGExternalDataInterop/Source/PCGExternalDataInteropEditor/PCGExternalDataInteropEditor.Build.cs, строка 7 · method

```
PCGExternalDataInteropEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "PCG" })
20 Если Target.bBuildEditor == true
22   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PCGEditor", "PCGExternalDataInterop", "UnrealEd", "AlembicLib", "AlembicLibrary" } )
```

<a id="sym-2010"></a>

## PCGGeometryScriptInterop

Plugins/PCGInterops/PCGGeometryScriptInterop/Source/PCGGeometryScriptInterop/PCGGeometryScriptInterop.Build.cs, строка 7 · method

```
PCGGeometryScriptInterop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GeometryScriptingCore", "Projects", "RenderCore", "RHI", "PCG", "ModelingOperators" })
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DynamicMesh", "GeometryAlgorithms", "GeometryCore", "GeometryFramework", "ModelingComponents" } )
35 Если Target.bBuildEditor == true
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "UnrealEd", "PCGEditor" } )
```

<a id="sym-2011"></a>

## PCGPythonInteropEditor

Plugins/PCGInterops/PCGPythonInterop/Source/PCGPythonInteropEditor/PCGPythonInteropEditor.Build.cs, строка 7 · method

```
PCGPythonInteropEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "PCG" })
20 Если Target.bBuildEditor
22   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "PCGEditor", "UnrealEd", "PythonScriptPlugin", "Slate" } )
```

<a id="sym-2012"></a>

## AutomatedPerfTestLaunchExtension

Plugins/Performance/AutomatedPerfTestTools/Source/AutomatedPerfTestLaunchExtension/AutomatedPerfTestLaunchExtension.Build.cs, строка 7 · method

```
AutomatedPerfTestLaunchExtension(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PrivateDependencyModuleNames.AddRange( [ "Core", "CoreUObject", "Json", "Slate", "SlateCore", "Sockets", "TraceLog", "ProjectLauncher", "DeveloperSettings", "ToolWidgets", ])
24 Если Target.bBuildEditor
26   Вызывает PrivateDependencyModuleNames.AddRange( [ "UnrealEd", "Engine" ])
```

<a id="sym-2013"></a>

## AutomatedPerfTesting

Plugins/Performance/AutomatedPerfTesting/Source/AutomatedPerfTesting/AutomatedPerfTesting.Build.cs, строка 14 · method

```
AutomatedPerfTesting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–72

```
16 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
18 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
25 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
32 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Gauntlet" // ... add other public dependencies that you statically link with here ... } )
40 Если Target.bCompileAgainstEditor && SupportedProjectLauncherPlatforms.Contains(Target.Platform)
42   Вызывает PublicDependencyModuleNames.AddRange( [ "ProjectLauncher", "Projects", "UnrealEd" ])
50 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "LevelSequence", "MovieScene", "DeveloperSettings", "Json", "JsonUtilities" // ... add private dependencies that you statically link with here ... } )
66 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2014"></a>

## PerformanceMonitor

Plugins/Performance/PerformanceMonitor/Source/PerformanceMonitor/PerformanceMonitor.Build.cs, строка 7 · method

```
PerformanceMonitor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RHI", "RenderCore", } )
21 Если Target.bBuildEditor
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-2015"></a>

## LauncherChunkInstaller

Plugins/Portal/LauncherChunkInstaller/Source/LauncherChunkInstaller/LauncherChunkInstaller.Build.cs, строка 7 · method

```
LauncherChunkInstaller(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "PakFile", } )
17 Если Target.Platform != UnrealTargetPlatform.Linux && Target.Platform != UnrealTargetPlatform.Win64 && Target.Platform != UnrealTargetPlatform.Mac
19   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
```

<a id="sym-2016"></a>

## MQTTCore

Plugins/Protocols/MQTT/Source/MQTTCore/MQTTCore.Build.cs, строка 7 · method

```
MQTTCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core", "CoreUObject", "JsonBlueprintUtilities", "JsonUtilities", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "Engine", "Json", "JsonBlueprintUtilities", "Networking", "Projects", "Sockets" } )
31 Если Target.bBuildEditor
33   Вызывает PrivateDependencyModuleNames.AddRange( new[] { "FunctionalTesting", "UnrealEd" })
```

<a id="sym-2017"></a>

## MQTTCoreEditor

Plugins/Protocols/MQTT/Source/MQTTCoreEditor/MQTTCoreEditor.Build.cs, строка 7 · method

```
MQTTCoreEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core", "CoreUObject" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "Engine", "MQTTCore", "Settings", "Slate", "SlateCore", "UnrealEd" })
```

<a id="sym-2018"></a>

## RPCBase

Plugins/RPCBase/Source/RPCBase/RPCBase.Build.cs, строка 7 · method

```
RPCBase(ReadOnlyTargetRules target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PrivateDependencyModuleNames.AddRange( [ "Core", "CoreUObject", "Json" ])
16 Если Target.Configuration < UnrealTargetConfiguration.Shipping
18   Вызывает PublicDependencyModuleNames.Add("ExternalRpcRegistry")
19   Вызывает PublicDependencyModuleNames.Add("HTTPServer")
20   Вызывает PublicDefinitions.Add("WITH_RPC_REGISTRY=1")
23 Иначе
24   Вызывает PublicDefinitions.Add("WITH_RPC_REGISTRY=0")
```

<a id="sym-2019"></a>

## RenderGraphInsights

Plugins/RenderGraphInsights/Source/RenderGraphInsights/RenderGraphInsights.Build.cs, строка 7 · method

```
RenderGraphInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RenderCore", "RHI", "SlateCore", "Slate", "TraceLog", "TraceAnalysis", "TraceServices", "TraceInsights", "TraceInsightsCore", "InputCore" })
```

<a id="sym-2020"></a>

## RenderTraceInsights

Plugins/RenderTraceInsights/Source/RenderTraceInsights/RenderTraceInsights.Build.cs, строка 7 · method

```
RenderTraceInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "RenderCore", "RHI", "SlateCore", "Slate", "TraceLog", "TraceAnalysis", "TraceServices", "TraceInsights", "TraceInsightsCore", "InputCore" })
```

<a id="sym-2021"></a>

## ADMSpatialization

Plugins/Runtime/ADM/Source/ADMSpatialization/ADMSpatialization.Build.cs, строка 7 · method

```
ADMSpatialization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "Core", "CoreUObject", "DeveloperSettings", "Engine", "Networking", "OSC" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixerCore", "AudioMixer", "SignalProcessing" } )
```

<a id="sym-2022"></a>

## ARUtilities

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/ARUtilities.Build.cs, строка 7 · method

```
ARUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "LiveLinkAnimationCore", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "AugmentedReality", "MRMesh", })
```

<a id="sym-2023"></a>

## AppleARKit

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKit/AppleARKit.Build.cs, строка 8 · method

```
AppleARKit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–81

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateIncludePaths.AddRange(new string[] { })
17 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "MRMesh", "EyeTracker", })
25 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Slate", "SlateCore", "RHI", "Renderer", "RenderCore", "HeadMountedDisplay", "XRBase", "AugmentedReality", "AppleImageUtils", "Projects", "ARUtilities", })
41 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { })
46 Если Target.Platform == UnrealTargetPlatform.IOS
48   Вызывает PrivateDependencyModuleNames.Add("IOSRuntimeSettings")
50   Вызывает PublicFrameworks.AddRange(new string[] { "ARKit", "MetalPerformanceShaders", "CoreLocation", })
57   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MetalRHI", })
61   Вызывает PublicWeakFrameworks.Add("Metal")
62   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
64   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
65   Вызывает AdditionalPropertiesForReceipt.Add("IOSPlugin", Path.Combine(PluginPath, "AppleARKit_IOS_UPL.xml"))
67 Иначе
67   Если Target.Platform == UnrealTargetPlatform.Mac
69     Вызывает PublicFrameworks.AddRange(new string[] { "MetalPerformanceShaders", })
74     Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MetalRHI", })
78     Вызывает PublicWeakFrameworks.Add("Metal")
79     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
```

<a id="sym-2024"></a>

## AppleARKitPoseTrackingLiveLink

Plugins/Runtime/AR/AppleAR/AppleARKit/Source/AppleARKitPoseTrackingLiveLink/AppleARKitPoseTrackingLiveLink.build.cs, строка 7 · method

```
AppleARKitPoseTrackingLiveLink(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "HeadMountedDisplay", "XRBase", "LiveLinkAnimationCore", "LiveLinkInterface", "AppleARKit", "AppleImageUtils", "ARUtilities", })
32 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { })
36 Если Target.Platform == UnrealTargetPlatform.IOS
38   Вызывает PublicFrameworks.Add( "ARKit" )
```

<a id="sym-2025"></a>

## AppleARKitFaceSupport

Plugins/Runtime/AR/AppleAR/AppleARKitFaceSupport/Source/AppleARKitFaceSupport/AppleARKitFaceSupport.Build.cs, строка 7 · method

```
AppleARKitFaceSupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–62

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "HeadMountedDisplay", "XRBase", "AugmentedReality", "ProceduralMeshComponent", "LiveLinkInterface", // "OnlineSubsystem", "Sockets", "AppleARKit", "AppleImageUtils" // ... add private dependencies that you statically link with here ... } )
39 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
46 Если Target.Platform == UnrealTargetPlatform.IOS
48   Вызывает PublicFrameworks.Add( "ARKit" )
51 Если Target.bCompileAgainstEditor
53   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", "PropertyEditor" } )
```

<a id="sym-2026"></a>

## GoogleARCoreBase

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreBase/GoogleARCoreBase.Build.cs, строка 11 · method

```
GoogleARCoreBase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–92

```
13 Записывает в CppCompileWarningSettings.DeterministicWarningLevel значение WarningLevel.Off
15 Вызывает PublicIncludePathModuleNames.Add("TargetPlatform")
17 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "HeadMountedDisplay", "AugmentedReality", })
23 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "EngineSettings", "Slate", "SlateCore", "RHI", "RenderCore", "AndroidPermission", "GoogleARCoreRendering", "GoogleARCoreSDK", "OpenGL", "ProceduralMeshComponent", "UElibPNG", "zlib", "MRMesh", "XRBase", })
44 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings" // For editor settings panel. } )
51 Если Target.Platform == UnrealTargetPlatform.Android
54   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // Vulkan support for ARCore "Vulkan", "VulkanRHI", "Launch", "OpenGLDrv" } )
67   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
68   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "GoogleARCoreBase_APL.xml"))
71 Если Target.bBuildEditor
73   Объявляет — string ExecName = "";
74   Если Target.Platform == UnrealTargetPlatform.Win64
76     Записывает в ExecName значение "Windows/arcoreimg.exe"
78   Иначе
78     Если Target.Platform == UnrealTargetPlatform.Linux
80       Записывает в ExecName значение "Linux/arcoreimg"
82     Иначе
82       Если Target.Platform == UnrealTargetPlatform.Mac
84         Записывает в ExecName значение "Mac/ptdbtool_macos_lipobin"
87   Если ExecName.Length > 0
89     Вызывает RuntimeDependencies.Add("$(EngineDir)/Plugins/Runtime/AR/Google/GoogleARCore/Binaries/ThirdParty/Google/ARCoreImg/" + ExecName)
```

<a id="sym-2027"></a>

## GoogleARCoreRendering

Plugins/Runtime/AR/Google/GoogleARCore/Source/GoogleARCoreRendering/GoogleARCoreRendering.Build.cs, строка 7 · method

```
GoogleARCoreRendering(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Json", "CoreUObject", "Engine", "RHI", "Engine", "Renderer", "RenderCore", "ARUtilities", })
```

<a id="sym-2028"></a>

## GoogleARCoreServices

Plugins/Runtime/AR/Google/GoogleARCoreServices/Source/GoogleARCoreServices/GoogleARCoreServices.Build.cs, строка 11 · method

```
GoogleARCoreServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–46

```
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "HeadMountedDisplay", "AugmentedReality", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GoogleARCoreSDK", "XRBase", } )
32 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings" // For editor settings panel. } )
40 Если Target.Platform == UnrealTargetPlatform.Android
43   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
44   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "GoogleARCoreServices_APL.xml"))
```

<a id="sym-2029"></a>

## ActorLayerUtilities

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilities/ActorLayerUtilities.Build.cs, строка 7 · method

```
ActorLayerUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine" } )
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
```

<a id="sym-2030"></a>

## ActorLayerUtilitiesEditor

Plugins/Runtime/ActorLayerUtilities/Source/ActorLayerUtilitiesEditor/ActorLayerUtilitiesEditor.Build.cs, строка 7 · method

```
ActorLayerUtilitiesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorLayerUtilities", "Core", "CoreUObject", "EditorWidgets", "Engine", "Layers", "LevelEditor", "PropertyEditor", "SlateCore", "Slate", "UnrealEd", "EditorStyle", } )
```

<a id="sym-2031"></a>

## IOSTapJoy

Plugins/Runtime/Advertising/IOSTapJoy/Source/IOSTapJoy/IOSTapJoy.Build.cs, строка 7 · method

```
IOSTapJoy( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–54

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Advertising", "ApplicationCore", // ... add private dependencies that you statically link with here ... } )
28 Вызывает PublicIncludePathModuleNames.Add( "Advertising" )
31 Вызывает PublicAdditionalFrameworks.Add( new Framework( "Tapjoy", // Framework name "../../ThirdPartyFrameworks/Tapjoy.embeddedframework.zip", // Zip name "Resources/TapjoyResources.bundle" // Resources we need copied and staged ) )
39 Вызывает PublicFrameworks.AddRange( new string[] { "EventKit", "MediaPlayer", "AdSupport", "CoreLocation", "SystemConfiguration", "MessageUI", "Security", "CoreTelephony", "Twitter", "Social" } )
```

<a id="sym-2032"></a>

## AdjustEditor

Plugins/Runtime/Analytics/Adjust/Source/AdjustEditor/AdjustEditor.Build.cs, строка 7 · method

```
AdjustEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Analytics", "AnalyticsVisualEditing", "Engine", "Projects" } )
```

<a id="sym-2033"></a>

## AndroidAdjust

Plugins/Runtime/Analytics/Adjust/Source/AndroidAdjust/AndroidAdjust.Build.cs, строка 9 · method

```
AndroidAdjust(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–50

```
11 Записывает в BinariesSubFolder значение "NotForLicensees"
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "ApplicationCore", // ... add private dependencies that you statically link with here ... } )
30 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Analytics", "Core", "Launch", } )
39 Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
40 Объявляет — bool bHasAdjustSDK = true;
41 Если bHasAdjustSDK
43   Вызывает PublicDefinitions.Add("WITH_ADJUST=1")
44   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "Adjust_UPL.xml"))
47 Иначе
48   Вызывает PublicDefinitions.Add("WITH_ADJUST=0")
```

<a id="sym-2034"></a>

## IOSAdjust

Plugins/Runtime/Analytics/Adjust/Source/IOSAdjust/IOSAdjust.Build.cs, строка 9 · method

```
IOSAdjust(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–63

```
11 Записывает в bRequiresPlatformSDK значение true
13 Записывает в BinariesSubFolder значение "NotForLicensees"
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", // ... add private dependencies that you statically link with here ... } )
32 Вызывает PublicAdditionalFrameworks.Add( new Framework( "AdjustSdk", // Framework name "../../ThirdPartyFrameworks/AdjustSdk.embeddedframework.zip" // Zip name ) )
39 Вызывает PublicFrameworks.AddRange( new string[] { // "AdSupport", // optional // "iAd", // optional } )
46 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Analytics", } )
54 Объявляет — bool bHasAdjustSDK = true;
55 Если bHasAdjustSDK
57   Вызывает PublicDefinitions.Add("WITH_ADJUST=1")
60 Иначе
61   Вызывает PublicDefinitions.Add("WITH_ADJUST=0")
```

<a id="sym-2035"></a>

## AnalyticsBlueprintLibrary

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/AnalyticsBlueprintLibrary.Build.cs, строка 7 · method

```
AnalyticsBlueprintLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", // ... add private dependencies that you statically link with here ... } )
27 Вызывает PublicIncludePathModuleNames.Add("Analytics")
```

<a id="sym-2036"></a>

## AnalyticsMulticastEditor

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/AnalyticsMulticastEditor.Build.cs, строка 7 · method

```
AnalyticsMulticastEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Analytics", "AnalyticsVisualEditing", "Slate", "SlateCore", "Engine", "EditorFramework", "UnrealEd", // for Asset Editor Subsystem "PropertyEditor", "WorkspaceMenuStructure", "EditorWidgets", "Projects", "DeveloperSettings" } )
28 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools" } )
```

<a id="sym-2037"></a>

## AnalyticsMulticast

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/AnalyticsMulticast.Build.cs, строка 7 · method

```
AnalyticsMulticast(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "DeveloperSettings" // ... add private dependencies that you statically link with here ... } )
28 Вызывает PublicIncludePathModuleNames.Add("Analytics")
```

<a id="sym-2038"></a>

## FileLogging

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/FileLogging.Build.cs, строка 7 · method

```
FileLogging( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", // ... add private dependencies that you statically link with here ... } )
27 Вызывает PublicIncludePathModuleNames.Add("Analytics")
```

<a id="sym-2039"></a>

## AndroidBackgroundService

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/AndroidBackgroundService.Build.cs, строка 9 · method

```
AndroidBackgroundService(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–24

```
11 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Launch", })
19 Если Target.Platform == UnrealTargetPlatform.Android
21   Объявляет — string ModulePath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
22   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(ModulePath, "AndroidBackgroundService_UPL.xml"))
```

<a id="sym-2040"></a>

## AndroidDeviceProfileCommandlets

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileCommandlets/AndroidDeviceProfileCommandlets.Build.cs, строка 8 · method

```
AndroidDeviceProfileCommandlets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Вызывает PublicIncludePaths.Add("Developer/Android/AndroidDeviceDetection/Public")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Json", "JsonUtilities", "AndroidDeviceProfileSelector", "PIEPreviewDeviceSpecification" } )
```

<a id="sym-2041"></a>

## AndroidDeviceProfileSelector

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/AndroidDeviceProfileSelector.Build.cs, строка 9 · method

```
AndroidDeviceProfileSelector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–51

```
11 Записывает в ShortName значение "AndroidDPS"
14 Объявляет — ConfigHierarchy Ini = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, Target.ProjectFile != null ? Target.ProjectFile.Directory : null, Target.Platform);
15 Объявляет — string SecretGuid;
16 Вызывает Ini.GetString("AndroidDPSBuildSettings", "SecretGuid", out SecretGuid)
17 Если !string.IsNullOrEmpty(SecretGuid)
19   Вызывает PrivateDefinitions.Add("HASH_PEPPER_SECRET_GUID="+ SecretGuid)
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
37 Если Target.Type == TargetType.Editor
39   Если !Target.GlobalDefinitions.Contains("WITH_ANDROID_DEVICE_DETECTION=0")
41     Вызывает PrivateDefinitions.Add("WITH_ANDROID_DEVICE_DETECTION=1")
42     Вызывает PrivateDependencyModuleNames.Add("AndroidDeviceDetection")
45   Вызывает PrivateDependencyModuleNames.Add("PIEPreviewDeviceSpecification")
46   Вызывает PublicDependencyModuleNames.Add("Json")
47   Вызывает PublicDependencyModuleNames.Add("JsonUtilities")
48   Вызывает PrivateDependencyModuleNames.Add("RHI")
49   Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
```

<a id="sym-2042"></a>

## AndroidDeviceProfileSelectorRuntime

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/AndroidDeviceProfileSelectorRuntime.Build.cs, строка 7 · method

```
AndroidDeviceProfileSelectorRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в ShortName значение "AndroidDPSRT"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AndroidDeviceProfileSelector", "HeadMountedDisplay", } )
```

<a id="sym-2043"></a>

## AndroidFileServer

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/AndroidFileServer.Build.cs, строка 8 · method

```
AndroidFileServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", } )
31 Если Target.Platform == UnrealTargetPlatform.Android
33   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
34   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "AndroidFileServer_UPL.xml"))
36   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Launch" })
```

<a id="sym-2044"></a>

## AndroidFileServerEditor

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/AndroidFileServerEditor.Build.cs, строка 7 · method

```
AndroidFileServerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "UnrealEd", })
```

<a id="sym-2045"></a>

## AndroidMoviePlayer

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/AndroidMoviePlayer.Build.cs, строка 7 · method

```
AndroidMoviePlayer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // "OpenGL" })
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MoviePlayer", "RenderCore", // "OpenGLDrv", // "RHI", // "Slate" } )
```

<a id="sym-2046"></a>

## AndroidPermission

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/AndroidPermission.Build.cs, строка 8 · method

```
AndroidPermission(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Вызывает PublicIncludePathModuleNames.Add("Launch")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Slate", "SlateCore", } )
31 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
36 Если Target.Platform == UnrealTargetPlatform.Android
38   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
39   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "AndroidPermission_APL.xml"))
```

<a id="sym-2047"></a>

## AnimationBudgetAllocator

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/AnimationBudgetAllocator.Build.cs, строка 7 · method

```
AnimationBudgetAllocator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
```

<a id="sym-2048"></a>

## ApexDestruction

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/ApexDestruction.Build.cs, строка 8 · method

```
ApexDestruction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–35

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // @todo Mac: for some reason it's needed to link in debug on Mac "Engine", // "PhysX", // "APEX", "RHI", "RenderCore", // "ApexDestructionLib", "NavigationSystem", } )
24 Если Target.Type == TargetType.Editor
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd" } )
34 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-2049"></a>

## ApexDestructionEditor

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/ApexDestructionEditor.Build.cs, строка 8 · method

```
ApexDestructionEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // @todo Mac: for some reason it's needed to link in debug on Mac "Engine", "ApexDestruction", "AssetTools", // "PhysX", // "APEX", "InputCore", "RenderCore", "RHI", "Slate", "SlateCore", "EditorStyle", "EditorFramework", "UnrealEd", "DesktopPlatform", "AssetRegistry", "ContentBrowser", "Projects", // "ApexDestructionLib" } )
35 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX" )
39 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-2050"></a>

## AppleImageUtils

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/AppleImageUtils.Build.cs, строка 7 · method

```
AppleImageUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в bRequiresPlatformSDK значение true
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", // ... add other public dependencies that you statically link with here ... } )
19 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
21   Вызывает PublicFrameworks.AddRange( new string[] { "CoreImage", "ImageIO" // ... add other public dependencies that you statically link with here ... } )
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject" // ... add private dependencies that you statically link with here ... } )
39 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2051"></a>

## AppleImageUtilsBlueprintSupport

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtilsBlueprintSupport/AppleImageUtilsBlueprintSupport.Build.cs, строка 7 · method

```
AppleImageUtilsBlueprintSupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
24 Вызывает PrivateIncludePathModuleNames.Add("AppleImageUtils")
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "BlueprintGraph", "AppleImageUtils" // ... add other public dependencies that you statically link with here ... } )
37 Вызывает PublicFrameworks.AddRange( new string[] { // ... add other public dependencies that you statically link with here ... } )
44 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject" // ... add private dependencies that you statically link with here ... } )
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2052"></a>

## AppleMoviePlayer

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/AppleMoviePlayer.Build.cs, строка 7 · method

```
AppleMoviePlayer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в bRequiresPlatformSDK значение true
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MoviePlayer", "RenderCore", "RHI", "Slate", "ApplicationCore", "MetalRHI" } )
24 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalCPP")
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", } )
32 Если Target.Platform == UnrealTargetPlatform.Mac
34   Вызывает PublicFrameworks.AddRange( new string[] { "QuartzCore" } )
```

<a id="sym-2053"></a>

## ArchVisCharacter

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/ArchVisCharacter.Build.cs, строка 7 · method

```
ArchVisCharacter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // "RenderCore", // "RHI" } )
```

<a id="sym-2054"></a>

## AssetTags

Plugins/Runtime/AssetTags/Source/AssetTags/AssetTags.Build.cs, строка 7 · method

```
AssetTags(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
17 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", } )
29 Если Target.bBuildEditor
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CollectionManager", "UnrealEd" } )
```

<a id="sym-2055"></a>

## AudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCapture/AudioCapture.Build.cs, строка 7 · method

```
AudioCapture(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioMixer", "AudioCaptureCore" } )
19 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
21   Вызывает PrivateDependencyModuleNames.Add("AudioCaptureWasapi")
22   Вызывает PrivateDependencyModuleNames.Add("AudioCaptureRtAudio")
24 Иначе
24   Если Target.Platform == UnrealTargetPlatform.Mac
26     Вызывает PrivateDependencyModuleNames.Add("AudioCaptureRtAudio")
28   Иначе
28     Если Target.Platform == UnrealTargetPlatform.IOS
30       Вызывает PrivateDependencyModuleNames.Add("AudioCaptureAudioUnit")
32     Иначе
32       Если Target.Platform == UnrealTargetPlatform.Android
34         Вызывает PrivateDependencyModuleNames.Add("AudioCaptureAndroid")
```

<a id="sym-2056"></a>

## AudioCaptureEditor

Plugins/Runtime/AudioCapture/Source/AudioCaptureEditor/AudioCaptureEditor.build.cs, строка 7 · method

```
AudioCaptureEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EditorFramework", "UnrealEd", "AudioEditor", "AudioCapture", "AudioCaptureCore", "AudioCaptureRtAudio" } )
23 Если Target.Platform == UnrealTargetPlatform.Win64
25   Вызывает PrivateDependencyModuleNames.Add("AudioCaptureWasapi")
28   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DirectSound")
```

<a id="sym-2057"></a>

## AudioModulation

Plugins/Runtime/AudioModulation/Source/AudioModulation/AudioModulation.Build.cs, строка 13 · method

```
AudioModulation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–81

```
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AudioMixer", "Core", "LevelSequence", "MovieScene", "MovieSceneTracks", "WaveTable" } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "AudioMixerCore", "CoreUObject", "DeveloperSettings", "Engine", "Projects", "SignalProcessing", "TraceLog" } )
42 Если bIncludeMetaSoundSupport
44   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MetasoundEngine", "MetasoundFrontend", "MetasoundGraphCore" } )
54 Если Target.Type == TargetType.Editor
56   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore" } )
65 Вызывает PublicDefinitions.Add("WITH_AUDIOMODULATION=1")
66 Если bIncludeMetaSoundSupport
68   Вызывает PublicDefinitions.Add("WITH_AUDIOMODULATION_METASOUND_SUPPORT=1")
71 Иначе
72   Вызывает PublicDefinitions.Add("WITH_AUDIOMODULATION_METASOUND_SUPPORT=0")
75 Вызывает PrivateDefinitions.AddRange( new string[] { "METASOUND_PLUGIN=AudioModulation", "METASOUND_MODULE=AudioModulation" })
```

<a id="sym-2058"></a>

## AudioModulationEditor

Plugins/Runtime/AudioModulation/Source/AudioModulationEditor/AudioModulationEditor.build.cs, строка 13 · method

```
AudioModulationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 13–65

```
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "Engine", "EditorFramework", "GameProjectGeneration", "UnrealEd", "PropertyEditor", "SequenceRecorder", "Slate", "SlateCore", "InputCore", "AudioEditor", "AudioExtensions", "AudioModulation", "CurveEditor", "EditorWidgets", "ToolWidgets", "WaveTable", "WaveTableEditor", "MovieScene", "Sequencer", "SequencerCore", "MovieSceneTools", "LevelSequence" } )
46 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Sequencer", "MovieSceneTools" } )
54 Если bIncludeMetaSoundSupport
56   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MetasoundGraphCore", "MetasoundFrontend", "MetasoundEditor" } )
```

<a id="sym-2059"></a>

## AudioMotorSim

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSim/AudioMotorSim.Build.cs, строка 7 · method

```
AudioMotorSim(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
```

<a id="sym-2060"></a>

## AudioMotorSimDebug

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimDebug/AudioMotorSimDebug.Build.cs, строка 7 · method

```
AudioMotorSimDebug(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMotorSim", "Core", "CoreUObject", "Engine", "SlateCore", "SlateIM" } )
24 Если Target.Type == TargetType.Editor
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", } )
```

<a id="sym-2061"></a>

## AudioMotorSimStandardComponents

Plugins/Runtime/AudioMotorSim/Source/AudioMotorSimStandardComponents/AudioMotorSimStandardComponents.Build.cs, строка 7 · method

```
AudioMotorSimStandardComponents(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioMotorSim", "Core", "CoreUObject", "Engine" } )
```

<a id="sym-2062"></a>

## AudioSynesthesia

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesia/AudioSynesthesia.Build.cs, строка 10 · method

```
AudioSynesthesia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–24

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SignalProcessing", "AudioMixerCore", "AudioMixer", "AudioAnalyzer", "AudioSynesthesiaCore" } )
```

<a id="sym-2063"></a>

## AudioSynesthesiaCore

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/AudioSynesthesiaCore.Build.cs, строка 10 · method

```
AudioSynesthesiaCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–31

```
12 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AudioAnalyzer" } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SignalProcessing", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixerCore" } )
```

<a id="sym-2064"></a>

## AudioSynesthesiaEditor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/AudioSynesthesiaEditor.Build.cs, строка 7 · method

```
AudioSynesthesiaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioAnalyzer", "AudioEditor", "AudioSynesthesia", "Core", "CoreUObject", "Engine", "EditorFramework", "EditorStyle", "InputCore", "Slate", "SlateCore", "UnrealEd", } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition" })
```

<a id="sym-2065"></a>

## AudioWidgets

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/AudioWidgets.Build.cs, строка 7 · method

```
AudioWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "AudioAnalyzer", "AudioSynesthesia", "AudioWidgetsCore", "Core", "UMG" } )
23 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AppFramework", "AudioMixer", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "AdvancedWidgets", "SignalProcessing" } )
39 Если Target.bBuildEditor
41   Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "UnrealEd", } )
50 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-2066"></a>

## AudioWidgetsCore

Plugins/Runtime/AudioWidgets/Source/AudioWidgetsCore/AudioWidgetsCore.Build.cs, строка 7 · method

```
AudioWidgetsCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AppFramework", "AudioMixerCore", "CoreUObject", "InputCore", "Slate", "SlateCore", } )
32 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-2067"></a>

## AudioWidgetsEditor

Plugins/Runtime/AudioWidgets/Source/AudioWidgetsEditor/AudioWidgetsEditor.build.cs, строка 7 · method

```
AudioWidgetsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "AudioExtensions", "PropertyEditor" } )
```

<a id="sym-2068"></a>

## CableComponent

Plugins/Runtime/CableComponent/Source/CableComponent/CableComponent.Build.cs, строка 7 · method

```
CableComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI" } )
```

<a id="sym-2069"></a>

## CelestialVault

Plugins/Runtime/CelestialVault/Source/CelestialVault/CelestialVault.Build.cs, строка 7 · method

```
CelestialVault(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DaySequence", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
46 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2070"></a>

## CelestialVaultEditor

Plugins/Runtime/CelestialVault/Source/CelestialVaultEditor/CelestialVaultEditor.Build.cs, строка 7 · method

```
CelestialVaultEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "UnrealEd", "CelestialVault" } )
```

<a id="sym-2071"></a>

## ChunkDownloader

Plugins/Runtime/ChunkDownloader/Source/ChunkDownloader.Build.cs, строка 7 · method

```
ChunkDownloader(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "CoreUObject", "HTTP", } )
17 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-2072"></a>

## CommonInput

Plugins/Runtime/CommonUI/Source/CommonInput/CommonInput.Build.cs, строка 7 · method

```
CommonInput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "EnhancedInput", "DeveloperSettings" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", "ApplicationCore", "EngineSettings" } )
31 Если Target.Type == TargetType.Editor
33   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", } )
41 Объявляет — string CommonUIPlatform = ToCommonUIPlatform(Target.Platform);
42 Если !string.IsNullOrEmpty(CommonUIPlatform)
44   Вызывает PublicDefinitions.Add("UE_COMMONINPUT_PLATFORM_TYPE = " + CommonUIPlatform)
47 Вызывает PrivateDefinitions.Add("UE_COMMONINPUT_PLATFORM_KBM_REQUIRES_ATTACHED_MOUSE=" + (bPlatformKBMRequiresAttachedMouse ? "1" : "0"))
48 Вызывает PrivateDefinitions.Add("UE_COMMONINPUT_FORCE_TOUCH_SUPPORT_DISABLED=" + (bForceTouchSupportDisabled ? "1" : "0"))
```

<a id="sym-2073"></a>

## ToCommonUIPlatform

Plugins/Runtime/CommonUI/Source/CommonInput/CommonInput.Build.cs, строка 51 · method

```
ToCommonUIPlatform(UnrealTargetPlatform TargetPlatform)
```

AST · строки 51–75

```
53 Если TargetPlatform.IsInGroup(UnrealPlatformGroup.Windows)
55   Возвращает "PC"
57 Иначе
57   Если TargetPlatform == UnrealTargetPlatform.Mac
59     Возвращает "Mac"
61   Иначе
61     Если TargetPlatform == UnrealTargetPlatform.Linux
63       Возвращает "PC"
65     Иначе
65       Если TargetPlatform == UnrealTargetPlatform.IOS
67         Возвращает "IOS"
69       Иначе
69         Если TargetPlatform == UnrealTargetPlatform.Android
71           Возвращает "Android"
74 Возвращает string.Empty
```

<a id="sym-2074"></a>

## CommonUI

Plugins/Runtime/CommonUI/Source/CommonUI/CommonUI.Build.cs, строка 7 · method

```
CommonUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "InputCore", "Slate", "UMG", "WidgetCarousel", "CommonInput", "EnhancedInput", "MediaAssets", "GameplayTags" } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Analytics", "AnalyticsET", "EngineSettings", "AudioMixer", "DeveloperSettings" } )
39 Если Target.Type == TargetType.Editor
41   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", } )
48 Вызывает PrivateDefinitions.Add("UE_COMMONUI_PLATFORM_KBM_REQUIRES_ATTACHED_MOUSE=" + (bPlatformKBMRequiresAttachedMouse ? "1" : "0"))
49 Вызывает PrivateDefinitions.Add("UE_COMMONUI_PLATFORM_REQUIRES_CURSOR_HIDDEN_FOR_TOUCH=" + (bPlatformRequiresCursorHiddenForTouch ? "1" : "0"))
51 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-2075"></a>

## CommonUIEditor

Plugins/Runtime/CommonUI/Source/CommonUIEditor/CommonUIEditor.Build.cs, строка 7 · method

```
CommonUIEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "ApplicationCore", "Engine", "EngineAssetDefinitions", "PropertyEditor", "InputCore", "Slate", "UMG", "SlateCore", "CommonUI", "EditorWidgets", "UnrealEd", "GameplayTags", "GameplayTagsEditor", "AssetRegistry", "ToolMenus", } )
35 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DataTableEditor", } )
41 Вызывает PublicIncludePaths.AddRange( new string[] { } )
```

<a id="sym-2076"></a>

## ComputeDataInterface

Plugins/Runtime/ComputeFramework/Source/ComputeDataInterface/ComputeDataInterface.Build.cs, строка 7 · method

```
ComputeDataInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ComputeFramework", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "RHI", } )
```

<a id="sym-2077"></a>

## ComputeFramework

Plugins/Runtime/ComputeFramework/Source/ComputeFramework/ComputeFramework.Build.cs, строка 7 · method

```
ComputeFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "RHI", // We include RHIDefinitions.h in a public header, which is required for the symbol HAS_GPU_STATS } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "RenderCore", "Renderer", } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", } )
```

<a id="sym-2078"></a>

## ComputeFrameworkEditor

Plugins/Runtime/ComputeFramework/Source/ComputeFrameworkEditor/ComputeFrameworkEditor.Build.cs, строка 7 · method

```
ComputeFrameworkEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeFramework", "Core", "Engine", "UnrealEd", } )
```

<a id="sym-2079"></a>

## EditableComputeGraph

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraph/EditableComputeGraph.Build.cs, строка 7 · method

```
EditableComputeGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ComputeFramework", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ComputeDataInterface", "RenderCore", "RHI", } )
```

<a id="sym-2080"></a>

## EditableComputeGraphEditor

Plugins/Runtime/ComputeFramework/Source/EditableComputeGraphEditor/EditableComputeGraphEditor.Build.cs, строка 7 · method

```
EditableComputeGraphEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ComputeDataInterface", "ComputeFramework", "EditableComputeGraph", "Core", "CoreUObject", "Engine", "InputCore", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2081"></a>

## CustomMeshComponent

Plugins/Runtime/CustomMeshComponent/Source/CustomMeshComponent/CustomMeshComponent.Build.cs, строка 7 · method

```
CustomMeshComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI" } )
```

<a id="sym-2082"></a>

## DataRegistry

Plugins/Runtime/DataRegistry/Source/DataRegistry/DataRegistry.Build.cs, строка 7 · method

```
DataRegistry(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTags", "DeveloperSettings" } )
21 Если Target.bBuildEditor
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd" } )
```

<a id="sym-2083"></a>

## DataRegistryEditor

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/DataRegistryEditor.Build.cs, строка 10 · method

```
DataRegistryEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–38

```
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "Engine", "GameplayTags", "DataRegistry", "GameplayTagsEditor", "DataTableEditor", "InputCore", "PropertyEditor", "Slate", "SlateCore", "BlueprintGraph", "Kismet", "KismetCompiler", "GraphEditor", "UnrealEd", "WorkspaceMenuStructure", "ContentBrowser", "EditorWidgets", "ApplicationCore", } )
```

<a id="sym-2084"></a>

## DatabaseSupport

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/DatabaseSupport.Build.cs, строка 7 · method

```
DatabaseSupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
15 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
36 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2085"></a>

## RemoteDatabaseSupport

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/RemoteDatabaseSupport.Build.cs, строка 7 · method

```
RemoteDatabaseSupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
15 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DatabaseSupport", // ... add other public dependencies that you statically link with here ... } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Sockets", // ... add private dependencies that you statically link with here ... } )
38 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2086"></a>

## SQLiteCore

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/SQLiteCore.Build.cs, строка 9 · method

```
SQLiteCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–63

```
11 Записывает в IWYUSupport значение IWYUSupport.None
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TraceLog" } )
22 Вызывает PublicDefinitions.Add("SQLITE_API=SQLITECORE_API")
25 Вызывает PrivateDefinitions.Add("SQLITE_OMIT_AUTOINIT")
28 Вызывает PrivateDefinitions.Add("SQLITE_HAVE_ISNAN=1")
34 Вызывает PrivateDefinitions.Add("SQLITE_ENABLE_FTS4")
35 Вызывает PrivateDefinitions.Add("SQLITE_ENABLE_FTS5")
38 Вызывает PrivateDefinitions.Add("SQLITE_ENABLE_DESERIALIZE")
39 Вызывает PrivateDefinitions.Add("SQLITE_ENABLE_RTREE")
42 Вызывает PrivateDefinitions.Add("SQLITE_ENABLE_JSON1")
44 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "..", "ThirdParty"))
46 Если Target.bCompileICU
48   Вызывает PrivateDefinitions.Add("SQLITE_ENABLE_ICU")
49   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "ICU")
53 Если Target.bCompileCustomSQLitePlatform
58   Вызывает PrivateDefinitions.Add("SQLITE_OS_OTHER=1")
59   Вызывает PrivateDefinitions.Add("SQLITE_ZERO_MALLOC")
60   Вызывает PrivateDefinitions.Add("SQLITE_MUTEX_NOOP")
61   Вызывает PrivateDefinitions.Add("SQLITE_OMIT_LOAD_EXTENSION")
```

<a id="sym-2087"></a>

## SQLiteSupport

Plugins/Runtime/Database/SQLiteSupport/Source/SQLiteSupport/SQLiteSupport.Build.cs, строка 9 · method

```
SQLiteSupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–18

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DatabaseSupport", "SQLiteCore", } )
```

<a id="sym-2088"></a>

## ExampleDeviceProfileSelector

Plugins/Runtime/ExampleDeviceProfileSelector/Source/ExampleDeviceProfileSelector/ExampleDeviceProfileSelector.Build.cs, строка 7 · method

```
ExampleDeviceProfileSelector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
```

<a id="sym-2089"></a>

## ExternalGPUStatistics

Plugins/Runtime/ExternalGPUStatistics/Source/ExternalGPUStatistics/ExternalGPUStatistics.Build.cs, строка 9 · method

```
ExternalGPUStatistics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–54

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RenderCore", "RHI", } )
28 Объявляет — bool bWithNVIDIA = (Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) && Target.Architecture.bIsX64) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix);
30 Если bWithNVIDIA
32   Вызывает PrivateDependencyModuleNames.Add("NVML")
33   Вызывает PrivateDefinitions.Add("WITH_VENDOR_NVIDIA=1")
36 Иначе
37   Вызывает PrivateDefinitions.Add("WITH_VENDOR_NVIDIA=0")
41 Объявляет — bool bWithIntel = (Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) && Target.Architecture.bIsX64) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix);
43 Если bWithIntel
45   Вызывает PrivateDependencyModuleNames.Add("oneAPILevelZero")
46   Вызывает PrivateDefinitions.Add("WITH_VENDOR_INTEL=1")
49 Иначе
50   Вызывает PrivateDefinitions.Add("WITH_VENDOR_INTEL=0")
53 Записывает в ShortName значение "ExtGPUStats"
```

<a id="sym-2090"></a>

## Firebase

Plugins/Runtime/Firebase/Source/Firebase.Build.cs, строка 9 · method

```
Firebase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–123

```
11 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Launch" })
19 Вызывает PublicDefinitions.Add("WITH_FIREBASE=1")
20 Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
22 Если Target.Platform == UnrealTargetPlatform.Android
24   Вызывает PrivateDependencyModuleNames.Add("Launch")
26   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "Firebase.upl.xml"))
28 Иначе
28   Если Target.Platform == UnrealTargetPlatform.IOS
30     Вызывает PrivateDependencyModuleNames.Add("Swift")
32     Вызывает PublicDefinitions.Add("WITH_FIREBASE_IOS=1")
33     Объявляет — string FirebaseBaseIOSDir = Path.Combine(ModuleDirectory, "ThirdParty/IOS/");
34     Вызывает PublicSystemIncludePaths.AddRange( new string[] { FirebaseBaseIOSDir + "include", } )
41     Вызывает PublicAdditionalFrameworks.Add( new Framework( "FirebaseAnalytics", Path.Combine(FirebaseBaseIOSDir, "FirebaseAnalytics.framework.zip"), "" ) )
49     Вызывает PublicAdditionalFrameworks.Add( new Framework( "FirebaseCore", Path.Combine(FirebaseBaseIOSDir, "FirebaseCore.framework.zip"), "" ) )
57     Вызывает PublicAdditionalFrameworks.Add( new Framework( "FirebaseMessaging", Path.Combine(FirebaseBaseIOSDir, "FirebaseMessaging.framework.zip"), "" ) )
65     Вызывает PublicAdditionalFrameworks.Add( new Framework( "nanopb", Path.Combine(FirebaseBaseIOSDir, "nanopb.framework.zip"), "" ) )
73     Вызывает PublicAdditionalFrameworks.Add( new Framework( "FirebaseCoreInternal", Path.Combine(FirebaseBaseIOSDir, "FirebaseCoreInternal.framework.zip"), "" ) )
81     Вызывает PublicAdditionalFrameworks.Add( new Framework( "FirebaseInstallations", Path.Combine(FirebaseBaseIOSDir, "FirebaseInstallations.framework.zip"), "" ) )
89     Вызывает PublicAdditionalFrameworks.Add( new Framework( "GoogleUtilities", Path.Combine(FirebaseBaseIOSDir, "GoogleUtilities.framework.zip"), "" ) )
97     Вызывает PublicAdditionalFrameworks.Add( new Framework( "GoogleDataTransport", Path.Combine(FirebaseBaseIOSDir, "GoogleDataTransport.framework.zip"), "" ) )
105     Вызывает PublicAdditionalFrameworks.Add( new Framework( "FBLPromises", Path.Combine(FirebaseBaseIOSDir, "FBLPromises.framework.zip"), "" ) )
113     Вызывает PublicAdditionalFrameworks.Add( new Framework( "GoogleAppMeasurement", Path.Combine(FirebaseBaseIOSDir, "GoogleAppMeasurement.framework.zip"), "" ) )
122 Вызывает PublicIncludePathModuleNames.Add("Launch")
```

<a id="sym-2091"></a>

## GameFeatures

Plugins/Runtime/GameFeatures/Source/GameFeatures/GameFeatures.Build.cs, строка 7 · method

```
GameFeatures(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в bTreatAsEngineModule значение true
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "ModularGameplay", "DataRegistry" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "GameplayTags", "InstallBundleManager", "IoStoreOnDemandCore", "IrisCore", "Json", "JsonUtilities", "PakFile", "Projects", "RenderCore", // required for FDeferredCleanupInterface "TraceLog", } )
40 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "IoStoreOnDemandCore", } )
47 Если Target.bBuildEditor
49   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "PlacementMode", "PluginUtils", } )
```

<a id="sym-2092"></a>

## GameFeaturesEditor

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/GameFeaturesEditor.Build.cs, строка 7 · method

```
GameFeaturesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "GameFeatures", "UnrealEd", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "AssetRegistry", "DataLayerEditor", "DataValidation", "DeveloperSettings", "Engine", "ModularGameplay", "EditorSubsystem", "Projects", "EditorFramework", "Slate", "SlateCore", "PropertyEditor", "SharedSettingsWidgets", "Json" } )
```

<a id="sym-2093"></a>

## PLUGIN_NAMERuntime

Plugins/Runtime/GameFeatures/Templates/GameFeaturePluginWithCode/Source/PLUGIN_NAMERuntime/PLUGIN_NAMERuntime.Build.cs, строка 7 · method

```
PLUGIN_NAMERuntime(ReadOnlyTargetRules Target)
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

<a id="sym-2094"></a>

## GameInputBase

Plugins/Runtime/GameInput/Source/GameInputBase/GameInputBase.build.cs, строка 31 · method

```
GameInputBase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 31–86

```
34 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
39 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "SlateCore", "Slate", "Engine", "InputCore", "InputDevice", "CoreUObject", "DeveloperSettings", // AudioExtensions is always a public dep because UGameInputHapticEndpointSettings (UCLASS) // must not be inside preprocessor blocks per UHT requirements. "AudioExtensions", } )
59 Вызывает PublicDefinitions.Add("GAME_INPUT_SUPPORT=" + (HasGameInputSupport ? "1" : "0"))
61 Вызывает PublicDefinitions.Add("UE_GAME_INPUT_SUPPORTS_DLI=" + (HasGameInputSupport && bSupportsDynamicLatencyInput ? "1" : "0"))
62 Вызывает PublicDefinitions.Add("UE_GAME_INPUT_SUPPORTS_HAPTICS=" + (HasGameInputSupport && bSupportsHapticDevices ? "1" : "0"))
65 Если HasGameInputSupport
67   Вызывает PublicDependencyModuleNames.AddRange(RequiredModuleDepNames)
71 Если bSupportsHapticDevices && HasGameInputSupport
73   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AudioMixerCore", "AudioMixer" })
75   Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
78     Вызывает PrivateDependencyModuleNames.Add("WindowsMMDeviceEnumeration")
83     Вызывает PublicSystemLibraries.AddRange(new string[] { "mmdevapi.lib", "Avrt.lib" })
```

<a id="sym-2095"></a>

## GameInputBaseEditor

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/GameInputBaseEditor.build.cs, строка 7 · method

```
GameInputBaseEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameInputBase", "Settings", "UnrealEd" } )
```

<a id="sym-2096"></a>

## GameInputWindowsLibrary

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/GameInputWindowsLibrary.build.cs, строка 10 · method

```
GameInputWindowsLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–29

```
12 Записывает в Type значение ModuleType.External
18 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
21   Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "ThirdParty"))
25   Объявляет — string LibPath = Path.GetFullPath(Path.Combine(ModuleDirectory, "ThirdParty/Binaries/x64"));
27   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "GameInput.lib"))
```

<a id="sym-2097"></a>

## GameplayAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/GameplayAbilities.Build.cs, строка 7 · method

```
GameplayAbilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в NumIncludedBytesPerUnityCPPOverride значение 491520
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "Engine", "GameplayTags", "GameplayTasks", "MovieScene", "PhysicsCore", "DeveloperSettings", "DataRegistry" } )
29 Вызывает PrivateDependencyModuleNames.Add("Niagara")
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
35   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
36   Вызывает PrivateDependencyModuleNames.Add("Slate")
37   Вызывает PrivateDependencyModuleNames.Add("SequenceRecorder")
40 Вызывает SetupGameplayDebuggerSupport(Target)
42 Вызывает SetupIrisSupport(Target)
```

<a id="sym-2098"></a>

## GameplayAbilitiesEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilitiesEditor/GameplayAbilitiesEditor.Build.cs, строка 7 · method

```
GameplayAbilitiesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Вызывает PublicDependencyModuleNames.Add("GameplayTasks")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... "AssetDefinition", "Core", "CoreUObject", "Engine", "EngineAssetDefinitions", "AssetTools", "ClassViewer", "GameplayTags", "GameplayTagsEditor", "GameplayAbilities", "GameplayTasksEditor", "InputCore", "PropertyEditor", "Slate", "SlateCore", "BlueprintGraph", "Kismet", "KismetCompiler", "GraphEditor", "LevelSequence", "MainFrame", "EditorFramework", "UnrealEd", "WorkspaceMenuStructure", "ContentBrowser", "EditorWidgets", "SourceControl", "SequencerCore", "Sequencer", "MovieSceneTools", "MovieScene", "DataRegistry", "DataRegistryEditor", "ToolMenus", "ApplicationCore", } )
```

<a id="sym-2099"></a>

## GameplayBehaviorSmartObjectsModule

Plugins/Runtime/GameplayBehaviorSmartObjects/Source/GameplayBehaviorSmartObjectsModule/GameplayBehaviorSmartObjectsModule.Build.cs, строка 7 · method

```
GameplayBehaviorSmartObjectsModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в ShortName значение "GameplayBhvSO"
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "Core", "GameplayBehaviorsModule", "GameplayTags", "GameplayTasks", "SmartObjectsModule" } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
```

<a id="sym-2100"></a>

## GameplayInteractionsModule

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/GameplayInteractionsModule.Build.cs, строка 7 · method

```
GameplayInteractionsModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в ShortName значение "GameplayInteractions"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "ContextualAnimation", "Core", "CoreUObject", "Engine", "GameplayStateTreeModule", "GameplayTags", "GameplayTasks", "NavCorridor", "NavigationSystem", "SmartObjectsModule", "StateTreeModule", } )
```

<a id="sym-2101"></a>

## GameplayStateTreeModule

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/GameplayStateTreeModule.Build.cs, строка 7 · method

```
GameplayStateTreeModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "Core", "CoreUObject", "Engine", "GameplayTags", "GameplayTasks", "NavigationSystem", "PropertyBindingUtils", "StateTreeModule", } )
```

<a id="sym-2102"></a>

## GeoReferencing

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/GeoReferencing.Build.cs, строка 11 · method

```
GeoReferencing(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–43

```
13 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "InputCore", "Engine", "PROJ", "Projects", "SQLiteCore", "RHI" } )
36 Если Target.bCompileAgainstEditor
38   Вызывает PrivateDependencyModuleNames.Add("Slate")
41 Объявляет — string ProjRedistFolder = Path.Combine(PluginDirectory, @"Resources/PROJ/*");
42 Вызывает RuntimeDependencies.Add(ProjRedistFolder, StagedFileType.UFS)
```

<a id="sym-2103"></a>

## GeoReferencingEditor

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/GeoReferencingEditor.Build.cs, строка 11 · method

```
GeoReferencingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–29

```
13 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GeoReferencing", "InputCore", "Projects", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-2104"></a>

## PROJ

Plugins/Runtime/GeoReferencing/Source/ThirdParty/Proj.Build.cs, строка 10 · method

```
PROJ(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–61

```
12 Записывает в Type значение ModuleType.External
13 Записывает в bEnableExceptions значение true
15 Если Target.Platform == UnrealTargetPlatform.Win64
17   Объявляет — string Triplet = (Target.Architecture == UnrealArch.Arm64) ? "overlay-arm64-uwp" : "overlay-x64-windows";
18   Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, VcPkgInstalled, Triplet, "include"))
20   Объявляет — string LibPath = Path.Combine(ModuleDirectory, VcPkgInstalled, Triplet, "lib");
21   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "proj.lib"))
23 Иначе
23   Если Target.Platform == UnrealTargetPlatform.Mac
25     Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, VcPkgInstalled, "overlay-x64_arm64-osx", "include"))
27     Объявляет — string LibPath = Path.Combine(ModuleDirectory, VcPkgInstalled, "overlay-x64_arm64-osx", "lib");
28     Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libproj.a"))
30   Иначе
30     Если Target.Platform == UnrealTargetPlatform.IOS
32       Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, VcPkgInstalled, "overlay-arm64-ios", "include"))
34       Объявляет — string LibPath = Path.Combine(ModuleDirectory, VcPkgInstalled, "overlay-arm64-ios", "lib");
35       Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libproj.a"))
37     Иначе
37       Если Target.Platform == UnrealTargetPlatform.Linux
39         Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, VcPkgInstalled, "overlay-x64-linux", "include"))
41         Объявляет — string LibPath = Path.Combine(ModuleDirectory, VcPkgInstalled, "overlay-x64-linux", "lib");
42         Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libproj.a"))
44       Иначе
44         Если Target.IsInPlatformGroup(UnrealPlatformGroup.Android)
47           Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, VcPkgInstalled, "overlay-x64-windows", "include"))
49           Объявляет — string[] Triplets = new string[] { "arm64-android", "x64-android", };
55           Перебор — foreach(var Triplet in Triplets)
57             Объявляет — string LibPath = Path.Combine(ModuleDirectory, VcPkgInstalled, Triplet, "lib");
58             Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, "libproj.a"))
```

<a id="sym-2105"></a>

## GeometryCache

Plugins/Runtime/GeometryCache/Source/GeometryCache/GeometryCache.Build.cs, строка 7 · method

```
GeometryCache(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "RenderCore", "RHI", "Niagara", "NiagaraCore" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GeometryCore", "MeshConversion", "MeshDescription", "StaticMeshDescription", "TraceLog", } )
33 Вызывает PublicIncludePathModuleNames.Add("TargetPlatform")
34 Вызывает PrivateIncludePathModuleNames.Add("Shaders")
36 Если Target.bBuildEditor
38   Вызывает PublicIncludePathModuleNames.Add("GeometryCacheEd")
39   Вызывает DynamicallyLoadedModuleNames.Add("GeometryCacheEd")
40   Вызывает PrivateDependencyModuleNames.Add("MeshUtilitiesCommon")
41   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
44 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2106"></a>

## GeometryCacheEd

Plugins/Runtime/GeometryCache/Source/GeometryCacheEd/GeometryCacheEd.Build.cs, строка 7 · method

```
GeometryCacheEd(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "RenderCore", "RHI", "EditorFramework", "EditorWidgets", "UnrealEd", "AssetTools", "GeometryCache", "ToolMenus", "NiagaraEditor", "AdvancedPreviewScene", "SequencerWidgets", "TimeManagement" } )
33 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2107"></a>

## GeometryCacheSequencer

Plugins/Runtime/GeometryCache/Source/GeometryCacheSequencer/GeometryCacheSequencer.Build.cs, строка 7 · method

```
GeometryCacheSequencer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Sequencer", } )
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LevelSequence", "MovieScene", "MovieSceneTracks", "SequencerCore", "Sequencer", "Slate", "SlateCore", "UnrealEd", "GeometryCacheTracks", "GeometryCache" } )
33 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2108"></a>

## GeometryCacheStreamer

Plugins/Runtime/GeometryCache/Source/GeometryCacheStreamer/GeometryCacheStreamer.Build.cs, строка 7 · method

```
GeometryCacheStreamer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "GeometryCache", "Slate", } )
20 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2109"></a>

## GeometryCacheTracks

Plugins/Runtime/GeometryCache/Source/GeometryCacheTracks/GeometryCacheTracks.Build.cs, строка 7 · method

```
GeometryCacheTracks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "GeometryCache", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimGraphRuntime", "TimeManagement", } )
31 Вызывает PublicIncludePathModuleNames.Add("TargetPlatform")
33 Если Target.bBuildEditor
35   Вызывает PublicIncludePathModuleNames.Add("GeometryCacheSequencer")
36   Вызывает DynamicallyLoadedModuleNames.Add("GeometryCacheSequencer")
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", } )
47 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2110"></a>

## DynamicMesh

Plugins/Runtime/GeometryProcessing/Source/DynamicMesh/DynamicMesh.Build.cs, строка 7 · method

```
DynamicMesh(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в NumIncludedBytesPerUnityCPPOverride значение 589824
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryCore", "GeometryAlgorithms", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Eigen", "MeshConversion" } )
31 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2111"></a>

## GeometryAlgorithms

Plugins/Runtime/GeometryProcessing/Source/GeometryAlgorithms/GeometryAlgorithms.Build.cs, строка 7 · method

```
GeometryAlgorithms(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в IWYUSupport значение IWYUSupport.KeepAsIsForNow
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryCore" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Eigen", } )
29 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
32 Объявляет — bool bUseTBB = false;
33 Если bUseTBB && // Note TBB is not supported on all platforms, so we only enable it on windows and mac (Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) || Target.Platform == UnrealTargetPlatform.Mac)
36   Вызывает PrivateDefinitions.Add("FLOAT_TETWILD_USE_TBB")
37   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelTBB" )
42 Записывает в bDisableAutoRTFMInstrumentation значение true
44 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MikkTSpace")
```

<a id="sym-2112"></a>

## MeshFileUtils

Plugins/Runtime/GeometryProcessing/Source/MeshFileUtils/MeshFileUtils.build.cs, строка 7 · method

```
MeshFileUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryCore" } )
21 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2113"></a>

## GeometryScriptingCore

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingCore/GeometryScriptingCore.Build.cs, строка 7 · method

```
GeometryScriptingCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–75

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PhysicsCore", "RenderCore", "GeometryCore", "GeometryFramework", "DynamicMesh" } )
38 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "MeshConversion", "MeshConversionEngineTypes", "GeometryAlgorithms", "ModelingOperators", "ModelingComponents", "PlanarCut", "Chaos", "GeometryCollectionEngine" } )
58 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
66 Если Target.bBuildEditor == true
68   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
69   Вызывает PrivateDependencyModuleNames.Add("ModelingOperatorsEditorOnly")
70   Вызывает PrivateDependencyModuleNames.Add("MeshReductionInterface")
71   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
74 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-2114"></a>

## GeometryScriptingEditor

Plugins/Runtime/GeometryScripting/Source/GeometryScriptingEditor/GeometryScriptingEditor.Build.cs, строка 7 · method

```
GeometryScriptingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–67

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PhysicsCore", "RenderCore", "GeometryCore", "GeometryFramework", "DynamicMesh", "GeometryScriptingCore", "EditorSubsystem" } )
41 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "MeshDescription", "StaticMeshDescription", "MeshConversion", "GeometryAlgorithms", "ModelingOperators", "ModelingComponents", "ModelingComponentsEditorOnly", "EditorFramework", "UnrealEd", "BSPUtils", "ImageCore" } )
60 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2115"></a>

## GoogleCloudMessaging

Plugins/Runtime/GoogleCloudMessaging/Source/GoogleCloudMessaging/GoogleCloudMessaging.Build.cs, строка 9 · method

```
GoogleCloudMessaging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–32

```
11 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "Launch" })
19 Если Target.bBuildEditor
21   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
22   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
25 Если Target.Platform == UnrealTargetPlatform.Android
27   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
28   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "GoogleCloudMessaging_UPL.xml"))
31 Вызывает PublicIncludePathModuleNames.Add("Launch")
```

<a id="sym-2116"></a>

## GooglePAD

Plugins/Runtime/GooglePAD/Source/GooglePAD/GooglePAD.Build.cs, строка 9 · method

```
GooglePAD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–53

```
11 Вызывает PublicIncludePathModuleNames.Add("Launch")
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", } )
32 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
38 Если Target.Platform == UnrealTargetPlatform.Android
40   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
41   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "GooglePAD_APL.xml"))
43   Объявляет — string PlayCoreSDKPath = Path.Combine(ModuleDirectory, "..", "ThirdParty", "play-core-native-sdk");
44   Объявляет — string PlayCoreIncludePath = Path.Combine(PlayCoreSDKPath, "include");
45   Объявляет — string PlayCoreLibPath = Path.Combine(PlayCoreSDKPath, "libs");
47   Объявляет — string NDKVersion = "ndk23.0.7599858";
48   Вызывает PublicAdditionalLibraries.Add(Path.Combine(PlayCoreLibPath, "arm64-v8a", NDKVersion, "c++_static", "libplaycore_static.a"))
49   Вызывает PublicAdditionalLibraries.Add(Path.Combine(PlayCoreLibPath, "x86_64", NDKVersion, "c++_static", "libplaycore_static.a"))
51   Вызывает PrivateIncludePaths.Add(PlayCoreIncludePath)
```

<a id="sym-2117"></a>

## GooglePADEditor

Plugins/Runtime/GooglePAD/Source/GooglePADEditor/GooglePADEditor.Build.cs, строка 7 · method

```
GooglePADEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "UnrealEd", })
```

<a id="sym-2118"></a>

## HDRIBackdrop

Plugins/Runtime/HDRIBackdrop/Source/HDRIBackdrop/HDRIBackdrop.Build.cs, строка 7 · method

```
HDRIBackdrop(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–56

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Projects", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "PlacementMode", // ... add private dependencies that you statically link with here ... } )
50 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2119"></a>

## HPMotionController

Plugins/Runtime/HPMotionController/Source/HPMotionController/HPMotionController.Build.cs, строка 7 · method

```
HPMotionController(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "OpenXRHMD", } )
21 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenXR")
```

<a id="sym-2120"></a>

## HTTPChunkInstaller

Plugins/Runtime/HTTPChunkInstaller/Source/HTTPChunkInstaller.Build.cs, строка 7 · method

```
HTTPChunkInstaller(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BuildPatchServices", "Core", "ApplicationCore", "Engine", "HTTP", "Json", "PakFile", } )
```

<a id="sym-2121"></a>

## HairCardGeneratorFramework

Plugins/Runtime/HairStrands/Source/HairCardGeneratorFramework/HairCardGeneratorFramework.Build.cs, строка 7 · method

```
HairCardGeneratorFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
42 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2122"></a>

## HairStrandsCore

Plugins/Runtime/HairStrands/Source/HairStrandsCore/HairStrandsCore.Build.cs, строка 7 · method

```
HairStrandsCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GeometryCache", "Projects", "MeshDescription", "MovieScene", "NiagaraCore", "NiagaraShader", "DataflowCore", "DataflowEngine", "RenderCore", "Renderer", "VectorVM", "RHI", "TraceLog", "StaticMeshDescription", "Eigen", "ChaosCore", "Chaos", "GeometryCore" })
35 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Niagara", "ChaosCaching" })
42 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Shaders", })
48 Если Target.bBuildEditor == true
50   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DerivedDataCache", "MeshBuilder", "NaniteBuilder" })
58   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", })
```

<a id="sym-2123"></a>

## HairStrandsDataflow

Plugins/Runtime/HairStrands/Source/HairStrandsDataflow/HairStrandsDataflow.Build.cs, строка 7 · method

```
HairStrandsDataflow(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ChaosCore", "Chaos", "DataflowCore", "DataflowEngine", "DataflowEditor", "DataflowNodes", "DataflowEnginePlugin", "HairStrandsCore", "Engine", "GeometryAlgorithms", "GeometryCore", "MeshConversion", "MeshConversionEngineTypes", "MeshDescription", "DynamicMesh", "SkeletalMeshDescription", "SkeletalMeshUtilitiesCommon", "StaticMeshDescription", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-2124"></a>

## HairStrandsDeformer

Plugins/Runtime/HairStrands/Source/HairStrandsDeformer/HairStrandsDeformer.Build.cs, строка 8 · method

```
HairStrandsDeformer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NiagaraCore", "Niagara", "RenderCore", "Renderer", "RHI", "ComputeFramework", "OptimusCore", "HairStrandsCore", "HairStrandsSolver", "Chaos", })
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Shaders", })
34 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(EngineDirectory,"Source/Runtime/Renderer/Private"), } )
```

<a id="sym-2125"></a>

## HairStrandsEditor

Plugins/Runtime/HairStrands/Source/HairStrandsEditor/HairStrandsEditor.Build.cs, строка 7 · method

```
HairStrandsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "Engine", "GeometryCache", "HairStrandsCore", "DataflowCore", "DataflowEngine", "InputCore", "MainFrame", "Slate", "SlateCore", "Projects", "ToolMenus", "ContentBrowser", "UnrealEd", "AssetDefinition", "AssetTools", "EditorInteractiveToolsFramework", "AdvancedPreviewScene", "InputCore", "Renderer", "PropertyEditor", "RHI", "LevelSequence", "MovieScene", "MovieSceneTools", "SequencerCore", "Sequencer", "HairCardGeneratorFramework", "CommonMenuExtensions", "RenderCore", "DataflowEditor", "JsonUtilities", "Json", "ApplicationCore", "ToolWidgets", })
51 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Analytics" })
57 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX" )
```

<a id="sym-2126"></a>

## HairStrandsRuntime

Plugins/Runtime/HairStrands/Source/HairStrandsRuntime/HairStrandsRuntime.Build.cs, строка 7 · method

```
HairStrandsRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "HairStrandsCore" })
```

<a id="sym-2127"></a>

## HairStrandsSolver

Plugins/Runtime/HairStrands/Source/HairStrandsSolver/HairStrandsSolver.Build.cs, строка 7 · method

```
HairStrandsSolver(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "HairStrandsCore", "DataflowCore", "DataflowEngine", "DataflowSimulation", "Engine", "RHI", "RenderCore", "OptimusCore", "ComputeFramework", "ChaosCaching" } )
```

<a id="sym-2128"></a>

## Harmonix

Plugins/Runtime/Harmonix/Source/Harmonix/Harmonix.Build.cs, строка 8 · method

```
Harmonix(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AudioExtensions", "DeveloperSettings" })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", })
```

<a id="sym-2129"></a>

## HarmonixDsp

Plugins/Runtime/Harmonix/Source/HarmonixDsp/HarmonixDsp.Build.cs, строка 7 · method

```
HarmonixDsp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "Core", "CoreUObject", "DeveloperSettings", "HarmonixMidi", "AudioExtensions", "Harmonix" })
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SignalProcessing" })
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.Add("AssetRegistry")
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
37 Вызывает AddHmxDefines()
```

<a id="sym-2130"></a>

## AddHmxDefines

Plugins/Runtime/Harmonix/Source/HarmonixDsp/HarmonixDsp.Build.cs, строка 40 · method

```
AddHmxDefines()
```

AST · строки 40–44

```
42 Вызывает PublicDefinitions.Add("SIMD_IN_DEBUG=1")
43 Вызывает PublicDefinitions.Add("FUSION_VOICE_DEBUG_DUMP_ENABLED=0")
```

<a id="sym-2131"></a>

## HarmonixDspEditor

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/HarmonixDspEditor.Build.cs, строка 7 · method

```
HarmonixDspEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "DeveloperSettings" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioEditor", "ContentBrowser", "CurveEditor", "Engine", "EditorWidgets", "EditorScriptingUtilities", "Harmonix", "HarmonixEditor", "HarmonixMidi", "HarmonixDsp", "UnrealEd", "Json", "AssetRegistry", "AssetDefinition", "AssetTools", "PropertyEditor", "DetailCustomizations", "Slate", "SlateCore", "Settings", "ToolMenus", "InputCore" } )
```

<a id="sym-2132"></a>

## HarmonixDspTests

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/HarmonixDspTests.Build.cs, строка 7 · method

```
HarmonixDspTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateIncludePaths.Add(System.IO.Path.Combine(GetModuleDirectory("HarmonixDspEditor"), "Private"))
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "UnrealEd", "HarmonixDsp", "HarmonixDspEditor", "HarmonixMidi", "Projects", "SignalProcessing", "Json" } )
```

<a id="sym-2133"></a>

## HarmonixEditor

Plugins/Runtime/Harmonix/Source/HarmonixEditor/HarmonixEditor.Build.cs, строка 7 · method

```
HarmonixEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "EditorWidgets", "Harmonix", "UnrealEd", "PropertyEditor", "Slate", "SlateCore", "Settings", "InputCore" } )
```

<a id="sym-2134"></a>

## HarmonixMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/HarmonixMetasound.Build.cs, строка 7 · method

```
HarmonixMetasound(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
13 Записывает в IWYUSupport значение IWYUSupport.None
15 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "Core", "CoreUObject", "MusicEnvironment", "TimeManagement", "MovieScene", "MetasoundStandardNodes", "HarmonixDsp", "HarmonixMidi", "Harmonix" })
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "MetasoundEngine", "MetasoundGraphCore", "MetasoundFrontend", "MetasoundGenerator", "SignalProcessing" })
42 Если Target.bBuildEditor == true
44   Вызывает PrivateDependencyModuleNames.Add("AssetRegistry")
45   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
48 Вызывает PrivateDefinitions.AddRange( new string[] { "METASOUND_PLUGIN=Harmonix", "METASOUND_MODULE=HarmonixMetasound" } )
```

<a id="sym-2135"></a>

## HarmonixMetasoundEditor

Plugins/Runtime/Harmonix/Source/HarmonixMetasoundEditor/HarmonixMetasoundEditor.Build.cs, строка 7 · method

```
HarmonixMetasoundEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "PropertyEditor" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "UnrealEd", "HarmonixMidi", "UnrealEd", "AssetDefinition", "HarmonixMetasound", "MetasoundEditor", "MetasoundFrontend", "MetasoundGraphCore", "DetailCustomizations", "Projects" } )
```

<a id="sym-2136"></a>

## HarmonixMetasoundTests

Plugins/Runtime/Harmonix/Source/HarmonixMetasoundTests/HarmonixMetasoundTests.Build.cs, строка 7 · method

```
HarmonixMetasoundTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "FunctionalTesting", "UnrealEd", "AudioExtensions", "MetasoundEngine", "MetasoundEngineTest", "MetasoundFrontend", "MetasoundGenerator", "MetasoundGraphCore", "MetasoundStandardNodes", "HarmonixDsp", "HarmonixMetasound", "HarmonixMidi", "Projects", "SignalProcessing" } )
```

<a id="sym-2137"></a>

## HarmonixMidi

Plugins/Runtime/Harmonix/Source/HarmonixMidi/HarmonixMidi.Build.cs, строка 7 · method

```
HarmonixMidi(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TimeManagement", "MusicEnvironment", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "Engine", "Harmonix", })
29 Если Target.bBuildEditor == true
31   Вызывает PrivateDependencyModuleNames.Add("AssetRegistry")
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2138"></a>

## HarmonixMidiEditor

Plugins/Runtime/Harmonix/Source/HarmonixMidiEditor/HarmonixMidiEditor.Build.cs, строка 7 · method

```
HarmonixMidiEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "PropertyEditor", "GraphEditor", "EditorStyle", "Settings", "BlueprintGraph", "EditorFramework" } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "UnrealEd", "HarmonixMidi", "AssetDefinition", "DetailCustomizations", "InputCore", "ContentBrowser", "AssetTools", "ToolMenus", } )
```

<a id="sym-2139"></a>

## HarmonixMidiTests

Plugins/Runtime/Harmonix/Source/HarmonixMidiTests/HarmonixMidiTests.Build.cs, строка 8 · method

```
HarmonixMidiTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "HarmonixMidi", } )
```

<a id="sym-2140"></a>

## IOSDeviceProfileSelector

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSDeviceProfileSelector/IOSDeviceProfileSelector.Build.cs, строка 7 · method

```
IOSDeviceProfileSelector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
```

<a id="sym-2141"></a>

## IOSPreviewDeviceProfileSelector

Plugins/Runtime/IOSDeviceProfileSelector/Source/IOSPreviewDeviceProfileSelector/IOSPreviewDeviceProfileSelector.Build.cs, строка 9 · method

```
IOSPreviewDeviceProfileSelector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–43

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "RHI", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "JsonUtilities", "PIEPreviewDeviceSpecification", "Projects", } )
33 Если IsPlatformAvailable(UnrealTargetPlatform.IOS) && (Target.Type == TargetType.Editor) && (Target.Platform == UnrealTargetPlatform.Win64 || (Target.Platform == UnrealTargetPlatform.Mac))
35   Вызывает PrivateDefinitions.Add("WITH_IOS_DEVICE_DETECTION=1")
36   Вызывает PublicIncludePathModuleNames.Add("IOSTargetPlatformControls")
37   Вызывает PrivateDependencyModuleNames.Add("IOSTargetPlatformControls")
40 Иначе
41   Вызывает PrivateDefinitions.Add("WITH_IOS_DEVICE_DETECTION=0")
```

<a id="sym-2142"></a>

## IOSReplayKit

Plugins/Runtime/IOSReplayKit/Source/IOSReplayKit/IOSReplayKit.Build.cs, строка 9 · method

```
IOSReplayKit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine" })
20 Если Target.bBuildEditor
22   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
23   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
26 Если Target.Platform == UnrealTargetPlatform.IOS
28   Вызывает PublicFrameworks.AddRange( new string[]{ "ReplayKit" })
32   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
33   Вызывает AdditionalPropertiesForReceipt.Add("IOSPlugin", Path.Combine(PluginPath, "IOSReplayKit_UPL.xml"))
```

<a id="sym-2143"></a>

## InputDebugging

Plugins/Runtime/InputDebugging/Source/InputDebugging/InputDebugging.Build.cs, строка 7 · method

```
InputDebugging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", } )
21 Если Target.bBuildEditor
23   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "UnrealEd" } )
```

<a id="sym-2144"></a>

## InputDebuggingEditor

Plugins/Runtime/InputDebugging/Source/InputDebuggingEditor/InputDebuggingEditor.Build.cs, строка 7 · method

```
InputDebuggingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "Engine", "MainFrame", "Slate", "SlateCore", } )
```

<a id="sym-2145"></a>

## InstancedActors

Plugins/Runtime/InstancedActors/Source/InstancedActors/InstancedActors.Build.cs, строка 7 · method

```
InstancedActors(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTags", "MassCore", "MassEntity", "MassCommon", "MassActors", "MassRepresentation", "MassSpawner", "MassLOD", "MassSmartObjects", "MassSignals", "DataRegistry", "DeveloperSettings", "NetCore", "GameFeatures" } )
33 Если Target.bBuildEditor == true
35   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
38 Если Target.Configuration != UnrealTargetConfiguration.Shipping
40   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "MassGameplayDebug" } )
48 Вызывает SetupGameplayDebuggerSupport(Target)
49 Вызывает SetupIrisSupport(Target)
```

<a id="sym-2146"></a>

## InstancedActorsEditor

Plugins/Runtime/InstancedActors/Source/InstancedActorsEditor/InstancedActorsEditor.Build.cs, строка 7 · method

```
InstancedActorsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "LevelEditor", "SlateCore", "Slate", "LevelEditor", "InstancedActors", "MassCore", "MassEntity", "EditorSubsystem" } )
```

<a id="sym-2147"></a>

## InstancedActorsTestSuite

Plugins/Runtime/InstancedActors/Source/InstancedActorsTestSuite/InstancedActorsTestSuite.Build.cs, строка 9 · method

```
InstancedActorsTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–22

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InstancedActors", "AITestSuite", } )
```

<a id="sym-2148"></a>

## LevelStreamingPersistence

Plugins/Runtime/LevelStreamingPersistence/Source/LevelStreamingPersistence/LevelStreamingPersistence.Build.cs, строка 7 · method

```
LevelStreamingPersistence(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyPath", "DeveloperSettings" } )
```

<a id="sym-2149"></a>

## LinuxDeviceProfileSelector

Plugins/Runtime/LinuxDeviceProfileSelector/Source/LinuxDeviceProfileSelector/LinuxDeviceProfileSelector.Build.cs, строка 7 · method

```
LinuxDeviceProfileSelector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "HeadMountedDisplay", } )
```

<a id="sym-2150"></a>

## LiveLinkOverNDisplay

Plugins/Runtime/LiveLinkOvernDisplay/Source/LiveLinkOverNDisplay/LiveLinkOverNDisplay.Build.cs, строка 8 · method

```
LiveLinkOverNDisplay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "Engine", "LiveLinkInterface", })
25 Если Target.bBuildEditor == true
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Settings" })
```

<a id="sym-2151"></a>

## LocationServicesAndroidEditor

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidEditor/LocationServicesAndroidEditor.Build.cs, строка 7 · method

```
LocationServicesAndroidEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AndroidPermission" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
26 Если Target.Type == TargetType.Editor
28   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Settings", } )
35   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
```

<a id="sym-2152"></a>

## LocationServicesAndroidImpl

Plugins/Runtime/LocationServicesAndroidImpl/Source/LocationServicesAndroidImpl/LocationServicesAndroidImpl.Build.cs, строка 9 · method

```
LocationServicesAndroidImpl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–51

```
11 Вызывает PublicIncludePathModuleNames.AddRange ( new string[] { "LocationServicesBPLibrary", "LocationServicesAndroidImpl", "AndroidPermission" } )
21 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Launch", "LocationServicesBPLibrary", // ... add private dependencies that you statically link with here ... } )
31 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "LocationServicesBPLibrary", // ... add private dependencies that you statically link with here ... } )
46 Если Target.Platform == UnrealTargetPlatform.Android
48   Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
49   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "LocationServicesAndroidImpl_UPL.xml"))
```

<a id="sym-2153"></a>

## LocationServicesBPLibrary

Plugins/Runtime/LocationServicesBPLibrary/Source/LocationServicesBPLibrary/LocationServicesBPLibrary.Build.cs, строка 7 · method

```
LocationServicesBPLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2154"></a>

## LocationServicesIOSEditor

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSEditor/LocationServicesIOSEditor.Build.cs, строка 7 · method

```
LocationServicesIOSEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
25 Если Target.Type == TargetType.Editor
27   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Settings", } )
34   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
```

<a id="sym-2155"></a>

## LocationServicesIOSImpl

Plugins/Runtime/LocationServicesIOSImpl/Source/LocationServicesIOSImpl/LocationServicesIOSImpl.Build.cs, строка 9 · method

```
LocationServicesIOSImpl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–56

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PublicIncludePathModuleNames.AddRange ( new string[] { "LocationServicesBPLibrary", "LocationServicesIOSImpl" } )
22 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Launch", "LocationServicesBPLibrary" // ... add private dependencies that you statically link with here ... } )
32 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "LocationServicesBPLibrary", // ... add private dependencies that you statically link with here ... } )
46 Если Target.Platform == UnrealTargetPlatform.IOS
48   Вызывает PublicFrameworks.AddRange ( new string[] { "CoreLocation", } )
```

<a id="sym-2156"></a>

## MIDIDevice

Plugins/Runtime/MIDIDevice/Source/MIDIDevice/MIDIDevice.Build.cs, строка 7 · method

```
MIDIDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
16 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "portmidi")
```

<a id="sym-2157"></a>

## MassActors

Plugins/Runtime/MassGameplay/Source/MassActors/MassActors.Build.cs, строка 7 · method

```
MassActors(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MassCore", "MassEntity", "AIModule", "MassCommon", "MassMovement", "MassSpawner", "MassSimulation", "MassReplication", "MassSignals", "NetCore", } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2158"></a>

## MassCharacterTrajectory

Plugins/Runtime/MassGameplay/Source/MassCharacterTrajectory/MassCharacterTrajectory.Build.cs, строка 7 · method

```
MassCharacterTrajectory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MassCore", "MassEntity", "MassCommon", "MassMovement", "PoseSearch", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MassSpawner", } )
```

<a id="sym-2159"></a>

## MassCommon

Plugins/Runtime/MassGameplay/Source/MassCommon/MassCommon.Build.cs, строка 7 · method

```
MassCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "MassCore", "MassEntity", "MassEngine", } )
25 Если Target.bBuildEditor == true
27   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2160"></a>

## MassEQS

Plugins/Runtime/MassGameplay/Source/MassEQS/MassEQS.Build.cs, строка 9 · method

```
MassEQS(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–30

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicIncludePaths.AddRange( new string[] { } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "MassCommon", "MassCore", "MassEntity", "MassSignals", } )
```

<a id="sym-2161"></a>

## MassGameplayDebug

Plugins/Runtime/MassGameplay/Source/MassGameplayDebug/MassGameplayDebug.Build.cs, строка 7 · method

```
MassGameplayDebug(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "MassCore", "MassEntity", "NavigationSystem", "StateTreeModule", "MassActors", "MassCommon", "MassMovement", "MassSmartObjects", "MassSpawner", "MassSimulation", "MassRepresentation", "MassLOD", } )
34 Если Target.bBuildEditor == true
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
37   Вызывает PublicDependencyModuleNames.Add("MassEntityEditor")
40 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-2162"></a>

## MassGameplayEditor

Plugins/Runtime/MassGameplay/Source/MassGameplayEditor/MassGameplayEditor.Build.cs, строка 7 · method

```
MassGameplayEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicIncludePaths.AddRange( new string[] { } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "AssetTools", "UnrealEd", "Slate", "SlateCore", "PropertyEditor", "MassSpawner", "MassCore", "MassEntity", "MassEntityEditor", "MassActors", "DetailCustomizations", "ComponentVisualizers", "Projects", "EditorSubsystem", } )
42 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "GraphEditor", "KismetWidgets", "PropertyEditor", "AIGraph", "ToolMenus", "DataValidation", } )
```

<a id="sym-2163"></a>

## MassGameplayExternalTraits

Plugins/Runtime/MassGameplay/Source/MassGameplayExternalTraits/MassGameplayExternalTraits.Build.cs, строка 7 · method

```
MassGameplayExternalTraits(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MassCore", "MassEntity", } )
```

<a id="sym-2164"></a>

## MassGameplayTestSuite

Plugins/Runtime/MassGameplay/Source/MassGameplayTestSuite/MassGameplayTestSuite.Build.cs, строка 9 · method

```
MassGameplayTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicIncludePaths.AddRange( new string[] { } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AITestSuite", "MassCore", "MassEntity", "MassEntityTestSuite", "MassLOD", "MassMovement", "MassSpawner", "MassCharacterTrajectory", "PoseSearch", } )
```

<a id="sym-2165"></a>

## MassLOD

Plugins/Runtime/MassGameplay/Source/MassLOD/MassLOD.Build.cs, строка 7 · method

```
MassLOD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "MassCore", "MassEntity", "MassCommon", "MassSimulation", "MassSpawner" } )
27 Если Target.bBuildEditor == true
29   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2166"></a>

## MassMovement

Plugins/Runtime/MassGameplay/Source/MassMovement/MassMovement.Build.cs, строка 7 · method

```
MassMovement(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "MassCore", "MassEntity", "Core", "CoreUObject", "Engine", "MassCommon", "MassLOD", "MassSignals", "MassSpawner", "NavigationSystem", "ZoneGraph", "ZoneGraphAnnotations", } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2167"></a>

## MassMovementEditor

Plugins/Runtime/MassGameplay/Source/MassMovementEditor/MassMovementEditor.Build.cs, строка 7 · method

```
MassMovementEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "AssetTools", "EditorFramework", "UnrealEd", "RHI", "Slate", "SlateCore", "PropertyEditor", "DetailCustomizations", "MassCore", "MassEntity", "MassCommon", "MassMovement", } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "KismetWidgets", "ToolMenus", "AppFramework", "Projects", } )
```

<a id="sym-2168"></a>

## MassReplication

Plugins/Runtime/MassGameplay/Source/MassReplication/MassReplication.Build.cs, строка 7 · method

```
MassReplication(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "MassCore", "MassEntity", "MassCommon", "MassSimulation", "MassSpawner", "MassLOD", "NetCore", "MassMovement", "ZoneGraph" } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2169"></a>

## MassRepresentation

Plugins/Runtime/MassGameplay/Source/MassRepresentation/MassRepresentation.Build.cs, строка 7 · method

```
MassRepresentation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "MassCore", "MassEntity", "MassCommon", "MassActors", "MassSpawner", "MassReplication", "MassLOD", "MassSimulation", "RenderCore", "RHI", "MassMovement", "MassSignals", } )
34 Если Target.bBuildEditor == true
36   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
37   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2170"></a>

## MassSimulation

Plugins/Runtime/MassGameplay/Source/MassSimulation/MassSimulation.Build.cs, строка 7 · method

```
MassSimulation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MassCommon", "NavigationSystem", "MassCore", "MassEntity", } )
25 Если Target.bBuildEditor == true
27   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
28   Вызывает PrivateDependencyModuleNames.Add("MassEntityEditor")
```

<a id="sym-2171"></a>

## MassSmartObjects

Plugins/Runtime/MassGameplay/Source/MassSmartObjects/MassSmartObjects.Build.cs, строка 7 · method

```
MassSmartObjects(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MassCore", "MassEntity", "Core", "CoreUObject", "Engine", "GameplayTags", "MassCommon", "MassLOD", "MassMovement", "MassSignals", "MassSimulation", "MassSpawner", "SmartObjectsModule", "ZoneGraph", "ZoneGraphAnnotations", "MassGameplayExternalTraits" } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MassActors" } )
```

<a id="sym-2172"></a>

## MassSpawner

Plugins/Runtime/MassGameplay/Source/MassSpawner/MassSpawner.Build.cs, строка 7 · method

```
MassSpawner(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "MassCore", "MassEntity", "MassCommon", "MassSimulation", "ZoneGraph", } )
27 Если Target.bBuildEditor == true
29   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "Slate" } )
36   Вызывает PublicDependencyModuleNames.Add("MassEntityEditor")
38   Вызывает PrivateIncludePathModuleNames.Add("MassGameplayEditor")
39   Вызывает DynamicallyLoadedModuleNames.Add("MassGameplayEditor")
```

<a id="sym-2173"></a>

## MeshModelingTools

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingTools/MeshModelingTools.Build.cs, строка 7 · method

```
MeshModelingTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "InteractiveToolsFramework", "GeometryCore", "GeometryFramework", "GeometryAlgorithms", "DynamicMesh", "MeshConversion", "MeshDescription", "StaticMeshDescription", "ModelingComponents", "ModelingOperators", // ... add other public dependencies that you statically link with here ... } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "SlateCore", // ... add private dependencies that you statically link with here ... } )
40 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-2174"></a>

## MeshModelingToolsEditorOnly

Plugins/Runtime/MeshModelingToolset/Source/MeshModelingToolsEditorOnly/MeshModelingToolsEditorOnly.Build.cs, строка 7 · method

```
MeshModelingToolsEditorOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "GeometryCore", "GeometryFramework", "DynamicMesh", "MeshConversion", "MeshModelingTools", "ModelingComponents", "ModelingComponentsEditorOnly", "ModelingOperators", "ModelingOperatorsEditorOnly", "PropertyEditor", "SkeletalMeshUtilitiesCommon", "SkeletalMeshModifiers" // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "RenderCore", "InputCore", "UnrealEd", "Persona", "AdvancedPreviewScene", "SceneOutliner", "Slate", "Json", "ApplicationCore", "SlateCore", "ToolWidgets" // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2175"></a>

## ModelingComponents

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponents/ModelingComponents.Build.cs, строка 7 · method

```
ModelingComponents(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PhysicsCore", "InteractiveToolsFramework", "MeshDescription", "StaticMeshDescription", "GeometryCore", "GeometryFramework", "GeometryAlgorithms", "DynamicMesh", "MeshConversion", "ModelingOperators", "DeveloperSettings", // ... add other public dependencies that you statically link with here ... } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Chaos", "Engine", "RenderCore", "RHI", "ImageWriteQueue", "SkeletalMeshDescription", // FSkeletalMeshAttributes::DefaultSkinWeightProfileName "SlateCore", "ImageCore", "PlanarCut", "GeometryCollectionEngine", "MeshConversionEngineTypes", "GeometryCache" // ... add private dependencies that you statically link with here ... } )
48 Если Target.bCompileAgainstEditor
50   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "Slate" })
58 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2176"></a>

## ModelingComponentsEditorOnly

Plugins/Runtime/MeshModelingToolset/Source/ModelingComponentsEditorOnly/ModelingComponentsEditorOnly.Build.cs, строка 7 · method

```
ModelingComponentsEditorOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "GeometryCore", "GeometryFramework", "GeometryAlgorithms", "DynamicMesh", "MeshConversion", "ModelingOperators", "ModelingComponents" // ... add other public dependencies that you statically link with here ... } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BSPUtils", "CoreUObject", "Engine", "InputCore", "RenderCore", "PhysicsCore", "Slate", "RHI", "AssetTools", "UnrealEd", "SkeletalMeshUtilitiesCommon", // required for asset factories, "SkeletalMeshModifiers" } )
48 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.Platform == UnrealTargetPlatform.Mac || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
50   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "OpenSubdiv", } )
58 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2177"></a>

## ModelingOperators

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperators/ModelingOperators.Build.cs, строка 7 · method

```
ModelingOperators(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", "GeometryCore", "DynamicMesh", "MeshConversion", "GeometryAlgorithms", // required for constrained Delaunay triangulation "SkeletalMeshDescription", "TextureUtilitiesCommon", // required for UDIM manipulation // ... add other public dependencies that you statically link with here ... } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", // ... add private dependencies that you statically link with here ... } )
33 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2178"></a>

## ModelingOperatorsEditorOnly

Plugins/Runtime/MeshModelingToolset/Source/ModelingOperatorsEditorOnly/ModelingOperatorsEditorOnly.Build.cs, строка 7 · method

```
ModelingOperatorsEditorOnly(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", "MeshDescription", "StaticMeshDescription", "ModelingOperators", "GeometryCore", "DynamicMesh", "MeshConversion", "GeometryAlgorithms", // required for constrained Delaunay triangulation, and MikkT "MeshUtilitiesCommon", // required by uvlayoutop // ... add other public dependencies that you statically link with here ... } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "MeshBuilder", "MeshReductionInterface", // for UE standard simplification "MeshUtilities", // for tangents calculation } )
39 Объявляет — bool bWithProxyLOD = Target.Platform == UnrealTargetPlatform.Win64;
40 Вызывает PrivateDefinitions.Add("WITH_PROXYLOD=" + (bWithProxyLOD ? '1' : '0'))
41 Если bWithProxyLOD
43   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ProxyLODMeshReduction", // currently Win64-only } )
51 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
59 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MikkTSpace")
```

<a id="sym-2179"></a>

## SkeletalMeshModifiers

Plugins/Runtime/MeshModelingToolset/Source/SkeletalMeshModifiers/SkeletalMeshModifiers.build.cs, строка 7 · method

```
SkeletalMeshModifiers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshDescription", "SkeletalMeshDescription", "SkeletalMeshUtilitiesCommon", "RenderCore", "CoreUObject", "Engine", "ApplicationCore", "SlateCore", "Slate", "UnrealEd", "ToolWidgets", "GeometryFramework", "GeometryCore" } )
40 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2180"></a>

## DummyMeshReconstructor

Plugins/Runtime/MeshReconstruction/DummyMeshReconstructor/Source/DummyMeshReconstructor/DummyMeshReconstructor.Build.cs, строка 7 · method

```
DummyMeshReconstructor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "MRMesh", } )
```

<a id="sym-2181"></a>

## MetasoundEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/MetasoundEditor.Build.cs, строка 10 · method

```
MetasoundEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–72

```
12 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AssetTools", "AppFramework", "AudioExtensions", "AudioSynesthesia", "ContentBrowser", "ContentBrowserAssetDataSource", "ContentBrowserData", "EditorWidgets", "Kismet", "KismetWidgets", "MetasoundEngine", "MetasoundFrontend", "MetasoundGenerator", "MetasoundGraphCore", "MetasoundStandardNodes", "Projects", "SignalProcessing", "SubobjectEditor", "ToolMenus", "ToolWidgets", "WaveTable", "WaveTableEditor" } )
41 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "ApplicationCore", "AudioAnalyzer", "AudioEditor", "AudioMixer", "AudioWidgets", "AssetDefinition", "ClassViewer", "ContentBrowser", "Core", "CoreUObject", "DetailCustomizations", "EditorFramework", "EditorStyle", "EditorSubsystem", "Engine", "GraphEditor", "InputCore", "ModelViewViewModel", "PropertyEditor", "RenderCore", "Slate", "SlateCore", "StructUtilsEditor", "UMG", "UnrealEd" } )
```

<a id="sym-2182"></a>

## MetasoundEngine

Plugins/Runtime/Metasound/Source/MetasoundEngine/MetasoundEngine.Build.cs, строка 10 · method

```
MetasoundEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–53

```
12 Вызывает PrivateIncludePathModuleNames.AddRange ( new string[] { "AVEncoder", } )
20 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AssetRegistry", "AudioExtensions", "AudioMixer", "MetasoundGraphCore", "MetasoundGenerator", "SignalProcessing", "AudioChannelAgnosticCore", "Projects" } )
35 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "MetasoundFrontend", "MetasoundStandardNodes", "Serialization", "AudioPlatformConfiguration", "WaveTable" } )
51 Вызывает PrivateDefinitions.Add("METASOUND_PLUGIN=Metasound")
52 Вызывает PrivateDefinitions.Add("METASOUND_MODULE=MetasoundEngine")
```

<a id="sym-2183"></a>

## MetasoundEngineTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/MetasoundEngineTest.Build.cs, строка 10 · method

```
MetasoundEngineTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–64

```
12 Вызывает PrivateDefinitions.AddRange( new string[] { "METASOUND_PLUGIN=Metasound", "METASOUND_MODULE=MetasoundEngineTest" } )
20 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "CQTest", "Engine", "AudioExtensions", "AudioChannelAgnosticCore", "AudioMixer", "SignalProcessing", "Projects", "AutomationDriver", "InputCore", "Slate", "SlateCore" } )
40 Если Target.bBuildEditor
42   Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "MetasoundEditor", "PropertyEditor", "UnrealEd" } )
53 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "MetasoundGraphCore", "MetasoundGenerator", "MetasoundFrontend", "MetasoundEngine", "MetasoundStandardNodes" } )
```

<a id="sym-2184"></a>

## MetasoundFrontend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/MetasoundFrontend.Build.cs, строка 10 · method

```
MetasoundFrontend(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–60

```
12 Записывает в NumIncludedBytesPerUnityCPPOverride значение 294912
14 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "AudioExtensions", "Core", "CoreUObject", "Json", "JsonUtilities", "Serialization", "SignalProcessing", "MetasoundGraphCore", "AudioChannelAgnosticCore", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", // For IPluginManager })
36 Если Target.bBuildWithEditorOnlyData
38   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore" } )
53 Вызывает PublicDefinitions.Add("UE_METASOUND_DISABLE_5_6_NODE_REGISTRATION_DEPRECATION_WARNINGS=0")
55 Вызывает PrivateDefinitions.Add("METASOUND_PLUGIN=Metasound")
56 Вызывает PrivateDefinitions.Add("METASOUND_MODULE=MetasoundFrontend")
59 Записывает в bValidateExperimentalApi значение false
```

<a id="sym-2185"></a>

## MetasoundGenerator

Plugins/Runtime/Metasound/Source/MetasoundGenerator/MetasoundGenerator.Build.cs, строка 10 · method

```
MetasoundGenerator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–32

```
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SignalProcessing", "Engine", "AudioExtensions", "TraceLog", "AudioChannelAgnosticCore" } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AudioMixer", "MetasoundGraphCore", "MetasoundStandardNodes", "MetasoundFrontend" } )
```

<a id="sym-2186"></a>

## MetasoundGraphCore

Plugins/Runtime/Metasound/Source/MetasoundGraphCore/MetasoundGraphCore.Build.cs, строка 10 · method

```
MetasoundGraphCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–29

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SignalProcessing", "AudioExtensions" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MathCore", "TraceLog" } )
```

<a id="sym-2187"></a>

## MetasoundStandardNodes

Plugins/Runtime/Metasound/Source/MetasoundStandardNodes/MetasoundStandardNodes.Build.cs, строка 10 · method

```
MetasoundStandardNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–41

```
12 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "AudioExtensions", "Core", "MetasoundFrontend", "Serialization", "SignalProcessing" } )
24 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "CoreUObject", "MetasoundGraphCore" } )
33 Записывает в NumIncludedBytesPerUnityCPPOverride значение 120 * 1024
35 Вызывает PrivateDefinitions.AddRange( new string[] { "METASOUND_PLUGIN=Metasound", "METASOUND_MODULE=MetasoundStandardNodes" })
```

<a id="sym-2188"></a>

## GDKPackageChunkInstall

Plugins/Runtime/Microsoft/GDKPackageChunkInstall/Source/GDKPackageChunkInstall/GDKPackageChunkInstall.Build.cs, строка 7 · method

```
GDKPackageChunkInstall(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "GRDK", "GDKPackageManifest", "GDKRuntime", } )
```

<a id="sym-2189"></a>

## GDKVirtualKeyboard

Plugins/Runtime/Microsoft/GDKVirtualKeyboard/Source/GDKVirtualKeyboard/GDKVirtualKeyboard.Build.cs, строка 8 · method

```
GDKVirtualKeyboard(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–20

```
10 Вызывает PrivateDependencyModuleNames.AddAll( "SlateCore", "Slate", "GDKRuntime", "GRDK" )
17 Вызывает PublicDependencyModuleNames.AddAll( "Core" )
```

<a id="sym-2190"></a>

## MakeBinariesPath

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/MicrosoftSpatialSound.Build.cs, строка 9 · method

```
MakeBinariesPath(ReadOnlyTargetRules Target, string EngineDir, string LibraryName)
```

AST · строки 9–20

```
11 Объявляет — string BinariesDir = System.IO.Path.Combine(EngineDir, "Binaries", "ThirdParty", LibraryName);
13 Объявляет — string Config = (Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT) ? "Debug" : "Release";
14 Объявляет — string Arch = Target.Architecture.WindowsLibDir;
15 Объявляет — string SubPath = System.IO.Path.Combine(Platform, Config, Arch);
17 Объявляет — string BinariesPath = System.IO.Path.Combine(BinariesDir, SubPath);
19 Возвращает BinariesPath
```

<a id="sym-2191"></a>

## MicrosoftSpatialSound

Plugins/Runtime/MicrosoftSpatialAudio/Source/MicrosoftSpatialSound/MicrosoftSpatialSound.Build.cs, строка 22 · method

```
MicrosoftSpatialSound(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 22–69

```
24 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
26 Вызывает PublicIncludePaths.AddRange( new string[] { } )
31 Объявляет — string EngineDir = System.IO.Path.GetFullPath(Target.RelativeEnginePath);
33 Объявляет — string LibraryName = "SpatialAudioClientInterop";
34 Объявляет — string BinariesPath = MakeBinariesPath(Target, EngineDir, LibraryName);
35 Объявляет — string lib = String.Format("{0}.lib", LibraryName);
36 Объявляет — string dll = String.Format("{0}.dll", LibraryName);
38 Если bSupportedPlatform
40   Вызывает PublicAdditionalLibraries.Add(System.IO.Path.Combine(BinariesPath, lib))
41   Вызывает PublicDelayLoadDLLs.Add(dll)
42   Вызывает RuntimeDependencies.Add(System.IO.Path.Combine(BinariesPath, dll))
45 Вызывает PrivateIncludePaths.AddRange( new string[] { System.IO.Path.Combine(EngineDir, "Source/ThirdParty/SpatialAudioClientInterop"), } )
52 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AudioExtensions" } )
61 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
68 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
```

<a id="sym-2192"></a>

## MixedRealityCaptureFramework

Plugins/Runtime/MixedRealityCaptureFramework/Source/MixedRealityCaptureFramework/MixedRealityCaptureFramework.Build.cs, строка 7 · method

```
MixedRealityCaptureFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MediaAssets" } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Media", "HeadMountedDisplay", "InputCore", "MediaUtils", "RenderCore", "OpenCVLensDistortion", "OpenCVHelper", "XRBase", } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
34   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2193"></a>

## MobilePatchingUtils

Plugins/Runtime/MobilePatchingUtils/Source/MobilePatchingUtils/MobilePatchingUtils.Build.cs, строка 7 · method

```
MobilePatchingUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "PakFile", "HTTP", "BuildPatchServices" })
```

<a id="sym-2194"></a>

## ModelViewViewModel

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModel/ModelViewViewModel.Build.cs, строка 9 · method

```
ModelViewViewModel(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–45

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "FieldNotification", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", "UMG", })
28 Если Target.bBuildEditor
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", })
37 Если Target.Configuration == UnrealTargetConfiguration.Test || Target.Configuration == UnrealTargetConfiguration.Shipping
39   Вызывает PublicDefinitions.Add("UE_WITH_MVVM_DEBUGGING=0")
42 Иначе
43   Вызывает PublicDefinitions.Add("UE_WITH_MVVM_DEBUGGING=1")
```

<a id="sym-2195"></a>

## ModelViewViewModelAssetSearch

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelAssetSearch/ModelViewViewModelAssetSearch.Build.cs, строка 9 · method

```
ModelViewViewModelAssetSearch(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–27

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetSearch", "Core", "CoreUObject", "ModelViewViewModel", "ModelViewViewModelBlueprint", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "UMGEditor", })
```

<a id="sym-2196"></a>

## ModelViewViewModelBlueprint

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelBlueprint/ModelViewViewModelBlueprint.Build.cs, строка 9 · method

```
ModelViewViewModelBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–37

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "FieldNotification", "ModelViewViewModel", })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "EnhancedInput", "Kismet", "KismetCompiler", "PropertyEditor", "PropertyPath", "SlateCore", "Slate", "UMG", "UMGEditor", "UnrealEd", })
```

<a id="sym-2197"></a>

## ModelViewViewModelDebugger

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebugger/ModelViewViewModelDebugger.Build.cs, строка 9 · method

```
ModelViewViewModelDebugger(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–27

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "FieldNotification", "ModelViewViewModel", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", "UMG", })
```

<a id="sym-2198"></a>

## ModelViewViewModelDebuggerEditor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelDebuggerEditor/ModelViewViewModelDebuggerEditor.Build.cs, строка 9 · method

```
ModelViewViewModelDebuggerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Записывает в ShortName значение "MVVMDebuggerEditor"
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ModelViewViewModel", "ModelViewViewModelDebugger", })
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "LevelEditor", "MessageLog", "Projects", "SlateCore", "Slate", "ToolMenus", "ToolWidgets", "WorkspaceMenuStructure", })
```

<a id="sym-2199"></a>

## ModelViewViewModelEditor

Plugins/Runtime/ModelViewViewModel/Source/ModelViewViewModelEditor/ModelViewViewModelEditor.Build.cs, строка 9 · method

```
ModelViewViewModelEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–49

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "EnhancedInput", "BlueprintGraph", "Core", "CoreUObject", "EditorSubsystem", "FieldNotification", "KismetCompiler", "ModelViewViewModel", "ModelViewViewModelBlueprint", "PropertyPath", })
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedWidgets", "ApplicationCore", "AssetTools", "EditorWidgets", "GraphEditor", "InputCore", "Kismet", "MessageLog", "Projects", "PropertyEditor", "StatusBar", "SlateCore", "Slate", "ToolMenus", "ToolWidgets", "UnrealEd", "UMG", "UMGEditor", })
```

<a id="sym-2200"></a>

## ModularGameplay

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/ModularGameplay.Build.cs, строка 7 · method

```
ModularGameplay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "GameplayTags", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", } )
30 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-2201"></a>

## ModularViewports

Plugins/Runtime/ModularViewports/Source/ModularViewports/ModularViewports.Build.cs, строка 7 · method

```
ModularViewports(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в bAllowUETypesInNamespaces значение true
11 Вызывает PublicDependencyModuleNames.AddRange([ "Core", "CoreUObject", "DeveloperSettings", "Engine", "UMG", ])
19 Вызывает PrivateDependencyModuleNames.AddRange([ "ApplicationCore", "EngineSettings", "InputCore", "RenderCore", "Renderer", "RHI", "Slate", "SlateCore", ])
30 Если Target.bBuildEditor
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2202"></a>

## MsQuicRuntime

Plugins/Runtime/MsQuic/Source/MsQuicRuntime.Build.cs, строка 7 · method

```
MsQuicRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MsQuic" } )
```

<a id="sym-2203"></a>

## MultiServerConfiguration

Plugins/Runtime/MultiServerReplication/Source/MultiServerConfiguration/MultiServerConfiguration.Build.cs, строка 7 · method

```
MultiServerConfiguration(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
```

<a id="sym-2204"></a>

## MultiServerReplication

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/MultiServerReplication.Build.cs, строка 7 · method

```
MultiServerReplication(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CoreOnline", "Engine", "NetCore", "MultiServerConfiguration", "IrisCore", "Sockets" } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "OnlineSubsystemUtils" } )
28 Записывает в bAllowUETypesInNamespaces значение true
```

<a id="sym-2205"></a>

## MusicEnvironment

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/MusicEnvironment.Build.cs, строка 7 · method

```
MusicEnvironment(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "TimeManagement", "GameplayTags", "MovieScene", } )
```

<a id="sym-2206"></a>

## MusicEnvironmentEditor

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentEditor/MusicEnvironmentEditor.Build.cs, строка 7 · method

```
MusicEnvironmentEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MusicEnvironment", "PropertyEditor", "Slate", "SlateCore" } )
```

<a id="sym-2207"></a>

## MusicEnvironmentTests

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironmentTests/MusicEnvironmentTests.Build.cs, строка 7 · method

```
MusicEnvironmentTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MusicEnvironment", } )
```

<a id="sym-2208"></a>

## NavCorridor

Plugins/Runtime/NavCorridor/Source/NavCorridor/NavCorridor.Build.cs, строка 7 · method

```
NavCorridor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AIModule", "Core", "CoreUObject", "Engine", "NavigationSystem", } )
```

<a id="sym-2209"></a>

## NetworkPrediction

Plugins/Runtime/NetworkPrediction/Source/NetworkPrediction/NetworkPrediction.Build.cs, строка 7 · method

```
NetworkPrediction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "Engine", "RenderCore", "PhysicsCore", "Chaos", "TraceLog" } )
24 Если Target.Type == TargetType.Editor
25   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", })
32 Вызывает SetupIrisSupport(Target)
```

<a id="sym-2210"></a>

## NetworkPredictionExtras

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtras/NetworkPredictionExtras.Build.cs, строка 7 · method

```
NetworkPredictionExtras(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "NetworkPrediction", "Core", "CoreUObject", "Engine", "RenderCore", "InputCore", "PhysicsCore", "Chaos", "Engine" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "NetCore", "TraceLog", "Engine" } )
33 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
40 Если Target.Type == TargetType.Editor
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", })
```

<a id="sym-2211"></a>

## NetworkPredictionExtrasLatentLoad

Plugins/Runtime/NetworkPredictionExtras/Source/NetworkPredictionExtrasLatentLoad/NetworkPredictionExtrasLatentLoad.Build.cs, строка 7 · method

```
NetworkPredictionExtrasLatentLoad(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в ShortName значение "NetPredExtrasLL"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "NetworkPrediction", "Core", "CoreUObject", "Engine", "RenderCore", "InputCore", "PhysicsCore", "Chaos", "Engine" } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TraceLog", "Engine" } )
35 Если Target.Type == TargetType.Editor
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", })
```

<a id="sym-2212"></a>

## NetworkPredictionInsights

Plugins/Runtime/NetworkPredictionInsights/Source/NetworkPredictionInsights/NetworkPredictionInsights.Build.cs, строка 7 · method

```
NetworkPredictionInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "SlateCore", "Slate", "TraceLog", "TraceAnalysis", "TraceServices", "TraceInsights", "TraceInsightsCore", "AssetRegistry", "ApplicationCore", })
26 Если Target.bCompileAgainstEngine
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "CoreUObject", })
36 Если Target.Type == TargetType.Editor
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "EditorWidgets", })
```

<a id="sym-2213"></a>

## GeForceNOWWrapper

Plugins/Runtime/Nvidia/GeForceNOWWrapper/Source/GeForceNOWWrapper.Build.cs, строка 8 · method

```
GeForceNOWWrapper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Вызывает PublicSystemIncludePaths.Add( Target.UEThirdPartySourceDirectory + "NVIDIA/GeForceNOW/include" )
14 Вызывает StaticAnalyzerDisabledCheckers.Add("unix.Malloc")
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "GeForceNOW", "Slate" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SlateCore" } )
30 Объявляет — bool bNVGFN = Target.Type != TargetRules.TargetType.Server && Target.Type != TargetRules.TargetType.Program && Target.Configuration != UnrealTargetConfiguration.Unknown && Target.Configuration != UnrealTargetConfiguration.Debug && Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64;
37 Вызывает PublicDefinitions.Add("NV_GEFORCENOW=" + (bNVGFN ? 1 : 0))
```

<a id="sym-2214"></a>

## Reflex

Plugins/Runtime/Nvidia/Reflex/Source/Reflex.Build.cs, строка 9 · method

```
Reflex(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–30

```
11 Вызывает PublicDependencyModuleNames.AddRange([ "Core", "Engine", "RHI", "CoreUObject", "SlateCore", "Slate" ])
20 Вызывает PrivateIncludePathModuleNames.AddRange([ "D3D11RHI", "D3D12RHI" ])
26 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAPI")
29 Вызывает PrivateIncludePaths.Add(Path.Combine(ModuleDirectory, "ThirdParty"))
```

<a id="sym-2215"></a>

## OSC

Plugins/Runtime/OSC/Source/OSC/OSC.Build.cs, строка 7 · method

```
OSC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "Networking", "Sockets", } )
```

<a id="sym-2216"></a>

## OpenCVHelper

Plugins/Runtime/OpenCV/Source/OpenCVHelper/OpenCVHelper.Build.cs, строка 7 · method

```
OpenCVHelper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "OpenCV", "Projects", } )
```

<a id="sym-2217"></a>

## OpenCV

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/OpenCV.Build.cs, строка 8 · method

```
OpenCV(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–67

```
10 Записывает в Type значение ModuleType.External
12 Объявляет — string PlatformDir = Target.Platform.ToString();
13 Объявляет — string IncPath = Path.Combine(ModuleDirectory, "include");
14 Объявляет — string BinaryPath = Path.GetFullPath(Path.Combine(ModuleDirectory, "../../../Binaries/ThirdParty", PlatformDir));
16 Если Target.Platform == UnrealTargetPlatform.Win64
18   Если Target.Architecture == UnrealArch.Arm64
21     Записывает в PlatformDir значение "WinArm64"
24   Вызывает PublicSystemIncludePaths.Add(IncPath)
26   Объявляет — string LibPath = Path.Combine(ModuleDirectory, "lib", PlatformDir);
27   Объявляет — string LibName = "opencv_world455";
29   Если Target.Configuration == UnrealTargetConfiguration.Debug && Target.bDebugBuildsActuallyUseDebugCRT
32     Обновляет LibName операцией += с "d"
35   Вызывает PublicAdditionalLibraries.Add(Path.Combine(LibPath, LibName + ".lib"))
36   Объявляет — string DLLName = LibName + ".dll";
37   Вызывает PublicDelayLoadDLLs.Add(DLLName)
38   Вызывает RuntimeDependencies.Add(Path.Combine(BinaryPath, DLLName))
39   Вызывает PublicDefinitions.Add("WITH_OPENCV=1")
40   Вызывает PublicDefinitions.Add("OPENCV_PLATFORM_PATH=Binaries/ThirdParty/" + PlatformDir)
41   Вызывает PublicDefinitions.Add("OPENCV_DLL_NAME=" + DLLName)
43 Иначе
43   Если Target.Platform == UnrealTargetPlatform.Linux
45     Вызывает PublicSystemIncludePaths.Add(IncPath)
47     Объявляет — string LibName = "libopencv_world.so";
48     Вызывает PublicAdditionalLibraries.Add(Path.Combine(BinaryPath, LibName))
49     Вызывает PublicRuntimeLibraryPaths.Add(BinaryPath)
50     Вызывает RuntimeDependencies.Add(Path.Combine(BinaryPath, LibName))
51     Вызывает RuntimeDependencies.Add(Path.Combine(BinaryPath, "libopencv_world.so.405"))
52     Вызывает PublicDefinitions.Add("WITH_OPENCV=1")
54   Иначе
54     Если Target.Platform == UnrealTargetPlatform.Mac
56       Вызывает PublicSystemIncludePaths.Add(IncPath)
58       Объявляет — string VersionedDylibName = "libopencv_world.4.5.5.dylib";
59       Вызывает PublicAdditionalLibraries.Add(Path.Combine(BinaryPath, VersionedDylibName))
60       Вызывает RuntimeDependencies.Add(Path.Combine(BinaryPath, VersionedDylibName))
61       Вызывает PublicDefinitions.Add("WITH_OPENCV=1")
64     Иначе
65       Вызывает PublicDefinitions.Add("WITH_OPENCV=0")
```

<a id="sym-2218"></a>

## OpenXRAR

Plugins/Runtime/OpenXR/Source/OpenXRAR/OpenXRAR.Build.cs, строка 8 · method

```
OpenXRAR(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "MRMesh" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ApplicationCore", "HeadMountedDisplay", "AugmentedReality", "RenderCore", "RHI", "Projects", "OpenXRHMD", "XRBase", } )
34 Если Target.bBuildEditor == true
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
39 Если Target.Platform == UnrealTargetPlatform.Win64
43 Вызывает PublicIncludePathModuleNames.Add("OpenXR")
```

<a id="sym-2219"></a>

## OpenXREditor

Plugins/Runtime/OpenXR/Source/OpenXREditor/OpenXREditor.Build.cs, строка 7 · method

```
OpenXREditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "UnrealEd", "OpenXRHMD", "OpenXRInput" } )
```

<a id="sym-2220"></a>

## OpenXRHMD

Plugins/Runtime/OpenXR/Source/OpenXRHMD/OpenXRHMD.Build.cs, строка 7 · method

```
OpenXRHMD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–101

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "OpenXR" } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "HeadMountedDisplay", "XRBase", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "BuildSettings", "InputCore", "RHI", "RenderCore", "Renderer", "RenderCore", "Slate", "SlateCore", "AugmentedReality", "EngineSettings", "DeveloperSettings", } )
44 Если Target.bBuildEditor == true
46   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
47   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
50 Если Target.Platform == UnrealTargetPlatform.Win64
52   Вызывает PrivateDefinitions.Add("OPENXRHMD_HAVE_DX11")
53   Вызывает PrivateDefinitions.Add("OPENXRHMD_HAVE_DX12")
55   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "D3D11RHI", "D3D12RHI" })
60   Если !bUsePrecompiled || Target.LinkType == TargetLinkType.Monolithic
62     Вызывает PublicDependencyModuleNames.AddRange(new string[] { "DX11", "DX12" })
69 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Android
71   Если Target.Platform == UnrealTargetPlatform.Win64
73     Вызывает PrivateDefinitions.Add("OPENXRHMD_HAVE_OPENGL")
76   Если Target.Platform == UnrealTargetPlatform.Android
78     Вызывает PrivateDefinitions.Add("OPENXRHMD_HAVE_OPENGLES")
81   Вызывает PublicDependencyModuleNames.Add("OpenGLDrv")
83   Если !bUsePrecompiled || Target.LinkType == TargetLinkType.Monolithic
85     Вызывает PublicDependencyModuleNames.Add("OpenGL")
89 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Android || Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
92   Вызывает PrivateDefinitions.Add("OPENXRHMD_HAVE_VULKAN")
94   Вызывает PublicDependencyModuleNames.Add("VulkanRHI")
96   Если !bUsePrecompiled || Target.LinkType == TargetLinkType.Monolithic
98     Вызывает PublicDependencyModuleNames.Add("Vulkan")
```

<a id="sym-2221"></a>

## OpenXRInput

Plugins/Runtime/OpenXR/Source/OpenXRInput/OpenXRInput.Build.cs, строка 9 · method

```
OpenXRInput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–37

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "InputDevice", "InputCore", "HeadMountedDisplay", "XRBase", "OpenXRHMD", } )
26 Вызывает PublicDependencyModuleNames.Add("EnhancedInput")
28 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenXR")
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
33   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
34   Вызывает PrivateDependencyModuleNames.Add("InputEditor")
35   Вызывает PrivateDependencyModuleNames.Add("SourceControl")
```

<a id="sym-2222"></a>

## OpenXREyeTracker

Plugins/Runtime/OpenXREyeTracker/Source/OpenXREyeTracker/OpenXREyeTracker.Build.cs, строка 7 · method

```
OpenXREyeTracker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
10 Вызывает PublicDependencyModuleNames.Add("EyeTracker")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "InputDevice", "InputCore", "HeadMountedDisplay", "OpenXRHMD", "OpenXRInput", "XRBase" } )
28 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenXR")
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2223"></a>

## OpenXRHandTracking

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTracking/OpenXRHandTracking.Build.cs, строка 7 · method

```
OpenXRHandTracking(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
10 Вызывает PublicDependencyModuleNames.Add("InputDevice")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "HeadMountedDisplay", "XRBase", "InputCore", "LiveLinkAnimationCore", "LiveLinkInterface", "OpenXRHMD", "OpenXRInput", "Slate", "SlateCore", "ApplicationCore" } )
31 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenXR")
33 Если Target.bBuildEditor == true
35   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
37   Вызывает PrivateDependencyModuleNames.Add("InputEditor")
```

<a id="sym-2224"></a>

## OpenXRHandTrackingEditor

Plugins/Runtime/OpenXRHandTracking/Source/OpenXRHandTrackingEditor/OpenXRHandTrackingEditor.Build.cs, строка 7 · method

```
OpenXRHandTrackingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "UnrealEd", "OpenXRHandTracking" } )
```

<a id="sym-2225"></a>

## OpenXRMsftHandInteraction

Plugins/Runtime/OpenXRMsftHandInteraction/Source/OpenXRMsftHandInteraction/OpenXRMsftHandInteraction.Build.cs, строка 10 · method

```
OpenXRMsftHandInteraction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–25

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "OpenXRHMD", "InputCore", } )
24 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenXR")
```

<a id="sym-2226"></a>

## OpenXRViveTracker

Plugins/Runtime/OpenXRViveTracker/Source/OpenXRViveTracker/OpenXRViveTracker.Build.cs, строка 10 · method

```
OpenXRViveTracker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–43

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "InputDevice" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "HeadMountedDisplay", "XRBase", "InputCore", "OpenXRHMD", "OpenXRInput", "Slate", "SlateCore", "ApplicationCore" } )
36 Вызывает PrivateIncludePathModuleNames.Add("OpenXR")
37 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenXR")
39 Если Target.bBuildEditor == true
41   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2227"></a>

## OptionalMobileFeaturesBPLibrary

Plugins/Runtime/OptionalMobileFeaturesBPLibrary/Source/OptionalMobileFeaturesBPLibrary/OptionalMobileFeaturesBPLibrary.Build.cs, строка 7 · method

```
OptionalMobileFeaturesBPLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", // ... add private dependencies that you statically link with here ... } )
27 Записывает в ShortName значение "OptMobFeatBPLib"
```

<a id="sym-2228"></a>

## PICOController

Plugins/Runtime/PICOController/Source/PICOController.Build.cs, строка 7 · method

```
PICOController(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "OpenXRHMD", } )
21 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenXR")
```

<a id="sym-2229"></a>

## AESGCMHandlerComponent

Plugins/Runtime/PacketHandlers/AESGCMHandlerComponent/Source/AESGCMHandlerComponent.Build.cs, строка 8 · method

```
AESGCMHandlerComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PacketHandler", "PlatformCrypto", "PlatformCryptoContext", "NetCore" } )
```

<a id="sym-2230"></a>

## AESHandlerComponent

Plugins/Runtime/PacketHandlers/AESHandlerComponent/Source/AESHandlerComponent.Build.cs, строка 8 · method

```
AESHandlerComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–19

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PacketHandler", "PlatformCrypto", "PlatformCryptoContext", } )
```

<a id="sym-2231"></a>

## DTLSHandlerComponent

Plugins/Runtime/PacketHandlers/DTLSHandlerComponent/Source/DTLSHandlerComponent.Build.cs, строка 8 · method

```
DTLSHandlerComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "PacketHandler", "Engine", } )
21 Если bPlatformSupportsOpenSSL
23   Вызывает PublicDefinitions.Add("UE_WITH_DTLS=1")
25   Вызывает PublicDependencyModuleNames.Add("SSL")
26   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
29 Иначе
30   Вызывает PublicDefinitions.Add("UE_WITH_DTLS=0")
31   Вызывает PrivateDefinitions.Add("WITH_SSL=0")
```

<a id="sym-2232"></a>

## PreLoadScreenMoviePlayer

Plugins/Runtime/PreLoadScreenMoviePlayer/Source/PreLoadScreenMoviePlayer/PreLoadScreenMoviePlayer.Build.cs, строка 9 · method

```
PreLoadScreenMoviePlayer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RHI", "RenderCore", "MoviePlayer", "Slate", "SlateCore", "InputCore", "Projects", "HTTP", "BuildPatchServices", "Json", "Engine", "RenderCore", "ApplicationCore", "Analytics", "AnalyticsET", "PreLoadScreen", "MoviePlayer", "CoreUObject", } )
```

<a id="sym-2233"></a>

## ProceduralMeshComponent

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponent/ProceduralMeshComponent.Build.cs, строка 7 · method

```
ProceduralMeshComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MeshDescription", "RenderCore", "RHI", "StaticMeshDescription", "PhysicsCore" } )
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Shaders", })
```

<a id="sym-2234"></a>

## ProceduralMeshComponentEditor

Plugins/Runtime/ProceduralMeshComponent/Source/ProceduralMeshComponentEditor/ProceduralMeshComponentEditor.Build.cs, строка 7 · method

```
ProceduralMeshComponentEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "Engine", "EditorFramework", "UnrealEd", "PropertyEditor", "RenderCore", "RHI", "ProceduralMeshComponent", "MeshDescription", "StaticMeshDescription", "AssetTools", "AssetRegistry" } )
```

<a id="sym-2235"></a>

## PropertyAccessEditor

Plugins/Runtime/PropertyAccess/Source/PropertyAccessEditor/PropertyAccessEditor.Build.cs, строка 7 · method

```
PropertyAccessEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GraphEditor", "BlueprintGraph", "Engine", "UnrealEd", "SlateCore", "InputCore", "KismetWidgets", "PropertyPath", "AnimGraph", } )
```

<a id="sym-2236"></a>

## PropertyBindingUtils

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtils/PropertyBindingUtils.Build.cs, строка 7 · method

```
PropertyBindingUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "RenderCore", "InputCore" } )
25 Если Target.bBuildEditor
27   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "UnrealEd", "BlueprintGraph", } )
```

<a id="sym-2237"></a>

## PropertyBindingUtilsEditor

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsEditor/PropertyBindingUtilsEditor.Build.cs, строка 9 · method

```
PropertyBindingUtilsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–31

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "EditorFramework", "Engine", "InputCore", "PropertyBindingUtils", "Slate", "SlateCore", "UnrealEd", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "StructUtilsEditor", } )
```

<a id="sym-2238"></a>

## PropertyBindingUtilsTestSuite

Plugins/Runtime/PropertyBindingUtils/Source/PropertyBindingUtilsTestSuite/PropertyBindingUtilsTestSuite.Build.cs, строка 9 · method

```
PropertyBindingUtilsTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–26

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "PropertyBindingUtils", "AITestSuite", } )
21 Если Target.bBuildEditor == true
23   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
24   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2239"></a>

## RenderTrace

Plugins/Runtime/RenderTrace/Source/RenderTrace.Build.cs, строка 8 · method

```
RenderTrace(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "DeveloperSettings", "Engine", "Projects", "RHI", "RenderCore", "Renderer", } )
28 Вызывает SetupModulePhysicsSupport(Target)
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "MaterialUtilities", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-2240"></a>

## ReplicationGraph

Plugins/Runtime/ReplicationGraph/Source/ReplicationGraph.Build.cs, строка 7 · method

```
ReplicationGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "Engine", "EngineSettings", "PerfCounters" } )
20 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
22 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-2241"></a>

## ReplicationSystemTestPlugin

Plugins/Runtime/ReplicationSystemTestPlugin/Source/ReplicationSystemTestPlugin.Build.cs, строка 10 · method

```
ReplicationSystemTestPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–63

```
13 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
15 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(GetModuleDirectory("IrisCore"), "Private"), } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Projects", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "NetCore", } )
39 Если Target.IsTestTarget
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LowLevelTestsRunner", } )
48 Иначе
48   Если Target.Platform != UnrealTargetPlatform.LinuxArm64
51     Вызывает PrivateDependencyModuleNames.Add("Catch2")
54   Иначе
55     Вызывает PrivateIncludePathModuleNames.Add("Catch2")
58 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
60 Вызывает PrivateDefinitions.Add(String.Format("UE_NET_WITH_LOW_LEVEL_TESTS={0}", Target.ExplicitTestsTarget ? "1" : "0"))
62 Вызывает SetupIrisSupport(Target)
```

<a id="sym-2242"></a>

## ResonanceAudio

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudio/ResonanceAudio.Build.cs, строка 12 · method

```
ResonanceAudio(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 12–91

```
14 Записывает в IWYUSupport значение IWYUSupport.KeepAsIsForNow
16 Записывает в PrivatePCHHeaderFile значение "Private/ResonanceAudioPrivatePCH.h"
18 Объявляет — string ResonanceAudioPath = ModuleDirectory + "/Private/ResonanceAudioLibrary";
19 Объявляет — string ResonanceAudioLibraryPath = ModuleDirectory + "/Private/ResonanceAudioLibrary/resonance_audio";
20 Объявляет — string PFFTPath = ModuleDirectory + "/Private/ResonanceAudioLibrary/third_party/pfft";
22 Вызывает PublicIncludePaths.AddRange( new string[] { } )
27 Вызывает PrivateIncludePaths.AddRange( new string[] { ResonanceAudioPath, ResonanceAudioLibraryPath, PFFTPath, System.IO.Path.Combine(GetModuleDirectory("AudioMixer"), "Private"), } )
36 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioMixer", "SoundFieldRendering", "ProceduralMeshComponent", } )
47 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TargetPlatform" } )
53 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "Projects", "AudioExtensions" } )
61 Если Target.bBuildEditor == true
63   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
64   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
65   Вызывает PrivateDependencyModuleNames.Add("Landscape")
68 Записывает в CppCompileWarningSettings.ShadowVariableWarningLevel значение WarningLevel.Off
70 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile", "Eigen" )
77 Если bSupportsProceduralMesh
79   Вызывает PrivateDependencyModuleNames.Add("ProceduralMeshComponent")
80   Вызывает PrivateDefinitions.Add("SUPPORTS_PROCEDURAL_MESH=1")
83 Иначе
84   Вызывает PrivateDefinitions.Add("SUPPORTS_PROCEDURAL_MESH=0")
87 Если Target.Platform == UnrealTargetPlatform.Android
89   Вызывает PrivateDefinitions.Add("PFFFT_SIMD_DISABLE=1")
```

<a id="sym-2243"></a>

## ResonanceAudioEditor

Plugins/Runtime/ResonanceAudio/Source/ResonanceAudioEditor/ResonanceAudioEditor.Build.cs, строка 11 · method

```
ResonanceAudioEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–51

```
13 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(GetModuleDirectory("ResonanceAudio"), "Private"), Path.Combine(GetModuleDirectory("ResonanceAudio"), "Private", "ResonanceAudioLibrary"), Path.Combine(GetModuleDirectory("ResonanceAudio"), "Private", "ResonanceAudioLibrary", "resonance_audio"), } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "UnrealEd", "LevelEditor", "RenderCore", "RHI", "AudioEditor", "AudioMixer", "ResonanceAudio" } )
38 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Slate", "SlateCore", "EditorFramework", "Landscape", "PropertyEditor", "Projects", "Eigen" } )
```

<a id="sym-2244"></a>

## RigVM

Plugins/Runtime/RigVM/Source/RigVM/RigVM.Build.cs, строка 8 · method

```
RigVM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDirectory,"Source/ThirdParty/AHEasing/AHEasing-1.3.2"))
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimGraphRuntime", "AnimationCore", "Core", "CoreUObject", "DeveloperSettings", "Engine", "Projects", "TraceLog", "RewindDebuggerRuntimeInterface", } )
28 Если Target.bBuildEditor == true
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "BlueprintGraph", "StructUtilsEditor", "AssetTools" } )
```

<a id="sym-2245"></a>

## RigVMDeveloper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/RigVMDeveloper.Build.cs, строка 8 · method

```
RigVMDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–56

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigVM", "VisualGraphUtils", "KismetCompiler", "Projects", "Json", "Scribble", "AssetTools", "AnimationCore" } )
28 Если Target.bBuildEditor == true
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "Slate", "SlateCore", "MessageLog", "BlueprintGraph", "GraphEditor", "ApplicationCore", } )
44   Объявляет — bool bAddBlueprintEditorDependency = true;
45   Вызывает PublicDefinitions.Add("WITH_RIGVMLEGACYEDITOR=" + (bAddBlueprintEditorDependency ? '1' : '0'))
46   Если bAddBlueprintEditorDependency
48     Вызывает PrivateDependencyModuleNames.Add("Kismet")
51   Вызывает PrivateIncludePathModuleNames.Add("RigVMEditor")
52   Вызывает DynamicallyLoadedModuleNames.Add("RigVMEditor")
54 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDirectory,"Source/ThirdParty/inja/inja-3.5.0/single_include"))
55 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDirectory,"Source/ThirdParty/inja/inja-3.5.0/third_party/include"))
```

<a id="sym-2246"></a>

## RigVMEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/RigVMEditor.Build.cs, строка 7 · method

```
RigVMEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–75

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RigVM", "RigVMDeveloper", "SlateCore", "BlueprintGraph", "GraphEditor", "UnrealEd", "Slate", "SlateCore", "RenderCore", "RHI", "UMG", "InputCore", "ToolWidgets", "KismetCompiler", "KismetWidgets", "AnimationWidgets", "ApplicationCore", "AppFramework", "AnimationCore", "PropertyEditor", "ToolMenus", "MessageLog", "StructUtilsEditor", "ContentBrowser", "ContentBrowserData", "EditorFramework", "AnimationEditorWidgets", "WidgetRegistration", "TraceAnalysis", "TraceLog", "TraceServices", "RewindDebuggerInterface", "GameplayInsights", "Scribble", "ScribbleEditor", "PythonScriptPlugin" } )
55 Объявляет — bool bAddBlueprintEditorDependency = true;
56 Вызывает PublicDefinitions.Add("WITH_RIGVMLEGACYEDITOR=" + (bAddBlueprintEditorDependency ? '1' : '0'))
57 Если bAddBlueprintEditorDependency
59   Вызывает PublicDependencyModuleNames.Add("Kismet")
62 Иначе
63   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ApplicationCore", "FieldNotification", "InputCore", "Json", "JsonUtilities", "ToolWidgets", "TraceLog", "WorkspaceMenuStructure" })
```

<a id="sym-2247"></a>

## EditorScriptableToolsFramework

Plugins/Runtime/ScriptableToolsFramework/Source/EditorScriptableToolsFramework/EditorScriptableToolsFramework.Build.cs, строка 7 · method

```
EditorScriptableToolsFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PhysicsCore", "RenderCore", "GeometryCore", "InteractiveToolsFramework", "ScriptableToolsFramework" } )
39 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "UnrealEd" } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2248"></a>

## ScriptableToolsFramework

Plugins/Runtime/ScriptableToolsFramework/Source/ScriptableToolsFramework/ScriptableToolsFramework.Build.cs, строка 7 · method

```
ScriptableToolsFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PhysicsCore", "RenderCore", "GeometryCore", "InputCore", "InteractiveToolsFramework", "ModelingComponents", "UMG", } )
42 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Slate", "SlateCore", } )
51 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2249"></a>

## SignificanceManager

Plugins/Runtime/SignificanceManager/Source/SignificanceManager/SignificanceManager.Build.cs, строка 7 · method

```
SignificanceManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EngineSettings" } )
```

<a id="sym-2250"></a>

## SkeletalMerging

Plugins/Runtime/SkeletalMerging/Source/SkeletalMerging/SkeletalMerging.build.cs, строка 7 · method

```
SkeletalMerging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
```

<a id="sym-2251"></a>

## SmartObjectsEditorModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsEditorModule/SmartObjectsEditorModule.Build.cs, строка 7 · method

```
SmartObjectsEditorModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "Core", "CoreUObject", "Engine", "GameplayTags", "SmartObjectsModule", "SourceControl", "UnrealEd", "WorldConditions", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "BlueprintGraph", "ComponentVisualizers", "InputCore", "PropertyAccessEditor", "PropertyBindingUtils", "PropertyBindingUtilsEditor", "PropertyEditor", "RenderCore", "Slate", "SlateCore", "StructUtilsEditor", "ToolWidgets", "ToolMenus" } )
```

<a id="sym-2252"></a>

## SmartObjectsModule

Plugins/Runtime/SmartObjects/Source/SmartObjectsModule/SmartObjectsModule.Build.cs, строка 7 · method

```
SmartObjectsModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "AIModule", "GameplayTags", "GameplayAbilities", "RHI", "WorldConditions", "NavigationSystem", "TargetingSystem", "PropertyBindingUtils", "MassCore", "MassEntity", } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "InputCore" } )
42 Если Target.bBuildEditor
44   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "UnrealEd", "BlueprintGraph", } )
52 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-2253"></a>

## SmartObjectsTestSuite

Plugins/Runtime/SmartObjects/Source/SmartObjectsTestSuite/SmartObjectsTestSuite.Build.cs, строка 7 · method

```
SmartObjectsTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
11 Вызывает PublicIncludePaths.AddRange( new string[] { } )
16 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core", "CoreUObject", "Engine", "SmartObjectsModule", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "AITestSuite", "GameplayTags", "WorldConditions", } )
33 Если Target.bBuildEditor
35   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2254"></a>

## SoundCueTemplates

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplates/SoundCueTemplates.Build.cs, строка 7 · method

```
SoundCueTemplates(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "DeveloperSettings" } )
```

<a id="sym-2255"></a>

## SoundCueTemplatesEditor

Plugins/Runtime/SoundCueTemplates/Source/SoundCueTemplatesEditor/SoundCueTemplatesEditor.Build.cs, строка 7 · method

```
SoundCueTemplatesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "SoundCueTemplates", "AudioEditor", "AssetDefinition", "ToolMenus" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "GameProjectGeneration", "UnrealEd", "Slate", "SlateCore", "ContentBrowser" } )
36 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools" } )
```

<a id="sym-2256"></a>

## SoundFields

Plugins/Runtime/SoundFields/Source/SoundFields/SoundFields.Build.cs, строка 8 · method

```
SoundFields(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "SignalProcessing", "SoundFieldRendering", "AudioExtensions" } )
30 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
```

<a id="sym-2257"></a>

## SoundMod

Plugins/Runtime/SoundMod/Source/SoundMod/SoundMod.Build.cs, строка 7 · method

```
SoundMod(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "Core", "CoreUObject", "Engine", } )
19 Вызывает PublicDefinitions.AddRange( new string[] { "BUILDING_STATIC" } )
25 Если Target.Platform == UnrealTargetPlatform.Win64
30   Если Target.WindowsPlatform.bNeedsLegacyStdioDefinitionsLib
32     Вызывает PublicSystemLibraries.Add("legacy_stdio_definitions.lib")
37 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "coremod")
```

<a id="sym-2258"></a>

## SoundModImporter

Plugins/Runtime/SoundMod/Source/SoundModImporter/SoundModImporter.Build.cs, строка 7 · method

```
SoundModImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SlateCore", "Slate", "SoundMod", "EditorFramework", "UnrealEd", "ToolMenus", })
22 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", })
27 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "AssetRegistry" })
33 Вызывает PublicDefinitions.AddRange( new string[] { "BUILDING_STATIC" } )
40 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "coremod")
```

<a id="sym-2259"></a>

## SoundUtilities

Plugins/Runtime/SoundUtilities/Source/SoundUtilities/SoundUtilities.Build.cs, строка 7 · method

```
SoundUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioMixer", "UMG", "Slate", "SlateCore", "InputCore", "Projects" } )
```

<a id="sym-2260"></a>

## SoundUtilitiesEditor

Plugins/Runtime/SoundUtilities/Source/SoundUtilitiesEditor/SoundUtilitiesEditor.Build.cs, строка 7 · method

```
SoundUtilitiesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EditorFramework", "UnrealEd", "AssetDefinition", "AudioEditor", "SoundUtilities", "AudioMixer", "Slate", "SlateCore", "ContentBrowser", "ToolMenus", } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "AudioEditor", } )
```

<a id="sym-2261"></a>

## Soundscape

Plugins/Runtime/Soundscape/Source/SoundScape/SoundScape.Build.cs, строка 7 · method

```
Soundscape(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "GameplayTags", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2262"></a>

## SoundscapeEditor

Plugins/Runtime/Soundscape/Source/SoundScapeEditor/SoundScapeEditor.Build.cs, строка 7 · method

```
SoundscapeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Soundscape", "AudioMixer", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "CoreUObject", "Engine", "Slate", "SlateCore", "UnrealEd", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2263"></a>

## Spatialization

Plugins/Runtime/Spatialization/Source/Spatialization/Spatialization.Build.cs, строка 8 · method

```
Spatialization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "SignalProcessing", "AudioExtensions" } )
30 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
```

<a id="sym-2264"></a>

## SpatializationEditor

Plugins/Runtime/Spatialization/Source/SpatializationEditor/SpatializationEditor.Build.cs, строка 8 · method

```
SpatializationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AudioEditor" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "CoreUObject", "EditorFramework", "Engine", "AudioMixer", "LevelEditor", "Spatialization", "UnrealEd" } )
35 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
```

<a id="sym-2265"></a>

## StateTreeDeveloper

Plugins/Runtime/StateTree/Source/StateTreeDeveloper/StateTreeDeveloper.Build.cs, строка 9 · method

```
StateTreeDeveloper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–42

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Записывает в bAllowUETypesInNamespaces значение true
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "SlateCore", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "InputCore", "Slate", "StateTreeModule", } )
30 Вызывает SetupStateTreeDebuggingSupport(Target)
32 Если IsStateTreeTraceRecordingSupported(Target)
34   Вызывает PublicDependencyModuleNames.AddRange( new [] { "RewindDebuggerRuntimeInterface", "TraceLog" } )
```

<a id="sym-2266"></a>

## StateTreeEditorModule

Plugins/Runtime/StateTree/Source/StateTreeEditorModule/StateTreeEditorModule.Build.cs, строка 7 · method

```
StateTreeEditorModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–85

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
11 Записывает в bAllowUETypesInNamespaces значение true
13 Вызывает PublicIncludePaths.AddRange( new string[] { } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "AssetTools", "EditorFramework", "UnrealEd", "Slate", "SlateCore", "EditorStyle", "PropertyEditor", "StateTreeDeveloper", "StateTreeModule", "SourceControl", "Projects", "BlueprintGraph", "PropertyBindingUtils", "PropertyBindingUtilsEditor", "PropertyAccessEditor", "StructUtilsEditor", "GameplayTags", "EditorSubsystem" } )
45 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "RenderCore", "GraphEditor", "KismetWidgets", "PropertyPath", "SourceCodeAccess", "ToolMenus", "ToolWidgets", "TraceLog", "TraceServices", "ApplicationCore", "DeveloperSettings", "GameplayInsights", "RewindDebuggerInterface", "DetailCustomizations", "AppFramework", "Kismet", "KismetCompiler", "EditorInteractiveToolsFramework", "EditorWidgets", "InteractiveToolsFramework", } )
71 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "MessageLog", })
76 Если (Target.Configuration != UnrealTargetConfiguration.Shipping || Target.bBuildEditor) && Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop)
79   Вызывает PublicDefinitions.Add("WITH_STATETREE_TRACE_DEBUGGER=1")
82 Иначе
83   Вызывает PublicDefinitions.Add("WITH_STATETREE_TRACE_DEBUGGER=0")
```

<a id="sym-2267"></a>

## StateTreeModuleBase

Plugins/Runtime/StateTree/Source/StateTreeModule/StateTreeModule.Build.cs, строка 7 · method

```
StateTreeModuleBase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–8

```
8 Пустое тело функции.
```

<a id="sym-2268"></a>

## IsStateTreeTraceRecordingSupported

Plugins/Runtime/StateTree/Source/StateTreeModule/StateTreeModule.Build.cs, строка 13 · method

```
IsStateTreeTraceRecordingSupported(ReadOnlyTargetRules target)
```

AST · строки 13–17

```
16 Возвращает (Target.Configuration != UnrealTargetConfiguration.Shipping || Target.bBuildEditor)
```

<a id="sym-2269"></a>

## IsStateTreeDebuggerSupported

Plugins/Runtime/StateTree/Source/StateTreeModule/StateTreeModule.Build.cs, строка 22 · method

```
IsStateTreeDebuggerSupported(ReadOnlyTargetRules target)
```

AST · строки 22–29

```
26 Возвращает IsStateTreeTraceRecordingSupported(target) && (Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop) && (Target.Type == TargetType.Editor || Target.Type == TargetType.Program))
```

<a id="sym-2270"></a>

## SetupStateTreeDebuggingSupport

Plugins/Runtime/StateTree/Source/StateTreeModule/StateTreeModule.Build.cs, строка 34 · method

```
SetupStateTreeDebuggingSupport(ReadOnlyTargetRules target)
```

AST · строки 34–53

```
36 Если IsStateTreeTraceRecordingSupported(target)
38   Вызывает PublicDefinitions.Add("WITH_STATETREE_TRACE=1")
41 Иначе
42   Вызывает PublicDefinitions.Add("WITH_STATETREE_TRACE=0")
45 Если IsStateTreeDebuggerSupported(target)
47   Вызывает PublicDefinitions.Add("WITH_STATETREE_TRACE_DEBUGGER=1")
50 Иначе
51   Вызывает PublicDefinitions.Add("WITH_STATETREE_TRACE_DEBUGGER=0")
```

<a id="sym-2271"></a>

## StateTreeModule

Plugins/Runtime/StateTree/Source/StateTreeModule/StateTreeModule.Build.cs, строка 58 · method

```
StateTreeModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 58–133

```
60 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
62 Записывает в bAllowUETypesInNamespaces значение true
64 Вызывает PublicIncludePaths.AddRange( new string[] { } )
69 Вызывает PublicDependencyModuleNames.AddRange( new [] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "AIModule", //@TODO Move to Private dependency when AITypes.h deprection is removed. "GameplayTags", "PropertyBindingUtils" } )
81 Вызывает PrivateDependencyModuleNames.AddRange( new [] { "PropertyPath", } )
87 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
89 Если Target.bBuildEditor
91   Вызывает PublicDependencyModuleNames.AddRange( new [] { "UnrealEd", "BlueprintGraph", } )
97   Вызывает PrivateDependencyModuleNames.AddRange( new [] { "StructUtilsEditor", "EditorSubsystem", "EditorFramework" } )
106 Вызывает SetupStateTreeDebuggingSupport(Target)
108 Если IsStateTreeTraceRecordingSupported(Target)
110   Вызывает PublicDependencyModuleNames.AddRange( new [] { "TraceLog" } )
118 Если IsStateTreeDebuggerSupported(Target)
120   Вызывает PublicDependencyModuleNames.AddRange( new[] { "TraceServices", "TraceAnalysis" })
127   Вызывает PrivateDependencyModuleNames.AddRange( new[] { "RewindDebuggerInterface" })
```

<a id="sym-2272"></a>

## StateTreeTestSuite

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/StateTreeTestSuite.Build.cs, строка 9 · method

```
StateTreeTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–40

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Записывает в bAllowUETypesInNamespaces значение true
15 Вызывает PublicIncludePaths.AddRange( new string[] { } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "StateTreeModule", "StateTreeEditorModule", "AITestSuite", "GameplayTags", "PropertyBindingUtils", "PropertyBindingUtilsEditor" } )
35 Если Target.bBuildEditor == true
37   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
38   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2273"></a>

## SteamAudio

Plugins/Runtime/Steam/SteamAudio/Source/SteamAudio/SteamAudio.Build.cs, строка 11 · method

```
SteamAudio(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–69

```
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioMixer", "InputCore", "RenderCore", "RHI" } )
25 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TargetPlatform", } )
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Projects", "AudioMixer", "AudioExtensions" } )
43 Если Target.bBuildEditor == true
45   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
46   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
47   Вызывает PrivateDependencyModuleNames.Add("Landscape")
50 Иначе
51   Вызывает RuntimeDependencies.Add("$(ProjectDir)/Content/SteamAudio/Runtime/...")
54 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libPhonon")
56 Если Target.Platform == UnrealTargetPlatform.Win64
58   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11Audio")
60   Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/Phonon/Win64/...")
61   Вызывает PublicDelayLoadDLLs.Add("GPUUtilities.dll")
62   Вызывает PublicDelayLoadDLLs.Add("tanrt64.dll")
64 Иначе
64   Если Target.Platform == UnrealTargetPlatform.Android
66     Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
67     Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "SteamAudio_APL.xml"))
```

<a id="sym-2274"></a>

## SteamController

Plugins/Runtime/Steam/SteamController/Source/SteamController/SteamController.Build.cs, строка 8 · method

```
SteamController(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "InputDevice", "InputCore" })
18 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "SteamShared" })
27 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Steamworks" )
```

<a id="sym-2275"></a>

## SteamShared

Plugins/Runtime/Steam/SteamShared/Source/SteamShared/SteamShared.Build.cs, строка 8 · method

```
SteamShared(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDefinitions.Add("STEAMSHARED_PACKAGE=1")
14 Если Directory.Exists(Target.UEThirdPartySourceDirectory + "Steamworks/")
16   Вызывает PublicDefinitions.Add("STEAM_SDK_INSTALLED")
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Sockets" } )
26 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Steamworks")
```

<a id="sym-2276"></a>

## SteamSockets

Plugins/Runtime/Steam/SteamSockets/Source/SteamSockets/SteamSockets.Build.cs, строка 8 · method

```
SteamSockets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Вызывает PublicDefinitions.Add("STEAMSOCKETS_MODULE=1")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NetCore", "Engine", "Sockets", "OnlineSubsystem", "OnlineSubsystemSteam", "PacketHandler", "SteamShared" } )
26 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Steamworks")
```

<a id="sym-2277"></a>

## SunPosition

Plugins/Runtime/SunPosition/Source/SunPosition/SunPosition.build.cs, строка 7 · method

```
SunPosition(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "Slate", "SlateCore", } )
20 Если Target.bBuildEditor
22   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "EditorFramework", "PlacementMode", } )
```

<a id="sym-2278"></a>

## Synthesis

Plugins/Runtime/Synthesis/Source/Synthesis/Synthesis.Build.cs, строка 7 · method

```
Synthesis(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AudioExtensions", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioMixer", "SignalProcessing", "UMG", "Slate", "SlateCore", "InputCore", "Projects", } )
30 Если Target.Type == TargetType.Editor
32   Вызывает PrivateDependencyModuleNames.Add("AudioSynesthesiaCore")
```

<a id="sym-2279"></a>

## SynthesisEditor

Plugins/Runtime/Synthesis/Source/SynthesisEditor/SynthesisEditor.Build.cs, строка 7 · method

```
SynthesisEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "EditorFramework", "UnrealEd", "AudioEditor", "Synthesis", "AudioMixer", "ToolMenus", "Slate", "SlateCore", "ContentBrowser", } )
28 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AssetDefinition", "AudioSynesthesiaCore", "DeveloperSettings", "UMG", "UMGEditor", "SignalProcessing" } )
41 Вызывает PrivateIncludePathModuleNames.AddRange ( new string[] { "AssetTools" } )
```

<a id="sym-2280"></a>

## USDClasses

Plugins/Runtime/USDCore/Source/USDClasses/USDClasses.Build.cs, строка 10 · method

```
USDClasses(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–49

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Analytics", "Core", "CoreUObject", "Engine", "Slate", "SlateCore" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "GeometryCache", "GeometryFramework", // For BaseDynamicMeshSceneProxy.h "HairStrandsCore", "Json", // To read/write plugInfo.json files from UnrealUSDWrapper.cpp "LevelSequence", "MeshDescription", "RenderCore", // For UUsdDrawModeComponent implementation "RHI", } )
39 Если Target.bBuildEditor
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", // For ResetTransaction within UE::USDAssetCache3::Private::SafeDeleteObjects "MaterialEditor", // For SetMaterialInstanceParent, when managing the DisplayColor materials } )
```

<a id="sym-2281"></a>

## USDUtilities

Plugins/Runtime/USDCore/Source/USDUtilities/USDUtilities.Build.cs, строка 11 · method

```
USDUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–91

```
13 Записывает в bUseRTTI значение true
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "UnrealUSDWrapper", "HairStrandsCore", // Objects/USDSchemaTranslator.h references FHairGroupsInterpolation "USDClasses", // So that consumers can also include IUsdClassesModule for the new definition of FDisplayColorMaterial } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "ControlRig", "Engine", "Foliage", "GeometryCache", // Just so that we can fetch its AssetImportData "HairStrandsCore", "IntelTBB", "Landscape", // So that GetSchemaNameForComponent knows what to do with landscape proxies "LiveLinkComponents", // For converting LiveLinkComponentController properties to USD "MeshDescription", "MovieScene", "MovieSceneTracks", "OpenSubdiv", "RenderCore", "RHI", // So that we can use GMaxRHIFeatureLevel when force-loading textures before baking materials "SkeletalMeshDescription", "Slate", "SlateCore", "StaticMeshDescription", } )
51 Объявляет — bool bEnableUsdMaterialX = false;
53 Если Target.bBuildEditor
55   Записывает в bEnableExceptions значение true
56   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", // For OpenFileDialog/SaveFileDialog "DeveloperSettings", // So that we can un/register the diagnostic delegate when the project settings change "MaterialBaking", // For the BakeMaterials function "MaterialEditor", "MeshUtilities", "MessageLog", "PropertyEditor", "TextureUtilitiesCommon", "UnrealEd", } )
71   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) || Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) || Target.Platform == UnrealTargetPlatform.Mac
77     Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MaterialX" } )
84     Записывает в bEnableUsdMaterialX значение true
88 Вызывает PublicDefinitions.Add("ENABLE_USD_MATERIALX=" + (bEnableUsdMaterialX ? "1" : "0"))
90 Вызывает UnrealUSDWrapper.CheckAndSetupUsdSdk(Target, this)
```

<a id="sym-2282"></a>

## CheckAndSetupUsdSdk

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/UnrealUSDWrapper.Build.cs, строка 13 · method

```
CheckAndSetupUsdSdk(ReadOnlyTargetRules Target, ModuleRules Module)
```

AST · строки 13–32

```
17 Объявляет — bool bEnableUEAllocatorsInUSD = true;
18 Объявляет — bool bIsUsdSdkEnabled = EnableUsdSdk(Target, Module);
21 Объявляет — bool bPlatformNeedsUsdMemoryOverloads = Target.Platform == UnrealTargetPlatform.Win64;
22 Объявляет — bool bEnableUsdMemoryOverloads = bIsUsdSdkEnabled && bEnableUEAllocatorsInUSD && bPlatformNeedsUsdMemoryOverloads;
23 Вызывает Module.PublicDefinitions.Add("ENABLE_USD_MEMORY_OVERLOADS=" + (bEnableUsdMemoryOverloads ? "1" : "0"))
25 Вызывает Module.PublicDefinitions.Add("USD_MERGED_MODULES=" + (Target.bMergeModules ? "1" : "0"))
26 Если !Target.bMergeModules && !bEnableUsdMemoryOverloads && bPlatformNeedsUsdMemoryOverloads
28   Вызывает Module.PrivateDefinitions.Add("SUPPRESS_PER_MODULE_INLINE_FILE")
31 Возвращает bIsUsdSdkEnabled
```

<a id="sym-2283"></a>

## UnrealUSDWrapper

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/UnrealUSDWrapper.Build.cs, строка 34 · method

```
UnrealUSDWrapper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 34–191

```
36 Записывает в bUseRTTI значение true
38 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "Engine", "IntelTBB", "Projects", // For plugin manager within UnrealUSDWrapper.cpp "USDClasses" } )
50 Объявляет — bool bIsUsdSdkEnabled = CheckAndSetupUsdSdk(Target, this);
53 Если bIsUsdSdkEnabled && (Target.Type == TargetType.Editor || Target.Platform == UnrealTargetPlatform.Win64)
55   Вызывает PublicDependencyModuleNames.Add("Python3")
57   Вызывает PublicDefinitions.Add("USE_USD_SDK=1")
58   Вызывает PublicDefinitions.Add("ENABLE_USD_DEBUG_PATH=0")
60   Объявляет — string ThirdPartyUSDDirectory = Path.Combine(ModuleDirectory, "..", "ThirdParty", "USD");
61   Объявляет — string USDIncludeDirectory = Path.Combine(ThirdPartyUSDDirectory, "include");
63   Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
64   Объявляет — var PythonPlatformName = (Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture == UnrealArch.Arm64) ? "WinArm64" : Target.Platform.ToString();
65   Объявляет — var PythonSourceTPSDir = Path.Combine(EngineDir, "Source", "ThirdParty", "Python3", PythonPlatformName);
66   Объявляет — var PythonBinaryTPSDir = Path.Combine(EngineDir, "Binaries", "ThirdParty", "Python3", PythonPlatformName);
68   Если Target.Platform == UnrealTargetPlatform.Win64
70     Вызывает PublicDefinitions.Add("USD_USES_SYSTEM_MALLOC=1")
73     Объявляет — string ArchDir = (Target.Architecture == UnrealArch.Arm64) ? "arm64" : "";
74     Вызывает PublicSystemIncludePaths.Add(Path.Combine(PythonSourceTPSDir, "include"))
75     Вызывает PublicSystemLibraryPaths.Add(Path.Combine(PythonSourceTPSDir, "libs"))
76     Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", ArchDir, "python311.dll"), Path.Combine(PythonBinaryTPSDir, "python311.dll"))
79     Вызывает PublicSystemIncludePaths.Add(USDIncludeDirectory)
80     Объявляет — string USDLibDir = Path.Combine( ThirdPartyUSDDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "lib");
85     Вызывает PublicSystemLibraryPaths.Add(USDLibDir)
86     Перебор — foreach (string UsdLib in Directory.EnumerateFiles(USDLibDir, "*.lib", SearchOption.AllDirectories))
88       Вызывает PublicAdditionalLibraries.Add(UsdLib)
90     Объявляет — string USDBinDir = Path.Combine( ThirdPartyUSDDirectory, "VS" + Target.WindowsPlatform.GetVisualStudioCompilerVersionName(), Target.Architecture.WindowsLibDir, "bin");
95     Перебор — foreach (string UsdDll in Directory.EnumerateFiles(USDBinDir, "*.dll", SearchOption.AllDirectories))
98       Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", Path.GetFileName(UsdDll)), UsdDll)
102     Перебор — foreach (string UsdPdb in Directory.EnumerateFiles(USDBinDir, "*.pdb", SearchOption.AllDirectories))
104       Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", Path.GetFileName(UsdPdb)), UsdPdb, StagedFileType.DebugNonUFS)
107   Иначе
107     Если Target.Platform == UnrealTargetPlatform.Linux
109       Вызывает PublicDefinitions.Add("USD_USES_SYSTEM_MALLOC=0")
112       Вызывает PublicSystemIncludePaths.Add(Path.Combine(PythonSourceTPSDir, "include"))
113       Вызывает PublicSystemLibraryPaths.Add(Path.Combine(PythonBinaryTPSDir, "lib"))
114       Вызывает PrivateRuntimeLibraryPaths.Add(Path.Combine(PythonBinaryTPSDir, "bin"))
115       Вызывает RuntimeDependencies.Add(Path.Combine(PythonBinaryTPSDir, "bin", "python3.11"))
118       Вызывает PublicSystemIncludePaths.Add(USDIncludeDirectory)
119       Объявляет — string USDLibDir = Path.Combine( ThirdPartyUSDDirectory, "Unix", Target.Architecture.LinuxName, "lib");
124       Вызывает PrivateRuntimeLibraryPaths.Add(USDLibDir)
125       Перебор — foreach (string LibPath in Directory.EnumerateFiles(USDLibDir, "*.so", SearchOption.AllDirectories))
127         Вызывает PublicAdditionalLibraries.Add(LibPath)
128         Вызывает RuntimeDependencies.Add(LibPath)
132       Если Target.Type == TargetType.Editor && (Target.BuildEnvironment != TargetBuildEnvironment.Unique)
134         Вызывает PublicDefinitions.Add("USE_LIBRARIES_FROM_PLUGIN_FOLDER=1")
137     Иначе
137       Если Target.Platform == UnrealTargetPlatform.Mac
139         Вызывает PublicDefinitions.Add("USD_USES_SYSTEM_MALLOC=0")
141         Объявляет — List<string> RuntimeModulePaths = new List<string>();
144         Вызывает PublicSystemIncludePaths.Add(Path.Combine(PythonSourceTPSDir, "include"))
145         Вызывает PublicSystemLibraryPaths.Add(Path.Combine(PythonBinaryTPSDir, "lib"))
146         Вызывает PrivateRuntimeLibraryPaths.Add(Path.Combine(PythonBinaryTPSDir, "bin"))
147         Вызывает RuntimeModulePaths.Add(Path.Combine(PythonBinaryTPSDir, "lib", "libpython3.11.dylib"))
150         Вызывает PublicSystemIncludePaths.Add(USDIncludeDirectory)
151         Объявляет — string USDLibDir = Path.Combine( ThirdPartyUSDDirectory, "Mac", "lib");
155         Перебор — foreach (string LibPath in Directory.EnumerateFiles(USDLibDir, "*.dylib", SearchOption.AllDirectories))
157           Вызывает RuntimeModulePaths.Add(LibPath)
160         Перебор — foreach (string RuntimeModulePath in RuntimeModulePaths)
162           Если !File.Exists(RuntimeModulePath)
164             Объявляет — string Err = string.Format("USD SDK module '{0}' not found.", RuntimeModulePath);
165             Вызывает System.Console.WriteLine(Err)
166             Выбрасывает исключение — throw new BuildException(Err);
169           Вызывает PublicDelayLoadDLLs.Add(RuntimeModulePath)
170           Вызывает RuntimeDependencies.Add(RuntimeModulePath)
174         Если Target.Type == TargetType.Editor && (Target.BuildEnvironment != TargetBuildEnvironment.Unique)
176           Вызывает PublicDefinitions.Add("USE_LIBRARIES_FROM_PLUGIN_FOLDER=1")
181   Вызывает RuntimeDependencies.Add( Path.Combine("$(TargetOutputDir)", "..", "ThirdParty", "USD", "UsdResources", Target.Platform.ToString()), Path.Combine("$(PluginDir)", "Resources", "UsdResources", Target.Platform.ToString(), "...") )
187 Иначе
188   Вызывает PublicDefinitions.Add("USE_USD_SDK=0")
189   Вызывает PublicDefinitions.Add("USD_USES_SYSTEM_MALLOC=0")
```

<a id="sym-2284"></a>

## EnableUsdSdk

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/UnrealUSDWrapper.Build.cs, строка 193 · method

```
EnableUsdSdk(ReadOnlyTargetRules Target, ModuleRules Module)
```

AST · строки 193–253

```
197 Объявляет — bool bEnableUsdSdk = ( Target.WindowsPlatform.Compiler != WindowsCompiler.Intel && Target.StaticAnalyzer == StaticAnalyzer.None );
203 Если Target.GlobalDefinitions.Contains("UE_INCLUDE_TOOL=1")
205   Записывает в bEnableUsdSdk значение false
208 Если !Target.bCompilePython
210   Записывает в bEnableUsdSdk значение false
238 Объявляет — bool bIsGameOrMonolithic = Target.LinkType == TargetLinkType.Monolithic || Target.Type == TargetType.Client || Target.Type == TargetType.Server || Target.Type == TargetType.Game;
239 Если bEnableUsdSdk && bIsGameOrMonolithic && ((Target.StaticAllocator != StaticAllocatorType.Ansi) || !Target.GlobalDefinitions.Contains("UE_USE_MALLOC_FILL_BYTES=0"))
244   Вызывает Module.PublicDefinitions.Add("USD_FORCE_DISABLED=1")
245   Записывает в bEnableUsdSdk значение false
248 Иначе
249   Вызывает Module.PublicDefinitions.Add("USD_FORCE_DISABLED=0")
252 Возвращает bEnableUsdSdk
```

<a id="sym-2285"></a>

## PFMExporter

Plugins/Runtime/WarpUtils/Source/PFMExporter/PFMExporter.Build.cs, строка 8 · method

```
PFMExporter(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–38

```
10 Вызывает PublicDefinitions.Add("PFMExporter_STATIC")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "RenderCore", "RHI" } )
33 Если Target.bBuildEditor == true
35   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
36   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2286"></a>

## WarpUtils

Plugins/Runtime/WarpUtils/Source/WarpUtils/WarpUtils.Build.cs, строка 7 · method

```
WarpUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", })
```

<a id="sym-2287"></a>

## WaveTable

Plugins/Runtime/WaveTable/Source/WaveTable/WaveTable.Build.cs, строка 7 · method

```
WaveTable(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "Core", "CoreUObject", "Engine" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SignalProcessing" } )
```

<a id="sym-2288"></a>

## WaveTableEditor

Plugins/Runtime/WaveTable/Source/WaveTableEditor/WaveTableEditor.Build.cs, строка 7 · method

```
WaveTableEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "AssetTools", "SlateCore", })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetDefinition", "AudioEditor", "AudioExtensions", "Core", "CoreUObject", "CurveEditor", "Engine", "EditorFramework", "EditorWidgets", "GameProjectGeneration", "InputCore", "PropertyEditor", "SequenceRecorder", "Slate", "ToolWidgets", "UnrealEd", "WaveTable", })
```

<a id="sym-2289"></a>

## WebBrowserNativeProxy

Plugins/Runtime/WebBrowserNativeProxy/Source/WebBrowserNativeProxy/WebBrowserNativeProxy.build.cs, строка 7 · method

```
WebBrowserNativeProxy(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "WebBrowser" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", } )
```

<a id="sym-2290"></a>

## WebBrowserWidget

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/WebBrowserWidget.build.cs, строка 10 · method

```
WebBrowserWidget(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–66

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "WebBrowser", "Slate", "SlateCore", "UMG", "Engine" } )
25 Если Target.bBuildEditor == true
29   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "UnrealEd", } )
35   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", } )
44 Если Target.bBuildEditor || Target.Platform == UnrealTargetPlatform.Android || Target.Platform == UnrealTargetPlatform.IOS
47   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "WebBrowserTexture", } )
53   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WebBrowserTexture", } )
60   Если Target.Platform == UnrealTargetPlatform.Android
62     Объявляет — string PluginPath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
63     Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(PluginPath, "WebBrowserWidget_UPL.xml"))
```

<a id="sym-2291"></a>

## WebMMoviePlayer

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/WebMMoviePlayer.Build.cs, строка 8 · method

```
WebMMoviePlayer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "MoviePlayer", "RenderCore", "RHI", "SlateCore", "Slate", "MediaUtils", "WebMMedia", })
24 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Unix)
26   Вызывает PrivateDependencyModuleNames.Add("SDL3")
28   Вызывает PrivateIncludePaths.Add("WebMMoviePlayer/Private/Audio/Unix")
31 Иначе
32   Вызывает PrivateIncludePaths.Add("WebMMoviePlayer/Private/Audio/Null")
34 Вызывает PrivateIncludePaths.Add("WebMMoviePlayer/Private/Audio")
36 Объявляет — bool bHaveWebMlibs = Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Win64 || (Target.IsInPlatformGroup(UnrealPlatformGroup.Unix) && Target.Architecture == UnrealArch.X64);
40 Вызывает PublicDefinitions.Add("WITH_WEBM_LIBS=" + (bHaveWebMlibs ? "1" : "0"))
```

<a id="sym-2292"></a>

## MSGameOSSSelector

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/MSGameOSSSelector.Build.cs, строка 7 · method

```
MSGameOSSSelector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new[]{ "Projects", "Core", "GRDK", })
18 Вызывает RuntimeDependencies.Add("$(ProjectDir)/Config/Windows/MSGameOSS/*.ini", StagedFileType.UFS)
```

<a id="sym-2293"></a>

## MSGameStore

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/MSGameStore.Build.cs, строка 8 · method

```
MSGameStore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–11

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
```

<a id="sym-2294"></a>

## MSGamingRuntime

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/MSGamingRuntime.Build.cs, строка 8 · method

```
MSGamingRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Вызывает PrivateDependencyModuleNames.AddAll( "GRDK", "GDKRuntime", "GDKSaveGameSystem", // requires [PlatformFeatures] SaveGameSystemModule=GDKSaveGameSystem in your project's WindowsEngine.ini "Core" )
17 Если Target.bCompileAgainstEditor
19   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2295"></a>

## MSGamingSupportEditor

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor.Build.cs, строка 9 · method

```
MSGamingSupportEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–23

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GDKPlatformEditor", "Settings", "Slate", "SlateCore", "Projects", } )
```

<a id="sym-2296"></a>

## WinDualShock

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/WinDualShock.Build.cs, строка 10 · method

```
WinDualShock(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–54

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "Slate", "InputDevice", "AudioMixerCore", "AudioMixer", "AudioExtensions", "Projects" })
28 Объявляет — System.Type LibScePadType = System.Type.GetType("LibScePad");
29 Объявляет — bool bHasSupport = false;
30 Объявляет — string PlatformName = "";
31 Если LibScePadType != null && Target.Architecture != UnrealArch.Arm64
33   Объявляет — MethodInfo GetPadLibLocationMethod = LibScePadType.GetMethod("GetPadLibLocation");
34   Объявляет — object[] GetPadLibLocationMethodParams = new object[] { EngineDirectory, Target.WindowsPlatform.Compiler, null };
35   Записывает в bHasSupport значение (bool)GetPadLibLocationMethod.Invoke(null, GetPadLibLocationMethodParams)
36   Записывает в PlatformName значение (string)LibScePadType.GetMethod("GetPlatformName").Invoke(null, new object[] { EngineDirectory, Target.WindowsPlatform.Compiler })
37   Если bHasSupport
39     Записывает в ExtraRootPath значение ("LibScePad", (string)GetPadLibLocationMethodParams[2])
41     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "LibScePad", "XAudio2_9" )
45     Объявляет — string[] Includes = new string[2];
46     Записывает в Includes[0] значение "ApplicationCore_Sony"
47     Записывает в Includes[1] значение "ApplicationCore_" + PlatformName
48     Вызывает PrivateIncludePathModuleNames.AddRange(Includes)
52 Вызывает PublicDefinitions.Add("DUALSHOCK4_SUPPORT=" + (bHasSupport ? "1" : "0"))
53 Вызывает PublicDefinitions.Add("DUALSENSE_SUPPORT=" + (PlatformName.Equals("PS5") ? "1" : "0"))
```

<a id="sym-2297"></a>

## WinVirtualKeyboard

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/WinVirtualKeyboard.Build.cs, строка 10 · method

```
WinVirtualKeyboard(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–27

```
12 Вызывает PrivateDependencyModuleNames.Add("SlateCore")
13 Вызывает PrivateDependencyModuleNames.Add("Slate")
14 Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
15 Вызывает PublicDependencyModuleNames.Add("Core")
16 Вызывает PublicSystemLibraries.Add("WindowsApp.lib")
18 Если bWithDebugRendering && Target.Configuration != UnrealTargetConfiguration.Shipping
20   Вызывает PrivateDefinitions.Add("WITH_DEBUG_DRAW=1")
21   Вызывает PublicDependencyModuleNames.Add("Engine")
24 Иначе
25   Вызывает PrivateDefinitions.Add("WITH_DEBUG_DRAW=0")
```

<a id="sym-2298"></a>

## XInputDevice

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/XInputDevice.build.cs, строка 9 · method

```
XInputDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–38

```
15 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "Engine", "InputDevice", } )
28 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
30   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "XInput" )
35 Иначе
36   Вызывает Console.Error.Write("XInput is only supported on the Windows target platform group!")
```

<a id="sym-2299"></a>

## WindowsDeviceProfileSelector

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/WindowsDeviceProfileSelector.Build.cs, строка 7 · method

```
WindowsDeviceProfileSelector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RHI", } )
```

<a id="sym-2300"></a>

## WindowsMoviePlayer

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/WindowsMoviePlayer.Build.cs, строка 7 · method

```
WindowsMoviePlayer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "HeadMountedDisplay", "Media", })
20 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // @todo Mac: for some reason CoreUObject and Engine are needed to link in debug on Mac "Engine", // @todo Mac: for some reason CoreUObject and Engine are needed to link in debug on Mac "InputCore", "MoviePlayer", "RenderCore", "RHI", "SlateCore", "Slate" } )
40 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
46 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
48   Вызывает PublicDelayLoadDLLs.Add("shlwapi.dll")
49   Вызывает PublicDelayLoadDLLs.Add("mf.dll")
50   Вызывает PublicDelayLoadDLLs.Add("mfplat.dll")
51   Вызывает PublicDelayLoadDLLs.Add("mfplay.dll")
52   Вызывает PublicDelayLoadDLLs.Add("mfuuid.dll")
```

<a id="sym-2301"></a>

## WorldConditions

Plugins/Runtime/WorldConditions/Source/WorldConditions/WorldConditions.Build.cs, строка 7 · method

```
WorldConditions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new[] { "Core", "CoreUObject", "Engine", "GameplayTags", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "PropertyBindingUtils", } )
```

<a id="sym-2302"></a>

## WorldConditionsEditor

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/WorldConditionsEditor.Build.cs, строка 7 · method

```
WorldConditionsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new [] { "Core", "CoreUObject", "Engine", "InputCore", "PropertyEditor", "SlateCore", "Slate", "WorldConditions", "UnrealEd", } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new [] { "RenderCore", "ApplicationCore", "StructUtilsEditor", } )
```

<a id="sym-2303"></a>

## WorldConditionsTestSuite

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/WorldConditionsTestSuite.Build.cs, строка 7 · method

```
WorldConditionsTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new[] { "AITestSuite", "Core", "CoreUObject", "Engine", "GameplayTags", "WorldConditions", } )
25 Если Target.bBuildEditor
27   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
28   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2304"></a>

## XRScribe

Plugins/Runtime/XR/XRScribe/Source/XRScribe/XRScribe.Build.cs, строка 11 · method

```
XRScribe(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–34

```
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "OpenXR", "OpenXRHMD", "RHI" })
23 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "DeveloperSettings", "Projects", })
29 Если Target.Platform == UnrealTargetPlatform.Win64
31   Вызывает PrivateDefinitions.Add("OPENXRHMD_HAVE_DX11")
32   Вызывает PrivateDefinitions.Add("OPENXRHMD_HAVE_DX12")
```

<a id="sym-2305"></a>

## XRVisualization

Plugins/Runtime/XR/XRVisualization/Source/XRVisualization/XRVisualization.Build.cs, строка 7 · method

```
XRVisualization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EngineSettings", "RenderCore", "RHI", "HeadMountedDisplay", "XRBase", "ProceduralMeshComponent", } )
```

<a id="sym-2306"></a>

## XRBase

Plugins/Runtime/XRBase/Source/XRBase/XRBase.Build.cs, строка 7 · method

```
XRBase(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "HeadMountedDisplay", "AugmentedReality", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EngineSettings", "Renderer", "RenderCore", "RHI", "InputCore", "Slate", } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "VREditor", })
```

<a id="sym-2307"></a>

## XRBaseEditor

Plugins/Runtime/XRBase/Source/XRBaseEditor/XRBaseEditor.Build.cs, строка 7 · method

```
XRBaseEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PropertyEditor", "InputCore", "SlateCore", "Slate", "HeadMountedDisplay", "XRBase", } )
23 Если Target.bBuildEditor == true
25   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { })
```

<a id="sym-2308"></a>

## ZoneGraph

Plugins/Runtime/ZoneGraph/Source/ZoneGraph/ZoneGraph.Build.cs, строка 7 · method

```
ZoneGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePathModuleNames.Add("AIModule")
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RHI", "RenderCore", "DeveloperSettings", "MassCore", "MassEntity" } )
26 Если Target.bBuildEditor == true
28   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
29   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2309"></a>

## ZoneGraphDebug

Plugins/Runtime/ZoneGraph/Source/ZoneGraphDebug/ZoneGraphDebug.Build.cs, строка 7 · method

```
ZoneGraphDebug(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTags", "GameplayTasks", "AIModule", "ZoneGraph" } )
25 Если Target.bBuildEditor == true
27   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
28   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
31 Вызывает SetupGameplayDebuggerSupport(Target)
```

<a id="sym-2310"></a>

## ZoneGraphEditor

Plugins/Runtime/ZoneGraph/Source/ZoneGraphEditor/ZoneGraphEditor.Build.cs, строка 7 · method

```
ZoneGraphEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { } )
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "AssetTools", "EditorFramework", "UnrealEd", "Slate", "SlateCore", "LevelEditor", "PropertyEditor", "ZoneGraph", "DetailCustomizations", "ComponentVisualizers", } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "GraphEditor", "KismetWidgets", "PropertyEditor", "AIGraph", "ToolMenus", "AppFramework", "Projects", } )
```

<a id="sym-2311"></a>

## ZoneGraphTestSuite

Plugins/Runtime/ZoneGraph/Source/ZoneGraphTestSuite/ZoneGraphTestSuite.Build.cs, строка 9 · method

```
ZoneGraphTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–42

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
15 Вызывает PublicIncludePaths.AddRange( new string[] { } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "ZoneGraph", "AITestSuite", } )
31 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
37 Если Target.bBuildEditor == true
39   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
40   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2312"></a>

## ZoneGraphAnnotations

Plugins/Runtime/ZoneGraphAnnotations/Source/ZoneGraphAnnotations/ZoneGraphAnnotations.Build.cs, строка 7 · method

```
ZoneGraphAnnotations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RHI", "ZoneGraph", "ZoneGraphDebug", "MassCore", "MassEntity", } )
26 Если Target.bBuildEditor == true
28   Вызывает PrivateDependencyModuleNames.Add("EditorFramework")
29   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2313"></a>

## DisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayCluster/DisplayCluster.Build.cs, строка 8 · method

```
DisplayCluster(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–85

```
12 Записывает в bTreatAsEngineModule значение true
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "DisplayClusterConfiguration", "DisplayClusterLightCardEditorShaders", "DisplayClusterLightCardExtender", "Engine", "EngineSettings", "EnhancedInput", "VirtualProduction", })
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HeadMountedDisplay", "CompositeCore", "InputCore", "Json", "JsonUtilities", "MediaAssets", "MediaIOCore", "Networking", "OpenColorIO", "OpenCV", "OpenCVHelper", "ProceduralMeshComponent", "Renderer", "RenderCore", "RHI", "SharedMemoryMedia", "Slate", "SlateCore", "Sockets", "UMG" })
52 Если Target.bBuildEditor == true
54   Вызывает PublicIncludePathModuleNames.Add("DisplayClusterConfigurator")
56   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
57   Вызывает PrivateDependencyModuleNames.Add("EditorWidgets")
58   Вызывает PrivateDependencyModuleNames.Add("LevelEditor")
61 Если Target.Type == TargetType.Editor
63   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertSyncClient" })
70 Если Target.Platform == UnrealTargetPlatform.Win64
72   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "D3D11RHI", "D3D12RHI", })
78   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
81 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux
83   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAPI")
```

<a id="sym-2314"></a>

## DisplayClusterColorGrading

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/DisplayClusterColorGrading.Build.cs, строка 8 · method

```
DisplayClusterColorGrading(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–36

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterConfiguration", "DisplayClusterOperator", "ApplicationCore", "AppFramework", "ColorCorrectRegions", "ColorGradingEditor", "Core", "CoreUObject", "DetailCustomizations", "EditorStyle", "Engine", "InputCore", "Kismet", "ObjectMixerEditor", "PropertyEditor", "PropertyPath", "Slate", "SlateCore", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-2315"></a>

## DisplayClusterConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/DisplayClusterConfiguration.Build.cs, строка 8 · method

```
DisplayClusterConfiguration(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–34

```
10 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterProjection", "DisplayClusterShaders", })
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ActorLayerUtilities", "CinematicCamera", "MediaAssets", "MediaIOCore", "OpenColorIO", })
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "JsonUtilities", })
```

<a id="sym-2316"></a>

## DisplayClusterConfigurator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfigurator/DisplayClusterConfigurator.Build.cs, строка 8 · method

```
DisplayClusterConfigurator(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–62

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterConfiguration", "DisplayClusterModularFeaturesEditor", "DisplayClusterProjection", "DisplayClusterWarp", "AdvancedPreviewScene", "ApplicationCore", "AppFramework", "AssetDefinition", "AssetTools", "CinematicCamera", "ClassViewer", "ColorGradingEditor", "Core", "CoreUObject", "DesktopPlatform", "BlueprintGraph", "GraphEditor", "EditorFramework", "EditorSubsystem", "EditorWidgets", "Engine", "EngineAssetDefinitions", "ImageWrapper", "InputCore", "Kismet", "KismetCompiler", "MainFrame", "MediaAssets", "MediaIOCore", "MessageLog", "Networking", "PinnedCommandList", "Projects", "PropertyEditor", "Serialization", "Settings", "Slate", "SlateCore", "StructUtilsEditor", "ToolMenus", "UnrealEd", "SubobjectEditor", "SubobjectDataInterface", "ToolWidgets", "ProceduralMeshComponent", })
```

<a id="sym-2317"></a>

## DisplayClusterDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterDetails/DisplayClusterDetails.Build.cs, строка 8 · method

```
DisplayClusterDetails(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–35

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterConfiguration", "DisplayClusterOperator", "ApplicationCore", "AppFramework", "ColorCorrectRegions", "ColorGradingEditor", "Core", "CoreUObject", "DetailCustomizations", "EditorStyle", "Engine", "InputCore", "Kismet", "PropertyEditor", "PropertyPath", "Slate", "SlateCore", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-2318"></a>

## DisplayClusterEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterEditor/DisplayClusterEditor.Build.cs, строка 8 · method

```
DisplayClusterEditor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–21

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DisplayCluster", "DisplayClusterConfiguration", "Engine", "EngineSettings", "EnhancedInput", "UnrealEd" })
```

<a id="sym-2319"></a>

## DisplayClusterFillDerivedDataCache

Plugins/Runtime/nDisplay/Source/DisplayClusterFillDerivedDataCache/DisplayClusterFillDerivedDataCache.build.cs, строка 8 · method

```
DisplayClusterFillDerivedDataCache(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–45

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "OutputLog", "UnrealEd" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "CoreUObject", "ContentBrowser", "Engine", "EditorStyle", "EditorWidgets", "InputCore", "Kismet", "Messaging", "Networking", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure" } )
```

<a id="sym-2320"></a>

## DisplayClusterLightCardEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditor/DisplayClusterLightCardEditor.Build.cs, строка 8 · method

```
DisplayClusterLightCardEditor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–48

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "ApplicationCore", "AppFramework", "Core", "CoreUObject", "DisplayCluster", "DisplayClusterConfiguration", "DisplayClusterOperator", "DisplayClusterLightCardExtender", "DisplayClusterLightCardEditorShaders", "DisplayClusterScenePreview", "EditorStyle", "Engine", "InputCore", "OpenCV", "OpenCVHelper", "ProceduralMeshComponent", "PropertyEditor", "RenderCore", "Renderer", "RHI", "SceneOutliner", "Slate", "SlateCore", "UMG", "UnrealEd", "ToolMenus", "ToolWidgets", "WorkspaceMenuStructure" })
44 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
```

<a id="sym-2321"></a>

## DisplayClusterLightCardEditorShaders

Plugins/Runtime/nDisplay/Source/DisplayClusterLightCardEditorShaders/DisplayClusterLightCardEditorShaders.Build.cs, строка 8 · method

```
DisplayClusterLightCardEditorShaders(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–26

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "Renderer", "RHI", "Projects" })
21 Вызывает PrivateIncludePaths.AddRange( new string[] { })
25 Записывает в ShortName значение "DCLCEShaders"
```

<a id="sym-2322"></a>

## DisplayClusterMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMedia/DisplayClusterMedia.Build.cs, строка 7 · method

```
DisplayClusterMedia(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 7–40

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DisplayClusterConfiguration", "Media", "MediaAssets", "MediaIOCore", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DisplayCluster", "DisplayClusterShaders", "Engine", "OpenColorIO", "Renderer", "RenderCore", "RHI", })
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
35 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
37   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
38   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
```

<a id="sym-2323"></a>

## DisplayClusterMediaEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterMediaEditor/DisplayClusterMediaEditor.Build.cs, строка 8 · method

```
DisplayClusterMediaEditor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–22

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "DisplayClusterMedia", "Engine", "MediaIOCore", "MediaIOEditor", "SharedMemoryMedia", "UnrealEd", })
```

<a id="sym-2324"></a>

## DisplayClusterMessageInterception

Plugins/Runtime/nDisplay/Source/DisplayClusterMessageInterceptor/DisplayClusterMessageInterception.Build.cs, строка 8 · method

```
DisplayClusterMessageInterception(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DisplayCluster", "Engine", "Messaging" })
18 Если Target.Type == TargetType.Editor || Target.Type == TargetType.Program
20   Вызывает PrivateDefinitions.Add("WITH_CONCERT=1")
21   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertSyncClient", "ConcertSyncCore", "ConcertTransport" })
```

<a id="sym-2325"></a>

## DisplayClusterMonitor

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/DisplayClusterMonitor.Build.cs, строка 7 · method

```
DisplayClusterMonitor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterConfiguration", "DisplayClusterShaders", "Engine", "MediaIOCore", "NDIMedia", "RenderCore", "RHI", })
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Messaging", "MessagingCommon", })
29 Если Target.bBuildEditor == true
31   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2326"></a>

## DisplayClusterMonitorEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/DisplayClusterMonitorEditor.Build.cs, строка 7 · method

```
DisplayClusterMonitorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DisplayClusterMedia", "DisplayClusterMonitor", "EditorStyle", "EditorWidgets", "InputCore", "LevelEditor", "Media", "MediaAssets", "MediaPlayerEditor", "NDIMedia", "OutputLog", "Projects", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-2327"></a>

## DisplayClusterMoviePipeline

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/DisplayClusterMoviePipeline.Build.cs, строка 7 · method

```
DisplayClusterMoviePipeline(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "Imath", "UEOpenExr", // Needed for multilayer EXRs "UEOpenExrRTTI", // Needed for EXR metadata "DisplayCluster" } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieRenderPipelineCore", "MovieRenderPipelineRenderPasses", "CinematicCamera", "MovieScene", "LevelSequence", "ImageWriteQueue", "RenderCore", "RHI", "ActorLayerUtilities", "OpenColorIO", "DisplayCluster", "DisplayClusterConfiguration", } )
```

<a id="sym-2328"></a>

## DisplayClusterMoviePipelineEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/DisplayClusterMoviePipelineEditor.Build.cs, строка 8 · method

```
DisplayClusterMoviePipelineEditor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–51

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterMoviePipeline", "DisplayClusterConfiguration", "ApplicationCore", "AppFramework", "AssetTools", "Core", "CoreUObject", "DesktopPlatform", "BlueprintGraph", "GraphEditor", "EditorFramework", "EditorSubsystem", "EditorWidgets", "Engine", "UnrealEd", "ImageWrapper", "InputCore", "Kismet", "KismetCompiler", "MainFrame", "MediaAssets", "MessageLog", "PinnedCommandList", "Projects", "PropertyEditor", "Serialization", "Settings", "Slate", "SlateCore", "ToolMenus", "SubobjectEditor", "SubobjectDataInterface", "ToolWidgets", })
```

<a id="sym-2329"></a>

## DisplayClusterMultiUser

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/DisplayClusterMultiUser.Build.cs, строка 9 · method

```
DisplayClusterMultiUser(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 9–20

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ConcertSyncClient", "DisplayClusterConfiguration", "Engine", "MediaAssets" })
```

<a id="sym-2330"></a>

## DisplayClusterOperator

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/DisplayClusterOperator.Build.cs, строка 8 · method

```
DisplayClusterOperator(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–30

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "Core", "CoreUObject", "EditorStyle", "Engine", "InputCore", "Kismet", "Projects", "Slate", "SlateCore", "SubobjectDataInterface", "SubobjectEditor", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-2331"></a>

## DisplayClusterProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/DisplayClusterProjection.Build.cs, строка 8 · method

```
DisplayClusterProjection(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–54

```
10 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "DisplayClusterConfiguration", "DisplayClusterShaders", "DisplayClusterWarp" })
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "DisplayCluster", "Engine", "Projects", "Slate", "SlateCore" })
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "ProceduralMeshComponent", "Projects", "RenderCore", "RHI" })
38 Если Target.bBuildEditor == true
40   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
43 Если Target.Platform == UnrealTargetPlatform.Win64
45   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "D3D11RHI", "D3D12RHI", })
50   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11", "DX12")
53 Вызывает AddThirdPartyDependencies(ROTargetRules)
```

<a id="sym-2332"></a>

## AddThirdPartyDependencies

Plugins/Runtime/nDisplay/Source/DisplayClusterProjection/DisplayClusterProjection.Build.cs, строка 56 · method

```
AddThirdPartyDependencies(ReadOnlyTargetRules ROTargetRules)
```

AST · строки 56–76

```
58 Объявляет — string ThirdPartyPath = Path.Combine(PluginDirectory, "Source", "ThirdParty");
60 Если Target.Platform == UnrealTargetPlatform.Win64
63   Вызывает PrivateIncludePaths.Add(Path.Combine(ThirdPartyPath, "EasyBlend", "Include"))
64   Вызывает RuntimeDependencies.Add(Path.Combine(ThirdPartyPath, "EasyBlend", "DLL", "mplEasyBlendSDKDX1164.dll"))
65   Вызывает RuntimeDependencies.Add(Path.Combine(ThirdPartyPath, "EasyBlend", "DLL", "mplEasyBlendSDK.dll"))
68   Вызывает PrivateIncludePaths.Add(Path.Combine(ThirdPartyPath, "VIOSO", "Include"))
69   Вызывает RuntimeDependencies.Add(Path.Combine(ThirdPartyPath, "VIOSO", "DLL", "VIOSOWarpBlend64.dll"))
72   Вызывает PrivateIncludePaths.Add(Path.Combine(ThirdPartyPath, "Domeprojection", "Include"))
73   Вызывает RuntimeDependencies.Add(Path.Combine(ThirdPartyPath, "Domeprojection", "DLL", "dpLib.dll"))
74   Вызывает RuntimeDependencies.Add(Path.Combine(ThirdPartyPath, "Domeprojection", "DLL", "WibuCm64.dll"))
```

<a id="sym-2333"></a>

## DisplayClusterRemoteControlInterceptor

Plugins/Runtime/nDisplay/Source/DisplayClusterRemoteControlInterceptor/DisplayClusterRemoteControlInterceptor.Build.cs, строка 9 · method

```
DisplayClusterRemoteControlInterceptor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 9–27

```
11 Записывает в ShortName значение "RCInterceptor"
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DisplayCluster", "Engine", "RemoteControlInterception", "Serialization", })
23 Если Target.bBuildEditor == true
25   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2334"></a>

## DisplayClusterReplication

Plugins/Runtime/nDisplay/Source/DisplayClusterReplication/DisplayClusterReplication.Build.cs, строка 8 · method

```
DisplayClusterReplication(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–29

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DisplayCluster", "DisplayClusterConfiguration", "Engine" })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NetCore", "OnlineSubsystem", "OnlineSubsystemUtils", "Sockets" })
```

<a id="sym-2335"></a>

## DisplayClusterScenePreview

Plugins/Runtime/nDisplay/Source/DisplayClusterScenePreview/DisplayClusterScenePreview.Build.cs, строка 7 · method

```
DisplayClusterScenePreview(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DisplayClusterLightCardEditorShaders", "DisplayClusterLightCardExtender", "RHI", "DisplayCluster" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayClusterConfiguration", "Core", "CoreUObject", "Engine", "ProceduralMeshComponent", "RenderCore" })
28 Если Target.bBuildEditor == true
30   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2336"></a>

## DisplayClusterShaders

Plugins/Runtime/nDisplay/Source/DisplayClusterShaders/DisplayClusterShaders.Build.cs, строка 8 · method

```
DisplayClusterShaders(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–31

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "RenderCore", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterWarp", "RHI", "Renderer" })
27 Если Target.bBuildEditor == true
29   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2337"></a>

## DisplayClusterStageMonitoring

Plugins/Runtime/nDisplay/Source/DisplayClusterStageMonitoring/DisplayClusterStageMonitoring.Build.cs, строка 8 · method

```
DisplayClusterStageMonitoring(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "DisplayCluster", "DisplayClusterConfiguration", "Engine", "RenderCore", "RHI", "StageDataCore", })
23 Вызывает PrivateIncludePathModuleNames.AddRange([ "D3D11RHI", "D3D12RHI", ])
28 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "NVAPI")
```

<a id="sym-2338"></a>

## DisplayClusterTests

Plugins/Runtime/nDisplay/Source/DisplayClusterTests/DisplayClusterTests.Build.cs, строка 8 · method

```
DisplayClusterTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–26

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterConfiguration", "DisplayClusterConfigurator", "Core", "CoreUObject", "Engine", "OpenColorIO", "SubobjectDataInterface", "UnrealEd", "SlateCore" })
24 Записывает в OptimizeCode значение CodeOptimization.Never
25 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
```

<a id="sym-2339"></a>

## DisplayClusterWarp

Plugins/Runtime/nDisplay/Source/DisplayClusterWarp/DisplayClusterWarp.Build.cs, строка 7 · method

```
DisplayClusterWarp(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "DisplayCluster", "Engine", "Projects" })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "ProceduralMeshComponent", "RenderCore", "RHI", "Renderer", "ScalableMPCDI" })
29 Если Target.bBuildEditor == true
31   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2340"></a>

## SharedMemoryMedia

Plugins/Runtime/nDisplay/Source/SharedMemoryMedia/SharedMemoryMedia.Build.cs, строка 9 · method

```
SharedMemoryMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MediaIOCore", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Media", "MediaAssets", "RenderCore", "Renderer", "RHI", })
28 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
30   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
31   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
```

<a id="sym-2341"></a>

## SharedMemoryMediaEditor

Plugins/Runtime/nDisplay/Source/SharedMemoryMediaEditor/SharedMemoryMediaEditor.Build.cs, строка 9 · method

```
SharedMemoryMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–22

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "DisplayClusterModularFeaturesEditor", "Engine", "MediaPlayerEditor", "SharedMemoryMedia", "UnrealEd", })
```

<a id="sym-2342"></a>

## ScalableMPCDI

Plugins/Runtime/nDisplay/Source/ThirdParty/ScalableMPCDI/ScalableMPCDI.Build.cs, строка 8 · method

```
ScalableMPCDI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Записывает в Type значение ModuleType.External
12 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux
15   Вызывает PublicDefinitions.Add("MPCDI_STATIC")
17   Объявляет — string IncludePath = Path.Combine(ModuleDirectory, "include");
20   Вызывает PublicIncludePaths.Add(IncludePath)
21   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "Base"))
22   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "Container"))
23   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "Creators"))
24   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "IO"))
25   Вызывает PublicIncludePaths.Add(Path.Combine(IncludePath, "Utils"))
28   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "TinyXML2")
29   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UElibPNG")
30   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib")
33   Если Target.Platform == UnrealTargetPlatform.Win64
35     Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "lib", "Win64", Target.Architecture.WindowsLibDir, "Release", "mpcdi.lib"))
37   Иначе
37     Если Target.Platform == UnrealTargetPlatform.Linux && Target.Architecture == UnrealArch.X64
39       Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "lib", "Linux", Target.Architecture.LinuxName, "Release", "libmpcdi.a"))
```

<a id="sym-2343"></a>

## DisplayClusterLightCardExtender

Plugins/Runtime/nDisplayModularFeatures/Source/DisplayClusterLightCardExtender/DisplayClusterLightCardExtender.build.cs, строка 8 · method

```
DisplayClusterLightCardExtender(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–26

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" })
17 Если Target.Type == TargetType.Editor
19   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Sequencer", "UnrealEd" })
```

<a id="sym-2344"></a>

## DisplayClusterModularFeaturesEditor

Plugins/Runtime/nDisplayModularFeatures/Source/DisplayClusterModularFeaturesEditor/DisplayClusterModularFeaturesEditor.build.cs, строка 8 · method

```
DisplayClusterModularFeaturesEditor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–24

```
10 Записывает в ShortName значение "NDCModFeaturesEd"
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd" })
```

<a id="sym-2345"></a>

## ScriptEditorPlugin

Plugins/ScriptPlugin/Source/ScriptEditorPlugin/ScriptEditorPlugin.Build.cs, строка 7 · method

```
ScriptEditorPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "EditorFramework", "UnrealEd", "AssetTools", "ScriptPlugin", "ClassViewer", "KismetCompiler", "Kismet", "BlueprintGraph" // ... add other public dependencies that you statically link with here ... } )
```

<a id="sym-2346"></a>

## AppendGenericWrapperFunctionDeclaration

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 16 · method

```
AppendGenericWrapperFunctionDeclaration(this StringBuilder builder, UhtClass classObj, string functionName)
```

AST · строки 16–19

```
18 Возвращает builder.Append("int32 ").Append(classObj.EngineName).Append('_').Append(functionName).Append("(void* InScriptContext)")
```

<a id="sym-2347"></a>

## AppendGenericFunctionParamDeclaration

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 21 · method

```
AppendGenericFunctionParamDeclaration(this StringBuilder builder, UhtClass _ , UhtProperty property)
```

AST · строки 21–37

```
23 Если property is UhtObjectPropertyBase
25   Вызывает builder.Append("UObject* ").Append(property.SourceName).Append(" = nullptr;")
28 Иначе
29   Вызывает builder .AppendPropertyText(property, UhtPropertyTextType.GenericFunctionArgOrRetVal) .Append(' ') .Append(property.SourceName) .Append(" = ").AppendPropertyText(property, UhtPropertyTextType.GenericFunctionArgOrRetVal) .Append("();")
36 Возвращает builder
```

<a id="sym-2348"></a>

## AppendGenericObjectDeclarationFromContext

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 39 · method

```
AppendGenericObjectDeclarationFromContext(this StringBuilder builder, UhtClass _ )
```

AST · строки 39–42

```
41 Возвращает builder.Append("UObject* Obj = (UObject*)InScriptContext;")
```

<a id="sym-2349"></a>

## AppendGenericReturnValueHandler

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 44 · method

```
AppendGenericReturnValueHandler(this StringBuilder builder, UhtClass _1 , UhtProperty? _2 )
```

AST · строки 44–47

```
46 Возвращает builder.Append("return 0;")
```

<a id="sym-2350"></a>

## GenericScriptCodeGenerator

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 52 · method

```
GenericScriptCodeGenerator(IUhtExportFactory factory)
```

Границы Ctags · строки 52–55

```
54 Пустое тело функции.
```

<a id="sym-2351"></a>

## CanExportClass

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 57 · method

```
CanExportClass(UhtClass classObj)
```

AST · строки 57–82

```
59 Если !base.CanExportClass(classObj)
61   Возвращает false
64 Перебор — foreach (UhtType child in classObj.Children)
66   Если child is UhtFunction function
68     Если CanExportFunction(classObj, function)
70       Возвращает true
73   Иначе
73     Если child is UhtProperty property
75       Если CanExportProperty(classObj, property)
77         Возвращает true
81 Возвращает false
```

<a id="sym-2352"></a>

## ExportClass

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 84 · method

```
ExportClass(StringBuilder builder, UhtClass classObj)
```

AST · строки 84–136

```
86 Вызывает builder.Append("#pragma once\r\n\r\n")
88 Объявляет — List<UhtFunction> functions = classObj.Children.Where(x => x is UhtFunction).Cast<UhtFunction>().Reverse().ToList();
91 Перебор — foreach (UhtFunction function in classObj.Functions.Reverse())
93   Если CanExportFunction(classObj, function)
95     Вызывает ExportFunction(builder, classObj, function)
106 Перебор — foreach (UhtType child in classObj.Children)
108   Если child is UhtProperty property && CanExportProperty(classObj, property)
110     Вызывает ExportProperty(builder, classObj, property)
114 Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.Abstract)
116   Вызывает builder.AppendGenericWrapperFunctionDeclaration(classObj, "New").Append("\r\n")
117   Вызывает builder.Append("{\r\n")
118   Вызывает builder.Append("\tUObject* Outer = NULL;\r\n")
119   Вызывает builder.Append("\tFName Name = FName(\"ScriptObject\");\r\n")
120   Вызывает builder.Append("\tUObject* Obj = NewObject<").Append(classObj.SourceName).Append(">(Outer, Name);\r\n")
121   Вызывает builder.Append("\tif (Obj)\r\n\t{\r\n")
122   Вызывает builder.Append("\t\tFScriptObjectReferencer::Get().AddObjectReference(Obj);\r\n")
123   Вызывает builder.Append("\t\t// @todo: Register the object with the script context here\r\n")
124   Вызывает builder.Append("\t}\r\n\treturn 0;\r\n")
125   Вызывает builder.Append("}\r\n\r\n")
127   Вызывает builder.AppendGenericWrapperFunctionDeclaration(classObj, "Destroy").Append("\r\n")
128   Вызывает builder.Append("{\r\n")
129   Вызывает builder.Append('\t').AppendGenericObjectDeclarationFromContext(classObj).Append("\r\n")
130   Вызывает builder.Append("\tif (Obj)\r\n\t{\r\n")
131   Вызывает builder.Append("\t\tFScriptObjectReferencer::Get().RemoveObjectReference(Obj);\r\n")
132   Вызывает builder.Append("\t\t// @todo: Remove the object from the script context here if required\r\n")
133   Вызывает builder.Append("\t}\r\n\treturn 0;\r\n")
134   Вызывает builder.Append("}\r\n\r\n")
```

<a id="sym-2353"></a>

## ExportFunction

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 138 · method

```
ExportFunction(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 138–146

```
140 Вызывает builder.AppendGenericWrapperFunctionDeclaration(classObj, function.SourceName).Append("\r\n")
141 Вызывает builder.Append("{\r\n")
142 Вызывает builder.Append('\t').AppendGenericObjectDeclarationFromContext(classObj).Append("\r\n")
143 Вызывает AppendFunctionDispatch(builder, classObj, function)
144 Вызывает builder.Append('\t').AppendGenericReturnValueHandler(classObj, function.ReturnProperty).Append("\r\n")
145 Вызывает builder.Append("}\r\n\r\n")
```

<a id="sym-2354"></a>

## ExportProperty

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 148 · method

```
ExportProperty(StringBuilder builder, UhtClass classObj, UhtProperty property)
```

AST · строки 148–170

```
151 Вызывает builder.AppendGenericWrapperFunctionDeclaration(classObj, $"Get_{property.SourceName}").Append("\r\n")
152 Вызывает builder.Append("{\r\n")
153 Вызывает builder.Append('\t').AppendGenericObjectDeclarationFromContext(classObj).Append("\r\n")
154 Вызывает builder.Append("\tstatic FProperty* Property = FindScriptPropertyHelper(").Append(classObj.SourceName).Append("::StaticClass(), TEXT(\"").Append(property.SourceName).Append("\"));\r\n")
155 Вызывает builder.Append('\t').AppendGenericFunctionParamDeclaration(classObj, property).Append("\r\n")
156 Вызывает builder.Append("\tProperty->CopyCompleteValue(&").Append(property.SourceName).Append(", Property->ContainerPtrToValuePtr<void>(Obj));\r\n")
157 Вызывает builder.Append("\t// @todo: handle property value here\r\n")
158 Вызывает builder.Append("\treturn 0;\r\n")
159 Вызывает builder.Append("}\r\n\r\n")
162 Вызывает builder.AppendGenericWrapperFunctionDeclaration(classObj, $"Set_{property.SourceName}").Append("\r\n")
163 Вызывает builder.Append("{\r\n")
164 Вызывает builder.Append('\t').AppendGenericObjectDeclarationFromContext(classObj).Append("\r\n")
165 Вызывает builder.Append("\tstatic FProperty* Property = FindScriptPropertyHelper(").Append(classObj.SourceName).Append("::StaticClass(), TEXT(\"").Append(property.SourceName).Append("\"));\r\n")
166 Вызывает builder.Append('\t').AppendGenericFunctionParamDeclaration(classObj, property).Append("\r\n")
167 Вызывает builder.Append("\tProperty->CopyCompleteValue(Property->ContainerPtrToValuePtr<void>(Obj), &").Append(property.SourceName).Append(");\r\n")
168 Вызывает builder.Append("\treturn 0;\r\n")
169 Вызывает builder.Append("}\r\n\r\n")
```

<a id="sym-2355"></a>

## Finish

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/GenericScriptCodeGenerator.cs, строка 172 · method

```
Finish(StringBuilder builder, List<UhtClass> classes)
```

AST · строки 172–201

```
174 Объявляет — HashSet<UhtHeaderFile> uniqueHeaders = new();
175 Перебор — foreach (UhtClass classObj in classes)
177   Вызывает uniqueHeaders.Add(classObj.HeaderFile)
179 Объявляет — List<string> sortedHeaders = new();
180 Перебор — foreach (UhtHeaderFile headerFile in uniqueHeaders)
182   Вызывает sortedHeaders.Add(headerFile.FilePath)
184 Вызывает sortedHeaders.Sort(StringComparerUE.OrdinalIgnoreCase)
185 Перебор — foreach (string filePath in sortedHeaders)
187   Объявляет — string relativePath = Factory.GetPluginShortestIncludePath(filePath);
188   Вызывает builder.Append("#include \"").Append(relativePath).Append("\"\r\n")
191 Вызывает sortedHeaders.Clear()
192 Перебор — foreach (UhtClass classObj in classes)
194   Вызывает sortedHeaders.Add($"{classObj.EngineName}.script.h")
196 Вызывает sortedHeaders.Sort(StringComparerUE.OrdinalIgnoreCase)
197 Перебор — foreach (string filePath in sortedHeaders)
199   Вызывает builder.Append("#include \"").Append(filePath).Append("\"\r\n")
```

<a id="sym-2356"></a>

## AppendLuaWrapperFunctionDeclaration

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 16 · method

```
AppendLuaWrapperFunctionDeclaration(this StringBuilder builder, UhtClass classObj, string functionName)
```

AST · строки 16–19

```
18 Возвращает builder.Append("int32 ").Append(classObj.EngineName).Append('_').Append(functionName).Append("(lua_State* InScriptContext)")
```

<a id="sym-2357"></a>

## AppendLuaObjectDeclarationFromContext

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 21 · method

```
AppendLuaObjectDeclarationFromContext(this StringBuilder builder, UhtClass classObj)
```

AST · строки 21–24

```
23 Возвращает builder.Append("UObject* Obj = (").Append(classObj.SourceName).Append("*)lua_touserdata(InScriptContext, 1);")
```

<a id="sym-2358"></a>

## AppendLuaReturnValueHandler

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 26 · method

```
AppendLuaReturnValueHandler(this StringBuilder builder, UhtClass _ , UhtProperty? returnValue, string? returnValueName)
```

AST · строки 26–100

```
28 Если returnValue != null
30   Если returnValue is UhtIntProperty
32     Вызывает builder.Append("lua_pushinteger(InScriptContext, ").Append(returnValueName).Append(");\r\n")
34   Иначе
34     Если returnValue is UhtFloatProperty
36       Вызывает builder.Append("lua_pushnumber(InScriptContext, ").Append(returnValueName).Append(");\r\n")
38     Иначе
38       Если returnValue is UhtStrProperty
40         Вызывает builder.Append("lua_pushstring(InScriptContext, TCHAR_TO_ANSI(*").Append(returnValueName).Append("));\r\n")
42       Иначе
42         Если returnValue is UhtNameProperty
44           Вызывает builder.Append("lua_pushstring(InScriptContext, TCHAR_TO_ANSI(*").Append(returnValueName).Append(".ToString()));\r\n")
46         Иначе
46           Если returnValue is UhtBoolProperty
48             Вызывает builder.Append("lua_pushboolean(InScriptContext, ").Append(returnValueName).Append(");\r\n")
50           Иначе
50             Если returnValue is UhtStructProperty structProperty
52               Если structProperty.ScriptStruct.EngineName == "Vector2D"
54                 Вызывает builder.Append("FLuaVector2D::Return(InScriptContext, ").Append(returnValueName).Append(");\r\n")
56               Иначе
56                 Если structProperty.ScriptStruct.EngineName == "Vector"
58                   Вызывает builder.Append("FLuaVector::Return(InScriptContext, ").Append(returnValueName).Append(");\r\n")
60                 Иначе
60                   Если structProperty.ScriptStruct.EngineName == "Vector4"
62                     Вызывает builder.Append("FLuaVector4::Return(InScriptContext, ").Append(returnValueName).Append(");\r\n")
64                   Иначе
64                     Если structProperty.ScriptStruct.EngineName == "Quat"
66                       Вызывает builder.Append("FLuaQuat::Return(InScriptContext, ").Append(returnValueName).Append(");\r\n")
68                     Иначе
68                       Если structProperty.ScriptStruct.EngineName == "LinearColor"
70                         Вызывает builder.Append("FLuaLinearColor::Return(InScriptContext, ").Append(returnValueName).Append(");\r\n")
72                       Иначе
72                         Если structProperty.ScriptStruct.EngineName == "Color"
74                           Вызывает builder.Append("FLuaLinearColor::Return(InScriptContext, FLinearColor(").Append(returnValueName).Append("));\r\n")
76                         Иначе
76                           Если structProperty.ScriptStruct.EngineName == "Transform"
78                             Вызывает builder.Append("FLuaTransform::Return(InScriptContext, ").Append(returnValueName).Append(");\r\n")
81                           Иначе
82                             Выбрасывает исключение — throw new UhtIceException($"Unsupported function return value struct type: {structProperty.ScriptStruct.EngineName}");
85             Иначе
85               Если returnValue is UhtObjectPropertyBase
87                 Вызывает builder.Append("lua_pushlightuserdata(InScriptContext, ").Append(returnValueName).Append(");\r\n")
90               Иначе
91                 Выбрасывает исключение — throw new UhtIceException($"Unsupported function return type: {returnValue.GetType().Name}");
93   Вызывает builder.Append("\treturn 1;")
96 Иначе
97   Вызывает builder.Append("return 0;")
99 Возвращает builder
```

<a id="sym-2359"></a>

## LuaScriptCodeGenerator

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 105 · method

```
LuaScriptCodeGenerator(IUhtExportFactory factory)
```

Границы Ctags · строки 105–108

```
107 Пустое тело функции.
```

<a id="sym-2360"></a>

## CanExportClass

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 110 · method

```
CanExportClass(UhtClass classObj)
```

AST · строки 110–142

```
112 Если !base.CanExportClass(classObj)
114   Возвращает false
117 Цикл — for (UhtClass? current = classObj; current != null; current = current.SuperClass)
119   Перебор — foreach (UhtType child in current.Children)
121     Если child is UhtFunction function
123       Если CanExportFunction(classObj, function)
125         Возвращает true
131 Перебор — foreach (UhtType child in classObj.Children)
133   Если child is UhtProperty property
135     Если CanExportProperty(classObj, property)
137       Возвращает true
141 Возвращает false
```

<a id="sym-2361"></a>

## CanExportFunction

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 144 · method

```
CanExportFunction(UhtClass classObj, UhtFunction function)
```

AST · строки 144–162

```
146 Если !base.CanExportFunction(classObj, function)
148   Возвращает false
151 Перебор — foreach (UhtType child in function.Children)
153   Если child is UhtProperty property
155     Если !IsPropertyTypeSupported(property)
157       Возвращает false
161 Возвращает true
```

<a id="sym-2362"></a>

## CanExportProperty

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 164 · method

```
CanExportProperty(UhtClass classObj, UhtProperty property)
```

AST · строки 164–167

```
166 Возвращает property.PropertyFlags.HasAnyFlags(EPropertyFlags.Edit) && IsPropertyTypeSupported(property)
```

<a id="sym-2363"></a>

## IsPropertyTypeSupported

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 169 · method

```
IsPropertyTypeSupported(UhtProperty property)
```

AST · строки 169–201

```
171 Если property is UhtStructProperty structProperty
173   Возвращает structProperty.ScriptStruct.EngineName == "Vector2D" || structProperty.ScriptStruct.EngineName == "Vector" || structProperty.ScriptStruct.EngineName == "Vector4" || structProperty.ScriptStruct.EngineName == "Quat" || structProperty.ScriptStruct.EngineName == "LinearColor" || structProperty.ScriptStruct.EngineName == "Color" || structProperty.ScriptStruct.EngineName == "Transform"
182 Иначе
182   Если property is UhtLazyObjectPtrProperty || property is UhtSoftObjectProperty || property is UhtSoftClassProperty || property is UhtWeakObjectPtrProperty
188     Возвращает false
190   Иначе
190     Если property is UhtIntProperty || property is UhtFloatProperty || property is UhtStrProperty || property is UhtNameProperty || property is UhtBoolProperty || property is UhtObjectPropertyBase
198       Возвращает true
200 Возвращает false
```

<a id="sym-2364"></a>

## ExportClass

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 203 · method

```
ExportClass(StringBuilder builder, UhtClass classObj)
```

AST · строки 203–300

```
205 Вызывает builder.Append("#pragma once\r\n\r\n")
207 Объявляет — List<UhtFunction> functions = classObj.Children.Where(x => x is UhtFunction).Cast<UhtFunction>().Reverse().ToList();
210 Цикл — for (UhtClass? current = classObj; current != null; current = current.SuperClass)
212   Перебор — foreach (UhtFunction function in current.Functions.Reverse())
214     Если CanExportFunction(classObj, function)
216       Вызывает ExportFunction(builder, classObj, function)
221 Цикл — for (UhtClass? current = classObj; current != null; current = current.SuperClass)
223   Перебор — foreach (UhtType child in current.Children)
225     Если child is UhtProperty property && CanExportProperty(classObj, property)
227       Вызывает ExportProperty(builder, classObj, property)
232 Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.Abstract)
234   Вызывает builder.AppendLuaWrapperFunctionDeclaration(classObj, "New").Append("\r\n")
235   Вызывает builder.Append("{\r\n")
236   Вызывает builder.Append("\tUObject* Outer = (UObject*)lua_touserdata(InScriptContext, 1);\r\n")
237   Вызывает builder.Append("\tFName Name = FName(luaL_checkstring(InScriptContext, 2));\r\n")
238   Вызывает builder.Append("\tUObject* Obj = NewObject<").Append(classObj.SourceName).Append(">(Outer, Name);\r\n")
239   Вызывает builder.Append("\tif (Obj)\r\n\t{\r\n")
240   Вызывает builder.Append("\t\tFScriptObjectReferencer::Get().AddObjectReference(Obj);\r\n")
241   Вызывает builder.Append("\t}\r\n")
242   Вызывает builder.Append("\tlua_pushlightuserdata(InScriptContext, Obj);\r\n")
243   Вызывает builder.Append("\treturn 1;\r\n")
244   Вызывает builder.Append("}\r\n\r\n")
246   Вызывает builder.AppendLuaWrapperFunctionDeclaration(classObj, "Destroy").Append("\r\n")
247   Вызывает builder.Append("{\r\n")
248   Вызывает builder.Append('\t').AppendLuaObjectDeclarationFromContext(classObj).Append("\r\n")
249   Вызывает builder.Append("\tif (Obj)\r\n\t{\r\n")
250   Вызывает builder.Append("\t\tFScriptObjectReferencer::Get().RemoveObjectReference(Obj);\r\n")
251   Вызывает builder.Append("\t}\r\n")
252   Вызывает builder.Append("\treturn 0;\r\n")
253   Вызывает builder.Append("}\r\n\r\n")
257 Вызывает builder.AppendLuaWrapperFunctionDeclaration(classObj, "Class").Append("\r\n")
258 Вызывает builder.Append("{\r\n")
259 Вызывает builder.Append("\tUClass* Class = ").Append(classObj.SourceName).Append("::StaticClass();\r\n")
260 Вызывает builder.Append("\tlua_pushlightuserdata(InScriptContext, Class);\r\n")
261 Вызывает builder.Append("\treturn 1;\r\n")
262 Вызывает builder.Append("}\r\n\r\n")
265 Вызывает builder.Append("static const luaL_Reg ").Append(classObj.EngineName).Append("_Lib[] =\r\n")
266 Вызывает builder.Append("{\r\n")
267 Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.Abstract)
269   Вызывает builder.Append("\t{ \"New\", ").Append(classObj.EngineName).Append("_New },\r\n")
270   Вызывает builder.Append("\t{ \"Destroy\", ").Append(classObj.EngineName).Append("_Destroy },\r\n")
271   Вызывает builder.Append("\t{ \"Class\", ").Append(classObj.EngineName).Append("_Class },\r\n")
275 Цикл — for (UhtClass? current = classObj; current != null; current = current.SuperClass)
277   Перебор — foreach (UhtFunction function in current.Functions.Reverse())
279     Если CanExportFunction(classObj, function)
281       Вызывает builder.Append("\t{ \"").Append(function.SourceName).Append("\", ").Append(classObj.EngineName).Append('_').Append(function.SourceName).Append(" },\r\n")
286 Цикл — for (UhtClass? current = classObj; current != null; current = current.SuperClass)
288   Перебор — foreach (UhtType child in current.Children)
290     Если child is UhtProperty property && CanExportProperty(classObj, property)
292       Вызывает builder.Append("\t{ \"Get_").Append(property.SourceName).Append("\", ").Append(classObj.EngineName).Append("_Get_").Append(property.SourceName).Append(" },\r\n")
293       Вызывает builder.Append("\t{ \"Set_").Append(property.SourceName).Append("\", ").Append(classObj.EngineName).Append("_Set_").Append(property.SourceName).Append(" },\r\n")
298 Вызывает builder.Append("\t{ NULL, NULL }\r\n")
299 Вызывает builder.Append("};\r\n\r\n")
```

<a id="sym-2365"></a>

## ExportFunction

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 302 · method

```
ExportFunction(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 302–324

```
304 Объявляет — UhtClass? functionSuper = null;
305 Если function.Outer != null && function.Outer != classObj && function.Outer is UhtClass outerClass && base.CanExportClass(outerClass)
307   Записывает в functionSuper значение outerClass
310 Вызывает builder.AppendLuaWrapperFunctionDeclaration(classObj, function.SourceName).Append("\r\n")
311 Вызывает builder.Append("{\r\n")
312 Если functionSuper == null
314   Вызывает builder.Append('\t').AppendLuaObjectDeclarationFromContext(classObj).Append("\r\n")
315   Вызывает AppendFunctionDispatch(builder, classObj, function)
316   Объявляет — string returnValueName = function.ReturnProperty != null ? $"Params.{function.ReturnProperty.SourceName}" : String.Empty;
317   Вызывает builder.Append('\t').AppendLuaReturnValueHandler(classObj, function.ReturnProperty, returnValueName).Append("\r\n")
320 Иначе
321   Вызывает builder.Append("\treturn ").Append(functionSuper.EngineName).Append('_').Append(function.SourceName).Append("(InScriptContext);\r\n")
323 Вызывает builder.Append("}\r\n\r\n")
```

<a id="sym-2366"></a>

## ExportProperty

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 326 · method

```
ExportProperty(StringBuilder builder, UhtClass classObj, UhtProperty property)
```

AST · строки 326–368

```
328 Объявляет — UhtClass? propertySuper = null;
329 Если property.Outer != null && property.Outer != classObj && property.Outer is UhtClass outerClass && base.CanExportClass(outerClass)
331   Записывает в propertySuper значение outerClass
335 Вызывает builder.AppendLuaWrapperFunctionDeclaration(classObj, $"Get_{property.SourceName}").Append("\r\n")
336 Вызывает builder.Append("{\r\n")
337 Если propertySuper == null
339   Вызывает builder.Append('\t').AppendLuaObjectDeclarationFromContext(classObj).Append("\r\n")
340   Вызывает builder.Append("\tstatic FProperty* Property = FindScriptPropertyHelper(").Append(classObj.SourceName).Append("::StaticClass(), TEXT(\"").Append(property.SourceName).Append("\"));\r\n")
341   Вызывает builder.Append('\t').AppendPropertyText(property, UhtPropertyTextType.GenericFunctionArgOrRetVal).Append(" PropertyValue;\r\n")
342   Вызывает builder.Append("\tProperty->CopyCompleteValue(&PropertyValue, Property->ContainerPtrToValuePtr<void>(Obj));\r\n")
343   Вызывает builder.Append('\t').AppendLuaReturnValueHandler(classObj, property, "PropertyValue").Append("\r\n")
346 Иначе
347   Вызывает builder.Append("\treturn ").Append(propertySuper.EngineName).Append('_').Append("Get_").Append(property.SourceName).Append("(InScriptContext);\r\n")
349 Вызывает builder.Append("}\r\n\r\n")
352 Вызывает builder.AppendLuaWrapperFunctionDeclaration(classObj, $"Set_{property.SourceName}").Append("\r\n")
353 Вызывает builder.Append("{\r\n")
354 Если propertySuper == null
356   Вызывает builder.Append('\t').AppendLuaObjectDeclarationFromContext(classObj).Append("\r\n")
357   Вызывает builder.Append("\tstatic FProperty* Property = FindScriptPropertyHelper(").Append(classObj.SourceName).Append("::StaticClass(), TEXT(\"").Append(property.SourceName).Append("\"));\r\n")
358   Вызывает builder.Append('\t').AppendPropertyText(property, UhtPropertyTextType.GenericFunctionArgOrRetVal).Append(" PropertyValue = ")
359   Вызывает AppendInitializeFunctionDispatchParam(builder, classObj, null, property, 0).Append(";\r\n")
360   Вызывает builder.Append("\tProperty->CopyCompleteValue(Property->ContainerPtrToValuePtr<void>(Obj), &PropertyValue);\r\n")
361   Вызывает builder.Append("\treturn 0;\r\n")
364 Иначе
365   Вызывает builder.Append("\treturn ").Append(propertySuper.EngineName).Append('_').Append("Set_").Append(property.SourceName).Append("(InScriptContext);\r\n")
367 Вызывает builder.Append("}\r\n\r\n")
```

<a id="sym-2367"></a>

## Finish

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 370 · method

```
Finish(StringBuilder builder, List<UhtClass> classes)
```

AST · строки 370–403

```
372 Объявляет — HashSet<UhtHeaderFile> uniqueHeaders = new();
373 Перебор — foreach (UhtClass classObj in classes)
375   Вызывает uniqueHeaders.Add(classObj.HeaderFile)
377 Объявляет — List<string> sortedHeaders = new();
378 Перебор — foreach (UhtHeaderFile headerFile in uniqueHeaders)
380   Вызывает sortedHeaders.Add(headerFile.FilePath)
382 Вызывает sortedHeaders.Sort(StringComparerUE.OrdinalIgnoreCase)
383 Перебор — foreach (string filePath in sortedHeaders)
385   Объявляет — string relativePath = Factory.GetPluginShortestIncludePath(filePath);
386   Вызывает builder.Append("#include \"").Append(relativePath).Append("\"\r\n")
389 Вызывает classes.Sort((x, y) => StringComparerUE.OrdinalIgnoreCase.Compare(x.EngineName, y.EngineName))
390 Вызывает sortedHeaders.Clear()
391 Перебор — foreach (UhtClass classObj in classes)
393   Вызывает builder.Append("#include \"").Append(classObj.EngineName).Append(".script.h\"\r\n")
395 Вызывает builder.Append("\r\n")
396 Вызывает builder.Append("void LuaRegisterExportedClasses(lua_State* InScriptContext)\r\n")
397 Вызывает builder.Append("{\r\n")
398 Перебор — foreach(UhtClass classObj in classes)
400   Вызывает builder.Append("\tFLuaUtils::RegisterLibrary(InScriptContext, ").Append(classObj.EngineName).Append("_Lib, \"").Append(classObj.EngineName).Append("\");\r\n")
402 Вызывает builder.Append("}\r\n\r\n")
```

<a id="sym-2368"></a>

## AppendInitializeFunctionDispatchParam

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/LuaScriptCodeGenerator.cs, строка 405 · method

```
AppendInitializeFunctionDispatchParam(StringBuilder builder, UhtClass classObj, UhtFunction? function, UhtProperty property, int propertyIndex)
```

AST · строки 405–484

```
407 Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.ReturnParm)
409   Объявляет — int paramIndex = propertyIndex + 2;
410   Если property is UhtIntProperty
412     Вызывает builder.Append("(luaL_checkint")
414   Иначе
414     Если property is UhtFloatProperty
416       Вызывает builder.Append("(float)(luaL_checknumber")
418     Иначе
418       Если property is UhtStrProperty
420         Вызывает builder.Append("ANSI_TO_TCHAR(luaL_checkstring")
422       Иначе
422         Если property is UhtNameProperty
424           Вызывает builder.Append("FName(luaL_checkstring")
426         Иначе
426           Если property is UhtBoolProperty
428             Вызывает builder.Append("!!(lua_toboolean")
430           Иначе
430             Если property is UhtStructProperty structProperty
432               Если structProperty.ScriptStruct.EngineName == "Vector2D"
434                 Вызывает builder.Append("(FLuaVector2D::Get")
436               Иначе
436                 Если structProperty.ScriptStruct.EngineName == "Vector"
438                   Вызывает builder.Append("(FLuaVector::Get")
440                 Иначе
440                   Если structProperty.ScriptStruct.EngineName == "Vector4"
442                     Вызывает builder.Append("(FLuaVector4::Get")
444                   Иначе
444                     Если structProperty.ScriptStruct.EngineName == "Quat"
446                       Вызывает builder.Append("(FLuaQuat::Get")
448                     Иначе
448                       Если structProperty.ScriptStruct.EngineName == "LinearColor"
450                         Вызывает builder.Append("(FLuaLinearColor::Get")
452                       Иначе
452                         Если structProperty.ScriptStruct.EngineName == "Color"
454                           Вызывает builder.Append("FColor(FLuaLinearColor::Get")
456                         Иначе
456                           Если structProperty.ScriptStruct.EngineName == "Transform"
458                             Вызывает builder.Append("(FLuaTransform::Get")
461                           Иначе
462                             Выбрасывает исключение — throw new UhtIceException($"Unsupported function param struct type: {structProperty.ScriptStruct.EngineName}");
465             Иначе
465               Если property is UhtClassProperty
467                 Вызывает builder.Append("(UClass*)(lua_touserdata")
469               Иначе
469                 Если property is UhtObjectPropertyBase
471                   Вызывает builder.Append('(').AppendPropertyText(property, UhtPropertyTextType.GenericFunctionArgOrRetVal).Append(")(lua_touserdata")
474                 Иначе
475                   Выбрасывает исключение — throw new UhtIceException($"Unsupported function param type: {property.GetType().Name}");
477   Вызывает builder.Append("(InScriptContext, ").Append(paramIndex).Append("))")
480 Иначе
481   Вызывает base.AppendInitializeFunctionDispatchParam(builder, classObj, function, property, propertyIndex)
483 Возвращает builder
```

<a id="sym-2369"></a>

## ScriptCodeGeneratorBase

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 21 · method

```
ScriptCodeGeneratorBase(IUhtExportFactory factory)
```

Границы Ctags · строки 21–24

```
23 Записывает в Factory значение factory
```

<a id="sym-2370"></a>

## Generate

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 29 · method

```
Generate()
```

AST · строки 29–62

```
31 Объявляет — DirectoryReference configDirectory = DirectoryReference.Combine(Unreal.EngineDirectory, "Programs/UnrealBuildTool");
32 Объявляет — ConfigHierarchy ini = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, configDirectory, BuildHostPlatform.Current.Platform);
33 Вызывает ini.GetArray("Plugins", "ScriptSupportedModules", out List<string>? supportedScriptModules)
36 Объявляет — List<UhtClass> classes = new();
37 Объявляет — List<Task?> tasks = new();
38 Перебор — foreach (UhtModule module in Session.Modules)
40   Если module.Module.ModuleType != UHTModuleType.EngineRuntime && module.Module.ModuleType != UHTModuleType.GameRuntime
42     Переходит к следующей итерации — continue;
45   Если supportedScriptModules != null && !supportedScriptModules.Any(x => String.Compare(x, module.Module.Name, StringComparison.OrdinalIgnoreCase) == 0)
47     Переходит к следующей итерации — continue;
50   Вызывает QueueClassExports(module.ScriptPackage, module.ScriptPackage, classes, tasks)
54 Объявляет — Task[]? waitTasks = tasks.Where(x => x != null).Cast<Task>().ToArray();
55 Если waitTasks.Length > 0
57   Вызывает Task.WaitAll(waitTasks)
61 Вызывает Finish(classes)
```

<a id="sym-2371"></a>

## QueueClassExports

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 71 · method

```
QueueClassExports(UhtPackage package, UhtType type, List<UhtClass> classes, List<Task?> tasks)
```

AST · строки 71–85

```
73 Если type is UhtClass classObj
75   Если CanExportClass(classObj)
77     Вызывает classes.Add(classObj)
78     Вызывает tasks.Add(Factory.CreateTask((factory) => { ExportClass(classObj); }))
81 Перебор — foreach (UhtType child in type.Children)
83   Вызывает QueueClassExports(package, child, classes, tasks)
```

<a id="sym-2372"></a>

## CanExportClass

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 92 · method

```
CanExportClass(UhtClass classObj)
```

AST · строки 92–95

```
94 Возвращает classObj.ClassFlags.HasAnyFlags(EClassFlags.RequiredAPI | EClassFlags.MinimalAPI)
```

<a id="sym-2373"></a>

## CanExportFunction

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 103 · method

```
CanExportFunction(UhtClass classObj, UhtFunction function)
```

AST · строки 103–128

```
106 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate)
108   Возвращает false
112 Перебор — foreach (UhtType child in function.Children)
114   Если child is UhtArrayProperty || child is UhtDelegateProperty || child is UhtMulticastDelegateProperty || child is UhtWeakObjectPtrProperty || child is UhtInterfaceProperty
120     Возвращает false
122   Если child is UhtProperty property && property.IsStaticArray
124     Возвращает false
127 Возвращает true
```

<a id="sym-2374"></a>

## CanExportProperty

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 136 · method

```
CanExportProperty(UhtClass classObj, UhtProperty property)
```

AST · строки 136–163

```
139 Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.RequiredAPI)
141   Возвращает false
145 Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.NativeAccessSpecifierPrivate | EPropertyFlags.NativeAccessSpecifierProtected) || !property.PropertyFlags.HasAnyFlags(EPropertyFlags.Edit)
148   Возвращает false
152 Если property.IsStaticArray || property is UhtArrayProperty || property is UhtDelegateProperty || property is UhtMulticastDelegateProperty || property is UhtWeakObjectPtrProperty || property is UhtInterfaceProperty || property is UhtStructProperty
160   Возвращает false
162 Возвращает true
```

<a id="sym-2375"></a>

## ExportClass

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 169 · method

```
ExportClass(UhtClass classObj)
```

AST · строки 169–175

```
171 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Big);
172 Вызывает ExportClass(borrower.StringBuilder, classObj)
173 Объявляет — string fileName = Factory.MakePath(classObj.EngineName, ".script.h");
174 Вызывает Factory.CommitOutput(fileName, borrower.StringBuilder)
```

<a id="sym-2376"></a>

## Finish

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 177 · method

```
Finish(List<UhtClass> classes)
```

AST · строки 177–183

```
179 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Big);
180 Вызывает Finish(borrower.StringBuilder, classes)
181 Объявляет — string fileName = Factory.MakePath("GeneratedScriptLibraries", ".inl");
182 Вызывает Factory.CommitOutput(fileName, borrower.StringBuilder)
```

<a id="sym-2377"></a>

## ExportClass

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 185 · method

```
ExportClass(StringBuilder builder, UhtClass classObj)
```

Явное объявление · строки 185–185

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-2378"></a>

## Finish

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 187 · method

```
Finish(StringBuilder builder, List<UhtClass> classes)
```

Явное объявление · строки 187–187

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-2379"></a>

## AppendInitializeFunctionDispatchParam

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 189 · method

```
AppendInitializeFunctionDispatchParam(StringBuilder builder, UhtClass classObj, UhtFunction? function, UhtProperty property, int propertyIndex)
```

AST · строки 189–200

```
191 Если property is UhtObjectPropertyBase
193   Вызывает builder.Append("NULL")
196 Иначе
197   Вызывает builder.AppendPropertyText(property, UhtPropertyTextType.GenericFunctionArgOrRetVal).Append("()")
199 Возвращает builder
```

<a id="sym-2380"></a>

## AppendFunctionDispatch

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptCodeGeneratorBase.cs, строка 202 · method

```
AppendFunctionDispatch(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 202–235

```
204 Объявляет — bool hasParamsOrReturnValue = function.Children.Count > 0;
205 Если hasParamsOrReturnValue
207   Вызывает builder.Append("\tstruct FDispatchParams\r\n")
208   Вызывает builder.Append("\t{\r\n")
209   Перебор — foreach (UhtProperty property in function.Children)
211     Вызывает builder.Append("\t\t").AppendPropertyText(property, UhtPropertyTextType.GenericFunctionArgOrRetVal).Append(' ').Append(property.SourceName).Append(";\r\n")
213   Вызывает builder.Append("\t} Params;\r\n")
214   Объявляет — int propertyIndex = 0;
215   Перебор — foreach (UhtProperty property in function.Children)
217     Вызывает builder.Append("\tParams.").Append(property.SourceName).Append(" = ")
218     Вызывает AppendInitializeFunctionDispatchParam(builder, classObj, function, property, propertyIndex).Append(";\r\n")
219     Операция — propertyIndex++
223 Вызывает builder.Append("\tstatic UFunction* Function = Obj->FindFunctionChecked(TEXT(\"").Append(function.SourceName).Append("\"));\r\n")
225 Если hasParamsOrReturnValue
227   Вызывает builder.Append("\tcheck(Function->ParmsSize == sizeof(FDispatchParams));\r\n")
228   Вызывает builder.Append("\tObj->ProcessEvent(Function, &Params);\r\n")
231 Иначе
232   Вызывает builder.Append("\tObj->ProcessEvent(Function, NULL);\r\n")
234 Возвращает builder
```

<a id="sym-2381"></a>

## ScriptGeneratorExporter

Plugins/ScriptPlugin/Source/ScriptGeneratorUbtPlugin/ScriptGenerator.cs, строка 12 · method

```
ScriptGeneratorExporter(IUhtExportFactory Factory)
```

AST · строки 12–37

```
16 Если !Factory.Session.IsPluginEnabled("ScriptPlugin", false)
18   Завершает вызов без значения
22 Если Factory.PluginModule != null
24   Объявляет — int Value;
25   Если Factory.PluginModule.TryGetDefine("WITH_LUA", out Value)
27     Если Value == 0
29       Вызывает new GenericScriptCodeGenerator(Factory).Generate()
32     Иначе
33       Вызывает new LuaScriptCodeGenerator(Factory).Generate()
```

<a id="sym-2382"></a>

## ScriptPlugin

Plugins/ScriptPlugin/Source/ScriptPlugin/ScriptPlugin.Build.cs, строка 9 · method

```
ScriptPlugin(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–57

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "SlateCore", // ... add other public dependencies that you statically link with here ... } )
23 Если Target.bBuildEditor == true
26   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", } )
36 Объявляет — var LuaPath = Path.Combine("..", "Plugins", "ScriptPlugin", "Source", "Lua");
37 Объявляет — var LuaLibDirectory = Path.Combine(LuaPath, "Lib", Target.Platform.ToString(), "Release");
38 Объявляет — var LuaLibPath = Path.Combine(LuaLibDirectory, "Lua.lib");
39 Если File.Exists(LuaLibPath)
41   Вызывает PublicDefinitions.Add("WITH_LUA=1")
44   Объявляет — var IncludePath = Path.GetFullPath(Path.Combine(LuaPath, "Include"));
45   Вызывает PrivateIncludePaths.Add(IncludePath)
48   Вызывает PublicAdditionalLibraries.Add(LuaLibPath)
53 Иначе
55   Вызывает PublicDefinitions.Add("WITH_LUA=0")
```

<a id="sym-2383"></a>

## SlateInsights

Plugins/Slate/SlateInsights/Source/SlateInsights/SlateInsights.Build.cs, строка 7 · method

```
SlateInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "SlateCore", "Slate", "TraceLog", "TraceAnalysis", "TraceServices", "TraceInsights", "TraceInsightsCore", "AssetRegistry", "ApplicationCore", "SourceCodeAccess", })
27 Если Target.bCompileAgainstEngine
29   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", })
```

<a id="sym-2384"></a>

## SlateScriptingCommands

Plugins/Slate/SlateScripting/Source/SlateScriptingCommands/SlateScriptingCommands.Build.cs, строка 7 · method

```
SlateScriptingCommands(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "Engine" })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore" })
```

<a id="sym-2385"></a>

## SubtitlesAndClosedCaptions

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptions/SubtitlesAndClosedCaptions.Build.cs, строка 7 · method

```
SubtitlesAndClosedCaptions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Slate", "SlateCore", } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "InputCore", "MovieSceneTracks", "MovieScene", "UMG", "ViewportWidgetOverlay" } )
```

<a id="sym-2386"></a>

## SubtitlesAndClosedCaptionsEditor

Plugins/SubtitlesAndClosedCaptions/Source/SubtitlesAndClosedCaptionsEditor/SubtitlesAndClosedCaptionsEditor.Build.cs, строка 7 · method

```
SubtitlesAndClosedCaptionsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AssetTools", "Blutility", "LevelSequence", "MovieScene", "MovieSceneTools", "Overlay", "Sequencer", "SequencerCore", "Slate", "SlateCore", "SubtitlesAndClosedCaptions", } )
29 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "AssetDefinition", "Core", "CoreUObject", "Engine", "UnrealEd" } )
```

<a id="sym-2387"></a>

## AudioCQTests

Plugins/Tests/AudioCQTests/Source/AudioCQTests/AudioCQTests.Build.cs, строка 8 · method

```
AudioCQTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–26

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AudioExtensions", "AudioLinkEngine", "AudioMixer", "Core", "CoreUObject", "CQTest", "Engine", "SignalProcessing", "SoundFieldRendering", } )
```

<a id="sym-2388"></a>

## AutomationDriverTests

Plugins/Tests/AutomationDriverTests/Source/AutomationDriverTests/AutomationDriverTests.Build.cs, строка 7 · method

```
AutomationDriverTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "AutomationDriver", // ... add other public dependencies that you statically link with here ... } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "AutomationDriver", "Core", "ApplicationCore", "Json", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2389"></a>

## CQTestTests

Plugins/Tests/CQTest/Source/CQTestTests/CQTestTests.Build.cs, строка 7 · method

```
CQTestTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "CQTest" } )
22 Если Target.bBuildEditor
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "EngineSettings", "LevelEditor", "UnrealEd" })
33 Вызывает SetupIrisSupport(Target)
```

<a id="sym-2390"></a>

## CQTestEnhancedInput

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInput/CQTestEnhancedInput.Build.cs, строка 7 · method

```
CQTestEnhancedInput(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EnhancedInput" } )
```

<a id="sym-2391"></a>

## CQTestEnhancedInputTests

Plugins/Tests/CQTestEnhancedInput/Source/CQTestEnhancedInputTests/CQTestEnhancedInputTests.Build.cs, строка 7 · method

```
CQTestEnhancedInputTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "EnhancedInput", "CQTest", "CQTestEnhancedInput", } )
```

<a id="sym-2392"></a>

## CQTestExperimentalTests

Plugins/Tests/CQTestExperimental/Source/CQTestExperimentalTests/CQTestExperimentalTests.Build.cs, строка 7 · method

```
CQTestExperimentalTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NetCore", "CQTest" } )
22 Если Target.bBuildEditor
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EngineSettings", "LevelEditor", "UnrealEd" })
32 Вызывает SetupIrisSupport(Target)
```

<a id="sym-2393"></a>

## EditorTests

Plugins/Tests/EditorTests/Source/EditorTests/EditorTests.Build.cs, строка 7 · method

```
EditorTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "ApplicationCore", "InputCore", "LevelEditor", "CoreUObject", "RenderCore", "Engine", "NavigationSystem", "Slate", "SlateCore", "AssetTools", "MainFrame", "MaterialEditor", "JsonUtilitiesEditor", "JsonUtilities", "Json", "Analytics", "ContentBrowser", "SourceControl", "RHI", "BlueprintGraph", "AddContentDialog", "GraphEditor", "DirectoryWatcher", "Projects", "EditorFramework", "UnrealEd", "AudioEditor", "AnimGraphRuntime", "MeshMergeUtilities", "MaterialBaking", "MeshDescription", "StaticMeshDescription", "MeshBuilder", "RawMesh", "AutomationController", "Blutility", "UMGEditor", "UMG" } )
```

<a id="sym-2394"></a>

## FbxAutomationTestBuilder

Plugins/Tests/FbxAutomationTestBuilder/Source/FbxAutomationTestBuilder/FbxAutomationTestBuilder.Build.cs, строка 7 · method

```
FbxAutomationTestBuilder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "InputCore", "CoreUObject", "Slate", "Engine", "UnrealEd", "PropertyEditor", "LevelEditor" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "UnrealEd", "WorkspaceMenuStructure" } )
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "SlateCore", "Slate", } )
```

<a id="sym-2395"></a>

## FunctionalTestingEditor

Plugins/Tests/FunctionalTestingEditor/Source/FunctionalTestingEditor.Build.cs, строка 7 · method

```
FunctionalTestingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "InputCore", "CoreUObject", "SlateCore", "Slate", "Engine", "AssetRegistry" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "EditorFramework", "UnrealEd", "LevelEditor", "SessionFrontend", "FunctionalTesting", "PlacementMode", "WorkspaceMenuStructure", "ScreenShotComparisonTools", "ToolMenus", } )
```

<a id="sym-2396"></a>

## InterchangeTestEditor

Plugins/Tests/InterchangeTests/Source/InterchangeTestEditor/InterchangeTestEditor.Build.cs, строка 9 · method

```
InterchangeTestEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–40

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ContentBrowser", "Engine", "EditorStyle", "InputCore", "InterchangeCore", "InterchangeTests", "LevelEditor", "PropertyEditor", "ToolMenus", "UnrealEd" } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetTools", "WorkspaceMenuStructure", "SlateCore", "Slate", "AutomationTest" } )
```

<a id="sym-2397"></a>

## InterchangeTests

Plugins/Tests/InterchangeTests/Source/InterchangeTests/InterchangeTests.Build.cs, строка 9 · method

```
InterchangeTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–41

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Json", "JsonUtilities" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "InterchangePipelines", "InterchangeCore", "InterchangeDispatcher", "InterchangeEngine", "LevelSequence", "MeshDescription", "MovieScene", "StaticMeshDescription", "SkeletalMeshDescription", "UnrealEd", "VariantManagerContent", "FunctionalTesting", "LevelEditor" } )
```

<a id="sym-2398"></a>

## PythonAutomationTest

Plugins/Tests/PythonAutomationTest/Source/PythonAutomationTest/PythonAutomationTest.Build.cs, строка 7 · method

```
PythonAutomationTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine", "Projects", "UnrealEd", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "PythonScriptPlugin", } )
```

<a id="sym-2399"></a>

## RHITests

Plugins/Tests/RHITests/Source/RHITests/RHITests.Build.cs, строка 7 · method

```
RHITests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RHI", "Engine", "RenderCore", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", } )
```

<a id="sym-2400"></a>

## RuntimeTests

Plugins/Tests/RuntimeTests/Source/RuntimeTests/RuntimeTests.Build.cs, строка 7 · method

```
RuntimeTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MassCore", "MassEntity", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "AsyncMessageSystem", "GameplayTags", } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.Add("ScreenShotComparisonTools")
```

<a id="sym-2401"></a>

## TestFramework

Plugins/Tests/TestFramework/Source/TestFramework/TestFramework.Build.cs, строка 7 · method

```
TestFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2402"></a>

## TestSamples

Plugins/Tests/TestSamples/Source/TestSamples/TestSamples.Build.cs, строка 7 · method

```
TestSamples(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2403"></a>

## WidgetAutomationTests

Plugins/Tests/WidgetAutomationTests/Source/WidgetAutomationTests/WidgetAutomationTests.Build.cs, строка 7 · method

```
WidgetAutomationTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–56

```
10 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorTests", "Engine", "Slate", "SlateCore", "Json", "UnrealEd", "UMG", "UMGEditor" // ... add other public dependencies that you statically link with here ... } )
42 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
50 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2404"></a>

## TextureGraph

Plugins/TextureGraph/Source/TextureGraph/TextureGraph.Build.cs, строка 7 · method

```
TextureGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в bEnableExceptions значение true
11 Записывает в bDisableAutoRTFMInstrumentation значение true
13 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TextureGraphEngine" })
18 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
25 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
32 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "ImageCore", "TextureGraphEngine", "Renderer", "RenderCore", "RHI", "MutableRuntime" // ... add other public dependencies that you statically link with here ... } )
47 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", // ... add private dependencies that you statically link with here ... } )
59 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2405"></a>

## TextureGraphEditor

Plugins/TextureGraph/Source/TextureGraphEditor/TextureGraphEditor.Build.cs, строка 6 · method

```
TextureGraphEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–77

```
8 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
9 Записывает в bEnableExceptions значение true
10 Записывает в bDisableAutoRTFMInstrumentation значение true
12 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
17 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
22 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "TextureGraph", "TextureGraphEngine", "Renderer", "RenderCore", "RHI", "Projects", "ToolWidgets", "KismetWidgets", "WorkspaceMenuStructure" // ... add other public dependencies that you statically link with here ... } )
39 Если Target.bBuildEditor == true
42   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "AssetTools", "UnrealEd", "EditorFramework", "ToolMenus", "AdvancedPreviewScene", "PropertyEditor", "ContentBrowser", "ContentBrowserData" })
54 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ApplicationCore", "Engine", "Slate", "SlateCore", "InputCore", "GraphEditor", "MessageLog", "EditorWidgets", "AssetDefinition", "ImageWidgets" // ... add private dependencies that you statically link with here ... } )
71 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2406"></a>

## AddDefaultIncludePaths

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.Build.cs, строка 9 · method

```
AddDefaultIncludePaths()
```

AST · строки 9–28

```
13 Вызывает PublicIncludePaths.Add(ModuleDirectory)
16 Объявляет — string PublicDirectory = Path.Combine(ModuleDirectory, "Public");
17 Если Directory.Exists(PublicDirectory)
19   Вызывает PublicIncludePaths.Add(PublicDirectory)
23 Объявляет — string PrivateDirectory = Path.Combine(ModuleDirectory, "Private");
24 Если Directory.Exists(PrivateDirectory)
26   Вызывает PrivateIncludePaths.Add(PrivateDirectory)
```

<a id="sym-2407"></a>

## TextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.Build.cs, строка 31 · method

```
TextureGraphEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 31–118

```
33 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
34 Записывает в bEnableExceptions значение true
35 Записывает в bDisableAutoRTFMInstrumentation значение true
38 Если Target.StaticAnalyzer != StaticAnalyzer.None && Target.Platform.IsInGroup(UnrealPlatformGroup.Microsoft) && Target.WindowsPlatform.Compiler.IsClang()
43   Записывает в bDisableStaticAnalysis значение true
48 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(ModuleDirectory, "../../../../Source/Runtime/Engine/Private") } )
54 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Slate", "SlateCore", "UMG", "MutableRuntime" })
62 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "XmlParser" , "ProceduralMeshComponent", "Renderer", "RenderCore", "RHI", "HTTP", "Json", "JsonUtilities", "ImageCore", "ImageWrapper", "Projects", "ImageWriteQueue", "LibJpegTurbo", "Function2", "Continuable", "Sockets", "Networking", "DeveloperSettings", })
88 Если Target.bBuildDeveloperTools && (Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux)
90   Вызывает PublicDependencyModuleNames.Add("RenderDocPlugin")
91   Вызывает PublicDefinitions.Add("TEXTUREGRAPH_RENDERDOC_ENABLED=1")
94 Иначе
95   Вызывает PublicDefinitions.Add("TEXTUREGRAPH_RENDERDOC_ENABLED=0")
98 Если Target.bBuildEditor == true
101   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "UnrealEd", "AssetTools" })
108 Вызывает AddDefaultIncludePaths()
110 Если !ModuleDirectory.StartsWith(EngineDirectory)
111   Выбрасывает исключение — throw new BuildException("TextureGraphEngine module directory must be under engine");
113 Объявляет — string ModuleRelativeToEngineDir = ModuleDirectory.Substring(EngineDirectory.Length + 1);
115 Объявляет — string ModDirLiteral = ModuleRelativeToEngineDir.Replace('\\', '/');
116 Объявляет — string defModuleName = "MODULE_DIR \"" + ModDirLiteral + "\"=";
117 Вызывает PrivateDefinitions.Add(defModuleName)
```

<a id="sym-2408"></a>

## TextureGraphInsight

Plugins/TextureGraph/Source/TextureGraphInsight/TextureGraphInsight.Build.cs, строка 6 · method

```
TextureGraphInsight(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–35

```
8 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
9 Записывает в bEnableExceptions значение true
10 Записывает в bDisableAutoRTFMInstrumentation значение true
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RenderCore", "RHI" })
21 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Slate", "SlateCore", "UMG" })
28 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "TextureGraphEngine", "FreeImage", "Function2", "Continuable", })
```

<a id="sym-2409"></a>

## TextureGraphInsightEditor

Plugins/TextureGraph/Source/TextureGraphInsightEditor/TextureGraphInsightEditor.Build.cs, строка 7 · method

```
TextureGraphInsightEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
18 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Projects", "InputCore", "UnrealEd", "ToolMenus", "CoreUObject", "Engine", "Slate", "SlateCore", "Blutility", "UMG", "UMGEditor", "AdvancedPreviewScene", "StaticMeshEditor", // ... add private dependencies that you statically link with here ... "Continuable", "DeveloperSettings", "TextureGraphEngine", "TextureGraphInsight", } )
59 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2410"></a>

## Continuable

Plugins/TextureGraph/Source/ThirdParty/Continuable.Build.cs, строка 7 · method

```
Continuable(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–13

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — string incDir = Path.Combine(ModuleDirectory, "inc");
12 Вызывает PublicSystemIncludePaths.Add(Path.Combine(incDir, "continuable"))
```

<a id="sym-2411"></a>

## Function2

Plugins/TextureGraph/Source/ThirdParty/Function2.Build.cs, строка 7 · method

```
Function2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–13

```
9 Записывает в Type значение ModuleType.External
11 Объявляет — string incDir = Path.Combine(ModuleDirectory, "inc");
12 Вызывает PublicSystemIncludePaths.Add(Path.Combine(incDir, "function2"))
```

<a id="sym-2412"></a>

## EditorTraceUtilities

Plugins/TraceUtilities/Source/EditorTraceUtilities/EditorTraceUtilities.Build.cs, строка 7 · method

```
EditorTraceUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
19 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessageLog", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "InputCore", "Slate", "SlateCore", "ToolMenus", "TraceAnalysis", "TraceInsightsFrontend", "TraceTools", "TraceLog", "UATHelper", } )
```

<a id="sym-2413"></a>

## InsightsEditor

Plugins/TraceUtilities/Source/InsightsEditor/InsightsEditor.Build.cs, строка 7 · method

```
InsightsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TraceInsights", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "InputCore", "Slate", "SlateCore", "ToolMenus", "TraceLog", } )
```

<a id="sym-2414"></a>

## TraceUtilities

Plugins/TraceUtilities/Source/TraceUtilities/TraceUtilities.Build.cs, строка 7 · method

```
TraceUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "TraceLog", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2415"></a>

## UbaController

Plugins/UbaController/Source/UbaController.build.cs, строка 8 · method

```
UbaController(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 8–66

```
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "DistributedBuildInterface", "Projects", "RenderCore", "TargetPlatform", "Horde", "HTTP", "Sockets", "UbaCoordinatorHorde", "Json" })
24 Объявляет — string UbaSourcePath = Path.Combine(EngineDirectory, "Source", "Programs", "UnrealBuildAccelerator");
26 Вызывает PublicIncludePaths.Add(UbaSourcePath)
27 Вызывает PublicIncludePaths.Add(Path.Combine(UbaSourcePath, "Core", "Public"))
28 Вызывает PublicIncludePaths.Add(Path.Combine(UbaSourcePath, "Common", "Public"))
29 Вызывает PublicIncludePaths.Add(Path.Combine(UbaSourcePath, "Host", "Public"))
31 Объявляет — string UbaBinariesPath = Path.Combine(EngineDirectory, "Binaries", Target.Platform.ToString(), "UnrealBuildAccelerator");
33 Если Target.Platform == UnrealTargetPlatform.Win64
35   Записывает в UbaBinariesPath значение Path.Combine(UbaBinariesPath, TargetRules.Architecture.WindowsLibDir)
37   Вызывает PublicAdditionalLibraries.Add(Path.Combine(UbaBinariesPath, "UbaHost.lib"))
38   Вызывает PrivateRuntimeLibraryPaths.Add(Path.Combine(ModuleDirectory, "lib"))
40   Вызывает PublicDelayLoadDLLs.Add("UbaHost.dll")
41   Вызывает RuntimeDependencies.Add(Path.Combine(UbaBinariesPath, "UbaHost.dll"))
42   Вызывает AdditionalPropertiesForReceipt.Add("Uba", Path.Combine(UbaBinariesPath, "UbaDetours.dll"))
43   Вызывает AdditionalPropertiesForReceipt.Add("Uba", Path.Combine(UbaBinariesPath, "UbaAgent.exe"))
49   Вызывает AdditionalPropertiesForReceipt.Add("Uba", Path.Combine(UbaBinariesPath, "UbaHost.toml"))
50   Вызывает AdditionalPropertiesForReceipt.Add("Uba", Path.Combine(UbaBinariesPath, "UbaAgent.toml"))
52 Иначе
52   Если Target.Platform == UnrealTargetPlatform.Mac
54     Вызывает PublicDelayLoadDLLs.Add(Path.Combine(UbaBinariesPath, "libUbaHost.dylib"))
55     Вызывает RuntimeDependencies.Add(Path.Combine(UbaBinariesPath, "libUbaHost.dylib"))
56     Вызывает AdditionalPropertiesForReceipt.Add("Uba", Path.Combine(UbaBinariesPath, "libUbaDetours.dylib"))
57     Вызывает AdditionalPropertiesForReceipt.Add("Uba", Path.Combine(UbaBinariesPath, "UbaAgent"))
59   Иначе
59     Если Target.Platform == UnrealTargetPlatform.Linux
61       Вызывает PublicDelayLoadDLLs.Add(Path.Combine(UbaBinariesPath, "libUbaHost.so"))
62       Вызывает RuntimeDependencies.Add(Path.Combine(UbaBinariesPath, "libUbaHost.so"))
63       Вызывает AdditionalPropertiesForReceipt.Add("Uba", Path.Combine(UbaBinariesPath, "libUbaDetours.so"))
64       Вызывает AdditionalPropertiesForReceipt.Add("Uba", Path.Combine(UbaBinariesPath, "UbaAgent"))
```

<a id="sym-2416"></a>

## AccumulationDOF

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOF/AccumulationDOF.Build.cs, строка 8 · method

```
AccumulationDOF(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–48

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateIncludePaths.AddRange(new string[] { Path.Combine(ModuleDirectory, "Private/Rendering"), Path.Combine(ModuleDirectory, "Private/Shaders"), Path.Combine(ModuleDirectory, "Private/Utils"), })
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "Engine", "MovieRenderPipelineCore", "Slate", "SlateCore", } )
30 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "ImageWriteQueue", "MovieRenderPipelineRenderPasses", "Projects", "RenderCore", "Renderer", "RHI", } )
44 Если Target.bBuildEditor
46   Вызывает PrivateDependencyModuleNames.Add("PropertyEditor")
```

<a id="sym-2417"></a>

## AccumulationDOFEditor

Plugins/VirtualProduction/AccumulationDOF/Source/AccumulationDOFEditor/AccumulationDOFEditor.Build.cs, строка 8 · method

```
AccumulationDOFEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Объявляет — string RuntimeModuleDir = Path.Combine(ModuleDirectory, "..", "AccumulationDOF");
14 Вызывает PrivateIncludePaths.AddRange(new string[] { Path.Combine(RuntimeModuleDir, "Private/Rendering"), Path.Combine(RuntimeModuleDir, "Private/Shaders"), Path.Combine(RuntimeModuleDir, "Private/Utils"), })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AccumulationDOF", "CinematicCamera", "Core", "CoreUObject", "Engine", "InputCore", "LevelEditor", "RenderCore", "Renderer", "RHI", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2418"></a>

## ActorModifier

Plugins/VirtualProduction/ActorModifier/Source/ActorModifier/ActorModifier.Build.cs, строка 7 · method

```
ActorModifier(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", } )
```

<a id="sym-2419"></a>

## ActorModifierEditor

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierEditor/ActorModifierEditor.Build.cs, строка 7 · method

```
ActorModifierEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "ActorModifier", "ActorModifierLayout", "ClonerEffectorEditor", "CoreUObject", "Engine", "Projects", "Slate", "SlateCore" } )
```

<a id="sym-2420"></a>

## ActorModifierLayout

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierLayout/ActorModifierLayout.Build.cs, строка 7 · method

```
ActorModifierLayout(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ActorModifier", "ActorModifierCore", "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine" } )
```

<a id="sym-2421"></a>

## ActorModifierRendering

Plugins/VirtualProduction/ActorModifier/Source/ActorModifierRendering/ActorModifierRendering.Build.cs, строка 7 · method

```
ActorModifierRendering(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ActorModifier", "ActorModifierCore", "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CompositeCore", "CoreUObject", "Engine" } )
```

<a id="sym-2422"></a>

## ActorModifierCore

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCore/ActorModifierCore.Build.cs, строка 7 · method

```
ActorModifierCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Slate", "SlateCore", "TraceLog" } )
30 Если Target.Type == TargetRules.TargetType.Editor
32   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
```

<a id="sym-2423"></a>

## ActorModifierCoreBlueprint

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreBlueprint/ActorModifierCoreBlueprint.Build.cs, строка 7 · method

```
ActorModifierCoreBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "Engine", "SlateCore" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore" } )
```

<a id="sym-2424"></a>

## ActorModifierCoreEditor

Plugins/VirtualProduction/ActorModifierCore/Source/ActorModifierCoreEditor/ActorModifierCoreEditor.Build.cs, строка 7 · method

```
ActorModifierCoreEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "ActorModifierCoreBlueprint", "ApplicationCore", "AssetDefinition", "CoreUObject", "CustomDetailsView", "EditorSubsystem", "Engine", "InputCore", "Json", "JsonUtilities", "OperatorStackEditor", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure" } )
```

<a id="sym-2425"></a>

## Avalanche

Plugins/VirtualProduction/Avalanche/Source/Avalanche/Avalanche.Build.cs, строка 7 · method

```
Avalanche(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–83

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheAttribute", "AvalancheCore", "AvalancheRemoteControl", "AvalancheSceneTree", "AvalancheSequence", "AvalancheTag", "AvalancheTransition", "CinematicCamera", "Core", "Engine", "GeometryCore", "GeometryFramework", "GeometryScriptingCore", "Niagara", "RawMesh", "RemoteControl", "RemoteControlLogic", "Text3D", } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "ApplicationCore", "AvalancheCamera", "AvalancheRemoteControl", "CinematicCamera", "CoreUObject", "DynamicMaterial", "DynamicMesh", "GeometryCore", "GeometryFramework", "GeometryScriptingCore", "HeadMountedDisplay", "InputCore", "MediaCompositing", "MovieScene", "Niagara", "NiagaraCore", "ProceduralMeshComponent", "Projects", "RHI", "RawMesh", "RemoteControlComponents", "RenderCore", "Slate", "SlateCore", "StateTreeModule", "StaticMeshDescription", "Text3D", "UMG", } )
70 Если Target.Type == TargetRules.TargetType.Editor
72   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AvalancheOutliner", "DynamicMaterialEditor", "TypedElementFramework", "UnrealEd", })
80   Вызывает PublicIncludePathModuleNames.Add("AvalancheEditor")
81   Вызывает PublicIncludePathModuleNames.Add("AvalancheOutliner")
```

<a id="sym-2426"></a>

## AvalancheAttribute

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttribute/AvalancheAttribute.Build.cs, строка 7 · method

```
AvalancheAttribute(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheTag", "Core", "CoreUObject", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Slate", "SlateCore", } )
```

<a id="sym-2427"></a>

## AvalancheAttributeEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheAttributeEditor/AvalancheAttributeEditor.Build.cs, строка 7 · method

```
AvalancheAttributeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheAttribute", "CoreUObject", "Engine", "PropertyEditor", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-2428"></a>

## AvalancheCamera

Plugins/VirtualProduction/Avalanche/Source/AvalancheCamera/AvalancheCamera.Build.cs, строка 7 · method

```
AvalancheCamera(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "AvalancheTransition", "Core", "StateTreeModule", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
29 Если Target.Type == TargetRules.TargetType.Editor
31   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "SlateCore", })
```

<a id="sym-2429"></a>

## AvalancheComponentVisualizers

Plugins/VirtualProduction/Avalanche/Source/AvalancheComponentVisualizers/AvalancheComponentVisualizers.Build.cs, строка 7 · method

```
AvalancheComponentVisualizers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ComponentVisualizers", "Core", "CoreUObject", "Engine", "SlateCore" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheViewport", "CustomDetailsView", "GeometryFramework", "DeveloperSettings", "EditorFramework", "Slate", "UnrealEd" } )
36 Записывает в ShortName значение "AvCompViz"
```

<a id="sym-2430"></a>

## AvalancheCore

Plugins/VirtualProduction/Avalanche/Source/AvalancheCore/AvalancheCore.Build.cs, строка 7 · method

```
AvalancheCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
```

<a id="sym-2431"></a>

## AvalancheEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditor/AvalancheEditor.Build.cs, строка 7 · method

```
AvalancheEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–129

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Avalanche", "Core", "CoreUObject", "Engine", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "ActorModifier", "ActorModifierCoreEditor", "AdvancedPreviewScene", "AdvancedRenamer", "AppFramework", "ApplicationCore", "AssetRegistry", "AssetTools", "AvalancheAttributeEditor", "AvalancheComponentVisualizers", "AvalancheCore", "AvalancheEditorCore", "AvalancheEffectors", "AvalancheInteractiveTools", "AvalancheLevelViewport", "AvalancheMedia", "AvalancheMediaEditor", "AvalancheModifiers", "AvalancheOutliner", "AvalanchePropertyAnimator", "AvalancheRemoteControlEditor", "AvalancheSceneRig", "AvalancheSceneRigEditor", "AvalancheSceneTree", "AvalancheSequence", "AvalancheSequencer", "AvalancheShapes", "AvalancheTag", "AvalancheText", "AvalancheTransition", "AvalancheTransitionEditor", "AvalancheViewport", "BlueprintGraph", "CinematicCamera", "ClonerEffector", "CommonMenuExtensions", "ContentBrowser", "CustomDetailsView", "DeveloperSettings", "DynamicMaterial", "DynamicMaterialEditor", "EditorFramework", "EditorWidgets", "Engine", "GeometryAlgorithms", "GeometryCore", "GraphEditor", "InputCore", "InteractiveToolsFramework", "Kismet", "KismetCompiler", "Landscape", "LevelEditor", "LevelSequence", "LevelSequenceEditor", "MaterialEditor", "MediaCompositing", "MediaPlate", "ModelingEditorUI", "MovieScene", "OperatorStackEditor", "PlacementMode", "Projects", "PropertyAnimatorCore", "PropertyEditor", "RHI", "RawMesh", "RemoteControl", "RemoteControlComponents", "RemoteControlUI", "RenderCore", "SVGImporter", "SVGImporterEditor", "SceneOutliner", "Sequencer", "Slate", "SlateCore", "StateTreeEditorModule", "StateTreeModule", "StatusBar", "SubobjectDataInterface", "SubobjectEditor", "Text3D", "ToolMenus", "ToolWidgets", "TypedElementFramework", "TypedElementRuntime", "UElibPNG", "UMG", "UMGEditor", "UnrealEd", "XmlParser", "zlib", } )
121 Если Target.Type != TargetType.Server
123   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, new string[] { "FreeType2" })
```

<a id="sym-2432"></a>

## AvalancheEditorCore

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/AvalancheEditorCore.Build.cs, строка 7 · method

```
AvalancheEditorCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheCore", "Core", "InputCore", "Slate", "SlateCore", "UnrealEd", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "EditorFramework", "Engine", "LevelEditor", "Projects", "StatusBar", "ToolMenus", "TypedElementFramework", "TypedElementRuntime", "WorkspaceMenuStructure", } )
```

<a id="sym-2433"></a>

## AvalancheEffectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/AvalancheEffectors.Build.cs, строка 7 · method

```
AvalancheEffectors(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheCore", "AvalancheSceneTree", "ClonerEffector", "Core", "CoreUObject", "Engine", } )
24 Если Target.Type == TargetRules.TargetType.Editor
26   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AvalancheOutliner", "UnrealEd" })
```

<a id="sym-2434"></a>

## AvalancheEffectorsEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/AvalancheEffectorsEditor.Build.cs, строка 7 · method

```
AvalancheEffectorsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AvalancheShapesEditor", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheComponentVisualizers", "AvalancheCore", "AvalancheEffectors", "AvalancheInteractiveTools", "AvalancheOutliner", "AvalancheShapes", "ClonerEffector", "ClonerEffectorEditor", "ComponentVisualizers", "Core", "CoreUObject", "Engine", "InputCore", "InteractiveToolsFramework", "Projects", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-2435"></a>

## AvalancheFunctionalTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/AvalancheFunctionalTest.Build.cs, строка 7 · method

```
AvalancheFunctionalTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Avalanche", "Core", "CoreUObject", "Engine", "FunctionalTesting", "Niagara", "RenderCore", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", } )
32 Если Target.bBuildEditor
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "LevelEditor", } )
```

<a id="sym-2436"></a>

## AvalancheInteractiveTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/AvalancheInteractiveTools.Build.cs, строка 7 · method

```
AvalancheInteractiveTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheInteractiveToolsRuntime", "AvalancheViewport", "AvalancheText", "DeveloperSettings", "EditorFramework", "EditorInteractiveToolsFramework", "InputCore", "InteractiveToolsFramework", "PlacementMode", "Projects", "ToolMenus", "TypedElementRuntime", "UnrealEd", "WidgetRegistration" } )
43 Записывает в ShortName значение "AvIntTools"
```

<a id="sym-2437"></a>

## AvalancheInteractiveToolsRuntime

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveToolsRuntime/AvalancheInteractiveToolsRuntime.Build.cs, строка 7 · method

```
AvalancheInteractiveToolsRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Записывает в ShortName значение "AvIntToolsRT"
```

<a id="sym-2438"></a>

## AvalancheLevelViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheLevelViewport/AvalancheLevelViewport.Build.cs, строка 7 · method

```
AvalancheLevelViewport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AvalancheInteractiveTools", "SceneOutliner", } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheViewport", "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "UnrealEd" } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Avalanche", "AvalancheComponentVisualizers", "AvalancheEditorCore", "AvalancheFunctionalTest", "AvalancheInteractiveTools", "AvalancheViewport", "CinematicCamera", "CustomDetailsView", "EditorFramework", "FunctionalTesting", "InputCore", "LevelEditor", "Projects", "PropertyAnimatorCore", "PropertyEditor", "ToolMenus", "TypedElementRuntime" } )
```

<a id="sym-2439"></a>

## AvalancheMRQ

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQ/AvalancheMRQ.Build.cs, строка 7 · method

```
AvalancheMRQ(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheMedia", "Core", "MovieRenderPipelineCore", "RemoteControl", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheRemoteControl", "CoreUObject", "Engine", "Slate", "SlateCore", } )
```

<a id="sym-2440"></a>

## AvalancheMRQEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMRQEditor/AvalancheMRQEditor.Build.cs, строка 7 · method

```
AvalancheMRQEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheMRQ", "AvalancheMedia", "AvalancheMediaEditor", "AvalancheSequence", "AvalancheSequencer", "Core", "CoreUObject", "DeveloperSettings", "Engine", "MovieRenderPipelineCore", "MovieRenderPipelineEditor", "MovieRenderPipelineRenderPasses", "RemoteControl", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-2441"></a>

## AvalancheMask

Plugins/VirtualProduction/Avalanche/Source/AvalancheMask/AvalancheMask.Build.cs, строка 7 · method

```
AvalancheMask(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheMaterial", "AvalancheModifiers", "AvalancheShapes", "Core", "CoreUObject", "GeometryMask", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "ActorModifier", "AssetRegistry", "Avalanche", "AvalancheCore", "AvalancheText", "DeveloperSettings", "DynamicMaterial", "Engine", "GeometryFramework", "MediaPlate", "Slate", "SlateCore", "Text3D", })
39 Если Target.bBuildEditor == true
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "DynamicMaterialEditor", "Projects", "UnrealEd", })
```

<a id="sym-2442"></a>

## AvalancheMaskEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaskEditor/AvalancheMaskEditor.Build.cs, строка 7 · method

```
AvalancheMaskEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "Avalanche", "AvalancheEditorCore", "AvalancheMask", "AvalancheModifiers", "AvalancheShapes", "CoreUObject", "DynamicMaterialEditor", "EditorFramework", "EditorSubsystem", "Engine", "GeometryMask", "GeometryMaskEditor", "InputCore", "LevelEditor", "MediaPlateEditor", "Projects", "Slate", "SlateCore", "ToolMenus", "TypedElementFramework", "TypedElementRuntime", "UnrealEd", })
```

<a id="sym-2443"></a>

## AvalancheMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheMaterial/AvalancheMaterial.Build.cs, строка 7 · method

```
AvalancheMaterial(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheCore", "Core", "CoreUObject", "DeveloperSettings", "Engine", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "RHI", } )
```

<a id="sym-2444"></a>

## AvalancheMedia

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/AvalancheMedia.Build.cs, строка 8 · method

```
AvalancheMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–82

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Messaging", })
17 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheSequence", "AvalancheTag", "AvalancheTransition", "Core", "CoreUObject", "DeveloperSettings", "Engine", "MediaIOCore", "RemoteControl", "RemoteControlLogic", } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "AvalancheCore", "AvalancheMaterial", "AvalancheRemoteControl", "HeadMountedDisplay", "Json", "JsonUtilities", "ImageCore", "InputCore", "Projects", "RHI", "RemoteControlCommon", "RenderCore", "Renderer", "Slate", "SlateCore", "StateTreeModule", "UMG", "Serialization", "XmlSerialization", "HTTPServer", } )
62 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "MessagingCommon", })
68 Если Target.Type == TargetRules.TargetType.Editor
70   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", "GraphEditor", })
77 Если (Target.IsInPlatformGroup(UnrealPlatformGroup.Windows))
80   Вызывает PublicSystemLibraries.Add("DXGI.lib")
```

<a id="sym-2445"></a>

## AvalancheMediaEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/AvalancheMediaEditor.Build.cs, строка 7 · method

```
AvalancheMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheCore", "AvalancheMedia", "Core", "CoreUObject", "DeveloperSettings", "Engine", "MediaIOCore", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetTools", "Avalanche", "AvalancheEditorCore", "AvalancheRemoteControl", "AvalancheTag", "ContentBrowser", "EditorWidgets", "GraphEditor", "InputCore", "Json", "JsonSerialization", "JsonUtilities", "Kismet", "MediaIOEditor", "Messaging", "Projects", "PropertyEditor", "RHI", "RemoteControl", "RemoteControlLogic", "RemoteControlUI", "RenderCore", "Serialization", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "XmlSerialization", } )
```

<a id="sym-2446"></a>

## AvalancheModifiers

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiers/AvalancheModifiers.Build.cs, строка 7 · method

```
AvalancheModifiers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ActorModifier", "ActorModifierCore", "ActorModifierLayout", "Avalanche", "AvalancheSequence", "Core", "CoreUObject", "DynamicMesh", "Engine", "GeometryCore" } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheSceneTree", "AvalancheShapes", "ClonerEffectorMeshBuilder", "DynamicMaterial", "GeometryAlgorithms", "GeometryFramework", "GeometryMask", "GeometryScriptingCore", "MeshModelingToolsExp", "ModelingComponents", "ModelingOperators", "ProceduralMeshComponent", "Text3D" } )
47 Если Target.Type == TargetRules.TargetType.Editor
49   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetRegistry", "AssetTools", "AvalancheOutliner", "SlateCore", "UnrealEd" })
```

<a id="sym-2447"></a>

## AvalancheModifiersEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheModifiersEditor/AvalancheModifiersEditor.Build.cs, строка 7 · method

```
AvalancheModifiersEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheModifiers", "AvalancheOutliner", "Core", "SlateCore", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifier", "ActorModifierCore", "ActorModifierCoreEditor", "ActorModifierEditor", "CoreUObject", "Engine", "Projects", "Slate", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2448"></a>

## AvalancheOutliner

Plugins/VirtualProduction/Avalanche/Source/AvalancheOutliner/AvalancheOutliner.Build.cs, строка 7 · method

```
AvalancheOutliner(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheCore", "Core", "CoreUObject", "DeveloperSettings", "Engine", "Slate", "SlateCore", "UnrealEd", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheEditorCore", "AvalancheSceneTree", "BlueprintGraph", "EditorWidgets", "InputCore", "Projects", "ToolMenus", "ToolWidgets", "TypedElementRuntime", } )
```

<a id="sym-2449"></a>

## AvalanchePropertyAnimator

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimator/AvalanchePropertyAnimator.Build.cs, строка 7 · method

```
AvalanchePropertyAnimator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheSequence", "AvalancheText", "Core", "CoreUObject", "Engine", "MovieScene", "PropertyAnimator", "PropertyAnimatorCore", "Slate", "SlateCore", "Text3D" } )
29 Если Target.Type == TargetRules.TargetType.Editor
31   Вызывает PrivateDependencyModuleNames.Add("Sequencer")
```

<a id="sym-2450"></a>

## AvalanchePropertyAnimatorEditor

Plugins/VirtualProduction/Avalanche/Source/AvalanchePropertyAnimatorEditor/AvalanchePropertyAnimatorEditor.Build.cs, строка 7 · method

```
AvalanchePropertyAnimatorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheOutliner", "Core", "CoreUObject", "Engine", "PropertyAnimator", "PropertyAnimatorCore", "PropertyAnimatorCoreEditor", "Slate", "SlateCore" } )
```

<a id="sym-2451"></a>

## AvalancheRemoteControl

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControl/AvalancheRemoteControl.Build.cs, строка 7 · method

```
AvalancheRemoteControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RemoteControl", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RemoteControlComponents", "RemoteControlLogic", "Slate", "SlateCore", } )
31 Записывает в ShortName значение "AvRC"
```

<a id="sym-2452"></a>

## AvalancheRemoteControlEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheRemoteControlEditor/AvalancheRemoteControlEditor.Build.cs, строка 7 · method

```
AvalancheRemoteControlEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheEditorCore", "AvalancheOutliner", "AvalancheRemoteControl", "Core", "CoreUObject", "Engine", "InputCore", "RemoteControl", "RemoteControlComponents", "RemoteControlComponentsEditor", "RemoteControlUI", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
32 Записывает в ShortName значение "AvRCEd"
```

<a id="sym-2453"></a>

## AvalancheSVGEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSVGEditor/AvalancheSVGEditor.Build.cs, строка 7 · method

```
AvalancheSVGEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "AvalancheInteractiveTools", "AvalancheModifiers", "Core", "CoreUObject", "Engine", "InteractiveToolsFramework", "Slate", "SlateCore", "SVGImporter", "SVGImporterEditor", "ToolMenus", } )
```

<a id="sym-2454"></a>

## AvalancheSceneRig

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRig/AvalancheSceneRig.Build.cs, строка 7 · method

```
AvalancheSceneRig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Engine" } )
```

<a id="sym-2455"></a>

## AvalancheSceneRigEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneRigEditor/AvalancheSceneRigEditor.Build.cs, строка 7 · method

```
AvalancheSceneRigEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "Avalanche", "AvalancheOutliner", "AvalancheSceneRig", "Engine", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "UnrealEd" } )
```

<a id="sym-2456"></a>

## AvalancheSceneTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheSceneTree/AvalancheSceneTree.Build.cs, строка 7 · method

```
AvalancheSceneTree(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
```

<a id="sym-2457"></a>

## AvalancheSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequence/AvalancheSequence.Build.cs, строка 7 · method

```
AvalancheSequence(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheTag", "AvalancheTransition", "Core", "CoreUObject", "Engine", "LevelSequence", "MovieScene", "MovieSceneTracks", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheCore", "StateTreeModule", })
32 Если Target.Type == TargetRules.TargetType.Editor
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Sequencer", })
```

<a id="sym-2458"></a>

## AvalancheSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/AvalancheSequencer.Build.cs, строка 7 · method

```
AvalancheSequencer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–83

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheSequence", "AvalancheTag", "Core", "CoreUObject", "MovieScene", "Sequencer", "SlateCore", "UnrealEd", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Avalanche", "AvalancheCore", "AvalancheEditorCore", "AvalancheOutliner", "AvalancheTransition", "AvalancheTransitionEditor", "BlueprintGraph", "ClassViewer", "CustomDetailsView", "DeveloperSettings", "EditorSubsystem", "Engine", "GeometryCacheTracks", "InputCore", "Json", "JsonUtilities", "KismetCompiler", "LevelSequence", "MediaCompositing", "MediaCompositingEditor", "MovieSceneTools", "MovieSceneTracks", "Projects", "SceneOutliner", "SequencerCore", "Settings", "Slate", "StateTreeEditorModule", "StateTreeModule", "TimeManagement", "ToolMenus", "ToolWidgets", "UMG", } )
65 Если Target.Version.MinorVersion >= 2
67   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GeometryCacheSequencer", } )
75 Иначе
76   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GeometryCache", } )
```

<a id="sym-2459"></a>

## AvalancheShapes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/AvalancheShapes.Build.cs, строка 7 · method

```
AvalancheShapes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheCore", "Avalanche", "AvalancheInteractiveToolsRuntime", "AvalancheMaterial", "Core", "CoreUObject", "Engine", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "DeveloperSettings", "DynamicMaterial", "DynamicMesh", "GeometryCore", "GeometryFramework", "GeometryScriptingCore", "GeometryAlgorithms", "InputCore", "MovieScene", "MovieSceneTracks" } )
41 Если Target.Type == TargetRules.TargetType.Editor
43   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AvalancheEditorCore", "DynamicMaterialEditor", "TypedElementFramework", "UnrealEd", })
```

<a id="sym-2460"></a>

## AvalancheShapesEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapesEditor/AvalancheShapesEditor.Build.cs, строка 7 · method

```
AvalancheShapesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–49

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheComponentVisualizers", "AvalancheEditorCore", "AvalancheInteractiveTools", "AvalancheLevelViewport", "AvalancheShapes", "AvalancheViewport", "ComponentVisualizers", "CoreUObject", "DeveloperSettings", "EditorFramework", "Engine", "GeometryCore", "GeometryFramework", "InputCore", "InteractiveToolsFramework", "MeshConversion", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "Projects", "Sequencer", "Slate", "SlateCore", "UnrealEd", "WidgetRegistration" } )
```

<a id="sym-2461"></a>

## AvalancheTag

Plugins/VirtualProduction/Avalanche/Source/AvalancheTag/AvalancheTag.Build.cs, строка 7 · method

```
AvalancheTag(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
```

<a id="sym-2462"></a>

## AvalancheTagEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTagEditor/AvalancheTagEditor.Build.cs, строка 7 · method

```
AvalancheTagEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AvalancheTag", "Core", "CoreUObject", "Engine", "InputCore", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2463"></a>

## AvalancheText

Plugins/VirtualProduction/Avalanche/Source/AvalancheText/AvalancheText.Build.cs, строка 7 · method

```
AvalancheText(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheCore", "AvalancheMaterial", "Core", "CoreUObject", "Engine", "SlateCore", "Text3D", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorModifierCore", "Avalanche", } )
32 Если Target.Type == TargetRules.TargetType.Editor
34   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
```

<a id="sym-2464"></a>

## AvalancheTextEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTextEditor/AvalancheTextEditor.Build.cs, строка 8 · method

```
AvalancheTextEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AvalancheShapesEditor", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheComponentVisualizers", "AvalancheEditorCore", "AvalancheInteractiveTools", "AvalancheLevelViewport", "AvalancheText", "ComponentVisualizers", "Core", "CoreUObject", "DynamicMaterialEditor", "Engine", "EditorScriptingUtilities", "InteractiveToolsFramework", "InputCore", "Projects", "PropertyEditor", "Slate", "SlateCore", "Text3D", "UnrealEd", } )
```

<a id="sym-2465"></a>

## AvalancheTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransition/AvalancheTransition.Build.cs, строка 7 · method

```
AvalancheTransition(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheTag", "Core", "CoreUObject", "Engine", "StateTreeModule", } )
22 Если Target.Type == TargetRules.TargetType.Editor
24   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "StateTreeEditorModule", "UnrealEd", })
```

<a id="sym-2466"></a>

## AvalancheTransitionEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/AvalancheTransitionEditor.Build.cs, строка 7 · method

```
AvalancheTransitionEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheTag", "Core", "CoreUObject", "StateTreeEditorModule", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetTools", "AvalancheCore", "AvalancheTransition", "DeveloperSettings", "EditorStyle", "Engine", "InputCore", "MessageLog", "Projects", "PropertyBindingUtils", "PropertyEditor", "Slate", "SlateCore", "StateTreeModule", "StructUtilsEditor", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2467"></a>

## AvalancheViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/AvalancheViewport.Build.cs, строка 7 · method

```
AvalancheViewport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Avalanche", "AvalancheCore", "Core", "CoreUObject", "DeveloperSettings", "Engine", "SlateCore", "UnrealEd" } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheEditorCore", "AvalancheShapes", "InputCore", "Json", "Projects", "SettingsEditor", "Slate" } )
```

<a id="sym-2468"></a>

## AvalancheDataLink

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLink/AvalancheDataLink.Build.cs, строка 7 · method

```
AvalancheDataLink(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheRemoteControl", "Core", "CoreUObject", "DataLink", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "DataLinkJson", "Engine", "Json", "JsonUtilities", "PropertyBindingUtils", "RemoteControl", "RemoteControlLogic", } )
```

<a id="sym-2469"></a>

## AvalancheDataLinkEditor

Plugins/VirtualProduction/AvalancheDataLink/Source/AvalancheDataLinkEditor/AvalancheDataLinkEditor.Build.cs, строка 7 · method

```
AvalancheDataLinkEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheDataLink", "AvalancheInteractiveTools", "Core", "CoreUObject", "Engine", "InteractiveToolsFramework", "PropertyEditor", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-2470"></a>

## AvalancheSceneState

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneState/AvalancheSceneState.Build.cs, строка 7 · method

```
AvalancheSceneState(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AvalancheRemoteControl", "AvalancheSequence", "AvalancheTag", "Core", "CoreUObject", "SceneState", "SceneStateBinding", "SceneStateTasks", "SceneStateGameplay", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Avalanche", "Engine", "PropertyBindingUtils", "RemoteControl", "RemoteControlLogic", "SceneStateEvent", } )
38 Если Target.Type == TargetRules.TargetType.Editor
40   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SceneStateBlueprint", "SceneStateBlueprintEditor", })
```

<a id="sym-2471"></a>

## AvalancheSceneStateBlueprint

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateBlueprint/AvalancheSceneStateBlueprint.Build.cs, строка 7 · method

```
AvalancheSceneStateBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "PropertyBindingUtils", "SceneStateBlueprint", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheSceneState", "CoreUObject", "SceneState", } )
```

<a id="sym-2472"></a>

## AvalancheSceneStateEditor

Plugins/VirtualProduction/AvalancheSceneState/Source/AvalancheSceneStateEditor/AvalancheSceneStateEditor.Build.cs, строка 7 · method

```
AvalancheSceneStateEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheEditorCore", "AvalancheSceneState", "AvalancheSceneStateBlueprint", "BlueprintGraph", "Core", "CoreUObject", "Engine", "KismetWidgets", "Projects", "PropertyEditor", "RemoteControlLogic", "SceneStateBlueprint", "SceneStateBlueprintEditor", "SceneStateGameplay", "Slate", "SlateCore", "StructUtilsEditor", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2473"></a>

## CameraCalibrationEditor

Plugins/VirtualProduction/CameraCalibration/Source/CameraCalibrationEditor/CameraCalibrationEditor.Build.cs, строка 7 · method

```
CameraCalibrationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
10 Записывает в bEnableExceptions значение true
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AppFramework", "AssetDefinition", "AssetRegistry", "AssetTools", "CameraCalibrationCore", "CinematicCamera", "ContentBrowserData", "Core", "CoreUObject", "CurveEditor", "DesktopPlatform", "DeveloperSettings", "EditorStyle", "EditorWidgets", "Engine", "RenderCore", "ImageCore", "InputCore", "Json", "JsonUtilities", "LensComponent", "MediaAssets", "MediaProfile", "MediaFrameworkUtilities", "OpenCV", "OpenCVHelper", "PlacementMode", "PropertyEditor", "SequencerWidgets", "Settings", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-2474"></a>

## TrackingAlignment

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignment/TrackingAlignment.Build.cs, строка 7 · method

```
TrackingAlignment(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "OpenCVHelper", "OpenCV", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-2475"></a>

## TrackingAlignmentEditor

Plugins/VirtualProduction/CameraCalibration/Source/TrackingAlignmentEditor/TrackingAlignmentEditor.Build.cs, строка 7 · method

```
TrackingAlignmentEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Blutility", "Slate", "SlateCore", "ToolMenus", "TrackingAlignment", "UMGEditor" } )
```

<a id="sym-2476"></a>

## CameraCalibrationCore

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCore/CameraCalibrationCore.Build.cs, строка 7 · method

```
CameraCalibrationCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "DeveloperSettings", "Engine", "GameplayCameras", "RenderCore", "RHI", "Slate", "SlateCore", "ProceduralMeshComponent", } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "LiveLinkInterface", "Projects", "Renderer", } )
38 Если Target.bBuildEditor == true
40   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
43 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
```

<a id="sym-2477"></a>

## CameraCalibrationCoreEditor

Plugins/VirtualProduction/CameraCalibrationCore/Source/CameraCalibrationCoreEditor/CameraCalibrationCoreEditor.Build.cs, строка 7 · method

```
CameraCalibrationCoreEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "Core", "CoreUObject", "Engine", "PlacementMode", "PropertyEditor", "Slate", "SlateCore", "UnrealEd", })
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "LevelEditor", })
```

<a id="sym-2478"></a>

## CameraCalibrationML

Plugins/VirtualProduction/CameraCalibrationML/Source/CameraCalibrationML/CameraCalibrationML.Build.cs, строка 7 · method

```
CameraCalibrationML(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CameraCalibrationEditor", "Core", } )
```

<a id="sym-2479"></a>

## CaptureDataCore

Plugins/VirtualProduction/CaptureData/Source/CaptureDataCore/CaptureDataCore.Build.cs, строка 7 · method

```
CaptureDataCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Media" })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "ImgMedia", "CameraCalibrationCore", "MeshDescription", "StaticMeshDescription", "Engine", "CaptureDataUtils" })
```

<a id="sym-2480"></a>

## CaptureDataEditor

Plugins/VirtualProduction/CaptureData/Source/CaptureDataEditor/CaptureDataEditor.Build.cs, строка 8 · method

```
CaptureDataEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "AssetDefinition", "UnrealEd", "CaptureDataCore", "PropertyEditor", "SlateCore", "Slate", "InputCore", "Engine", "EditorScriptingUtilities" })
```

<a id="sym-2481"></a>

## CaptureDataUtils

Plugins/VirtualProduction/CaptureData/Source/CaptureDataUtils/CaptureDataUtils.Build.cs, строка 7 · method

```
CaptureDataUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "ImgMedia", })
17 Если Target.bBuildEditor == true
19   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", "EditorScriptingUtilities" })
```

<a id="sym-2482"></a>

## CaptureManagerEditor

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerEditor/CaptureManagerEditor.Build.cs, строка 8 · method

```
CaptureManagerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "EditorStyle" })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "InputCore", "LiveLinkDevice", "LiveLinkEditor", "LiveLinkCapabilities", "LiveLinkHub", "Slate", "SlateCore", "ToolWidgets", "WorkspaceMenuStructure", "ContentBrowser", "UnrealEd", "Engine", "CaptureUtils", "CaptureManagerTakeMetadata", "CaptureManagerStyle", "OutputLog", "CaptureDataCore", "CaptureManagerSettings", "ImageCore", "NamingTokens", "Projects", "Settings", "CaptureManagerUnrealEndpoint", "CaptureDataConverter" })
```

<a id="sym-2483"></a>

## CaptureManagerSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerSettings/CaptureManagerSettings.Build.cs, строка 8 · method

```
CaptureManagerSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject" })
18 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "NamingTokens", "PropertyEditor", "Slate", "SlateCore", "Settings", "UnrealEd", "CaptureUtils", "CaptureDataConverter" })
```

<a id="sym-2484"></a>

## CaptureManagerUnrealEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/CaptureManagerUnrealEndpoint/CaptureManagerUnrealEndpoint.Build.cs, строка 8 · method

```
CaptureManagerUnrealEndpoint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в ShortName значение "CMUnrealEndpoint"
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureManagerSettings", "CaptureManagerTakeMetadata", "CaptureUtils", "Engine", "LiveLinkHubCaptureMessaging", "MessagingCommon", })
```

<a id="sym-2485"></a>

## ExampleLiveLinkDevices

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/ExampleLiveLinkDevices/ExampleLiveLinkDevices.Build.cs, строка 8 · method

```
ExampleLiveLinkDevices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "Core" })
18 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "LiveLinkDevice", "IngestLiveLinkDevice", "LiveLinkCapabilities", "CaptureManagerTakeMetadata", "CoreUObject", })
27 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2486"></a>

## IngestLiveLinkDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/IngestLiveLinkDevice/IngestLiveLinkDevice.Build.cs, строка 8 · method

```
IngestLiveLinkDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–48

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в ShortName значение "IngestLiveLinkDevice"
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "Core", "MediaAssets" })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureProtocolStack", "CaptureDataUtils", "CaptureDataConverter", "CaptureManagerMediaRW", "CaptureManagerUnrealEndpoint", "CaptureUtils", "Engine", "Json", "LiveLinkDevice", "LiveLinkCapabilities", "Media", "LiveLinkHubCaptureMessaging", "LiveLinkHub", "ToolWidgets", "Slate", "SlateCore", "CaptureManagerTakeMetadata", "CaptureManagerSettings", "CoreUObject", "UnrealEd", "ElectraPlayerPlugin", "MJPEGDecoderElectra", "NamingTokens" })
47 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2487"></a>

## LiveLinkCapabilities

Plugins/VirtualProduction/CaptureManager/CaptureManagerApp/Source/LiveLinkCapabilities/LiveLinkCapabilities.Build.cs, строка 8 · method

```
LiveLinkCapabilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в ShortName значение "LiveLinkCapabilities"
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "Core", "CaptureManagerUnrealEndpoint", // TODO: Only needed for the ULiveLinkHubIngestClientInfo definition, move it and remove this dependency "CaptureManagerTakeMetadata", "CaptureDataConverter" })
22 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureManagerMediaRW", "Json", "LiveLinkDevice", "Media", "LiveLinkHubCaptureMessaging", "SlateCore", "Slate", "CoreUObject", "MediaAssets", "MediaFrameworkUtilities", "MediaProfile", "Engine" })
38 Если Target.bBuildEditor
40   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
43 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2488"></a>

## CaptureDataConverter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureDataConverter/CaptureDataConverter.Build.cs, строка 8 · method

```
CaptureDataConverter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CaptureUtils", "CaptureManagerTakeMetadata", "CaptureManagerPipeline", "CaptureManagerMediaRW" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "CaptureDataUtils", "ImageWrapper", "Json", "DataIngestCore", "Media", "NamingTokens" })
```

<a id="sym-2489"></a>

## CaptureManagerCPSClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureManagerCPSClient/CaptureManagerCPSClient.Build.cs, строка 7 · method

```
CaptureManagerCPSClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Записывает в ShortName значение "CMCPSClient"
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CaptureUtils", "CaptureProtocolStack", })
```

<a id="sym-2490"></a>

## CaptureManagerMediaRW

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureManagerMediaRW/CaptureManagerMediaRW.Build.cs, строка 7 · method

```
CaptureManagerMediaRW(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Media" })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "RenderCore", "ImageWriteQueue", "ImageCore", "OodleDataCompression", "Json", "JsonUtilities", "DataIngestCore", "CaptureDataUtils" })
30 Если Target.Platform == UnrealTargetPlatform.Win64
33   Вызывает PublicDelayLoadDLLs.AddRange(new[] { "mf.dll", "mfplat.dll", "mfreadwrite.dll", "mfuuid.dll", "propsys.dll" })
37   Вызывает PublicSystemLibraries.AddRange(new[] { "mf.lib", "mfplat.lib", "mfreadwrite.lib", "mfuuid.lib", "propsys.lib" })
```

<a id="sym-2491"></a>

## CaptureManagerPipeline

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureManagerPipeline/CaptureManagerPipeline.Build.cs, строка 7 · method

```
CaptureManagerPipeline(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureManagerTakeMetadata" })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ControlFlows", "Core", "CoreUObject", "ImageWrapper", "CaptureUtils", "Projects" })
```

<a id="sym-2492"></a>

## CaptureManagerStyle

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureManagerStyle/CaptureManagerStyle.Build.cs, строка 7 · method

```
CaptureManagerStyle(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "EditorStyle" })
17 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Projects", "Slate", "SlateCore", "UnrealEd" })
```

<a id="sym-2493"></a>

## CaptureManagerTakeMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureManagerTakeMetadata/CaptureManagerTakeMetadata.Build.cs, строка 7 · method

```
CaptureManagerTakeMetadata(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "ImageCore" })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Projects", "RapidJSON" })
```

<a id="sym-2494"></a>

## CaptureMetadataExtraction

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureMetadataExtraction/CaptureMetadataExtraction.Build.cs, строка 9 · method

```
CaptureMetadataExtraction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureManagerTakeMetadata" })
21 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "Media", "CaptureDataCore", "CaptureManagerMediaRW", "DataIngestCore", "ElectraPlayerPlugin", "CaptureDataUtils", "Json", "MediaAssets" })
34 Записывает в ShortName значение "CapMetExt"
```

<a id="sym-2495"></a>

## CaptureProtocolStack

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/CaptureProtocolStack.Build.cs, строка 7 · method

```
CaptureProtocolStack(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CaptureUtils" })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "Json", "JsonUtilities", "Networking", "Sockets" })
```

<a id="sym-2496"></a>

## CaptureUtils

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/CaptureUtils.Build.cs, строка 7 · method

```
CaptureUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "Networking", "Sockets" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { })
```

<a id="sym-2497"></a>

## DataIngestCore

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/DataIngestCore/DataIngestCore.Build.cs, строка 8 · method

```
DataIngestCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "CaptureUtils", "Media" })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "InputCore", "PropertyEditor", "Json", "CaptureDataCore" })
```

<a id="sym-2498"></a>

## LiveLinkHubCaptureMessaging

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/LiveLinkHubCaptureMessaging/LiveLinkHubCaptureMessaging.Build.cs, строка 8 · method

```
LiveLinkHubCaptureMessaging(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureUtils", "CaptureProtocolStack" })
21 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "MessagingCommon" })
```

<a id="sym-2499"></a>

## CPSLiveLinkDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/CPSLiveLinkDevice/CPSLiveLinkDevice.Build.cs, строка 8 · method

```
CPSLiveLinkDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–45

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в ShortName значение "CPSLLD"
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "CaptureProtocolStack", "CaptureManagerCPSClient", "Core" })
21 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "Json", "CaptureManagerMediaRW", "DataIngestCore", "IngestLiveLinkDevice", "LiveLinkDevice", "LiveLinkCapabilities", "Media", "LiveLinkHubCaptureMessaging", "LiveLinkHub", "RTSPMedia", "CaptureMetadataExtraction", "ToolWidgets", "Slate", "SlateCore", "CaptureManagerTakeMetadata", "CaptureManagerSettings", "CoreUObject", "UnrealEd" })
44 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2500"></a>

## MonoVideoIngestDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/MonoVideoIngestDevice/MonoVideoIngestDevice.Build.cs, строка 8 · method

```
MonoVideoIngestDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в ShortName значение "MonoVideoIngest"
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "Core" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "Json", "CaptureManagerMediaRW", "IngestLiveLinkDevice", "LiveLinkDevice", "LiveLinkCapabilities", "Media", "LiveLinkHubCaptureMessaging", "LiveLinkHub", "ToolWidgets", "Slate", "SlateCore", "CaptureManagerTakeMetadata", "CaptureManagerSettings", "CoreUObject", "UnrealEd", "VideoLiveLinkDeviceCommon", "CaptureMetadataExtraction" })
41 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2501"></a>

## StereoVideoIngestDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/StereoVideoIngestDevice/StereoVideoIngestDevice.Build.cs, строка 8 · method

```
StereoVideoIngestDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–43

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в ShortName значение "StereoVideoIngest"
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "Core" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "Json", "CaptureManagerMediaRW", "IngestLiveLinkDevice", "DataIngestCore", "LiveLinkDevice", "LiveLinkCapabilities", "Media", "LiveLinkHubCaptureMessaging", "LiveLinkHub", "ToolWidgets", "Slate", "SlateCore", "CaptureManagerTakeMetadata", "CaptureManagerSettings", "CoreUObject", "UnrealEd", "VideoLiveLinkDeviceCommon", "CaptureMetadataExtraction" })
42 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2502"></a>

## TakeArchiveIngestDevice

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/TakeArchiveIngestDevice/TakeArchiveIngestDevice.Build.cs, строка 8 · method

```
TakeArchiveIngestDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в ShortName значение "TakeArchiveIngest"
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "Core" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine", "Json", "CaptureManagerMediaRW", "IngestLiveLinkDevice", "DataIngestCore", "LiveLinkDevice", "LiveLinkCapabilities", "Media", "LiveLinkHubCaptureMessaging", "LiveLinkHub", "ToolWidgets", "Slate", "SlateCore", "CaptureManagerTakeMetadata", "CaptureManagerSettings", "CaptureMetadataExtraction", "CoreUObject", "UnrealEd" })
41 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2503"></a>

## VideoLiveLinkDeviceCommon

Plugins/VirtualProduction/CaptureManager/CaptureManagerDevices/Source/VideoLiveLinkDeviceCommon/VideoLiveLinkDeviceCommon.Build.cs, строка 8 · method

```
VideoLiveLinkDeviceCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в ShortName значение "VideoLLDCommon"
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "CaptureManagerTakeMetadata", "ImageCore", "Core", })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureManagerMediaRW", "CaptureManagerSettings", "CaptureUtils", "Engine", "Slate", "SlateCore", "CoreUObject", "UnrealEd" })
```

<a id="sym-2504"></a>

## CaptureManagerDeviceBlueprint

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerDeviceBlueprint/CaptureManagerDeviceBlueprint.Build.cs, строка 8 · method

```
CaptureManagerDeviceBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureManagerCPSClient", "CaptureProtocolStack", "CaptureUtils", })
26 Записывает в ShortName значение "CapManDevBp"
```

<a id="sym-2505"></a>

## CaptureManagerEditorSettings

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerEditorSettings/CaptureManagerEditorSettings.Build.cs, строка 9 · method

```
CaptureManagerEditorSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–42

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureUtils" })
21 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "DeveloperSettings", "CaptureDataConverter", "CaptureManagerStyle", "ContentBrowser", "ContentBrowserData", "LiveLinkHubCaptureMessaging", "LiveLinkHubExportServer", "LiveLinkHubMessaging", "LiveLinkInterface", "NamingTokens", "PropertyEditor", "Slate", "SlateCore", "Settings", "ToolMenus", "UnrealEd" })
41 Записывает в ShortName значение "CapManEdSet"
```

<a id="sym-2506"></a>

## CaptureManagerIngestBlueprint

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/CaptureManagerIngestBlueprint/CaptureManagerIngestBlueprint.Build.cs, строка 9 · method

```
CaptureManagerIngestBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–34

```
11 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureDataCore", })
21 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureMetadataExtraction", "CaptureDataConverter", "CaptureManagerTakeMetadata", "DataIngestCore", "DataIngestCoreEditor", "CaptureUtils", "CaptureManagerEditorSettings", "NamingTokens" })
33 Записывает в ShortName значение "CapManIngBp"
```

<a id="sym-2507"></a>

## DataIngestCoreEditor

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/DataIngestCoreEditor/DataIngestCoreEditor.Build.cs, строка 8 · method

```
DataIngestCoreEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "Engine", "CaptureUtils", "CaptureDataCore" })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "UnrealEd", "Media", "ImgMedia", "CameraCalibrationCore", "MeshDescription", "StaticMeshDescription", "AssetDefinition", "Json", "JsonUtilities", "SlateCore", "Slate", "InputCore", "PropertyEditor", "DataIngestCore", "CaptureDataEditor", "CaptureDataCore", "CaptureManagerEditorSettings", "NamingTokens" })
43 Записывает в ShortName значение "DataIngCoEd"
```

<a id="sym-2508"></a>

## LiveLinkHubDiscoveryEditor

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubDiscoveryEditor/LiveLinkHubDiscoveryEditor.Build.cs, строка 7 · method

```
LiveLinkHubDiscoveryEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "CaptureUtils", "Core", "CoreUObject", "LiveLinkHubCaptureMessaging", "LiveLinkHubWorkerManager", "LiveLinkHubExportServer", "Messaging", "Sockets", })
21 Записывает в ShortName значение "LLHubDiscEd"
```

<a id="sym-2509"></a>

## LiveLinkHubExportServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubExportServer/LiveLinkHubExportServer.Build.cs, строка 8 · method

```
LiveLinkHubExportServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureUtils" })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Sockets", "LiveLinkHubCaptureMessaging" })
27 Записывает в ShortName значение "LLHubExpS"
```

<a id="sym-2510"></a>

## LiveLinkHubWorkerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerEditor/Source/LiveLinkHubWorkerManager/LiveLinkHubWorkerManager.Build.cs, строка 8 · method

```
LiveLinkHubWorkerManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "CaptureUtils" })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "LiveLinkHubCaptureMessaging", "ContentBrowserData", "DeveloperSettings", "MessagingCommon", "LiveLinkHubExportServer", "DataIngestCore", "DataIngestCoreEditor", "CaptureDataCore", "CaptureDataUtils", "CaptureManagerTakeMetadata", "CaptureManagerEditorSettings", "Settings", "UnrealEd", "NamingTokens" })
38 Записывает в ShortName значение "LLHubWorMan"
```

<a id="sym-2511"></a>

## CineAssemblyTools

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyTools/CineAssemblyTools.build.cs, строка 7 · method

```
CineAssemblyTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "LevelSequence", "NamingTokens", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json", "JsonUtilities", "MovieScene", "MovieSceneTracks", "SlateCore", "UniversalObjectLocator" } )
32 Если Target.bBuildEditor == true
34   Вызывает PrivateDependencyModuleNames.Add("MovieSceneTools")
```

<a id="sym-2512"></a>

## CineAssemblyToolsEditor

Plugins/VirtualProduction/CinematicAssemblyTools/Source/CineAssemblyToolsEditor/CineAssemblyToolsEditor.build.cs, строка 7 · method

```
CineAssemblyToolsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–65

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "CineAssemblyTools", "CinematicCamera", "ClassViewer", "ContentBrowser", "ContentBrowserData", "Core", "CoreUObject", "DesktopPlatform", "DeveloperSettings", "DirectoryPlaceholder", "EditorSubsystem", "EditorWidgets", "Engine", "InputCore", "Json", "JsonUtilities", "LevelSequence", "LevelSequenceEditor", "MovieRenderPipelineCore", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "NamingTokens", "NamingTokensUI", "Projects", "PropertyEditor", "Sequencer", "SequencerCore", "SharedSettingsWidgets", "Slate", "SlateCore", "SourceControl", "StructUtilsEditor", "TimeManagement", "TakeRecorder", "TakesCore", "ToolMenus", "ToolWidgets", "UniversalObjectLocator", "UnrealEd", "WorkspaceMenuStructure", } )
```

<a id="sym-2513"></a>

## ClonerEffector

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffector/ClonerEffector.Build.cs, строка 7 · method

```
ClonerEffector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ClonerEffectorMeshBuilder", "Core", "CoreUObject", "Engine", "Niagara" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "GeometryCore", "GeometryFramework", "GeometryScriptingCore", "NiagaraCore" } )
33 Если Target.Type == TargetRules.TargetType.Editor
35   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", "Slate", "SlateCore" })
43 Записывает в ShortName значение "CE"
```

<a id="sym-2514"></a>

## ClonerEffectorEditor

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorEditor/ClonerEffectorEditor.Build.cs, строка 7 · method

```
ClonerEffectorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorSubsystem", "Engine", "PropertyEditor", "UnrealEd" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ClonerEffector", "InputCore", "MovieScene", "Niagara", "NiagaraEditor", "NiagaraSimCaching", "Projects", "Sequencer", "Slate", "SlateCore", "ToolMenus" } )
40 Записывает в ShortName значение "CEEditor"
```

<a id="sym-2515"></a>

## ClonerEffectorMeshBuilder

Plugins/VirtualProduction/ClonerEffector/Source/ClonerEffectorMeshBuilder/ClonerEffectorMeshBuilder.Build.cs, строка 7 · method

```
ClonerEffectorMeshBuilder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DynamicMesh", "Engine", "GeometryCore", "GeometryFramework", "GeometryScriptingCore", "MeshConversion", "MeshDescription", "ModelingComponents", "Niagara", "NiagaraCore", "ProceduralMeshComponent", "StaticMeshDescription" } )
37 Записывает в ShortName значение "CEMB"
```

<a id="sym-2516"></a>

## CompositePlane

Plugins/VirtualProduction/CompositePlane/Source/CompositePlane/CompositePlane.Build.cs, строка 7 · method

```
CompositePlane(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "Slate", "SlateCore", } )
21 Если Target.bBuildEditor
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "PlacementMode", } )
```

<a id="sym-2517"></a>

## CustomDetailsView

Plugins/VirtualProduction/CustomDetailsView/Source/CustomDetailsView/CustomDetailsView.Build.cs, строка 7 · method

```
CustomDetailsView(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Slate", "SlateCore" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "PropertyEditor", "ToolMenus", "UnrealEd" } )
```

<a id="sym-2518"></a>

## DMXControlConsole

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsole/DMXControlConsole.Build.cs, строка 7 · method

```
DMXControlConsole(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DMXGDTF", "DMXProtocol", "DMXRuntime", "Engine", } )
```

<a id="sym-2519"></a>

## DMXControlConsoleEditor

Plugins/VirtualProduction/DMX/DMXControlConsole/Source/DMXControlConsoleEditor/DMXControlConsoleEditor.Build.cs, строка 7 · method

```
DMXControlConsoleEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в ShortName значение "DMXCtrlConsoleEditor"
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "AssetDefinition", "AssetRegistry", "ContentBrowser", "CoreUObject", "DMXControlConsole", "DMXEditor", "DMXProtocol", "DMXProtocolEditor", "DMXRuntime", "Engine", "InputCore", "LevelEditor", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", } )
```

<a id="sym-2520"></a>

## DMXDisplayCluster

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayCluster/DMXDisplayCluster.Build.cs, строка 7 · method

```
DMXDisplayCluster(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { })
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "DMXRuntime", "DMXProtocol", "DisplayCluster" })
```

<a id="sym-2521"></a>

## DMXDisplayClusterLightCard

Plugins/VirtualProduction/DMX/DMXDisplayCluster/Source/DMXDisplayClusterLightCard/DMXDisplayClusterLightCard.Build.cs, строка 7 · method

```
DMXDisplayClusterLightCard(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "DisplayCluster", "DisplayClusterLightCardExtender", "DMXProtocol", "DMXRuntime", })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", })
```

<a id="sym-2522"></a>

## DMXBlueprintGraph

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXBlueprintGraph/DMXBlueprintGraph.Build.cs, строка 7 · method

```
DMXBlueprintGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DMXProtocol", "DMXRuntime", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "AssetTools", "CoreUObject", "Kismet", "KismetCompiler", "EditorFramework", "UnrealEd", "PropertyEditor", "KismetWidgets", "Engine", "Slate", "SlateCore", "InputCore", "Json", "Projects", "BlueprintGraph", "GraphEditor", "DMXEditor", } )
```

<a id="sym-2523"></a>

## DMXEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/DMXEditor.Build.cs, строка 7 · method

```
DMXEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DMXProtocol", "DMXProtocolEditor", "DMXRuntime", "Sequencer", "ToolMenus" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "ContentBrowser", "CoreUObject", "DesktopPlatform", "DMXGDTF", "DMXZip", "EditorFramework", "EditorStyle", "EditorWidgets", "Engine", "InputCore", "Json", "JsonUtilities", "Kismet", "KismetWidgets", "Projects", "MainFrame", "MovieScene", "PropertyEditor", "SequencerCore", "Slate", "SlateCore", "TakesCore", "TakeRecorder", "TakeTrackRecorders", "ToolMenus", "ToolWidgets", "UnrealEd", "XmlParser", } )
```

<a id="sym-2524"></a>

## DMXRuntime

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXRuntime/DMXRuntime.Build.cs, строка 7 · method

```
DMXRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DatasmithContent", "DMXGDTF", "DMXProtocol", "Engine", "JsonUtilities", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "DMXFixtureActorInterface", "Json", "MovieScene", "Projects", "XmlParser", } )
36 Если Target.bBuildEditor == true
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", } )
```

<a id="sym-2525"></a>

## DMXFixtures

Plugins/VirtualProduction/DMX/DMXFixtures/Source/DMXFixtures/DMXFixtures.Build.cs, строка 7 · method

```
DMXFixtures(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "DMXFixtureActorInterface", "DMXRuntime", "DMXProtocol", "Engine", "RenderCore", "RHI", "ProceduralMeshComponent" })
22 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { })
```

<a id="sym-2526"></a>

## DMXGDTF

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTF/DMXGDTF.Build.cs, строка 7 · method

```
DMXGDTF(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DMXZip", "Engine", "XmlParser" } )
```

<a id="sym-2527"></a>

## DMXGDTFTests

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXGDTFTests/DMXGDTFTests.Build.cs, строка 7 · method

```
DMXGDTFTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DesktopPlatform", "DMXGDTF", "DMXZip", "Projects", "Slate", "SlateCore", "XmlParser" } )
```

<a id="sym-2528"></a>

## DMXZip

Plugins/VirtualProduction/DMX/DMXGDTF/Source/DMXZip/DMXZip.build.cs, строка 7 · method

```
DMXZip(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] {} )
```

<a id="sym-2529"></a>

## DMXFixtureActorInterface

Plugins/VirtualProduction/DMX/DMXModularFeatures/Source/DMXFixtureActorInterface/DMXFixtureActorInterface.Build.cs, строка 8 · method

```
DMXFixtureActorInterface(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 8–15

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", })
```

<a id="sym-2530"></a>

## DMXPixelMappingBlueprintGraph

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingBlueprintGraph/DMXPixelMappingBlueprintGraph.Build.cs, строка 7 · method

```
DMXPixelMappingBlueprintGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в ShortName значение "DMXPxlMapBPGraph"
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "BlueprintGraph", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "KismetCompiler", "BlueprintGraph", "Engine", "Slate", "SlateCore", "InputCore", "GraphEditor", "UnrealEd", "DMXPixelMappingRuntime", } )
```

<a id="sym-2531"></a>

## DMXPixelMappingCore

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingCore/DMXPixelMappingCore.build.cs, строка 7 · method

```
DMXPixelMappingCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DMXProtocol", "DMXRuntime", } )
```

<a id="sym-2532"></a>

## DMXPixelMappingEditor

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditor/DMXPixelMappingEditor.Build.cs, строка 8 · method

```
DMXPixelMappingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Объявляет — var EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "ApplicationCore", "AssetDefinition", "Core", "CoreUObject", "DMXEditor", "DMXPixelMappingCore", "DMXPixelMappingEditorWidgets", "DMXPixelMappingRuntime", "DMXPixelMappingRenderer", "DMXPixelMappingBlueprintGraph", "DMXRuntime", "EditorStyle", "Engine", "InputCore", "Projects", "PropertyEditor", "RenderCore", "RHI", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UMG", "UnrealEd", })
```

<a id="sym-2533"></a>

## DMXPixelMappingEditorWidgets

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingEditorWidgets/DMXPixelMappingEditorWidgets.Build.cs, строка 8 · method

```
DMXPixelMappingEditorWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–26

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "SlateCore", "DMXProtocol", "DMXRuntime", "DMXPixelMappingCore", })
```

<a id="sym-2534"></a>

## DMXPixelMappingRenderer

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRenderer/DMXPixelMappingRenderer.Build.cs, строка 7 · method

```
DMXPixelMappingRenderer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "CoreUObject", "Projects", "RenderCore", "RHI", "Slate", "SlateCore", "UMG", "DMXRuntime" } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-2535"></a>

## DMXPixelMappingRuntime

Plugins/VirtualProduction/DMX/DMXPixelMapping/Source/DMXPixelMappingRuntime/DMXPixelMappingRuntime.build.cs, строка 7 · method

```
DMXPixelMappingRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DMXRuntime", "DMXPixelMappingRenderer", "RHI", })
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "UMG", "Slate", "SlateCore", "DMXProtocol", "DMXRuntime", "DMXPixelMappingCore", } )
34 Если Target.bBuildEditor == true
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "DMXPixelMappingEditorWidgets", } )
```

<a id="sym-2536"></a>

## DMXProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/DMXProtocol.Build.cs, строка 7 · method

```
DMXProtocol(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Projects" })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Json", "Networking", "Serialization", "Sockets" })
30 Если Target.Type == TargetType.Editor
32   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Settings", })
37   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", })
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", "InputCore" } )
```

<a id="sym-2537"></a>

## DMXProtocolArtNet

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/DMXProtocolArtNet.Build.cs, строка 7 · method

```
DMXProtocolArtNet(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DMXProtocol" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Networking", "Sockets", "Json" } )
```

<a id="sym-2538"></a>

## DMXProtocolBlueprintGraph

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/DMXProtocolBlueprintGraph.Build.cs, строка 7 · method

```
DMXProtocolBlueprintGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DMXProtocol", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "AssetTools", "CoreUObject", "Kismet", "KismetCompiler", "UnrealEd", "PropertyEditor", "KismetWidgets", "Engine", "Slate", "SlateCore", "InputCore", "Json", "Projects", "BlueprintGraph", "GraphEditor", "DMXProtocolEditor" } )
```

<a id="sym-2539"></a>

## DMXProtocolEditor

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/DMXProtocolEditor.Build.cs, строка 7 · method

```
DMXProtocolEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DMXProtocol", "Networking", "Sockets", "PropertyEditor" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "InputCore", "Projects", "Slate", "SlateCore", "TimeManagement", "UnrealEd" } )
```

<a id="sym-2540"></a>

## DMXProtocolSACN

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/DMXProtocolsACN.Build.cs, строка 7 · method

```
DMXProtocolSACN(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DMXProtocol" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Networking", "Sockets", "Json" } )
```

<a id="sym-2541"></a>

## DatasmithMVRTranslator

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/DatasmithMVRTranslator.Build.cs, строка 7 · method

```
DatasmithMVRTranslator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "DatasmithContent", "DatasmithCore", "DatasmithNativeTranslator", "DatasmithTranslator", "DMXEditor", "DMXRuntime", "Engine", "Slate", } )
```

<a id="sym-2542"></a>

## DataCharts

Plugins/VirtualProduction/DataCharts/Source/DataCharts/DataCharts.Build.cs, строка 7 · method

```
DataCharts(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "Slate", "SlateCore", } )
```

<a id="sym-2543"></a>

## DataChartsEditor

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/DataChartsEditor.Build.cs, строка 7 · method

```
DataChartsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "Engine", "Projects", "Slate", "SlateCore", "UnrealEd", "PlacementMode", } )
```

<a id="sym-2544"></a>

## DataLink

Plugins/VirtualProduction/DataLink/Source/DataLink/DataLink.Build.cs, строка 7 · method

```
DataLink(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
26 Вызывает PublicDefinitions.Add("WITH_DATALINK_CONTEXT=!NO_LOGGING")
```

<a id="sym-2545"></a>

## DataLinkDataTable

Plugins/VirtualProduction/DataLink/Source/DataLinkDataTable/DataLinkDataTable.Build.cs, строка 7 · method

```
DataLinkDataTable(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataLink", "Engine", } )
```

<a id="sym-2546"></a>

## DataLinkEdGraph

Plugins/VirtualProduction/DataLink/Source/DataLinkEdGraph/DataLinkEdGraph.Build.cs, строка 7 · method

```
DataLinkEdGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataLink", "Engine", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", } )
28 Если Target.Type == TargetRules.TargetType.Editor
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "KismetCompiler", } )
```

<a id="sym-2547"></a>

## DataLinkEditor

Plugins/VirtualProduction/DataLink/Source/DataLinkEditor/DataLinkEditor.Build.cs, строка 7 · method

```
DataLinkEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "DataLink", "DataLinkEdGraph", "Engine", "GraphEditor", "PropertyEditor", "Slate", "SlateCore", "StructUtilsEditor", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2548"></a>

## DataLinkHttp

Plugins/VirtualProduction/DataLink/Source/DataLinkHttp/DataLinkHttp.Build.cs, строка 7 · method

```
DataLinkHttp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataLink", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HTTP", } )
```

<a id="sym-2549"></a>

## DataLinkJson

Plugins/VirtualProduction/DataLink/Source/DataLinkJson/DataLinkJson.Build.cs, строка 7 · method

```
DataLinkJson(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataLink", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Json", "JsonUtilities", } )
```

<a id="sym-2550"></a>

## DataLinkJsonEditor

Plugins/VirtualProduction/DataLink/Source/DataLinkJsonEditor/DataLinkJsonEditor.Build.cs, строка 7 · method

```
DataLinkJsonEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Json", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "BlueprintGraph", "ContentBrowser", "Core", "CoreUObject", "DataLinkEditor", "Engine", "JsonUtilities", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2551"></a>

## DataLinkWebSocket

Plugins/VirtualProduction/DataLink/Source/DataLinkWebSocket/DataLinkWebSocket.Build.cs, строка 7 · method

```
DataLinkWebSocket(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataLink", "Engine", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WebSockets", } )
```

<a id="sym-2552"></a>

## DataLinkOAuth

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuth/DataLinkOAuth.Build.cs, строка 7 · method

```
DataLinkOAuth(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataLink", "DataLinkHttp", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "HTTP", "HTTPServer", "Json", "Sockets", } )
```

<a id="sym-2553"></a>

## DataLinkOAuthEditor

Plugins/VirtualProduction/DataLinkOAuth/Source/DataLinkOAuthEditor/DataLinkOAuthEditor.Build.cs, строка 7 · method

```
DataLinkOAuthEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetTools", "Core", "CoreUObject", "ClassViewer", "DataLinkOAuth", "Engine", "UnrealEd", } )
```

<a id="sym-2554"></a>

## DynamicMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterial/DynamicMaterial.Build.cs, строка 7 · method

```
DynamicMaterial(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DynamicMaterialTextureSet", "Slate", "SlateCore", "UMG" } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Json", "JsonUtilities", "RenderCore" } )
33 Если Target.Type == TargetRules.TargetType.Editor
35   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" })
41 Записывает в ShortName значение "DynMat"
```

<a id="sym-2555"></a>

## DynamicMaterialEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/DynamicMaterialEditor.Build.cs, строка 7 · method

```
DynamicMaterialEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–58

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DynamicMaterial", "Engine", "MaterialEditor" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "AppFramework", "ApplicationCore", "AssetDefinition", "ContentBrowser", "ContentBrowserData", "CustomDetailsView", "DeveloperSettings", "DynamicMaterialShaders", "DynamicMaterialTextureSet", "DynamicMaterialTextureSetEditor", "EditorSubsystem", "EditorWidgets", "InputCore", "Json", "JsonUtilities", "MaterialEditor", "Projects", "PropertyEditor", "RenderCore", "Renderer", "RHI", "Slate", "SlateCore", "ToolMenus", "TypedElementRuntime", "UMG", "UnrealEd", "WorkspaceMenuStructure" } )
57 Записывает в ShortName значение "DynMatEd"
```

<a id="sym-2556"></a>

## DynamicMaterialShaders

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialShaders/DynamicMaterialShaders.Build.cs, строка 7 · method

```
DynamicMaterialShaders(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RenderCore" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Projects", "Renderer", "RHI" } )
30 Записывает в ShortName значение "DynMatEdShdrs"
```

<a id="sym-2557"></a>

## DynamicMaterialTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSet/DynamicMaterialTextureSet.Build.cs, строка 7 · method

```
DynamicMaterialTextureSet(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
26 Записывает в ShortName значение "DynMatTexSet"
```

<a id="sym-2558"></a>

## DynamicMaterialTextureSetEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialTextureSetEditor/DynamicMaterialTextureSetEditor.Build.cs, строка 7 · method

```
DynamicMaterialTextureSetEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "UnrealEd" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "DeveloperSettings", "DynamicMaterialTextureSet", "EditorWidgets", "Engine", "InputCore", "PropertyEditor", "Slate", "SlateCore", } )
35 Записывает в ShortName значение "DynMatTexSetEd"
```

<a id="sym-2559"></a>

## EpicStageApp

Plugins/VirtualProduction/EpicStageApp/Source/EpicStageApp/EpicStageApp.build.cs, строка 7 · method

```
EpicStageApp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Serialization" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "DiscoveryBeaconReceiver", "DisplayCluster", "DisplayClusterLightCardEditorShaders", "DisplayClusterLightCardExtender", "DisplayClusterScenePreview", "Engine", "ImageWrapper", "Networking", "RemoteControl", "RemoteControlCommon", "RHI", "Sockets", "WebRemoteControl" } )
36 Если Target.Type == TargetType.Editor
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DisplayClusterLightCardEditor", "UnrealEd", } )
```

<a id="sym-2560"></a>

## GeometryMask

Plugins/VirtualProduction/GeometryMask/Source/GeometryMask/GeometryMask.Build.cs, строка 8 · method

```
GeometryMask(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "GeometryCore", "GeometryFramework", "Projects", "RHI", "RenderCore", "Renderer", })
32 Если Target.Type == TargetType.Editor
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LevelEditor", "UnrealEd", })
```

<a id="sym-2561"></a>

## GeometryMaskEditor

Plugins/VirtualProduction/GeometryMask/Source/GeometryMaskEditor/GeometryMaskEditor.Build.cs, строка 7 · method

```
GeometryMaskEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "GeometryMask", "SlateCore", })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "InputCore", "Slate", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-2562"></a>

## ICVFXTesting

Plugins/VirtualProduction/ICVFXTesting/Source/ICVFXTesting/ICVFXTesting.build.cs, строка 7 · method

```
ICVFXTesting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "CoreUObject", "Gauntlet" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "DisplayCluster", "Engine", "LiveLink", "LiveLinkComponents", "LiveLinkInterface", "RenderCore" } )
```

<a id="sym-2563"></a>

## LensComponent

Plugins/VirtualProduction/LensComponent/Source/LensComponent/LensComponent.build.cs, строка 7 · method

```
LensComponent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "LiveLinkComponents", "LiveLinkInterface", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "CinematicCamera", "Core", "CoreUObject", "Engine", } )
```

<a id="sym-2564"></a>

## LensComponentEditor

Plugins/VirtualProduction/LensComponent/Source/LensComponentEditor/LensComponentEditor.build.cs, строка 7 · method

```
LensComponentEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "CameraCalibrationCoreEditor", "Core", "CoreUObject", "Engine", "LensComponent", "LevelSequence", "MovieScene", "MovieSceneTools", "Sequencer", "Slate", "SlateCore", "TakeTrackRecorders", "UnrealEd", } )
```

<a id="sym-2565"></a>

## FoliageSupport

Plugins/VirtualProduction/LevelSnapshots/Source/FoliageSupport/FoliageSupport.Build.cs, строка 7 · method

```
FoliageSupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "LevelSnapshots", "Foliage" } )
29 Если Target.bBuildEditor
32   Вызывает PrivateDependencyModuleNames.Add("FoliageEdit")
```

<a id="sym-2566"></a>

## LevelSnapshotFilters

Plugins/VirtualProduction/LevelSnapshots/Source/LevelShapshotFilters/LevelSnapshotFilters.Build.cs, строка 8 · method

```
LevelSnapshotFilters(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–35

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicIncludePaths.AddRange( new string[] { Path.Combine(ModuleDirectory, "Public", "Builtin"), } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine" } )
```

<a id="sym-2567"></a>

## LevelSnapshots

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshots/LevelSnapshots.Build.cs, строка 8 · method

```
LevelSnapshots(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–56

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicIncludePaths.AddRange( new string[] { Path.Combine(ModuleDirectory, "Public", "Data"), Path.Combine(ModuleDirectory, "Public", "Restorability"), Path.Combine(ModuleDirectory, "Public", "Settings") } )
20 Вызывает PrivateIncludePaths.AddRange( new string[] { Path.Combine(ModuleDirectory, "Private", "Archive"), Path.Combine(ModuleDirectory, "Private", "Data") } )
28 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TraceLog" } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Landscape", "LevelSnapshotFilters" } )
47 Если Target.bBuildEditor
49   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", // This is needed for undo / redo system in editor "Settings", // For registering settings "Projects" // For determining enabled plugins })
```

<a id="sym-2568"></a>

## LevelSnapshotsEditor

Plugins/VirtualProduction/LevelSnapshots/Source/LevelSnapshotsEditor/LevelSnapshotsEditor.build.cs, строка 8 · method

```
LevelSnapshotsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–50

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "BlueprintGraph", "CoreUObject", "ContentBrowser", "Engine", "EngineAssetDefinitions", "EditorFramework", "EditorStyle", "EditorWidgets", "GameProjectGeneration", "InputCore", "Kismet", "LevelSnapshots", "LevelSnapshotFilters", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UnrealEd", "WorkspaceMenuStructure" } )
```

<a id="sym-2569"></a>

## nDisplaySupport

Plugins/VirtualProduction/LevelSnapshots/Source/nDisplaySupport/nDisplaySupport.Build.cs, строка 7 · method

```
nDisplaySupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "LevelSnapshots" } )
```

<a id="sym-2570"></a>

## LiveLinkCamera

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCamera/LiveLinkCamera.build.cs, строка 7 · method

```
LiveLinkCamera(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "CinematicCamera", "Core", "CoreUObject", "Engine", "LiveLinkInterface", "LiveLink", "LiveLinkComponents", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LensComponent", } )
```

<a id="sym-2571"></a>

## LiveLinkCameraEditor

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraEditor/LiveLinkCameraEditor.build.cs, строка 7 · method

```
LiveLinkCameraEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "Core", "CoreUObject", "DetailCustomizations", "LiveLinkInterface", "LiveLinkCamera", "LiveLinkComponents", "PropertyEditor", "Slate", "SlateCore" } )
```

<a id="sym-2572"></a>

## LiveLinkCameraRecording

Plugins/VirtualProduction/LiveLinkCamera/Source/LiveLinkCameraRecording/LiveLinkCameraRecording.build.cs, строка 7 · method

```
LiveLinkCameraRecording(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "CinematicCamera", "Core", "CoreUObject", "Engine", "LevelSequence", "LiveLinkCamera", "LiveLinkComponents", "LiveLinkInterface", "LiveLinkMovieScene", "LiveLinkSequencer", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "Sequencer", "Slate", "SlateCore", "UnrealEd", "TakeTrackRecorders", } )
```

<a id="sym-2573"></a>

## LiveLinkFreeD

Plugins/VirtualProduction/LiveLinkFreeD/Source/LiveLinkFreeD/LiveLinkFreeD.Build.cs, строка 7 · method

```
LiveLinkFreeD(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Networking", "Sockets", "LiveLinkInterface", "Messaging", "UdpMessaging", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", } )
```

<a id="sym-2574"></a>

## LiveLinkInputDevice

Plugins/VirtualProduction/LiveLinkInputDevice/Source/LiveLinkInputDevice/LiveLinkInputDevice.Build.cs, строка 8 · method

```
LiveLinkInputDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "LiveLinkInterface", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "Engine", "InputDevice", "Slate", "SlateCore" } )
```

<a id="sym-2575"></a>

## LiveLinkKiProDevice

Plugins/VirtualProduction/LiveLinkKiProDevice/Source/LiveLinkKiProDevice/LiveLinkKiProDevice.Build.cs, строка 7 · method

```
LiveLinkKiProDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "LiveLinkDevice", "LiveLinkInterface", "Projects", "HTTP", "Json", "JsonUtilities", "Networking" } )
```

<a id="sym-2576"></a>

## LiveLinkLens

Plugins/VirtualProduction/LiveLinkLens/Source/LiveLinkLens/LiveLinkLens.Build.cs, строка 7 · method

```
LiveLinkLens(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CameraCalibrationCore", "CinematicCamera", "LiveLinkComponents", "LiveLinkInterface" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LensComponent", "LiveLinkMovieScene", "MovieScene", "MovieSceneTracks", } )
```

<a id="sym-2577"></a>

## LiveLinkMasterLockit

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockit/LiveLinkMasterLockit.Build.cs, строка 7 · method

```
LiveLinkMasterLockit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "LiveLinkInterface" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json", "Networking", "Sockets" } )
```

<a id="sym-2578"></a>

## LiveLinkMasterLockitEditor

Plugins/VirtualProduction/LiveLinkMasterLockit/Source/LiveLinkMasterLockitEditor/LiveLinkMasterLockitEditor.Build.cs, строка 7 · method

```
LiveLinkMasterLockitEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "LiveLinkMasterLockit", "PropertyEditor", "Slate", "SlateCore" })
```

<a id="sym-2579"></a>

## LiveLinkOBSDevice

Plugins/VirtualProduction/LiveLinkOBSDevice/Source/LiveLinkOBSDevice/LiveLinkOBSDevice.Build.cs, строка 7 · method

```
LiveLinkOBSDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CaptureManagerSettings", "CaptureManagerTakeMetadata", "CaptureUtils", "Core", "CoreUObject", "Engine", "IngestLiveLinkDevice", "Json", "LiveLinkCapabilities", "LiveLinkDevice", "LiveLinkHub", "LiveLinkInterface", "NamingTokens", "NamingTokensUI", "PropertyEditor", "Slate", "SlateCore", "VideoLiveLinkDeviceCommon", "WebSockets", } )
34 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
38   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
39   Вызывает PublicDefinitions.Add("LLOBS_WITH_OPENSSL=1")
42 Иначе
43   Вызывает PublicDefinitions.Add("LLOBS_WITH_OPENSSL=0")
46 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2580"></a>

## LiveLinkOpenTrackIO

Plugins/VirtualProduction/LiveLinkOpenTrackIO/Source/LiveLinkOpenTrackIO/LiveLinkOpenTrackIO.Build.cs, строка 8 · method

```
LiveLinkOpenTrackIO(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "LiveLinkInterface", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Cbor", "CoreUObject", "Engine", "Json", "JsonUtilities", "LiveLinkLens", "Projects", "Networking", "Sockets", "Slate", "SlateCore", "Serialization" } )
```

<a id="sym-2581"></a>

## LiveLinkPrestonMDR

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDR/LiveLinkPrestonMDR.Build.cs, строка 7 · method

```
LiveLinkPrestonMDR(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "LiveLinkInterface" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json", "Networking", "Sockets" } )
```

<a id="sym-2582"></a>

## LiveLinkPrestonMDREditor

Plugins/VirtualProduction/LiveLinkPrestonMDR/Source/LiveLinkPrestonMDREditor/LiveLinkPrestonMDREditor.Build.cs, строка 7 · method

```
LiveLinkPrestonMDREditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "LiveLinkPrestonMDR", "PropertyEditor", "Slate", "SlateCore" })
```

<a id="sym-2583"></a>

## LiveLinkSoundDevice

Plugins/VirtualProduction/LiveLinkSoundDevice/Source/LiveLinkSoundDevice/LiveLinkSoundDevice.Build.cs, строка 7 · method

```
LiveLinkSoundDevice(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "LiveLinkDevice", "LiveLinkInterface", "Projects", "HTTP", "Json", "JsonUtilities", "Networking" } )
```

<a id="sym-2584"></a>

## LiveLinkVRPN

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/LiveLinkVRPN.Build.cs, строка 8 · method

```
LiveLinkVRPN(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Networking", "Sockets", "LiveLinkInterface", "Messaging", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", } )
35 Вызывает AddThirdPartyDependencies(Target)
```

<a id="sym-2585"></a>

## AddThirdPartyDependencies

Plugins/VirtualProduction/LiveLinkVRPN/Source/LiveLinkVRPN/LiveLinkVRPN.Build.cs, строка 38 · method

```
AddThirdPartyDependencies(ReadOnlyTargetRules Target)
```

AST · строки 38–49

```
40 Объявляет — string ThirdPartyPath = Path.GetFullPath(Path.Combine(ModuleDirectory, "../../ThirdParty/"));
43 Объявляет — string PathLib = Path.Combine(ThirdPartyPath, "VRPN/Lib");
44 Объявляет — string PathInc = Path.Combine(ThirdPartyPath, "VRPN/Include");
45 Объявляет — string ArchDir = Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) ? Target.Architecture.WindowsLibDir : "";
46 Вызывает PublicAdditionalLibraries.Add(Path.Combine(PathLib, Target.Platform.ToString(), ArchDir, "Release", "vrpn.lib"))
47 Вызывает PublicAdditionalLibraries.Add(Path.Combine(PathLib, Target.Platform.ToString(), ArchDir, "Release", "quat.lib"))
48 Вызывает PublicIncludePaths.Add(PathInc)
```

<a id="sym-2586"></a>

## LiveLinkXR

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXR/LiveLinkXR.Build.cs, строка 7 · method

```
LiveLinkXR(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "LiveLinkInterface", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "HeadMountedDisplay", "LiveLinkXROpenXRExt", "OpenXRHMD", "Slate", "SlateCore", } )
```

<a id="sym-2587"></a>

## LiveLinkXROpenXRExt

Plugins/VirtualProduction/LiveLinkXR/Source/LiveLinkXROpenXRExt/LiveLinkXROpenXRExt.Build.cs, строка 8 · method

```
LiveLinkXROpenXRExt(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "HeadMountedDisplay", "InputCore", "OpenXRHMD", } )
```

<a id="sym-2588"></a>

## ConcertTakeRecorder

Plugins/VirtualProduction/MultiUserTakes/Source/ConcertTakeRecorder/ConcertTakeRecorder.build.cs, строка 7 · method

```
ConcertTakeRecorder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertSyncClient", "ConcertSyncCore", "ConcertTransport", "EditorStyle", "InputCore", "LevelSequence", "Projects", "Slate", "SlateCore", "TakesCore", "TakeRecorder", "UnrealEd", "Engine" } )
```

<a id="sym-2589"></a>

## OperatorStackEditor

Plugins/VirtualProduction/OperatorStack/Source/OperatorStack/OperatorStackEditor.Build.cs, строка 7 · method

```
OperatorStackEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "CustomDetailsView", "EditorSubsystem", "Engine", "InputCore", "LevelEditor", "Projects", "PropertyEditor", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "TypedElementRuntime", "UnrealEd", "WorkspaceMenuStructure" } )
```

<a id="sym-2590"></a>

## PerformanceCaptureWorkflow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/PerformanceCaptureWorkflow.Build.cs, строка 7 · method

```
PerformanceCaptureWorkflow(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–61

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Записывает в ShortName значение "PCWF"
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CommonUI", "PlacementMode" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "DeveloperSettings", "Settings", "PerformanceCaptureCore", "LiveLink", "LiveLinkInterface", "IKRig", "LiveLinkAnimationCore", "LevelSequence", "Projects", "InputCore", "EditorFramework", "MainFrame", "UnrealEd", "ToolMenus", "ModelViewViewModel", "UMG", "UMGEditor", "Blutility", "EditorSubsystem", "AnimationCore", "DataTableEditor", "AssetDefinition", "EngineAssetDefinitions", "CinematicCamera", "TakeRecorderSources", "TakesCore", "SubobjectDataInterface", "NamingTokens", "PerformanceCaptureWorkflowRuntime", "WorkspaceMenuStructure", "MovieScene" } )
```

<a id="sym-2591"></a>

## PerformanceCaptureWorkflowRuntime

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/PerformanceCaptureWorkflowRuntime.Build.cs, строка 6 · method

```
PerformanceCaptureWorkflowRuntime(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–32

```
8 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
9 Записывает в ShortName значение "PCWFR"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "LiveLink", "LiveLinkInterface", "LiveLinkAnimationCore", "PerformanceCaptureCore", "IKRig" } )
```

<a id="sym-2592"></a>

## PropertyAnimator

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/PropertyAnimator.Build.cs, строка 7 · method

```
PropertyAnimator(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MovieScene", "PropertyAnimatorCore", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AudioSynesthesia", "CoreUObject", "DeveloperSettings", "Engine", "Json", "MovieSceneTracks", "Text3D" })
32 Записывает в ShortName значение "PropAnim"
```

<a id="sym-2593"></a>

## PropertyAnimatorEditor

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/PropertyAnimatorEditor.Build.cs, строка 7 · method

```
PropertyAnimatorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateIncludePaths.AddRange( new string[] { System.IO.Path.Combine(GetModuleDirectory("MovieSceneTools"), "Private"), } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTools", "Projects", "PropertyAnimator", "PropertyAnimatorCore", "PropertyAnimatorCoreEditor", "Sequencer", "SequencerCore", "Slate", "SlateCore", "ToolMenus", "UnrealEd" } )
39 Записывает в ShortName значение "PropAnimEd"
```

<a id="sym-2594"></a>

## PropertyAnimatorCore

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/PropertyAnimatorCore.Build.cs, строка 7 · method

```
PropertyAnimatorCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MovieScene" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "DeveloperSettings", "Engine", "Json" } )
31 Если Target.Type == TargetRules.TargetType.Editor
33   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd" } )
40 Записывает в ShortName значение "PropAnimCore"
```

<a id="sym-2595"></a>

## PropertyAnimatorCoreEditor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCoreEditor/PropertyAnimatorCoreEditor.Build.cs, строка 7 · method

```
PropertyAnimatorCoreEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "CoreUObject", "EditorSubsystem", "EditorWidgets", "Engine", "InputCore", "LevelSequence", "MovieScene", "MovieSceneTools", "OperatorStackEditor", "Projects", "PropertyAnimatorCore", "PropertyEditor", "Sequencer", "SlateCore", "Slate", "ToolMenus", "UnrealEd" } )
43 Записывает в ShortName значение "PropAnimCoreEd"
```

<a id="sym-2596"></a>

## RemoteControl

Plugins/VirtualProduction/RemoteControl/Source/RemoteControl/RemoteControl.Build.cs, строка 7 · method

```
RemoteControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RemoteControlCommon", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Cbor", "Engine", "RemoteControlInterception", "Serialization" } )
27 Если Target.bBuildEditor
29   Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
34   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "DeveloperSettings", "MessageLog", "SharedSettingsWidgets", "UnrealEd", } )
```

<a id="sym-2597"></a>

## RemoteControlCommon

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlCommon/RemoteControlCommon.Build.cs, строка 8 · method

```
RemoteControlCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–50

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "Engine", "InputCore" } )
25 Если Target.bBuildEditor
27   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "PropertyEditor", } )
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "BlueprintGraph", "DeveloperSettings", "EditorWidgets", "EditorSubsystem", "Projects", "PropertyEditor", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-2598"></a>

## RemoteControlLogic

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlLogic/RemoteControlLogic.Build.cs, строка 7 · method

```
RemoteControlLogic(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Cbor", "Engine", "HTTP", "ImageCore", "RemoteControl", "RemoteControlCommon", "RenderCore", "RHI", "Serialization", } )
31 Если Target.bBuildEditor
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", } )
```

<a id="sym-2599"></a>

## RemoteControlMultiUser

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlMultiUser/RemoteControlMultiUser.Build.cs, строка 7 · method

```
RemoteControlMultiUser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ConcertSyncClient", // Dependancy to register our transaction filters. Needs to enable that plugin. Would be better to have modular feature interface functionality "Core", "CoreUObject", "RemoteControl", })
```

<a id="sym-2600"></a>

## RemoteControlProtocol

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocol/RemoteControlProtocol.Build.cs, строка 7 · method

```
RemoteControlProtocol(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RemoteControlCommon", "RemoteControl", } )
```

<a id="sym-2601"></a>

## RemoteControlProtocolWidgets

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlProtocolWidgets/RemoteControlProtocolWidgets.Build.cs, строка 8 · method

```
RemoteControlProtocolWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "EditorStyle", "EditorSubsystem", "EditorWidgets", "Engine", "GraphEditor", "InputCore", "Projects", "PropertyEditor", "RemoteControl", "RemoteControlCommon", "RemoteControlProtocol", "Slate", "SlateCore", "StructUtilsEditor", "UnrealEd", })
```

<a id="sym-2602"></a>

## RemoteControlUI

Plugins/VirtualProduction/RemoteControl/Source/RemoteControlUI/RemoteControlUI.Build.cs, строка 8 · method

```
RemoteControlUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–52

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "BlueprintGraph", "ClassViewer", "Core", "CoreUObject", "ContentBrowser", "DesktopWidgets", "DeveloperSettings", "EditorWidgets", "EditorStyle", "Engine", "GraphEditor", "HotReload", "InputCore", "LevelEditor", "MainFrame", "MessageLog", "Projects", "PropertyEditor", "RemoteControl", "RemoteControlCommon", "RemoteControlLogic", "RemoteControlProtocol", "RemoteControlProtocolWidgets", "SceneOutliner", "Serialization", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "TypedElementFramework", "TypedElementRuntime", "UnrealEd", "WidgetRegistration", "WorkspaceMenuStructure", } )
```

<a id="sym-2603"></a>

## WebRemoteControl

Plugins/VirtualProduction/RemoteControl/Source/WebRemoteControl/WebRemoteControl.Build.cs, строка 7 · method

```
WebRemoteControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "HTTPServer", "Serialization" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "HTTP", "Networking", "RemoteControl", "RemoteControlCommon", "RemoteControlLogic", "Sockets", "WebSocketNetworking" } )
31 Если Target.Type == TargetType.Editor
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "Engine", "ImageWrapper", "RemoteControlUI", "Settings", "SharedSettingsWidgets", "Slate", "SlateCore", "SourceControl", "UnrealEd", } )
```

<a id="sym-2604"></a>

## RemoteControlInterception

Plugins/VirtualProduction/RemoteControlInterception/Source/RemoteControlInterception/RemoteControlInterception.Build.cs, строка 7 · method

```
RemoteControlInterception(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Cbor", "Core", "CoreUObject", "Engine", "Serialization", })
```

<a id="sym-2605"></a>

## RemoteControlProtocolDMX

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMX/RemoteControlProtocolDMX.Build.cs, строка 7 · method

```
RemoteControlProtocolDMX(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DMXRuntime", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DMXProtocol", "Engine", "RemoteControl", "RemoteControlProtocol", } )
```

<a id="sym-2606"></a>

## RemoteControlProtocolDMXEditor

Plugins/VirtualProduction/RemoteControlProtocolDMX/Source/RemoteControlProtocolDMXEditor/RemoteControlProtocolDMXEditor.Build.cs, строка 7 · method

```
RemoteControlProtocolDMXEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Записывает в ShortName значение "RCPDMXEditor"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] {} )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DMXEditor", "DMXProtocol", "DMXRuntime", "DMXProtocolEditor", "Engine", "InputCore", "PropertyEditor", "RemoteControl", "RemoteControlProtocol", "RemoteControlProtocolDMX", "RemoteControlUI", "RemoteControlProtocolWidgets", "Slate", "SlateCore", "ToolMenus", "UnrealEd" } )
```

<a id="sym-2607"></a>

## RemoteControlProtocolMIDI

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDI/RemoteControlProtocolMIDI.Build.cs, строка 7 · method

```
RemoteControlProtocolMIDI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MIDIDevice", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RemoteControl", "RemoteControlProtocol", } )
24 Если Target.bBuildEditor
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "RemoteControlProtocolWidgets", } )
```

<a id="sym-2608"></a>

## RemoteControlProtocolMIDIEditor

Plugins/VirtualProduction/RemoteControlProtocolMIDI/Source/RemoteControlProtocolMIDIEditor/RemoteControlProtocolMIDIEditor.Build.cs, строка 8 · method

```
RemoteControlProtocolMIDIEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–35

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MIDIDevice", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorStyle", "EditorWidgets", "InputCore", "PropertyEditor", "RemoteControl", "RemoteControlProtocol", "RemoteControlProtocolMIDI", "Slate", "SlateCore", } )
34 Записывает в ShortName значение "RCPMidiEd"
```

<a id="sym-2609"></a>

## RemoteControlProtocolOSC

Plugins/VirtualProduction/RemoteControlProtocolOSC/Source/RemoteControlProtocolOSC/RemoteControlProtocolOSC.Build.cs, строка 7 · method

```
RemoteControlProtocolOSC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Networking", "OSC", "RemoteControl", "RemoteControlProtocol" } )
25 Если Target.Type == TargetType.Editor
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "RemoteControlProtocolWidgets", "Settings", } )
```

<a id="sym-2610"></a>

## RemoteControlWebInterface

Plugins/VirtualProduction/RemoteControlWebInterface/Source/RemoteControlWebInterface/RemoteControlWebInterface.Build.cs, строка 7 · method

```
RemoteControlWebInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Записывает в ShortName значение "RCWebIntf"
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "Projects", "RemoteControl", "Sockets", "WebRemoteControl", "WebSocketNetworking", } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RemoteControlCommon", "Serialization", } )
36 Если Target.Type == TargetType.Editor
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "EditorStyle", "EditorWidgets", "PropertyEditor", "RemoteControl", "RemoteControlLogic", "RemoteControlUI", "Settings", "UnrealEd", "ToolWidgets", } )
```

<a id="sym-2611"></a>

## RivermaxCore

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxCore/RivermaxCore.build.cs, строка 7 · method

```
RivermaxCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–60

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "MediaAssets", "RHI", "RivermaxLib", "TimeManagement" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Networking", "RenderCore", "Json" } )
30 Если Target.bBuildEditor
32   Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
43 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
46   Вызывает PrivateDependencyModuleNames.Add("D3D12RHI")
47   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "CUDA", "DX12")
50 Если Target.bBuildEditor
52   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "UnrealEd" } )
```

<a id="sym-2612"></a>

## RivermaxEditor

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxEditor/RivermaxEditor.build.cs, строка 7 · method

```
RivermaxEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "PropertyEditor", "RivermaxCore", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "EditorStyle", "InputCore", "Slate", "SlateCore", "UnrealEd", } )
28 Если Target.bBuildEditor
30   Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
35   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-2613"></a>

## RivermaxRendering

Plugins/VirtualProduction/Rivermax/RivermaxCore/Source/RivermaxRendering/RivermaxRendering.build.cs, строка 7 · method

```
RivermaxRendering(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "RenderCore", "RHI" } )
```

<a id="sym-2614"></a>

## RivermaxMedia

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMedia/RivermaxMedia.build.cs, строка 7 · method

```
RivermaxMedia(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "MediaAssets", "MediaIOCore", "RivermaxCore", "TimeManagement" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "OpenColorIO", "RenderCore", "RHI", "RivermaxRendering" } )
30 Если Target.bBuildEditor
32   Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-2615"></a>

## RivermaxMediaEditor

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaEditor/RivermaxMediaEditor.build.cs, строка 8 · method

```
RivermaxMediaEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetTools", "Core", "CoreUObject", "DisplayClusterModularFeaturesEditor", "EditorStyle", "Engine", "InputCore", "MediaAssets", "MediaIOCore", "MediaIOEditor", "MediaPlayerEditor", "RivermaxCore", "RivermaxEditor", "RivermaxMedia", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-2616"></a>

## RivermaxMediaFactory

Plugins/VirtualProduction/Rivermax/RivermaxMedia/Source/RivermaxMediaFactory/RivermaxMediaFactory.Build.cs, строка 7 · method

```
RivermaxMediaFactory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Media", "MediaAssets", "Projects", "RivermaxMedia" })
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { })
```

<a id="sym-2617"></a>

## RivermaxSync

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSync/RivermaxSync.Build.cs, строка 7 · method

```
RivermaxSync(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "DisplayCluster", "DisplayClusterMedia", "RivermaxCore", "StageDataCore", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "RivermaxMedia", })
24 Если Target.bBuildEditor == true
26   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2618"></a>

## RivermaxSyncEditor

Plugins/VirtualProduction/Rivermax/RivermaxSync/Source/RivermaxSyncEditor/RivermaxSyncEditor.Build.cs, строка 7 · method

```
RivermaxSyncEditor(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RivermaxSync", "UnrealEd" })
```

<a id="sym-2619"></a>

## SVGImporter

Plugins/VirtualProduction/SVGImporter/Source/SVGImporter/SVGImporter.Build.cs, строка 7 · method

```
SVGImporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "GeometryFramework", })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Engine", "GeometryAlgorithms", "GeometryCore", "GeometryFramework", "GeometryScriptingCore", "Projects", "RHI", "Slate", "SlateCore", })
36 Если Target.Type == TargetRules.TargetType.Editor
38   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "GeometryScriptingEditor", "LevelEditor", "UnrealEd" })
47 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Nanosvg")
```

<a id="sym-2620"></a>

## SVGImporterEditor

Plugins/VirtualProduction/SVGImporter/Source/SVGImporterEditor/SVGImporterEditor.Build.cs, строка 8 · method

```
SVGImporterEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–48

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Nanosvg")
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetTools", "ContentBrowser", "CoreUObject", "DetailCustomizations", "EditorFramework", "Engine", "InputCore", "LevelEditor", "Projects", "PropertyEditor", "pugixml", "RenderCore", "RHI", "Slate", "SlateCore", "SVGImporter", "ToolMenus", "TypedElementRuntime", "UnrealEd", "XmlParser", } )
```

<a id="sym-2621"></a>

## SceneState

Plugins/VirtualProduction/SceneState/Source/SceneState/SceneState.Build.cs, строка 7 · method

```
SceneState(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SceneStateBinding", "SceneStateEvent", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyBindingUtils", } )
29 Если Target.Type == TargetRules.TargetType.Editor
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "StructUtilsEditor", } )
```

<a id="sym-2622"></a>

## SceneStateBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/SceneStateBinding.Build.cs, строка 7 · method

```
SceneStateBinding(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PropertyBindingUtils", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
27 Если Target.Type == TargetRules.TargetType.Editor
29   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", } )
```

<a id="sym-2623"></a>

## SceneStateBlueprint

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/SceneStateBlueprint.Build.cs, строка 7 · method

```
SceneStateBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "Engine", "PropertyBindingUtils", "SceneStateBinding", "SceneStateMachineGraph", "SlateCore", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SceneState", "SceneStateEvent", "StructUtilsEditor", } )
34 Если Target.Type == TargetRules.TargetType.Editor
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", } )
```

<a id="sym-2624"></a>

## SceneStateBlueprintEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/SceneStateBlueprintEditor.Build.cs, строка 7 · method

```
SceneStateBlueprintEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SceneStateEditor", "UnrealEd", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "BlueprintGraph", "DetailCustomizations", "Engine", "GraphEditor", "InputCore", "Kismet", "KismetCompiler", "KismetWidgets", "PropertyBindingUtils", "PropertyBindingUtilsEditor", "PropertyEditor", "SceneState", "SceneStateBinding", "SceneStateBlueprint", "SceneStateEvent", "SceneStateMachineEditor", "SceneStateMachineGraph", "SceneStateTransitionGraph", "Slate", "SlateCore", "StructUtilsEditor", "ToolMenus", "ToolWidgets", } )
```

<a id="sym-2625"></a>

## SceneStateEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateEditor/SceneStateEditor.Build.cs, строка 7 · method

```
SceneStateEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SceneState", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
```

<a id="sym-2626"></a>

## SceneStateEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateEvent/SceneStateEvent.Build.cs, строка 7 · method

```
SceneStateEvent(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Slate", "SlateCore" } )
```

<a id="sym-2627"></a>

## SceneStateEventEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateEventEditor/SceneStateEventEditor.Build.cs, строка 7 · method

```
SceneStateEventEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetTools", "BlueprintGraph", "Core", "CoreUObject", "DetailCustomizations", "Engine", "GraphEditor", "InputCore", "KismetWidgets", "PropertyEditor", "SceneStateEvent", "Slate", "SlateCore", "StructUtilsEditor", "UnrealEd", } )
```

<a id="sym-2628"></a>

## SceneStateEventGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateEventGraph/SceneStateEventGraph.Build.cs, строка 7 · method

```
SceneStateEventGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "Engine", "SceneStateEvent", } )
22 Если Target.Type == TargetRules.TargetType.Editor
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "KismetCompiler", "UnrealEd", })
```

<a id="sym-2629"></a>

## SceneStateGameplay

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplay/SceneStateGameplay.Build.cs, строка 7 · method

```
SceneStateGameplay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SceneState", } )
```

<a id="sym-2630"></a>

## SceneStateGameplayEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateGameplayEditor/SceneStateGameplayEditor.Build.cs, строка 7 · method

```
SceneStateGameplayEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "LevelEditor", "SceneState", "SceneStateBlueprint", "SceneStateBlueprintEditor", "SceneStateGameplay", "Sequencer", "SequencerCore", "Slate", "SlateCore", "UnrealEd", } )
```

<a id="sym-2631"></a>

## SceneStateMachineEditor

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineEditor/SceneStateMachineEditor.Build.cs, строка 7 · method

```
SceneStateMachineEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SceneStateMachineGraph", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GraphEditor", "Projects", "PropertyEditor", "SceneState", "SceneStateTransitionGraph", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2632"></a>

## SceneStateMachineGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateMachineGraph/SceneStateMachineGraph.Build.cs, строка 7 · method

```
SceneStateMachineGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SceneState", "SceneStateEvent", "SceneStateBinding", "SceneStateTransitionGraph", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Slate", "SlateCore", "ToolMenus", })
33 Если Target.Type == TargetRules.TargetType.Editor
35   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GraphEditor", "SceneStateEditor", "StructUtilsEditor", "UnrealEd", })
```

<a id="sym-2633"></a>

## SceneStateTasks

Plugins/VirtualProduction/SceneState/Source/SceneStateTasks/SceneStateTasks.Build.cs, строка 7 · method

```
SceneStateTasks(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "SceneState", "SceneStateBinding", } )
22 Если Target.Type == TargetRules.TargetType.Editor
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", } )
```

<a id="sym-2634"></a>

## SceneStateTransitionGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateTransitionGraph/SceneStateTransitionGraph.Build.cs, строка 7 · method

```
SceneStateTransitionGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Core", "CoreUObject", "Engine", "SceneState", } )
22 Если Target.Type == TargetRules.TargetType.Editor
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "GraphEditor", "UnrealEd", })
```

<a id="sym-2635"></a>

## SceneStateDataLink

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLink/SceneStateDataLink.Build.cs, строка 7 · method

```
SceneStateDataLink(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataLink", "Engine", "SceneState", "SceneStateBinding", } )
```

<a id="sym-2636"></a>

## SceneStateDataLinkEditor

Plugins/VirtualProduction/SceneStateDataLink/Source/SceneStateDataLinkEditor/SceneStateDataLinkEditor.Build.cs, строка 7 · method

```
SceneStateDataLinkEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DataLink", "Engine", "PropertyEditor", "SceneStateBlueprintEditor", "SceneStateDataLink", } )
```

<a id="sym-2637"></a>

## SequencerPlaylists

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/SequencerPlaylists.Build.cs, строка 7 · method

```
SequencerPlaylists(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", })
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Projects", "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "CoreUObject", "Engine", "Slate", "SlateCore", "WorkspaceMenuStructure", "LevelSequence", "TakeRecorder", "PropertyEditor", "EditorStyle", "MovieScene", "LevelSequenceEditor", "TakesCore", "ToolWidgets", "MovieSceneTools", "EditorSubsystem", "ConcertClient", "ConcertSyncClient", "ConcertSyncCore", })
39 Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { })
```

<a id="sym-2638"></a>

## StageDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/StageDataProvider.build.cs, строка 7 · method

```
StageDataProvider(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "Engine", "RHI", "GameplayTags", "RenderCore", "StageDataCore", "StageMonitorCommon", "TimeManagement", "VPRoles", "VPUtilities", } )
35 Если Target.Type == TargetType.Editor
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LevelSequence", "TakeRecorder", } )
```

<a id="sym-2639"></a>

## StageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/StageMonitor.build.cs, строка 7 · method

```
StageMonitor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "StageDataCore", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "GameplayTags", "Json", "JsonUtilities", "Serialization", "StageMonitorCommon", "VPRoles", "VPUtilities", } )
```

<a id="sym-2640"></a>

## StageMonitorCommon

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/StageMonitorCommon.build.cs, строка 7 · method

```
StageMonitorCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DeveloperSettings", "StageDataCore" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "GameplayTags", "VPRoles", "VPUtilities", } )
```

<a id="sym-2641"></a>

## StageMonitorEditor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/StageMonitorEditor.Build.cs, строка 7 · method

```
StageMonitorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DesktopPlatform", "EditorStyle", "Engine", "GameplayTags", "InputCore", "Json", "LevelEditor", "Projects", "Slate", "SlateCore", "StageDataCore", "StageMonitor", "StageMonitorCommon", "UnrealEd", "WorkspaceMenuStructure", } )
```

<a id="sym-2642"></a>

## StormSyncCore

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/StormSyncCore.Build.cs, строка 7 · method

```
StormSyncCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "CoreUObject", "DeveloperSettings", "Engine", "Projects", "Serialization" } )
```

<a id="sym-2643"></a>

## StormSyncDrives

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/StormSyncDrives.Build.cs, строка 7 · method

```
StormSyncDrives(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "Engine", "Slate", "SlateCore", } )
27 Если Target.Type == TargetRules.TargetType.Editor
29   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "UnrealEd", "MessageLog" })
```

<a id="sym-2644"></a>

## StormSyncEditor

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/StormSyncEditor.Build.cs, строка 7 · method

```
StormSyncEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "AssetTools", "CoreUObject", "ContentBrowserData", "ContentBrowserAssetDataSource", "DesktopPlatform", "EditorFramework", "EditorSubsystem", "Engine", "InputCore", "MessageLog", "RenderCore", "Slate", "SlateCore", "Sockets", "StormSyncCore", "StormSyncTransportCore", "StormSyncTransportClient", "StormSyncTransportServer", "ToolMenus", "ToolWidgets", "UnrealEd", } )
```

<a id="sym-2645"></a>

## StormSyncImport

Plugins/VirtualProduction/StormSync/Source/StormSyncImport/StormSyncImport.Build.cs, строка 6 · method

```
StormSyncImport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–37

```
8 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "Slate", "SlateCore", "StormSyncCore", "StormSyncTransportCore", } )
24 Если Target.Type == TargetType.Editor
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "MessageLog", "SourceControl", "StormSyncEditor", "UnrealEd", } )
```

<a id="sym-2646"></a>

## StormSyncTests

Plugins/VirtualProduction/StormSync/Source/StormSyncTests/StormSyncTests.Build.cs, строка 7 · method

```
StormSyncTests(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects", "StormSyncCore", "StormSyncDrives", } )
```

<a id="sym-2647"></a>

## StormSyncTransportClient

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportClient/StormSyncTransportClient.Build.cs, строка 7 · method

```
StormSyncTransportClient(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "StormSyncTransportCore" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Json", "JsonUtilities", "Networking", "Sockets", "StormSyncCore", } )
```

<a id="sym-2648"></a>

## StormSyncTransportCore

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportCore/StormSyncTransportCore.Build.cs, строка 7 · method

```
StormSyncTransportCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "Engine", "MessagingCommon", "Networking", "Sockets", "StormSyncCore", } )
```

<a id="sym-2649"></a>

## StormSyncTransportServer

Plugins/VirtualProduction/StormSync/Source/StormSyncTransportServer/StormSyncTransportServer.Build.cs, строка 7 · method

```
StormSyncTransportServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Json", "JsonUtilities", "Networking", "Sockets", "StormSyncCore", "StormSyncTransportCore" } )
30 Если Target.Type == TargetType.Editor
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", } )
```

<a id="sym-2650"></a>

## StormSyncAvaBridge

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridge/StormSyncAvaBridge.Build.cs, строка 7 · method

```
StormSyncAvaBridge(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheMedia", "CoreUObject", "Engine", "Slate", "SlateCore", "StormSyncCore", "StormSyncTransportCore", "StormSyncTransportServer", "StormSyncTransportClient", } )
```

<a id="sym-2651"></a>

## StormSyncAvaBridgeEditor

Plugins/VirtualProduction/StormSyncAvalancheBridge/Source/StormSyncAvaBridgeEditor/StormSyncAvaBridgeEditor.Build.cs, строка 7 · method

```
StormSyncAvaBridgeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AvalancheMedia", "AvalancheMediaEditor", "CoreUObject", "EditorFramework", "Engine", "Slate", "SlateCore", "StormSyncAvaBridge", "StormSyncCore", "StormSyncEditor", "StormSyncTransportCore", "StormSyncTransportClient", "StormSyncTransportServer", } )
35 Записывает в ShortName значение "StScAvBridEd"
```

<a id="sym-2652"></a>

## SwitchboardCommon

Plugins/VirtualProduction/Switchboard/Source/SwitchboardCommon/SwitchboardCommon.build.cs, строка 7 · method

```
SwitchboardCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–13

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
```

<a id="sym-2653"></a>

## SwitchboardEditor

Plugins/VirtualProduction/Switchboard/Source/SwitchboardEditor/SwitchboardEditor.build.cs, строка 7 · method

```
SwitchboardEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Blutility", "Core", "CoreUObject", "DesktopPlatform", "Engine", "InputCore", "Json", "JsonUtilities", "MessageLog", "Projects", "PropertyEditor", "Settings", "Slate", "SlateCore", "SwitchboardCommon", "ToolMenus", "ToolWidgets", "UnrealEd", })
33 Если Target.Platform == UnrealTargetPlatform.Win64
35   Вызывает PrivateDefinitions.Add("SWITCHBOARD_SHORTCUTS=1")
38 Иначе
39   Вызывает PrivateDefinitions.Add("SWITCHBOARD_SHORTCUTS=0")
```

<a id="sym-2654"></a>

## CacheTrackRecorder

Plugins/VirtualProduction/Takes/Source/CacheTrackRecorder/CacheTrackRecorder.Build.cs, строка 7 · method

```
CacheTrackRecorder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new[] { "Core", "CoreUObject", "Engine", "LevelEditor", "LevelSequence", "MovieScene", "TakesCore", "TakeMovieScene", "Settings", "Slate", "SlateCore", "UnrealEd", } )
26 Вызывает PublicDependencyModuleNames.AddRange( new[] { "TakeTrackRecorders", "Sequencer", } )
```

<a id="sym-2655"></a>

## TakeMovieScene

Plugins/VirtualProduction/Takes/Source/TakeMovieScene/TakeMovieScene.Build.cs, строка 7 · method

```
TakeMovieScene(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieScene", "MovieSceneTracks", "Engine", } )
```

<a id="sym-2656"></a>

## TakeRecorder

Plugins/VirtualProduction/Takes/Source/TakeRecorder/TakeRecorder.Build.cs, строка 7 · method

```
TakeRecorder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–74

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "AssetRegistry", "Core", "CoreUObject", "Engine", "InputCore", "LevelSequence", "MovieScene", "TakesCore", "TakeMovieScene", "TimeManagement", "Slate", "SlateCore", "Analytics", "NamingTokens" } )
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "UMG", "TakeTrackRecorders", "SerializedRecorderInterface", "TraceLog" } )
38 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TakeRecorderNamingTokens" } )
45 Если Target.bBuildEditor == true
47   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "ContentBrowser", "ClassViewer", "EditorStyle", "EditorWidgets", "LevelEditor", "MovieSceneTools", "PropertyEditor", "EditorFramework", "UnrealEd", "WorkspaceMenuStructure", "SequencerCore", "NamingTokensUI", "ToolMenus", "ToolWidgets", } )
67   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorSubsystem", "Sequencer" } )
```

<a id="sym-2657"></a>

## TakeRecorderEditor

Plugins/VirtualProduction/Takes/Source/TakeRecorderEditor/TakeRecorderEditor.Build.cs, строка 7 · method

```
TakeRecorderEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "AssetDefinition", "AssetRegistry", "TakeTrackRecorders", "ClassViewer", "ContentBrowser", "Core", "CoreUObject", "Engine", "EditorStyle", "EditorWidgets", "LevelEditor", "MovieSceneTools", "PropertyEditor", "EditorFramework", "MovieScene", "MovieSceneTracks", "LevelSequence", "InputCore", "MessageLog", "UnrealEd", "WorkspaceMenuStructure", "SequencerCore", "Slate", "SlateCore", "NamingTokens", "NamingTokensUI", "TakeRecorder", "TakesCore", "TakeMovieScene", "ToolWidgets", "ToolMenus", "TimeManagement", "Projects" } )
48 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorSubsystem", "Sequencer" } )
```

<a id="sym-2658"></a>

## TakeRecorderNamingTokens

Plugins/VirtualProduction/Takes/Source/TakeRecorderNamingTokens/TakeRecorderNamingTokens.Build.cs, строка 7 · method

```
TakeRecorderNamingTokens(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "TakeRecorder", "TakesCore", "NamingTokens" } )
25 Если Target.bBuildEditor == true
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "MovieSceneTools" } )
```

<a id="sym-2659"></a>

## TakeRecorderSources

Plugins/VirtualProduction/Takes/Source/TakeRecorderSources/TakeRecorderSources.Build.cs, строка 7 · method

```
TakeRecorderSources(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CinematicCamera", "Core", "CoreUObject", "Engine", "InputCore", "LevelSequence", "MovieScene", "MovieSceneTracks", "SerializedRecorderInterface", "Slate", "SlateCore", "TakesCore", "TakeRecorder", "TakeMovieScene" } )
28 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TakeTrackRecorders", "Core", } )
36 Если Target.bBuildEditor == true
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "AudioCaptureEditor", "LevelEditor", "LevelSequenceEditor", "SceneOutliner", "SequenceRecorder", // For FTimecodeBoneMethod "UnrealEd", "Sequencer", } )
```

<a id="sym-2660"></a>

## TakeSequencer

Plugins/VirtualProduction/Takes/Source/TakeSequencer/TakeSequencer.Build.cs, строка 7 · method

```
TakeSequencer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "UnrealEd" } )
20 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieScene", "MovieSceneTracks", "MovieSceneTools", "Sequencer", "TakeMovieScene", "Engine", } )
```

<a id="sym-2661"></a>

## TakeTrackRecorders

Plugins/VirtualProduction/Takes/Source/TakeTrackRecorders/TakeTrackRecorders.Build.cs, строка 7 · method

```
TakeTrackRecorders(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "TakesCore", "TimeManagement", "SequenceRuntimeRecorder", // For FTimecodeBoneMethod and ETimecodeBoneMode "SerializedRecorderInterface", "LevelSequence" } )
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SequenceRuntimeRecorder" } )
30 Если Target.bBuildEditor == true
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SequenceRecorder", "UnrealEd", "Sequencer" } )
```

<a id="sym-2662"></a>

## TakesCore

Plugins/VirtualProduction/Takes/Source/TakesCore/TakesCore.Build.cs, строка 7 · method

```
TakesCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "NamingTokens", "TakeMovieScene", } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "LevelSequence", "SlateCore", "MovieScene", "MovieSceneTracks", "Engine", "SerializedRecorderInterface" } )
30 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TakeRecorderNamingTokens", "TakeTrackRecorders" } )
38 Если Target.bBuildEditor == true
40   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", } )
47   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieSceneTools", "LevelSequenceEditor", } )
```

<a id="sym-2663"></a>

## Text3D

Plugins/VirtualProduction/Text3D/Source/Text3D/Text3D.Build.cs, строка 8 · method

```
Text3D(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–56

```
10 Записывает в bEnableExceptions значение true
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", })
20 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "DeveloperSettings", "GeometryAlgorithms", "GeometryCore", "GeometryFramework", "GeometryScriptingCore", "ICU", "MeshDescription", "Slate", "SlateCore", "StaticMeshDescription", })
34 Если Target.Type != TargetType.Server
36   Если Target.bCompileFreeType
38     Вызывает PrivateDependencyModuleNames.Add("FreeType2")
41   Вызывает PrivateDependencyModuleNames.Add("HarfBuzz")
44 Если Target.Type == TargetType.Editor
46   Вызывает PrivateDependencyModuleNames.Add("MeshMergeUtilities")
47   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
52 Объявляет — string EnginePath = Path.GetFullPath(Target.RelativeEnginePath);
53 Вызывает PrivateIncludePaths.AddRange(new string[] { Path.Combine(EnginePath, "Source/Runtime/SlateCore/Private") })
```

<a id="sym-2664"></a>

## Text3DEditor

Plugins/VirtualProduction/Text3D/Source/Text3DEditor/Text3DEditor.Build.cs, строка 8 · method

```
Text3DEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–50

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetDefinition", "Core", "CoreUObject", "DeveloperSettings", "EditorFramework", "EditorSubsystem", "Engine", "FreeType2", "InputCore", "Projects", "PropertyEditor", "SlateCore", "Slate", "Text3D", "ToolMenus", "UnrealEd", })
31 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
33   Вызывает PrivateDependencyModuleNames.Add("DirectX")
35   Вызывает PublicAdditionalLibraries.AddRange(new string[] { Path.Combine(Target.WindowsPlatform.DirectXLibDir, "dwrite.lib") })
41 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "zlib", "UElibPNG" )
46 Если Target.Platform == UnrealTargetPlatform.Mac
48   Вызывает PublicFrameworks.AddRange(new string[] { "Foundation", "CoreText", "ApplicationServices"})
```

<a id="sym-2665"></a>

## TextureShare

Plugins/VirtualProduction/TextureShare/Source/TextureShare/TextureShare.Build.cs, строка 9 · method

```
TextureShare(ReadOnlyTargetRules ROTargetRules)
```

Границы Ctags · строки 9–91

```
11 Вызывает PrivateIncludePaths.AddRange(new string[] { Path.Combine(GetModuleDirectory("Renderer"), "Private"), Path.Combine(GetModuleDirectory("TextureShareCore"), "Private"), })
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Projects" } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "RHI", "RHICore", "Renderer", "RenderCore", "Slate", "SlateCore", "TextureShareCore" } )
41 Если Target.Platform == UnrealTargetPlatform.Win64
43   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "D3D11RHI", "D3D12RHI" } )
52 Объявляет — bool bEnableExtraDebugLog = false;
53 Если bEnableExtraDebugLog
56   Вызывает PublicDefinitions.Add("TEXTURESHARE_DEBUGLOG=1")
59 Иначе
60   Вызывает PublicDefinitions.Add("TEXTURESHARE_DEBUGLOG=0")
64 Объявляет — bool bSupportDeviceVulkan = false;
66 Если bSupportDeviceVulkan
68   Вызывает PublicDefinitions.Add("TEXTURESHARE_VULKAN=1")
71   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "VulkanRHI" })
72   Вызывает PrivateIncludePathModuleNames.Add("VulkanRHI")
74   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
77 Иначе
78   Вызывает PublicDefinitions.Add("TEXTURESHARE_VULKAN=0")
81 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
83   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
84   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
87 Если Target.bBuildEditor == true
89   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2666"></a>

## TextureShareCore

Plugins/VirtualProduction/TextureShare/Source/TextureShareCore/TextureShareCore.Build.cs, строка 9 · method

```
TextureShareCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–77

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" })
18 Объявляет — bool bEnableExtraDebugLog = false;
19 Если bEnableExtraDebugLog
21   Вызывает PublicDefinitions.Add("TEXTURESHARECORE_DEBUGLOG=1")
24 Иначе
25   Вызывает PublicDefinitions.Add("TEXTURESHARECORE_DEBUGLOG=0")
28 Объявляет — bool bEnableExtraDebugLogForInternalBarriers = false;
29 Если bEnableExtraDebugLogForInternalBarriers && bEnableExtraDebugLog
31   Вызывает PublicDefinitions.Add("TEXTURESHARECORE_BARRIER_DEBUGLOG=1")
34 Иначе
35   Вызывает PublicDefinitions.Add("TEXTURESHARECORE_BARRIER_DEBUGLOG=0")
39 Объявляет — bool bSupportDeviceVulkan = false;
41 Если bSupportDeviceVulkan
43   Вызывает PublicDefinitions.Add("TEXTURESHARECORE_VULKAN=1")
45   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
47   Если Target.bShouldCompileAsDLL==false
49     Вызывает PublicDefinitions.Add("TEXTURESHARECORE_INITIALIZEVULKANEXTENSIONS")
51     Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "VulkanRHI" })
52     Вызывает PrivateIncludePathModuleNames.Add("VulkanRHI")
56 Иначе
57   Вызывает PublicDefinitions.Add("TEXTURESHARECORE_VULKAN=0")
60 Если Target.bShouldCompileAsDLL
63   Вызывает PublicDefinitions.Add("TEXTURESHARECORE_SDK=1")
66 Иначе
67   Вызывает PublicDefinitions.Add("TEXTURESHARECORE_SDK=0")
70 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
72   Вызывает PublicIncludePathModuleNames.AddAll("D3D11RHI", "D3D12RHI")
74   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
75   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX12")
```

<a id="sym-2667"></a>

## TextureShareDisplayCluster

Plugins/VirtualProduction/TextureShare/Source/TextureShareDisplayCluster/TextureShareDisplayCluster.Build.cs, строка 9 · method

```
TextureShareDisplayCluster(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–50

```
12 Объявляет — string EngineDir = Path.GetFullPath(Target.RelativeEnginePath);
13 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDir, "Plugins", "VirtualProduction", "TextureShare", "Source", "TextureShareCore", "Private"))
14 Вызывает PrivateIncludePaths.Add(Path.Combine(EngineDir, "Plugins", "VirtualProduction", "TextureShare", "Source", "TextureShare", "Private"))
17 Объявляет — bool bEnableExtraDebugLog = false;
18 Если bEnableExtraDebugLog
21   Вызывает PublicDefinitions.Add("TEXTURESHAREDISPLAYCLUSTER_DEBUGLOG=1")
24 Иначе
25   Вызывает PublicDefinitions.Add("TEXTURESHAREDISPLAYCLUSTER_DEBUGLOG=0")
29 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DisplayCluster", "DisplayClusterShaders", "DisplayClusterConfiguration", })
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RHI", "Renderer", "RenderCore", "TextureShare", "TextureShareCore", })
```

<a id="sym-2668"></a>

## TimedDataMonitor

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitor/TimedDataMonitor.Build.cs, строка 7 · method

```
TimedDataMonitor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "StageDataCore", "TimeManagement", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", })
```

<a id="sym-2669"></a>

## TimedDataMonitorEditor

Plugins/VirtualProduction/TimedDataMonitor/Source/TimedDataMonitorEditor/TimedDataMonitorEditor.build.cs, строка 7 · method

```
TimedDataMonitorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "ContentBrowser", "Core", "CoreUObject", "EditorFramework", "EditorWidgets", "Engine", "EditorStyle", "InputCore", "LiveLink", "LiveLinkInterface", "MessageLog", "Projects", "Settings", "Slate", "SlateCore", "TimedDataMonitor", "TimeManagement", "UnrealEd", "WorkspaceMenuStructure", })
```

<a id="sym-2670"></a>

## ViewportWidgetOverlay

Plugins/VirtualProduction/ViewportWidgetOverlay/Source/ViewportWidgetOverlay/ViewportWidgetOverlay.build.cs, строка 7 · method

```
ViewportWidgetOverlay(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UMG" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Projects", "Renderer", "RenderCore", "RHI", "Slate", "SlateCore" } )
34 Если Target.Type == TargetType.Editor
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LevelEditor", "UnrealEd", "ViewportInteraction" } )
```

<a id="sym-2671"></a>

## VCamExtensions

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensions/VCamExtensions.build.cs, строка 7 · method

```
VCamExtensions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "VCamCore", "CinematicCamera" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DecoupledOutputProvider", "Engine", "InputCore", "Projects", "Slate", "SlateCore", } )
```

<a id="sym-2672"></a>

## VCamExtensionsEditor

Plugins/VirtualProduction/VirtualCamera/Source/VCamExtensionsEditor/VCamExtensionsEditor.build.cs, строка 7 · method

```
VCamExtensionsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetTools", "CoreUObject", "Engine", "UnrealEd", "VCamCore", "VCamCoreEditor", "VCamExtensions" } )
```

<a id="sym-2673"></a>

## VirtualCamera

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCamera/VirtualCamera.Build.cs, строка 7 · method

```
VirtualCamera(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–66

```
9 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AugmentedReality", "CinematicCamera", "Core", "CoreUObject", "Engine", "InputCore", "LevelSequence", "LiveLinkInterface", "MovieScene", "RemoteSession", "TimeManagement", "UMG", "VCamCore", "VPUtilities", "AssetRegistry", } )
32 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MediaIOCore", "Slate", "AdvancedWidgets", "MovieSceneTracks", "AnimationCore", // FTransformFilter, FFilterOptionPerAxis - ClearVCamConstraintBakeTracks "Constraints", // UTickableParentConstraint, FConstraintAndActiveChannel } )
44 Если Target.bBuildEditor == true
46   Вызывает PublicDependencyModuleNames.AddRange(new string[] { "LevelSequenceEditor", "Sequencer", "SlateCore", "TakeRecorder" })
54   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ConcertTakeRecorder", "EditorFramework", "EditorScriptingUtilities", "LevelEditor", "TakesCore", "TakeRecorderSources", "UnrealEd", "VPUtilitiesEditor", })
```

<a id="sym-2674"></a>

## VirtualCameraEditor

Plugins/VirtualProduction/VirtualCamera/Source/VirtualCameraEditor/VirtualCameraEditor.Build.cs, строка 7 · method

```
VirtualCameraEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CinematicCamera", "EditorWidgets", "Engine", "PlacementMode", "Settings", "UnrealEd", "TakeRecorderSources", "VCamCore", "VirtualCamera", "VPUtilitiesEditor", } )
```

<a id="sym-2675"></a>

## DecoupledOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/DecoupledOutputProvider/DecoupledOutputProvider.build.cs, строка 11 · method

```
DecoupledOutputProvider(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–25

```
14 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "VCamCore" })
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine" })
```

<a id="sym-2676"></a>

## PixelStreamingVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/PixelStreamingVCam/PixelStreamingVCam.Build.cs, строка 11 · method

```
PixelStreamingVCam(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–56

```
13 Записывает в bRequiresPlatformSDK значение true
16 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "InputDevice", "MediaIOCore", "VCamCore", "PixelStreaming", "PixelStreamingServers" })
25 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ApplicationCore", "Core", "CoreUObject", "DecoupledOutputProvider", "DiscoveryBeaconReceiver", "Engine", "InputCore", "Json", "LiveLinkInterface", "Networking", "RHI", "PixelCapture", "PixelStreamingEditor", "Projects", "PixelStreamingInput", "SceneOutliner", "Slate", "SlateCore", "UMG", "ViewportWidgetOverlay" })
50 Если Target.bBuildEditor
52   Вызывает PrivateDependencyModuleNames.Add("LevelEditor")
53   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2677"></a>

## VCamBlueprintNodes

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamBlueprintNodes/VCamBlueprintNodes.build.cs, строка 7 · method

```
VCamBlueprintNodes(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "VCamCore", } )
```

<a id="sym-2678"></a>

## VCamCore

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/VCamCore.Build.cs, строка 7 · method

```
VCamCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–57

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CinematicCamera", "DeveloperSettings", "EnhancedInput", "RemoteSession", "LiveLinkInterface", "VPUtilities", "ViewportWidgetOverlay" })
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "UMG", "GameplayTags", "MediaIOCore", "InputCore", "RenderCore", "Slate", "SlateCore", "VPRoles", "VPSettings", "ViewportWidgetOverlay" })
41 Если Target.bBuildEditor
43   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Concert", "ConcertSyncClient", "EditorFramework", "InputEditor", "LevelEditor", "MultiUserClient", "Projects", "UnrealEd" } )
```

<a id="sym-2679"></a>

## VCamCoreEditor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/VCamCoreEditor.build.cs, строка 7 · method

```
VCamCoreEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "CinematicCamera", "CoreUObject", "ConcertSyncClient", "ConcertSyncCore", "Engine", "EngineAssetDefinitions", "EditorFramework", "EnhancedInput", "InputBlueprintNodes", "InputCore", "KismetCompiler", "LiveLinkInterface", "PropertyEditor", "Slate", "SlateCore", "ToolWidgets", "UMG", "UMGEditor", "UnrealEd", "VCamCore", "VPUtilities" } )
```

<a id="sym-2680"></a>

## VirtualScouting

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/VirtualScouting.Build.cs, строка 7 · method

```
VirtualScouting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CommonUI", "Core", "XRCreative", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "Engine", "EnhancedInput", "HeadMountedDisplay", "InputCore", "InteractiveToolsFramework", "LevelSequence", "RenderCore", // TODO: Kill this? Only for FlushRenderingCommands "Slate", "SlateCore", "TypedElementFramework", "TypedElementRuntime", "UMG", } )
40 Если Target.bBuildEditor
42   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ConcertSyncClient", "ConcertSyncCore", "InputEditor", "LevelEditor", "MultiUserClient", "UnrealEd", "VREditor", })
```

<a id="sym-2681"></a>

## VirtualScoutingEditor

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingEditor/VirtualScoutingEditor.Build.cs, строка 7 · method

```
VirtualScoutingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", } )
19 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "OpenXRHMD", "OpenXRInput", "UnrealEd", "VREditor", "VirtualScoutingOpenXR", "EnhancedInput", "HeadMountedDisplay", "InputCore", "InputEditor", "InteractiveToolsFramework", "LevelEditor", "RenderCore", "Slate", "SlateCore", "UMG", "VirtualScouting", "XRCreative", } )
```

<a id="sym-2682"></a>

## VirtualScoutingOpenXR

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/VirtualScoutingOpenXR.Build.cs, строка 7 · method

```
VirtualScoutingOpenXR(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "OpenXRHMD", } )
23 Если Target.bBuildEditor
25   Вызывает PublicDependencyModuleNames.Add("VREditor")
28 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { } )
```

<a id="sym-2683"></a>

## HttpBlueprint

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/HttpBlueprint.Build.cs, строка 7 · method

```
HttpBlueprint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HTTP", "Slate", "SlateCore", } )
```

<a id="sym-2684"></a>

## HttpBlueprintGraph

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/HttpBlueprintGraph.Build.cs, строка 7 · method

```
HttpBlueprintGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "BlueprintGraph", "Core", "CoreUObject", "Engine", "GraphEditor", "HttpBlueprint", "HTTP", "InputCore", "JsonBlueprintUtilities", "Kismet", "KismetCompiler", "KismetWidgets", "Slate", "SlateCore", "ToolMenus" } )
34 Если Target.bBuildEditor
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "EditorStyle", "Projects", "PropertyEditor", "UnrealEd", } )
```

<a id="sym-2685"></a>

## CsvMetrics

Plugins/WorldMetrics/Source/CsvMetrics/CsvMetrics.Build.cs, строка 8 · method

```
CsvMetrics(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–35

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
18 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "CoreUObject", "WorldMetricsCore", } )
27 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "Engine", } )
```

<a id="sym-2686"></a>

## WorldMetricsCore

Plugins/WorldMetrics/Source/WorldMetricsCore/WorldMetricsCore.Build.cs, строка 8 · method

```
WorldMetricsCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–34

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
18 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "CoreUObject", } )
26 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "Engine", } )
```

<a id="sym-2687"></a>

## WorldMetricsTest

Plugins/WorldMetrics/Source/WorldMetricsTest/WorldMetricsTest.Build.cs, строка 8 · method

```
WorldMetricsTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–35

```
10 Записывает в PCHUsage значение PCHUsageMode.UseExplicitOrSharedPCHs
18 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "CoreUObject", "WorldMetricsCore", } )
27 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "Core", "Engine", } )
```

<a id="sym-2688"></a>

## WorldStreamingInsights

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/WorldStreamingInsights.Build.cs, строка 7 · method

```
WorldStreamingInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", "TraceAnalysis", "TraceInsights", "TraceInsightsCore", "TraceServices" } )
```

<a id="sym-2689"></a>

## XGEController

Plugins/XGEController/Source/XGEController.Build.cs, строка 7 · method

```
XGEController(ReadOnlyTargetRules TargetRules)
```

Границы Ctags · строки 7–26

```
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", // all these below are only to get access to GShaderCompilingManager "Slate", "RHI", "RenderCore", "Engine", })
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DistributedBuildInterface", } )
```

<a id="sym-2690"></a>

## Shaders

Shaders/Shaders.Build.cs, строка 9 · method

```
Shaders(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–17

```
12 Записывает в Type значение ModuleType.External
13 Записывает в CppCompileWarningSettings.ModuleIncludePathWarningLevel значение WarningLevel.Off
15 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Public"))
16 Вызывает PublicIncludePaths.Add(Path.Combine(ModuleDirectory, "Shared"))
```

<a id="sym-2691"></a>

## AITestSuite

Source/Developer/AITestSuite/AITestSuite.Build.cs, строка 7 · method

```
AITestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GameplayTasks", "AIModule", } )
20 Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
22 Вызывает PublicDefinitions.Add("WITH_AITESTSUITE 1")
```

<a id="sym-2692"></a>

## AndroidDeviceDetection

Source/Developer/Android/AndroidDeviceDetection/AndroidDeviceDetection.Build.cs, строка 7 · method

```
AndroidDeviceDetection( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–54

```
9 Записывает в bRequiresPlatformSDK значение true
11 Записывает в BinariesSubFolder значение "Android"
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Json", "JsonUtilities", "PIEPreviewDeviceSpecification", "Zen" } )
24 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TcpMessaging", } )
31 Если Target.bCompileAgainstEngine
33   Вызывает PrivateDependencyModuleNames.Add("Engine")
36 Если Target.bBuildEditor
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "SlateCore", "Slate", } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "TcpMessaging" } )
```

<a id="sym-2693"></a>

## AndroidPlatformEditor

Source/Developer/Android/AndroidPlatformEditor/AndroidPlatformEditor.Build.cs, строка 7 · method

```
AndroidPlatformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
10 Записывает в BinariesSubFolder значение "Android"
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", "EditorWidgets", "DesktopWidgets", "PropertyEditor", "SharedSettingsWidgets", "SourceControl", "AndroidRuntimeSettings", "AndroidDeviceDetection", "DesktopPlatform", "RenderCore", "RHI", "MaterialShaderQualitySettings", "MainFrame", "AudioSettingsEditor", "ShaderPlatformConfigEditor", } )
37 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
```

<a id="sym-2694"></a>

## AndroidTargetPlatform

Source/Developer/Android/AndroidTargetPlatform/AndroidTargetPlatform.Build.cs, строка 7 · method

```
AndroidTargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
10 Записывает в BinariesSubFolder значение "Android"
11 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.Android)
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "AndroidDeviceDetection", "AudioPlatformConfiguration" } )
25 Если Target.bCompileAgainstEngine
27   Вызывает PrivateDependencyModuleNames.Add("Engine")
28   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
31 Вызывает PublicDefinitions.Add("WITH_OGGVORBIS=1")
```

<a id="sym-2695"></a>

## AndroidTargetPlatformControls

Source/Developer/Android/AndroidTargetPlatformControls/AndroidTargetPlatformControls.Build.cs, строка 7 · method

```
AndroidTargetPlatformControls(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
10 Записывает в BinariesSubFolder значение "Android"
11 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.Android)
15 Записывает в ShortName значение "AndTPCon"
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "AndroidDeviceDetection", "AudioPlatformConfiguration", "AndroidTargetPlatformSettings" } )
30 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AndroidTargetPlatformSettings" } )
37 Если Target.bCompileAgainstEngine
39   Вызывает PrivateDependencyModuleNames.Add("Engine")
40   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
43 Вызывает PublicDefinitions.Add("WITH_OGGVORBIS=1")
```

<a id="sym-2696"></a>

## AndroidTargetPlatformSettings

Source/Developer/Android/AndroidTargetPlatformSettings/AndroidTargetPlatformSettings.Build.cs, строка 7 · method

```
AndroidTargetPlatformSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
10 Записывает в BinariesSubFolder значение "Android"
13 Записывает в ShortName значение "AndTPSet"
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", } )
25 Если Target.bCompileAgainstEngine
27   Вызывает PrivateDependencyModuleNames.Add("Engine")
```

<a id="sym-2697"></a>

## StartMonitor

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarder.cs, строка 11 · method

```
StartMonitor(string ADBPath, uint? ADBServerPortOpt, uint ZenServerPort)
```

AST · строки 11–23

```
13 Вызывает Console.WriteLine("Forwarder start requested")
15 Записывает в TokenSource значение new CancellationTokenSource()
17 Записывает в ForwarderAsync значение new AndroidPortForwarderAsync()
20 Записывает в StartMonitorTask значение ForwarderAsync.StartMonitorAsync(ADBPath, ADBServerPortOpt, ZenServerPort, TokenSource.Token)
22 Вызывает Console.WriteLine($"Forwarder started")
```

<a id="sym-2698"></a>

## Dispose

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarder.cs, строка 25 · method

```
Dispose()
```

AST · строки 25–50

```
27 Вызывает Console.WriteLine($"Forwarder stop requested")
29 Вызывает TokenSource?.Cancel()
31 Защищённый блок — try
33   Вызывает StartMonitorTask?.Wait()
35   Обработчик исключения — catch (AggregateException exception)
38     Вызывает exception.Flatten().Handle(inner => inner is OperationCanceledException)
41 Вызывает StartMonitorTask?.Dispose()
42 Вызывает ForwarderAsync?.Dispose()
43 Вызывает TokenSource?.Dispose()
45 Записывает в TokenSource значение null
46 Записывает в ForwarderAsync значение null
47 Записывает в StartMonitorTask значение null
49 Вызывает Console.WriteLine($"Forwarder stopped")
```

<a id="sym-2699"></a>

## StartMonitorAsync

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarderAsync.cs, строка 16 · method

```
StartMonitorAsync(string ADBPath, uint? ADBServerPortOpt, uint ZenServerPort, CancellationToken CancellationToken)
```

AST · строки 16–68

```
18 Защищённый блок — try
20   Если string.IsNullOrEmpty(ADBPath)
22     Записывает в ADBPath значение Environment.ExpandEnvironmentVariables("%ANDROID_HOME%/platform-tools/adb" + (OperatingSystem.IsWindows() ? ".exe" : ""))
25   Объявляет — uint ResolvedADBServerPort = ADBServerPortOpt.GetValueOrDefault((uint)AdbClient.AdbServerPort);
26   Записывает в Client значение new AdbClient(new IPEndPoint(IPAddress.Loopback, (int)ResolvedADBServerPort))
29   Записывает в AdbServer.Instance значение new AdbServer(Client, Factories.AdbSocketFactory, Path => new DetachedAdbCommandLineClient(Path))
31   Операция — await AdbServer.Instance.StartServerAsync(ADBPath, false, CancellationToken)
33   Вызывает Console.WriteLine($"Forwarder server started at '{ADBPath}'")
35   Записывает в DeviceMonitor значение new DeviceMonitor(Client.CreateAdbSocket())
37   Обновляет DeviceMonitor.DeviceConnected операцией += с async (_, args) => { if (args.Device.State == DeviceState.Online) { await ForwardPortsToDeviceAsync(Client, args.Device, ZenServerPort, CancellationToken); } }
44   Обновляет DeviceMonitor.DeviceChanged операцией += с async (_, args) => { if (args.Device.State == DeviceState.Online) { await ForwardPortsToDeviceAsync(Client, args.Device, ZenServerPort, CancellationToken); } }
52   Операция — await DeviceMonitor.StartAsync(CancellationToken)
54   Вызывает Console.WriteLine($"Forwarder ready")
56   Обработчик исключения — catch (System.Net.Sockets.SocketException e)
58     Вызывает Console.WriteLine($"Forwarder failed to connect to adb due to '{e}'")
60   Обработчик исключения — catch (FileNotFoundException e)
62     Вызывает Console.WriteLine($"Forwarder failed to connect to adb due to '{e}'")
64   Обработчик исключения — catch (Exception e)
66     Вызывает Console.Error.WriteLine($"Forwarder failed to start due to '{e}'")
```

<a id="sym-2700"></a>

## Dispose

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarderAsync.cs, строка 70 · method

```
Dispose()
```

AST · строки 70–85

```
72 Защищённый блок — try
74   Вызывает DeviceMonitor?.Dispose()
76   Обработчик исключения — catch (Exception e)
78     Вызывает Console.Error.WriteLine($"Forwarder failed to dispose due to '{e}'")
80 finally
82   Записывает в DeviceMonitor значение null
83   Записывает в Client значение null
```

<a id="sym-2701"></a>

## ForwardPortsToDeviceAsync

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarderAsync.cs, строка 87 · method

```
ForwardPortsToDeviceAsync(IAdbClient Client, DeviceData Device, uint Port, CancellationToken CancellationToken)
```

AST · строки 87–107

```
89 Защищённый блок — try
91   Если await DoesDeviceNeedsZenStreamingAsync(Client, Device, CancellationToken)
93     Объявляет — string Forward = $"tcp:{Port}";
94     Операция — await Client.CreateReverseForwardAsync(Device, Forward, Forward, true, CancellationToken)
96     Вызывает Console.WriteLine($"Android device '{Device.Serial}' '{Forward}' reverse forwarded.")
99   Иначе
100     Вызывает Console.WriteLine($"Android device '{Device.Serial}' has no zen enabled apps installed, skipping.")
103   Обработчик исключения — catch (Exception e)
105     Вызывает Console.Error.WriteLine($"Forwarder failed to forward ports due to '{e}'")
```

<a id="sym-2702"></a>

## DoesDeviceNeedsZenStreamingAsync

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarderAsync.cs, строка 109 · method

```
DoesDeviceNeedsZenStreamingAsync(IAdbClient Client, DeviceData Device, CancellationToken CancellationToken)
```

AST · строки 109–134

```
113 Объявляет — const string TokenActivity = "com.epicgames.unreal.Zen.StreamingEnabled";
115 Объявляет — const string Cmd = $"pm query-activities --brief -a {TokenActivity}";
117 Объявляет — bool bAnyActivities = false;
119 Операция — await Client.ExecuteShellCommandAsync(Device, Cmd, output => { // Output will contain "No activities found" or "%number% activities found:". // The strings are hardcoded in frameworks/base/services/core/java/com/android/server/pm/PackageManagerShellCommand.java, see // https://cs.android.com/android/platform/superproject/+/android15-qpr2-release:frameworks/base/services/core/java/com/android/server/pm/PackageManagerShellCommand.java;l=1442-1445 if (output.Contains("activities found")) { bAnyActivities = !output.Contains("No activities found"); return false; } return true; }, CancellationToken)
133 Возвращает bAnyActivities
```

<a id="sym-2703"></a>

## DetachedAdbCommandLineClient

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarderAsync.cs, строка 140 · method

```
DetachedAdbCommandLineClient(string AdbPath)
```

Границы Ctags · строки 140–207

```
142 Вложенное определение — private bool ShouldRunAsDetached(string Filename, string Command, ICollection<string>? ErrorOutput, ICollection<string>? StandardOutput)
149 Вложенное определение — protected override int RunProcess(string Filename, string Command, ICollection<string>? ErrorOutput, ICollection<string>? StandardOutput, int Timeout)
174 Вложенное определение — protected override async Task<int> RunProcessAsync(string Filename, string Command, ICollection<string>? ErrorOutput, ICollection<string>? StandardOutput, CancellationToken CancellationToken = default)
```

<a id="sym-2704"></a>

## forwarder.StartMonitor

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarderCLI.cs, строка 23 · method

```
forwarder.StartMonitor(string.Empty, null, 8558)
```

Вхождение вызова · строки 23–23

```
23 В содержащем коде вызывается forwarder.StartMonitor(string.Empty, null, 8558). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2705"></a>

## exitEvent.WaitOne

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/AndroidPortForwarderCLI.cs, строка 25 · method

```
exitEvent.WaitOne()
```

Вхождение вызова · строки 25–25

```
25 В содержащем коде вызывается exitEvent.WaitOne(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2706"></a>

## OutputDelegate

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 14 · method

```
OutputDelegate(LogLevel Level, string Line)
```

Явное объявление · строки 14–14

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-2707"></a>

## ConsoleRedirector

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 19 · method

```
ConsoleRedirector(OutputDelegate Delegate)
```

Границы Ctags · строки 19–28

```
21 Записывает в OriginalOut значение Console.Out
22 Записывает в OriginalError значение Console.Error
24 Вызывает Console.SetOut(new DelegateWriter(Delegate, LogLevel.Info))
25 Вызывает Console.SetError(new DelegateWriter(Delegate, LogLevel.Error))
27 Обновляет AppDomain.CurrentDomain.UnhandledException операцией += с OnCurrentDomainOnUnhandledException
```

<a id="sym-2708"></a>

## Dispose

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 30 · method

```
Dispose()
```

AST · строки 30–36

```
32 Обновляет AppDomain.CurrentDomain.UnhandledException операцией -= с OnCurrentDomainOnUnhandledException
34 Вызывает Console.SetOut(OriginalOut)
35 Вызывает Console.SetError(OriginalError)
```

<a id="sym-2709"></a>

## OnCurrentDomainOnUnhandledException

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 38 · method

```
OnCurrentDomainOnUnhandledException(object _, UnhandledExceptionEventArgs args)
```

AST · строки 38–42

```
40 Вызывает Console.Error.WriteLine($"Unhandled exception: {args.ExceptionObject}")
41 Вызывает Console.Error.Flush()
```

<a id="sym-2710"></a>

## DelegateWriter

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 49 · method

```
DelegateWriter(OutputDelegate InDelegate, LogLevel InLogLevel)
```

Границы Ctags · строки 49–53

```
51 Записывает в LogLevel значение InLogLevel
52 Записывает в Delegate значение InDelegate
```

<a id="sym-2711"></a>

## Flush

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 55 · method

```
Flush()
```

AST · строки 55–65

```
57 Объявляет — using var Reader = new StringReader(ToString());
58 Вызывает GetStringBuilder().Clear()
60 Объявляет — string? Line;
61 Цикл с условием — while ((Line = Reader.ReadLine()) != null)
63   Вызывает Delegate(LogLevel, Line)
```

<a id="sym-2712"></a>

## FlushLine

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 67 · method

```
FlushLine()
```

AST · строки 67–71

```
69 Вызывает Delegate(LogLevel, ToString())
70 Вызывает GetStringBuilder().Clear()
```

<a id="sym-2713"></a>

## Write

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 73 · method

```
Write(char[] buffer, int index, int count)
```

AST · строки 73–83

```
75 Если buffer == CoreNewLine && index == 0 && count == CoreNewLine.Length
77   Вызывает FlushLine()
80 Иначе
81   Вызывает base.Write(buffer, index, count)
```

<a id="sym-2714"></a>

## Write

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ConsoleRedirector.cs, строка 85 · method

```
Write(string? value)
```

AST · строки 85–95

```
87 Если value == NewLine
89   Вызывает FlushLine()
92 Иначе
93   Вызывает base.Write(value)
```

<a id="sym-2715"></a>

## StartAndroidPortForwarder

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ZenServerAdapter.cs, строка 13 · method

```
StartAndroidPortForwarder(delegate*<void*, int, char*, void> LogCallback, void* UsrPtr, IntPtr ADBPathPtr, uint* ADBServerPortOptPtr, uint ZenServerPort)
```

AST · строки 13–36

```
15 Вызывает ConsoleRedirector?.Dispose()
16 Записывает в ConsoleRedirector значение new ConsoleRedirector((Level, Line) => { IntPtr LinePtr = Marshal.StringToHGlobalAnsi(Line); try { LogCallback(UsrPtr, LogLevelToInt(Level), (char*)LinePtr); } finally { Marshal.FreeHGlobal(LinePtr); } })
29 Объявляет — string ADBPath = ADBPathPtr != IntPtr.Zero ? (Marshal.PtrToStringAnsi(ADBPathPtr) ?? string.Empty) : string.Empty;
30 Объявляет — uint? ADBServerPortOpt = ADBServerPortOptPtr != null ? *ADBServerPortOptPtr : null;
32 Вызывает AndroidPortForwarder?.Dispose()
33 Записывает в AndroidPortForwarder значение new AndroidPortForwarder()
35 Вызывает AndroidPortForwarder.StartMonitor(ADBPath, ADBServerPortOpt, ZenServerPort)
```

<a id="sym-2716"></a>

## StopAndroidPortForwarder

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ZenServerAdapter.cs, строка 39 · method

```
StopAndroidPortForwarder()
```

AST · строки 39–46

```
41 Вызывает AndroidPortForwarder?.Dispose()
42 Записывает в AndroidPortForwarder значение null
44 Вызывает ConsoleRedirector?.Dispose()
45 Записывает в ConsoleRedirector значение null
```

<a id="sym-2717"></a>

## LogLevelToInt

Source/Developer/Android/AndroidZenServerPlugin/AndroidPortForwarder/ZenServerAdapter.cs, строка 48 · method

```
LogLevelToInt(ConsoleRedirector.LogLevel Level)
```

AST · строки 48–56

```
50 Возвращает Level switch { ConsoleRedirector.LogLevel.Info => 0, ConsoleRedirector.LogLevel.Error => 1, _ => 0 }
```

<a id="sym-2718"></a>

## AnimationDataController

Source/Developer/AnimationDataController/AnimationDataController.build.cs, строка 7 · method

```
AnimationDataController(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "MovieScene" } )
25 Если Target.bCompileAgainstEditor
27   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "CurveEditor" } )
```

<a id="sym-2719"></a>

## AnimationWidgets

Source/Developer/AnimationWidgets/AnimationWidgets.Build.cs, строка 7 · method

```
AnimationWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "SlateCore", "InputCore", "ToolWidgets", "AnimationCore", } )
23 Если Target.Type == TargetType.Editor || Target.Type == TargetType.Program
25   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "CoreUObject", "UnrealEd", "GraphEditor", "PropertyEditor" } )
```

<a id="sym-2720"></a>

## MetalShaderFormat

Source/Developer/Apple/MetalShaderFormat/MetalShaderFormat.Build.cs, строка 8 · method

```
MetalShaderFormat(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–47

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
13 Вызывает PublicIncludePathModuleNames.Add("MetalRHI")
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "ShaderCompilerCommon", "HlslParser", "ShaderPreprocessor", "FileUtilities", "RHI", "Shaders" } )
28 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Win64
30   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SPIRVReflect")
31   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MetalShaderConverter")
33   Если Target.Platform == UnrealTargetPlatform.Mac
35     Объявляет — string SCBinariesDir = Path.Combine(Target.UEThirdPartyBinariesDirectory, "ShaderConductor", "Mac");
36     Вызывает PublicAdditionalLibraries.Add(SCBinariesDir + "/libdxcompiler.dylib")
37     Вызывает RuntimeDependencies.Add(SCBinariesDir + "/libdxcompiler.dylib")
39   Иначе
39     Если Target.Platform == UnrealTargetPlatform.Win64
41       Объявляет — string ArchDir = (Target.Architecture == UnrealArch.Arm64) ? "WinArm64" : "Win64";
42       Вызывает RuntimeDependencies.Add(Path.Combine(Target.UEThirdPartyBinariesDirectory, "ShaderConductor", ArchDir, "dxcompiler.dll"))
45   Вызывает PublicSystemIncludePaths.Add(Path.Combine(Target.UEThirdPartySourceDirectory, "ShaderConductor", "ShaderConductor", "External", "DirectXShaderCompiler", "include"))
```

<a id="sym-2721"></a>

## AssetTools

Source/Developer/AssetTools/AssetTools.Build.cs, строка 7 · method

```
AssetTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–106

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "EditorFramework", "UnrealEd", } )
19 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AssetDefinition", "Merge", "UnrealEd", } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Engine", "InputCore", "ApplicationCore", "Slate", "SourceControl", "PropertyEditor", "Kismet", "Landscape", "Foliage", "Projects", "RHI", "MaterialEditor", "ToolMenus", "ToolWidgets", "PhysicsCore", "DeveloperSettings", "ClassViewer", "EngineSettings", "InterchangeCore", "InterchangeEngine", "PhysicsUtilities", "AssetRegistry" } )
55 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Analytics", "ContentBrowser", "CollectionManager", "DesktopPlatform", "EditorWidgets", "MainFrame", "MessageLog", "PackagesDialog", "Persona", "AnimationEditor", "VirtualTexturingEditor" } )
71 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "ContentBrowser", "CollectionManager", "CurveTableEditor", "DataTableEditor", "DesktopPlatform", "EditorWidgets", "GameProjectGeneration", "ActorPickerMode", "MainFrame", "MessageLog", "PackagesDialog", "Persona", "FontEditor", "AudioEditor", "SkeletonEditor", "SkeletalMeshEditor", "AnimationEditor", "AnimationBlueprintEditor", "AnimationModifiers", "VirtualTexturingEditor" } )
96 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "UnrealEd", "Landscape", "Kismet", "MaterialEditor", } )
105 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2722"></a>

## AudioFormatADPCM

Source/Developer/AudioFormatADPCM/AudioFormatADPCM.Build.cs, строка 7 · method

```
AudioFormatADPCM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–17

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
10 Вызывает PrivateDependencyModuleNames.Add("AdpcmAudioDecoder")
11 Вызывает PrivateDependencyModuleNames.Add("Core")
12 Если Target.bCompileAgainstEngine
14   Вызывает PrivateDependencyModuleNames.Add("Engine")
```

<a id="sym-2723"></a>

## AudioFormatBink

Source/Developer/AudioFormatBink/AudioFormatBink.Build.cs, строка 8 · method

```
AudioFormatBink(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine" } )
17 Объявляет — string SdkDir = Path.Combine(ModuleDirectory, "..", "..", "Runtime", "BinkAudioDecoder", "SDK", "BinkAudio");
19 Объявляет — string LibName = null;
20 Если Target.Platform == UnrealTargetPlatform.Win64
22   Записывает в LibName значение (Target.Architecture == UnrealArch.Arm64) ? "binka_ue_encode_winarm64_static.lib" : "binka_ue_encode_win64_static.lib"
24 Если Target.Platform == UnrealTargetPlatform.Linux
26   Записывает в LibName значение "libbinka_ue_encode_lnx64_static.a"
28 Если Target.Platform == UnrealTargetPlatform.Mac
30   Записывает в LibName значение "libbinka_ue_encode_osx_static.a"
33 Вызывает PublicSystemIncludePaths.Add(Path.Combine(SdkDir, "Include"))
34 Если LibName != null
36   Вызывает PublicAdditionalLibraries.Add(Path.Combine(SdkDir, "Lib", LibName))
```

<a id="sym-2724"></a>

## AudioFormatOgg

Source/Developer/AudioFormatOgg/AudioFormatOgg.Build.cs, строка 14 · method

```
AudioFormatOgg(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–34

```
16 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "VorbisAudioDecoder" } )
26 Если bWithOggVorbis
28   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile" )
```

<a id="sym-2725"></a>

## AudioFormatOpus

Source/Developer/AudioFormatOpus/AudioFormatOpus.Build.cs, строка 14 · method

```
AudioFormatOpus(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 14–35

```
16 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "VorbisAudioDecoder", // for VorbisChannelInfo "OpusAudioDecoder" } )
27 Если bWithLibOpus
29   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libOpus" )
34 Вызывает PublicDefinitions.Add("WITH_OGGVORBIS=1")
```

<a id="sym-2726"></a>

## GetRadAudioPlatformString

Source/Developer/AudioFormatRad/AudioFormatRad.Build.cs, строка 9 · method

```
GetRadAudioPlatformString(ReadOnlyTargetRules Target, out bool bIsWindowsLib)
```

AST · строки 9–54

```
11 Записывает в bIsWindowsLib значение false
12 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
14   Записывает в bIsWindowsLib значение true
15   Если Target.Architecture == UnrealArch.Arm64
17     Возвращает new string[] { "winarm64" }
19   Если Target.Architecture == UnrealArch.X64
21     Возвращает new string[] { "win64" }
23   Если Target.Architecture == UnrealArch.Arm64ec
25     Возвращает new string[] { "win64" }
27   Вызывает System.Console.WriteLine("Unknown windows architecture ({0} in AudioFormatRad.Build.cs", Target.Architecture)
28   Возвращает null
30 Если Target.Platform == UnrealTargetPlatform.Linux
32   Если Target.Architecture == UnrealArch.Arm64
34     Возвращает new string[] { "linuxarm64" }
36   Если Target.Architecture == UnrealArch.X64
38     Возвращает new string[] { "linux64" }
41   Вызывает System.Console.WriteLine("Unknown linux architecture ({0} in AudioFormatRad.Build.cs", Target.Architecture)
42   Возвращает null
44 Если Target.Platform == UnrealTargetPlatform.LinuxArm64
46   Возвращает new string[] { "linuxarm64" }
48 Если Target.Platform == UnrealTargetPlatform.Mac
50   Возвращает new string[] { "osx" }
53 Возвращает null
```

<a id="sym-2727"></a>

## AudioFormatRad

Source/Developer/AudioFormatRad/AudioFormatRad.Build.cs, строка 57 · method

```
AudioFormatRad(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 57–91

```
59 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine" } )
66 Вызывает PublicSystemIncludePaths.Add(Path.Combine(ModuleDirectory, "..", "..", "Runtime", "RadAudioCodec", "SDK", "Include"))
68 Вызывает PublicDefinitions.Add("RADA_WRAP=UERA")
70 Объявляет — bool bIsWindowsLib = false;
71 Объявляет — string[] ArchitectureStrings = GetRadAudioPlatformString(Target, out bIsWindowsLib);
72 Если ArchitectureStrings is not null
74   Объявляет — string BasePath = Path.Combine(ModuleDirectory, "..", "..", "Runtime", "RadAudioCodec", "SDK", "Lib");
75   Перебор — foreach (string Architecture in ArchitectureStrings)
79     Если bIsWindowsLib
81       Вызывает PublicAdditionalLibraries.Add(Path.Combine(BasePath, "radaudio_decoder_" + Architecture + ".lib"))
82       Вызывает PublicAdditionalLibraries.Add(Path.Combine(BasePath, "radaudio_encoder_" + Architecture + ".lib"))
85     Иначе
86       Вызывает PublicAdditionalLibraries.Add(Path.Combine(BasePath, "libradaudio_decoder_" + Architecture + ".a"))
87       Вызывает PublicAdditionalLibraries.Add(Path.Combine(BasePath, "libradaudio_encoder_" + Architecture + ".a"))
```

<a id="sym-2728"></a>

## AudioSettingsEditor

Source/Developer/AudioSettingsEditor/AudioSettingsEditor.Build.cs, строка 7 · method

```
AudioSettingsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "Engine", "Slate", "SlateCore", "PropertyEditor", "UnrealEd", "CoreUObject" } )
23 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Engine", } )
```

<a id="sym-2729"></a>

## AutomationController

Source/Developer/AutomationController/AutomationController.Build.cs, строка 7 · method

```
AutomationController(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–55

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AutomationTest", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "AutomationMessages", "Json", "JsonUtilities", "ScreenShotComparisonTools", "HTTP", "AssetRegistry" } )
31 Если Target.bBuildEditor
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "MessageLog", "UnrealEdMessages", "UnrealEd", "Engine", // Needed for UWorld/GWorld to find current level } )
44 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessagingCommon" } )
51 Если Target.bCompileAgainstEngine && Target.Configuration != UnrealTargetConfiguration.Shipping
53   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-2730"></a>

## AutomationDriver

Source/Developer/AutomationDriver/AutomationDriver.Build.cs, строка 7 · method

```
AutomationDriver(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "InputCore", "Json", "Slate", "SlateCore", } )
```

<a id="sym-2731"></a>

## AutomationWindow

Source/Developer/AutomationWindow/AutomationWindow.Build.cs, строка 7 · method

```
AutomationWindow(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–50

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "AutomationController", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "InputCore", "ApplicationCore", "Slate", "SlateCore", "ToolWidgets", "CoreUObject", "Json", "JsonUtilities", "SourceControl", "AutomationTest" } )
33 Если Target.bBuildEditor
35   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "Kismet", "Engine", // Needed for UWorld/GWorld to find current level } )
45 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SessionServices", } )
```

<a id="sym-2732"></a>

## BSPUtils

Source/Developer/BSPUtils/BSPUtils.Build.cs, строка 7 · method

```
BSPUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { } )
```

<a id="sym-2733"></a>

## BlankModule

Source/Developer/BlankModule/BlankModule.Build.cs, строка 7 · method

```
BlankModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
15 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
21 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", // ... add other public dependencies that you statically link with here ... } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... } )
36 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2734"></a>

## CQTest

Source/Developer/CQTest/CQTest.Build.cs, строка 7 · method

```
CQTest(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
10 Вызывает PublicDependencyModuleNames.Add("DeveloperSettings")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "NetCore", "Slate" } )
22 Если Target.bBuildEditor
24   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EngineSettings", "LevelEditor", "UnrealEd" })
32 Вызывает SetupIrisSupport(Target)
```

<a id="sym-2735"></a>

## CSVUtils

Source/Developer/CSVUtils/CSVUtils.build.cs, строка 8 · method

```
CSVUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–18

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
```

<a id="sym-2736"></a>

## ChaosTestHarness

Source/Developer/ChaosTestHarness/ChaosTestHarness.Build.cs, строка 7 · method

```
ChaosTestHarness(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Catch2" })
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "LowLevelTestsRunner", })
21 Вызывает SetupModulePhysicsSupport(Target)
23 Записывает в bWarningsAsErrors значение true
```

<a id="sym-2737"></a>

## ChaosTestHarnessTarget

Source/Developer/ChaosTestHarness/ChaosTestHarness.Target.cs, строка 8 · method

```
ChaosTestHarnessTarget(TargetInfo Target)
```

Границы Ctags · строки 8–21

```
10 Записывает в bCompileAgainstEngine значение true
11 Записывает в bCompileAgainstCoreUObject значение true
12 Записывает в bCompileAgainstApplicationCore значение true
13 Записывает в bMockEngineDefaults значение true
14 Записывает в bUsePlatformFileStub значение true
16 Записывает в bWithLowLevelTestsOverride значение true
18 Вызывает GlobalDefinitions.Add("CATCH_CONFIG_ENABLE_BENCHMARKING=1")
20 Записывает в bWarningsAsErrors значение true
```

<a id="sym-2738"></a>

## CollectionManager

Source/Developer/CollectionManager/CollectionManager.Build.cs, строка 7 · method

```
CollectionManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DirectoryWatcher", "Analytics", "SourceControl", "DeveloperSettings" } )
```

<a id="sym-2739"></a>

## CollisionAnalyzer

Source/Developer/CollisionAnalyzer/CollisionAnalyzer.Build.cs, строка 7 · method

```
CollisionAnalyzer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DesktopPlatform", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", "Engine", "WorkspaceMenuStructure", } )
28 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "DesktopPlatform", "MainFrame", } )
```

<a id="sym-2740"></a>

## CookMetadata

Source/Developer/CookMetadata/CookMetadata.Build.cs, строка 7 · method

```
CookMetadata(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–14

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
```

<a id="sym-2741"></a>

## CookOnTheFlyNetServer

Source/Developer/CookOnTheFlyNetServer/CookOnTheFlyNetServer.Build.cs, строка 7 · method

```
CookOnTheFlyNetServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "TargetPlatform" })
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Sockets", "Networking", "CookOnTheFly" } )
```

<a id="sym-2742"></a>

## CookedEditor

Source/Developer/CookedEditor/CookedEditor.Build.cs, строка 7 · method

```
CookedEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Записывает в bRequiresPlatformSDK значение true
11 Если !Target.bCompileAgainstEngine
13   Выбрасывает исключение — throw new BuildException("CookedEditor module is meant for cooking only operations, and currently requires Engine to be enabled. This module is being included in a non-Engine-enabled target.");
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "AssetRegistry", "NetCore", "CoreOnline", "CoreUObject", "Projects", "Engine", })
27 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "TargetPlatform", })
32 Если IsPlatformAvailable(UnrealTargetPlatform.Win64, bIgnoreSDKCheck: true)
34   Вызывает PublicDefinitions.Add("COOKEDEDITOR_WITH_WINDOWSTARGETPLATFORM=1")
35   Вызывает PublicIncludePathModuleNames.Add("WindowsTargetPlatformSettings")
36   Вызывает PublicIncludePathModuleNames.Add("WindowsTargetPlatformControls")
39 Иначе
40   Вызывает PublicDefinitions.Add("COOKEDEDITOR_WITH_WINDOWSTARGETPLATFORM=0")
43 Если IsPlatformAvailable(UnrealTargetPlatform.Linux, bIgnoreSDKCheck: true)
45   Вызывает PublicDefinitions.Add("COOKEDEDITOR_WITH_LINUXTARGETPLATFORM=1")
46   Вызывает PublicIncludePathModuleNames.Add("LinuxTargetPlatformSettings")
47   Вызывает PublicIncludePathModuleNames.Add("LinuxTargetPlatformControls")
50 Иначе
51   Вызывает PublicDefinitions.Add("COOKEDEDITOR_WITH_LINUXTARGETPLATFORM=0")
54 Если IsPlatformAvailable(UnrealTargetPlatform.Mac)
56   Вызывает PublicDefinitions.Add("COOKEDEDITOR_WITH_MACTARGETPLATFORM=1")
57   Вызывает PublicIncludePathModuleNames.Add("MacTargetPlatformSettings")
58   Вызывает PublicIncludePathModuleNames.Add("MacTargetPlatformControls")
61 Иначе
62   Вызывает PublicDefinitions.Add("COOKEDEDITOR_WITH_MACTARGETPLATFORM=0")
```

<a id="sym-2743"></a>

## CrashDebugHelper

Source/Developer/CrashDebugHelper/CrashDebugHelper.Build.cs, строка 7 · method

```
CrashDebugHelper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–53

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateIncludePaths.AddRange( new string[] { "Developer/CrashDebugHelper/Private/", "Developer/CrashDebugHelper/Private/Linux", "Developer/CrashDebugHelper/Private/Mac", "Developer/CrashDebugHelper/Private/Windows", "Developer/CrashDebugHelper/Private/IOS", } )
21 Если Target.Type != TargetType.Game && Target.Type != TargetType.Client
23   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
30 Иначе
31   Записывает в IsRedistributableOverride значение true
32   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
39 Если Target.Platform == UnrealTargetPlatform.Win64 && Target.WindowsPlatform.bUseBundledDbgHelp
41   Выбрасывает исключение — throw new System.Exception("CrashDebugHelper uses DBGENG.DLL at runtime, which depends on a matching version of DBGHELP.DLL but cannot be redistributed. Please set WindowsPlatform.bUseBundledDbgHelp = false for this target.");
45 Вызывает PrivateIncludePathModuleNames.Add("PLCrashReporter")
46 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.IOS
48   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, new string[] { "PLCrashReporter" })
```

<a id="sym-2744"></a>

## DatasmithExporter

Source/Developer/Datasmith/DatasmithExporter/DatasmithExporter.Build.cs, строка 8 · method

```
DatasmithExporter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DatasmithCore", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "DirectLink", "FreeImage", "MeshDescription", "MessagingCommon", "Projects", "RawMesh", "StaticMeshDescription", "Slate", "InputCore", "SlateCore", "StandaloneRenderer", } )
38 Вызывает PrivateIncludePathModuleNames.Add("Launch")
```

<a id="sym-2745"></a>

## DatasmithExporterUI

Source/Developer/Datasmith/DatasmithExporterUI/DatasmithExporterUI.Build.cs, строка 10 · method

```
DatasmithExporterUI(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–26

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DatasmithCore", "DatasmithExporter", "DesktopPlatform", "DirectLink", "InputCore", "Slate", "SlateCore", })
```

<a id="sym-2746"></a>

## DatasmithFacade

Source/Developer/Datasmith/DatasmithFacade/DatasmithFacade.Build.cs, строка 10 · method

```
DatasmithFacade(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–29

```
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "DatasmithCore", "DirectLink", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DatasmithExporter", "Imath", } )
```

<a id="sym-2747"></a>

## DerivedDataCache

Source/Developer/DerivedDataCache/DerivedDataCache.Build.cs, строка 9 · method

```
DerivedDataCache(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–32

```
11 Вызывает PrivateDependencyModuleNames.Add("Core")
12 Вызывает PrivateDependencyModuleNames.Add("DevHttp")
13 Вызывает PrivateDependencyModuleNames.Add("Zen")
23 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "SSL", "Json", "Zen" })
24 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "DesktopPlatform", "Analytics" })
25 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libcurl")
26 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
29 Вызывает PrivateDefinitions.Add($"WITH_S3_DDC_BACKEND={(Target.Platform == UnrealTargetPlatform.Win64 ? 1 : 0)}")
31 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2748"></a>

## DesktopPlatform

Source/Developer/DesktopPlatform/DesktopPlatform.Build.cs, строка 7 · method

```
DesktopPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", "SlateFontDialog", "SlateFileDialogs", "LauncherPlatform" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ApplicationCore", "Json" } )
28 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
30   Если Target.Type == TargetType.Editor
32     Вызывает DynamicallyLoadedModuleNames.Add("SlateFontDialog")
35   Если Target.bCompileAgainstCoreUObject && Target.bUsesSlate
37     Вызывает DynamicallyLoadedModuleNames.Add("SlateFileDialogs")
40   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SDL3")
43 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2749"></a>

## DesktopWidgets

Source/Developer/DesktopWidgets/DesktopWidgets.Build.cs, строка 7 · method

```
DesktopWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "InputCore", } )
```

<a id="sym-2750"></a>

## DevHttp

Source/Developer/DevHttp/DevHttp.Build.cs, строка 9 · method

```
DevHttp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–24

```
11 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "SSL", "HTTP" })
13 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.WindowsPlatform.bUseXCurl
15   Вызывает PublicDependencyModuleNames.Add("XCurl")
18 Иначе
19   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libcurl")
21 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
23 Вызывает PrivateDefinitions.Add("WITH_CURL=1")
```

<a id="sym-2751"></a>

## DeveloperToolSettings

Source/Developer/DeveloperToolSettings/DeveloperToolSettings.Build.cs, строка 8 · method

```
DeveloperToolSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–15

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.Add("Projects")
12 Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
13 Вызывает PrivateDependencyModuleNames.Add("DeveloperSettings")
14 Вызывает PrivateDependencyModuleNames.Add("DesktopPlatform")
```

<a id="sym-2752"></a>

## DeviceManager

Source/Developer/DeviceManager/DeviceManager.Build.cs, строка 7 · method

```
DeviceManager(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TargetDeviceServices", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", "TargetPlatform", "DesktopPlatform", "WorkspaceMenuStructure", } )
```

<a id="sym-2753"></a>

## DirectoryWatcher

Source/Developer/DirectoryWatcher/DirectoryWatcher.Build.cs, строка 7 · method

```
DirectoryWatcher(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–13

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateDependencyModuleNames.Add("Core")
12 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2754"></a>

## DistributedBuildInterface

Source/Developer/DistributedBuildInterface/DistributedBuildInterface.build.cs, строка 7 · method

```
DistributedBuildInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–11

```
9 Записывает в Type значение ModuleType.External
10 Вызывает PublicSystemIncludePaths.Add(System.IO.Path.Combine(ModuleDirectory, "Public"))
```

<a id="sym-2755"></a>

## DrawPrimitiveDebugger

Source/Developer/DrawPrimitiveDebugger/DrawPrimitiveDebugger.Build.cs, строка 7 · method

```
DrawPrimitiveDebugger(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "Renderer", "InputCore", "SlateCore", "Slate", "DeveloperSettings", "RHI", })
27 Вызывает PrivateIncludePathModuleNames.Add("Settings")
30 Если Target.bBuildDeveloperTools || (Target.Configuration != UnrealTargetConfiguration.Shipping)
32   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-2756"></a>

## EditorAnalyticsSession

Source/Developer/EditorAnalyticsSession/EditorAnalyticsSession.Build.cs, строка 7 · method

```
EditorAnalyticsSession( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–15

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
```

<a id="sym-2757"></a>

## ExternalImagePicker

Source/Developer/ExternalImagePicker/ExternalImagePicker.Build.cs, строка 7 · method

```
ExternalImagePicker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "SlateCore", "DesktopPlatform", "ImageCore", "ImageWrapper", "PropertyEditor", // for 'reset to default' } )
```

<a id="sym-2758"></a>

## FileUtilities

Source/Developer/FileUtilities/FileUtilities.Build.cs, строка 7 · method

```
FileUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–15

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core" })
11 Если Target.bBuildEditor
13   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "libzip" })
```

<a id="sym-2759"></a>

## FunctionalTesting

Source/Developer/FunctionalTesting/FunctionalTesting.Build.cs, строка 7 · method

```
FunctionalTesting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–54

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "Slate", "SlateCore", "MessageLog", "NavigationSystem", "AIModule", "RenderCore", "AssetRegistry", "RHI", "UMG", "AutomationController", "ImageWrapper", } )
29 Если Target.bBuildEditor == true
31   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SourceControl", "EditorFramework", "UnrealEd", "LevelEditor", "SessionFrontend" } )
42   Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "UnrealEd", } )
50 Если Target.Configuration != UnrealTargetConfiguration.Shipping
52   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-2760"></a>

## GeometryProcessingInterfaces

Source/Developer/GeometryProcessingInterfaces/GeometryProcessingInterfaces.Build.cs, строка 8 · method

```
GeometryProcessingInterfaces(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–14

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
12 Вызывает PrivateDependencyModuleNames.Add("Engine")
13 Вызывает PrivateDependencyModuleNames.Add("GeometryCore")
```

<a id="sym-2761"></a>

## GraphColor

Source/Developer/GraphColor/GraphColor.Build.cs, строка 7 · method

```
GraphColor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–10

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core" })
```

<a id="sym-2762"></a>

## HierarchicalLODUtilities

Source/Developer/HierarchicalLODUtilities/HierarchicalLODUtilities.Build.cs, строка 6 · method

```
HierarchicalLODUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–46

```
8 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BSPUtils", "EditorFramework", "Engine", "MaterialUtilities", "MeshDescription", "StaticMeshDescription", "UnrealEd", "Projects", } )
30 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GeometryProcessingInterfaces" } )
37 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MeshUtilities", "MeshMergeUtilities", "MeshReductionInterface", "GeometryProcessingInterfaces" } )
```

<a id="sym-2763"></a>

## HlslParser

Source/Developer/HlslParser/HlslParser.Build.cs, строка 8 · method

```
HlslParser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–15

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
```

<a id="sym-2764"></a>

## Horde

Source/Developer/Horde/Horde.Build.cs, строка 8 · method

```
Horde(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–15

```
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "HTTP", "Json" })
12 Вызывает PrivateIncludePathModuleNames.Add("DesktopPlatform")
```

<a id="sym-2765"></a>

## HotReload

Source/Developer/HotReload/HotReload.Build.cs, строка 6 · method

```
HotReload(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–41

```
8 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "DirectoryWatcher", "DesktopPlatform", "Projects" } )
26 Если Target.bCompileAgainstEngine
28   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "UnrealEd", } )
37 Если Target.bWithLiveCoding
39   Вызывает PrivateIncludePathModuleNames.Add("LiveCoding")
```

<a id="sym-2766"></a>

## IOSPlatformEditor

Source/Developer/IOS/IOSPlatformEditor/IOSPlatformEditor.Build.cs, строка 7 · method

```
IOSPlatformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в BinariesSubFolder значение "IOS"
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "DesktopPlatform", "Engine", "MainFrame", "Slate", "SlateCore", "PropertyEditor", "SharedSettingsWidgets", "SourceControl", "IOSRuntimeSettings", "TargetPlatform", "MaterialShaderQualitySettings", "RenderCore", "AudioSettingsEditor", "GameProjectGeneration", "FreeImage", "MacTargetPlatformSettings", "MacTargetPlatformControls", "ShaderPlatformConfigEditor", "RHI" } )
39 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GameProjectGeneration", "Settings", "TurnkeySupport", } )
```

<a id="sym-2767"></a>

## IOSTargetPlatform

Source/Developer/IOS/IOSTargetPlatform/IOSTargetPlatform.Build.cs, строка 7 · method

```
IOSTargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в BinariesSubFolder значение "IOS"
10 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.IOS)
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "TargetPlatform", "DesktopPlatform", } )
```

<a id="sym-2768"></a>

## IOSTargetPlatformControls

Source/Developer/IOS/IOSTargetPlatformControls/IOSTargetPlatformControls.Build.cs, строка 7 · method

```
IOSTargetPlatformControls(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–48

```
9 Записывает в BinariesSubFolder значение "IOS"
12 Записывает в ShortName значение "IOSTPCon"
13 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.IOS)
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "LaunchDaemonMessages", "Projects", "Json", "AudioPlatformConfiguration", "Sockets", "Networking", "IOSTargetPlatformSettings" } )
32 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessagingCommon", "TargetDeviceServices", } )
39 Если Target.bCompileAgainstEngine
41   Вызывает PrivateDependencyModuleNames.Add("Engine")
44 Если Target.Platform == UnrealTargetPlatform.Mac
46   Вызывает PublicAdditionalLibraries.Add("/System/Library/PrivateFrameworks/MobileDevice.framework/Versions/Current/MobileDevice")
```

<a id="sym-2769"></a>

## IOSTargetPlatformSettings

Source/Developer/IOS/IOSTargetPlatformSettings/IOSTargetPlatformSettings.Build.cs, строка 7 · method

```
IOSTargetPlatformSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–27

```
9 Записывает в BinariesSubFolder значение "IOS"
12 Записывает в ShortName значение "IOSTPSet"
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", } )
23 Если Target.bCompileAgainstEngine
25   Вызывает PrivateDependencyModuleNames.Add("Engine")
```

<a id="sym-2770"></a>

## TVOSTargetPlatform

Source/Developer/IOS/TVOSTargetPlatform/TVOSTargetPlatform.Build.cs, строка 7 · method

```
TVOSTargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в BinariesSubFolder значение "IOS"
10 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.TVOS)
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "TargetPlatform", "DesktopPlatform", } )
```

<a id="sym-2771"></a>

## TVOSTargetPlatformControls

Source/Developer/IOS/TVOSTargetPlatformControls/TVOSTargetPlatformControls.Build.cs, строка 7 · method

```
TVOSTargetPlatformControls(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–45

```
9 Записывает в BinariesSubFolder значение "IOS"
12 Записывает в ShortName значение "TVOSTPCon"
13 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.TVOS)
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "LaunchDaemonMessages", "IOSTargetPlatformControls", "Projects" } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "TargetDeviceServices", } )
35 Если Target.bCompileAgainstEngine
37   Вызывает PrivateDependencyModuleNames.Add("Engine")
40 Вызывает PrivateIncludePaths.AddRange( new string[] { "Developer/IOS/IOSTargetPlatformControls/Private" } )
```

<a id="sym-2772"></a>

## TVOSTargetPlatformSettings

Source/Developer/IOS/TVOSTargetPlatformSettings/TVOSTargetPlatformSettings.Build.cs, строка 7 · method

```
TVOSTargetPlatformSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Записывает в BinariesSubFolder значение "IOS"
12 Записывает в ShortName значение "TVOSTPSet"
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "IOSTargetPlatformSettings", } )
25 Если Target.bCompileAgainstEngine
27   Вызывает PrivateDependencyModuleNames.Add("Engine")
30 Вызывает PrivateIncludePaths.AddRange( new string[] { "Developer/IOS/IOSTargetPlatformSettings/Private" } )
```

<a id="sym-2773"></a>

## IoStoreOnDemandUtilities

Source/Developer/IoStore/OnDemandUtilities/IoStoreOnDemandUtilities.Build.cs, строка 7 · method

```
IoStoreOnDemandUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PublicDependencyModuleNames.Add("Core")
10 Вызывает PublicDependencyModuleNames.Add("TraceLog")
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "IoStoreOnDemand", "IoStoreOnDemandCore", "IoStoreHttpClient", "Json" } )
21 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
23 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Desktop) && (Target.Type == TargetType.Editor || Target.Type == TargetType.Program)
26   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "S3Client", "RSA" })
```

<a id="sym-2774"></a>

## IoStoreUtilities

Source/Developer/IoStoreUtilities/IoStoreUtilities.Build.cs, строка 8 · method

```
IoStoreUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "StorageServerClient", "TargetPlatform", })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "AssetRegistry", "CookMetadata", "Core", "CoreUObject", "DerivedDataCache", "DeveloperToolSettings", "DevHttp", "Json", "PakFile", "Projects", "RenderCore", "RSA", "SandboxFile", "Sockets", "StudioTelemetry", "Zen", })
34 Вызывает PublicIncludePathModuleNames.AddRange(new string[] { "Zen", "CoreUObject", })
```

<a id="sym-2775"></a>

## LauncherServices

Source/Developer/LauncherServices/LauncherServices.Build.cs, строка 7 · method

```
LauncherServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
14 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TargetDeviceServices", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DesktopPlatform", "SessionMessages", "TargetPlatform", "UnrealEdMessages", "Json", "TurnkeyIO", "Zen" })
31 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", })
```

<a id="sym-2776"></a>

## LegacyProjectLauncher

Source/Developer/LegacyProjectLauncher/LegacyProjectLauncher.Build.cs, строка 7 · method

```
LegacyProjectLauncher(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "LauncherServices", } )
17 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TargetPlatform", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "ApplicationCore", "InputCore", "Slate", "SlateCore", "WorkspaceMenuStructure", "ToolWidgets", } )
36 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TargetDeviceServices", } )
```

<a id="sym-2777"></a>

## LinuxArm64TargetPlatform

Source/Developer/Linux/LinuxArm64TargetPlatform/LinuxArm64TargetPlatform.Build.cs, строка 7 · method

```
LinuxArm64TargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–19

```
9 Записывает в BinariesSubFolder значение "LinuxArm64"
10 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.LinuxArm64)
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "DesktopPlatform", "TargetPlatform", } )
```

<a id="sym-2778"></a>

## LinuxArm64TargetPlatformControls

Source/Developer/Linux/LinuxArm64TargetPlatformControls/LinuxArm64TargetPlatformControls.Build.cs, строка 7 · method

```
LinuxArm64TargetPlatformControls(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Записывает в BinariesSubFolder значение "LinuxArm64"
10 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.LinuxArm64)
14 Записывает в ShortName значение "LArm64TPCon"
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "DesktopPlatform", "TargetPlatform", "LinuxArm64TargetPlatformSettings", } )
25 Если Target.bCompileAgainstEngine
27   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine" } )
32   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
35 Вызывает PrivateIncludePathModuleNames.Add("LinuxArm64TargetPlatformSettings")
36 Вызывает PrivateIncludePathModuleNames.Add("LinuxTargetPlatformSettings")
37 Вызывает PrivateIncludePathModuleNames.Add("LinuxTargetPlatformControls")
```

<a id="sym-2779"></a>

## LinuxArm64TargetPlatformSettings

Source/Developer/Linux/LinuxArm64TargetPlatformSettings/LinuxArm64TargetPlatformSettings.Build.cs, строка 7 · method

```
LinuxArm64TargetPlatformSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–33

```
9 Записывает в BinariesSubFolder значение "LinuxArm64"
12 Записывает в ShortName значение "LArm64TPSet"
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "DesktopPlatform", "TargetPlatform", } )
22 Если Target.bCompileAgainstEngine
24   Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Engine" } )
29   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
32 Вызывает PrivateIncludePathModuleNames.Add("LinuxTargetPlatformSettings")
```

<a id="sym-2780"></a>

## LinuxPlatformEditor

Source/Developer/Linux/LinuxPlatformEditor/LinuxPlatformEditor.Build.cs, строка 7 · method

```
LinuxPlatformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–43

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "DesktopPlatform", "Engine", "MainFrame", "Slate", "SlateCore", "PropertyEditor", "SharedSettingsWidgets", "SourceControl", "LinuxTargetPlatformSettings", "LinuxTargetPlatformControls", "TargetPlatform", "MaterialShaderQualitySettings", "RenderCore", } )
31 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GameProjectGeneration", "Settings", } )
38 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "GameProjectGeneration", } )
```

<a id="sym-2781"></a>

## LinuxTargetPlatform

Source/Developer/Linux/LinuxTargetPlatform/LinuxTargetPlatform.Build.cs, строка 7 · method

```
LinuxTargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Записывает в BinariesSubFolder значение "Linux"
10 Вызывает SDKVersionRelevantPlatforms.AddRange(Utils.GetPlatformsInGroup(UnrealPlatformGroup.Linux))
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "TargetPlatform", "DesktopPlatform", "LinuxTargetPlatformSettings", "LinuxTargetPlatformControls", } )
```

<a id="sym-2782"></a>

## LinuxTargetPlatformControls

Source/Developer/Linux/LinuxTargetPlatformControls/LinuxTargetPlatformControls.Build.cs, строка 7 · method

```
LinuxTargetPlatformControls(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в BinariesSubFolder значение "Linux"
10 Вызывает SDKVersionRelevantPlatforms.AddRange(Utils.GetPlatformsInGroup(UnrealPlatformGroup.Linux))
14 Записывает в ShortName значение "LinuxTPCon"
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "Projects", "LinuxTargetPlatformSettings", } )
27 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings" } )
33 Если Target.bCompileAgainstEngine
35   Вызывает PublicIncludePathModuleNames.Add("Engine")
36   Вызывает PrivateDependencyModuleNames.Add("Engine")
37   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
```

<a id="sym-2783"></a>

## LinuxTargetPlatformSettings

Source/Developer/Linux/LinuxTargetPlatformSettings/LinuxTargetPlatformSettings.Build.cs, строка 7 · method

```
LinuxTargetPlatformSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в BinariesSubFolder значение "Linux"
12 Записывает в ShortName значение "LinuxTPSet"
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "Projects" } )
24 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings" } )
30 Если Target.bCompileAgainstEngine
32   Вызывает PublicIncludePathModuleNames.Add("Engine")
33   Вызывает PrivateDependencyModuleNames.Add("Engine")
34   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
37 Если Target.bCompileAgainstEditor
39   Вызывает PrivateIncludePathModuleNames.Add("LinuxArm64TargetPlatformControls")
```

<a id="sym-2784"></a>

## Localization

Source/Developer/Localization/Localization.Build.cs, строка 7 · method

```
Localization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "SourceControl", "Json", "JsonUtilities", "Projects", } )
28 Если Target.Configuration != UnrealTargetConfiguration.Shipping
30   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-2785"></a>

## LocalizationService

Source/Developer/LocalizationService/LocalizationService.Build.cs, строка 7 · method

```
LocalizationService(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", } )
18 Если !(Target.IsInPlatformGroup(UnrealPlatformGroup.Linux) && Target.Type == TargetType.Program)
20   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", } )
28 Если Target.bBuildEditor
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "PropertyEditor", } )
39 Если Target.bBuildDeveloperTools
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", } )
```

<a id="sym-2786"></a>

## LogVisualizer

Source/Developer/LogVisualizer/LogVisualizer.Build.cs, строка 8 · method

```
LogVisualizer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DesktopPlatform", } )
16 Вызывает PublicIncludePathModuleNames.Add("WorkspaceMenuStructure")
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "InputCore", "Json", "Slate", "SlateCore", "Engine", "EditorFramework", "UnrealEd", } )
34 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "DesktopPlatform", "MainFrame", } )
```

<a id="sym-2787"></a>

## LowLevelTestsRunner

Source/Developer/LowLevelTestsRunner/LowLevelTestsRunner.Build.cs, строка 9 · method

```
LowLevelTestsRunner(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–59

```
11 Записывает в bRequiresPlatformSDK значение true
13 Записывает в PCHUsage значение PCHUsageMode.NoPCHs
14 Записывает в PrecompileForTargets значение PrecompileTargetsType.None
15 Записывает в bUseUnity значение false
16 Записывает в bRequiresImplementModule значение false
18 Ветка препроцессора — #if WITH_CATCH2
19   Объявляет — string Catch2Version = Catch2.Catch2Version;
20   Ветка препроцессора — #else
21     Объявляет — string Catch2Version = "v3.11.0";
24 Вызывает PublicIncludePaths.AddRange( new string[] { Path.Combine(Target.UEThirdPartySourceDirectory, "Catch2", Catch2Version, "src") } )
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core" } )
37 Если TestTargetRules.bTestsRequireEditor
39   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
41 Если TestTargetRules.bTestsRequireEngine == true
43   Вызывает PrivateDependencyModuleNames.Add("Engine")
45 Если TestTargetRules.bTestsRequireApplicationCore
47   Вызывает PrivateDependencyModuleNames.Add("ApplicationCore")
49 Если TestTargetRules.bTestsRequireCoreUObject
51   Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
54 Если Target.Platform == UnrealTargetPlatform.Android
56   Объявляет — string ModulePath = Utils.MakePathRelativeTo(ModuleDirectory, Target.RelativeEnginePath);
57   Вызывает AdditionalPropertiesForReceipt.Add("AndroidPlugin", Path.Combine(ModulePath, "LowLevelTestsAndroid_UPL.xml"))
```

<a id="sym-2788"></a>

## MacPlatformEditor

Source/Developer/Mac/MacPlatformEditor/MacPlatformEditor.Build.cs, строка 7 · method

```
MacPlatformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "DesktopPlatform", "Engine", "MainFrame", "Slate", "SlateCore", "PropertyEditor", "SharedSettingsWidgets", "SourceControl", "MacTargetPlatformSettings", "MacTargetPlatformControls", "TargetPlatform", "MaterialShaderQualitySettings", "RenderCore", "SettingsEditor", "AudioSettingsEditor", "RHI", "UnrealEd", "ShaderPlatformConfigEditor", } )
35 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GameProjectGeneration", "Settings", } )
42 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "GameProjectGeneration", } )
```

<a id="sym-2789"></a>

## MacTargetPlatform

Source/Developer/Mac/MacTargetPlatform/MacTargetPlatform.Build.cs, строка 7 · method

```
MacTargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.Mac)
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "TargetPlatform", "DesktopPlatform", "MacTargetPlatformSettings", "MacTargetPlatformControls", } )
21 Если Target.bCompileAgainstEngine
23   Вызывает PublicIncludePathModuleNames.Add("Engine")
```

<a id="sym-2790"></a>

## MacTargetPlatformControls

Source/Developer/Mac/MacTargetPlatformControls/MacTargetPlatformControls.Build.cs, строка 7 · method

```
MacTargetPlatformControls(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–44

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.Mac)
15 Записывает в ShortName значение "MacTPCon"
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "MacTargetPlatformSettings" } )
27 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings" } )
33 Если Target.bCompileAgainstEngine
35   Вызывает PublicIncludePathModuleNames.Add("Engine")
36   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "CookedEditor", } )
42   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
```

<a id="sym-2791"></a>

## MacTargetPlatformSettings

Source/Developer/Mac/MacTargetPlatformSettings/MacTargetPlatformSettings.Build.cs, строка 7 · method

```
MacTargetPlatformSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–41

```
9 Записывает в bRequiresPlatformSDK значение true
13 Записывает в ShortName значение "MacTPSet"
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform" } )
24 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings" } )
30 Если Target.bCompileAgainstEngine
32   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CookedEditor", "RHI", } )
38   Вызывает PrivateDependencyModuleNames.Add("Engine")
39   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
```

<a id="sym-2792"></a>

## MassEntityTestSuite

Source/Developer/MassEntityTestSuite/MassEntityTestSuite.Build.cs, строка 10 · method

```
MassEntityTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–31

```
12 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
14 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AITestSuite", "MassCore", "MassEntity", } )
27 Если Target.bBuildEditor == true
29   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2793"></a>

## MaterialBaking

Source/Developer/MaterialBaking/MaterialBaking.Build.cs, строка 7 · method

```
MaterialBaking(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "RHI", "UnrealEd", "MainFrame", "SlateCore", "Slate", "InputCore", "PropertyEditor", "Renderer", "MeshDescription", "StaticMeshDescription" } )
```

<a id="sym-2794"></a>

## MaterialUtilities

Source/Developer/MaterialUtilities/MaterialUtilities.Build.cs, строка 8 · method

```
MaterialUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–50

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string [] { "Core", "CoreUObject", "EditorFramework", "Engine", "RenderCore", "Renderer", "RHI", "Landscape", "UnrealEd", "MaterialBaking", } )
25 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MeshMergeUtilities", } )
31 Вызывает PublicDependencyModuleNames.AddRange( new string [] { "MeshDescription", "StaticMeshDescription", "GeometryCore" } )
39 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MeshMergeUtilities", } )
45 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "Landscape" } )
```

<a id="sym-2795"></a>

## Merge

Source/Developer/Merge/Merge.Build.cs, строка 7 · method

```
Merge(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetTools", "Core", "CoreUObject", "EditorFramework", "Engine", // needed so that we can clone blueprints... "GraphEditor", "InputCore", "Kismet", "PropertyEditor", "Slate", "SlateCore", "SourceControl", "UnrealEd", } )
```

<a id="sym-2796"></a>

## MeshBoneReduction

Source/Developer/MeshBoneReduction/MeshBoneReduction.Build.cs, строка 8 · method

```
MeshBoneReduction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–16

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
12 Вызывает PrivateDependencyModuleNames.Add("Engine")
13 Вызывает PrivateDependencyModuleNames.Add("RenderCore")
14 Вызывает PrivateDependencyModuleNames.Add("RHI")
15 Вызывает PrivateDependencyModuleNames.Add("AnimationBlueprintLibrary")
```

<a id="sym-2797"></a>

## MeshBuilder

Source/Developer/MeshBuilder/MeshBuilder.Build.cs, строка 8 · method

```
MeshBuilder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MeshUtilitiesCommon", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RHI", "Core", "CoreUObject", "Engine", "RenderCore", "MeshDescription", "StaticMeshDescription", "SkeletalMeshDescription", "MeshReductionInterface", "RawMesh", "MeshUtilities", "ClothingSystemRuntimeNv", "MeshBoneReduction", "SkeletalMeshUtilitiesCommon", "MeshBuilderCommon", } )
38 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "QuadricMeshReduction")
40 Вызывает PrivateIncludePathModuleNames.Add("NaniteBuilder")
41 Вызывает DynamicallyLoadedModuleNames.Add("NaniteBuilder")
```

<a id="sym-2798"></a>

## MeshBuilderCommon

Source/Developer/MeshBuilderCommon/MeshBuilderCommon.Build.cs, строка 8 · method

```
MeshBuilderCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–23

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", } )
18 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "nvTriStrip", "ForsythTriOptimizer", "nvTessLib" )
```

<a id="sym-2799"></a>

## MeshDescriptionOperations

Source/Developer/MeshDescriptionOperations/MeshDescriptionOperations.Build.cs, строка 7 · method

```
MeshDescriptionOperations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshDescription", } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "StaticMeshDescription", } )
24 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MikkTSpace")
```

<a id="sym-2800"></a>

## MeshMergeUtilities

Source/Developer/MeshMergeUtilities/MeshMergeUtilities.Build.cs, строка 8 · method

```
MeshMergeUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–58

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string [] { "Core", "CoreUObject", "EditorFramework", "Engine", "RenderCore", "Renderer", "RHI", "Landscape", "UnrealEd", "MaterialUtilities", "SlateCore", "Slate", "StaticMeshEditor", "MaterialBaking", "MeshUtilitiesCommon", "ToolMenus", } )
31 Вызывает PublicDependencyModuleNames.AddRange( new string [] { "RawMesh", "MeshDescription", "StaticMeshDescription", } )
39 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "MeshReductionInterface", } )
45 Вызывает PrivateIncludePathModuleNames.AddRange( new string [] { "HierarchicalLODUtilities" } )
51 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "HierarchicalLODUtilities", "MeshUtilities", "MeshReductionInterface", } )
```

<a id="sym-2801"></a>

## MeshReductionInterface

Source/Developer/MeshReductionInterface/MeshReductionInterface.Build.cs, строка 8 · method

```
MeshReductionInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–13

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
12 Вызывает PrivateDependencyModuleNames.Add("Engine")
```

<a id="sym-2802"></a>

## QuadricMeshReduction

Source/Developer/MeshSimplifier/QuadricMeshReduction.Build.cs, строка 8 · method

```
QuadricMeshReduction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RenderCore", "NaniteUtilities", "MeshUtilitiesCommon", "MeshDescription", "StaticMeshDescription", } )
24 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MeshReductionInterface", } )
30 Вызывает PublicIncludePaths.Add("Developer/MeshSimplifier/Private")
```

<a id="sym-2803"></a>

## MeshUtilities

Source/Developer/MeshUtilities/MeshUtilities.Build.cs, строка 8 · method

```
MeshUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–85

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MaterialUtilities", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "RawMesh", "RenderCore", // For FPackedNormal "SlateCore", "Slate", "MeshBoneReduction", "EditorFramework", "UnrealEd", "RHI", "HierarchicalLODUtilities", "Landscape", "LevelEditor", "PropertyEditor", "GraphColor", "MeshBuilderCommon", "MeshUtilitiesCommon", "MeshDescription", "StaticMeshDescription", "ToolMenus", "MeshUtilitiesEngine", "SkeletalMeshUtilitiesCommon", "ClothingSystemRuntimeCommon", "Persona", } )
48 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "MeshMergeUtilities" } )
54 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AnimationBlueprintEditor", "AnimationEditor", "MaterialBaking", "SkeletalMeshEditor", } )
63 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AnimationBlueprintEditor", "AnimationEditor", "MeshMergeUtilities", "MaterialBaking", "SkeletalMeshEditor", } )
73 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "nvTriStrip")
74 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "ForsythTriOptimizer")
75 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "QuadricMeshReduction")
76 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MikkTSpace")
77 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "nvTessLib")
79 Если Target.Platform == UnrealTargetPlatform.Win64
81   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX9")
84 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Embree")
```

<a id="sym-2804"></a>

## MeshUtilitiesEngine

Source/Developer/MeshUtilitiesEngine/MeshUtilitiesEngine.Build.cs, строка 8 · method

```
MeshUtilitiesEngine(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–23

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", "MeshUtilitiesCommon", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-2805"></a>

## MessageLog

Source/Developer/MessageLog/MessageLog.Build.cs, строка 7 · method

```
MessageLog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–37

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Slate", "SlateCore", "InputCore", } )
20 Если Target.bBuildEditor
22   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Documentation", "MainFrame", "WorkspaceMenuStructure" } )
31 Если Target.bCompileAgainstEngine && Target.Configuration != UnrealTargetConfiguration.Shipping
33   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
36 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-2806"></a>

## GDKPlatformEditor

Source/Developer/Microsoft/GDKPlatformEditor/GDKPlatformEditor.Build.cs, строка 7 · method

```
GDKPlatformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–42

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "MainFrame", "Slate", "SlateCore", "PropertyEditor", "SharedSettingsWidgets", "SourceControl", "UnrealEd", "DeveloperToolSettings", "XmlParser", "Projects", "ToolWidgets", } )
29 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
35 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "PropertyEditor", } )
41 Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/DotNET/Microsoft/PartnerCenterTool/*")
```

<a id="sym-2807"></a>

## NaniteBuilder

Source/Developer/NaniteBuilder/NaniteBuilder.Build.cs, строка 8 · method

```
NaniteBuilder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает StaticAnalyzerDisabledCheckers.Add("core.StackAddressEscape")
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "GeometryCore", "ImageCore", "RenderCore", "NaniteUtilities", "QuadricMeshReduction" } )
28 Вызывает PrivateIncludePathModuleNames.Add("MeshUtilitiesCommon")
29 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "metis")
30 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "MikkTSpace")
31 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Embree")
```

<a id="sym-2808"></a>

## NaniteUtilities

Source/Developer/NaniteUtilities/NaniteUtilities.Build.cs, строка 7 · method

```
NaniteUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ImageCore", "DesktopWidgets", "GeometryCore" } )
```

<a id="sym-2809"></a>

## OutputLog

Source/Developer/OutputLog/OutputLog.Build.cs, строка 7 · method

```
OutputLog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–52

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", // @todo Mac: for some reason it's needed to link in debug on Mac "EngineSettings", "InputCore", "Slate", "SlateCore", "DesktopPlatform", "ToolWidgets", "ToolMenus", } )
23 Если Target.bBuildEditor
25   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "StatusBar", "UnrealEd", } )
34 Если Target.bBuildEditor || Target.bBuildDeveloperTools
36   Вызывает PrivateIncludePathModuleNames.Add("WorkspaceMenuStructure")
37   Вызывает PrivateDependencyModuleNames.Add("TargetPlatform")
38   Вызывает PrivateDefinitions.Add("OUTPUTLOG_HAS_TARGET_PLATFORMS=1")
41 Иначе
42   Вызывает PrivateDefinitions.Add("OUTPUTLOG_HAS_TARGET_PLATFORMS=0")
45 Если Target.bCompileAgainstEngine
48   Вызывает PrivateDependencyModuleNames.Add("Engine")
51 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2810"></a>

## PakFileUtilities

Source/Developer/PakFileUtilities/PakFileUtilities.Build.cs, строка 7 · method

```
PakFileUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "PakFile", "Json", "Projects", "RSA", "IoStoreUtilities", })
19 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "DerivedDataCache", })
23 Если Target.bBuildWithEditorOnlyData
25   Вызывает DynamicallyLoadedModuleNames.AddRange(new string[] { "DerivedDataCache", "Virtualization", })
```

<a id="sym-2811"></a>

## PhysicsUtilities

Source/Developer/PhysicsUtilities/PhysicsUtilities.Build.cs, строка 8 · method

```
PhysicsUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "PhysicsCore", "Chaos" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MeshUtilitiesCommon", "MeshUtilitiesEngine", "GeometryCore" // For mesh to level set conversion } )
28 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "VHACD")
```

<a id="sym-2812"></a>

## ProfileVisualizer

Source/Developer/ProfileVisualizer/ProfileVisualizer.Build.cs, строка 7 · method

```
ProfileVisualizer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "Engine", "InputCore" } )
21 Если (Target.bCompileAgainstEditor && (Target.Type == TargetType.Editor || Target.Type == TargetType.Program))
23   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", "DesktopPlatform" } )
31 Если Target.Configuration != UnrealTargetConfiguration.Shipping
33   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-2813"></a>

## S3Client

Source/Developer/S3Client/S3Client.Build.cs, строка 7 · method

```
S3Client(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Sockets", "SSL", "libcurl", "Json", "XmlParser" })
18 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libcurl")
19 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
20 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2814"></a>

## ScreenShotComparison

Source/Developer/ScreenShotComparison/ScreenShotComparison.Build.cs, строка 7 · method

```
ScreenShotComparison(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Записывает в IWYUSupport значение IWYUSupport.None
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ToolWidgets", "InputCore", "ScreenShotComparisonTools", "Slate", "SlateCore", "ImageWrapper", "CoreUObject", "DesktopWidgets", "SourceControl", "AutomationMessages", "Json", "JsonUtilities", "DirectoryWatcher" } )
35 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-2815"></a>

## ScreenShotComparisonTools

Source/Developer/ScreenShotComparisonTools/ScreenShotComparisonTools.Build.cs, строка 7 · method

```
ScreenShotComparisonTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationMessages", "ImageWrapper", "Json", "JsonUtilities", "DesktopPlatform", "RenderCore" } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessagingCommon", "LauncherServices" } )
35 Если Target.bCompileAgainstEngine && Target.Configuration != UnrealTargetConfiguration.Shipping
37   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-2816"></a>

## ScriptDisassembler

Source/Developer/ScriptDisassembler/ScriptDisassembler.Build.cs, строка 7 · method

```
ScriptDisassembler(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–16

```
9 Записывает в bRequiresImplementModule значение false
11 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject" })
```

<a id="sym-2817"></a>

## SessionFrontend

Source/Developer/SessionFrontend/SessionFrontend.Build.cs, строка 9 · method

```
SessionFrontend(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–44

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "ApplicationCore", "InputCore", "Json", "SessionServices", "SlateCore", // @todo gmp: remove these dependencies by making the session front-end extensible "AutomationWindow", "ScreenShotComparison", "ScreenShotComparisonTools", "TargetPlatform", "TraceTools", "WorkspaceMenuStructure", } )
38 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "TargetDeviceServices", } )
```

<a id="sym-2818"></a>

## Settings

Source/Developer/Settings/Settings.Build.cs, строка 7 · method

```
Settings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
21 Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-2819"></a>

## SettingsEditor

Source/Developer/SettingsEditor/SettingsEditor.Build.cs, строка 7 · method

```
SettingsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Settings", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "CoreUObject", "DesktopPlatform", "DeveloperSettings", "EditorWidgets", "Engine", "InputCore", "PropertyEditor", "SharedSettingsWidgets", "Slate", "SlateCore", "SourceControl", "ToolMenus", "ToolWidgets", } )
```

<a id="sym-2820"></a>

## ShaderCompilerCommon

Source/Developer/ShaderCompilerCommon/ShaderCompilerCommon.Build.cs, строка 8 · method

```
ShaderCompilerCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–52

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "ShaderPreprocessor", } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "HlslParser", } )
24 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TargetPlatform", } )
29 Если Target.bCompileAgainstEngine
31   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "FileUtilities", } )
38 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux
40   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "ShaderConductor")
41   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SPIRVReflect")
44 Если Target.Platform == UnrealTargetPlatform.Win64
46   Вызывает PublicSystemLibraries.Add("ImageHlp.lib")
50 Вызывает PublicSystemIncludePaths.Add(Path.Combine(Target.UEThirdPartySourceDirectory, "SPIRV-Reflect/SPIRV-Reflect"))
51 Вызывает PublicSystemIncludePaths.Add(Path.Combine(Target.UEThirdPartySourceDirectory, "ShaderConductor/ShaderConductor/External/SPIRV-Headers/include"))
```

<a id="sym-2821"></a>

## ShaderFormatOpenGL

Source/Developer/ShaderFormatOpenGL/ShaderFormatOpenGL.Build.cs, строка 7 · method

```
ShaderFormatOpenGL(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TargetPlatform", "OpenGLDrv" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "ShaderCompilerCommon", "ShaderPreprocessor", "RHI" // @todo platplug: this is caused by the DataDrivenShaderPlatformInfo stuff - maybe it should move to somewhere else, like RenderCore? } )
28 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenGL" )
32 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
34   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SDL3")
36 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux
38   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SPIRVReflect")
```

<a id="sym-2822"></a>

## ShaderFormatVectorVM

Source/Developer/ShaderFormatVectorVM/ShaderFormatVectorVM.Build.cs, строка 7 · method

```
ShaderFormatVectorVM(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–28

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TargetPlatform", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "ShaderCompilerCommon", "ShaderPreprocessor", "VectorVM", } )
25 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "HLSLCC" )
```

<a id="sym-2823"></a>

## ShaderPlatformConfigEditor

Source/Developer/ShaderPlatformConfigEditor/ShaderPlatformConfigEditor.Build.cs, строка 7 · method

```
ShaderPlatformConfigEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–32

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "Engine", "Slate", "SlateCore", "RHI", "RenderCore", "PropertyEditor", "UnrealEd", "CoreUObject", "TargetPlatform", } )
26 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Engine", "RHI", } )
```

<a id="sym-2824"></a>

## ShaderPreprocessor

Source/Developer/ShaderPreprocessor/ShaderPreprocessor.Build.cs, строка 7 · method

```
ShaderPreprocessor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", } )
16 Вызывает PrivateDefinitions.Add("STB_CONFIG=../StbConfig.h")
19 Записывает в bBuildLocallyWithSNDBS значение true
```

<a id="sym-2825"></a>

## SharedSettingsWidgets

Source/Developer/SharedSettingsWidgets/SharedSettingsWidgets.Build.cs, строка 7 · method

```
SharedSettingsWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", "RHI", "SourceControl", "TargetPlatform", } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ExternalImagePicker", } )
```

<a id="sym-2826"></a>

## SkeletalMeshUtilitiesCommon

Source/Developer/SkeletalMeshUtilitiesCommon/SkeletalMeshUtilitiesCommon.Build.cs, строка 11 · method

```
SkeletalMeshUtilitiesCommon(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 11–30

```
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ClothingSystemRuntimeCommon", "Core", "CoreUObject", "Engine", "ImageCore", "InterchangeCore", "MeshDescription", "MeshUtilitiesCommon", "RenderCore", "SkeletalMeshDescription", "Slate", "StaticMeshDescription", } )
```

<a id="sym-2827"></a>

## SlackIntegrations

Source/Developer/SlackIntegrations/SlackIntegrations.Build.cs, строка 7 · method

```
SlackIntegrations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "HTTP", } )
```

<a id="sym-2828"></a>

## SlateFileDialogs

Source/Developer/SlateFileDialogs/SlateFileDialogs.Build.cs, строка 7 · method

```
SlateFileDialogs(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", "DirectoryWatcher", } )
20 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
```

<a id="sym-2829"></a>

## SlateFontDialog

Source/Developer/SlateFontDialog/SlateFontDialog.Build.cs, строка 8 · method

```
SlateFontDialog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–38

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AppFramework", "InputCore", "Slate", "SlateCore" } )
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "TargetPlatform" } )
27 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "DesktopPlatform" } )
33 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, new string[] { "FreeType2", "FontConfig" })
```

<a id="sym-2830"></a>

## SlateReflector

Source/Developer/SlateReflector/SlateReflector.Build.cs, строка 7 · method

```
SlateReflector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–103

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "ApplicationCore", "InputCore", "Slate", "SlateCore", "Json", "AssetRegistry", "MessageLog", "ToolWidgets", "DesktopPlatform", "ImageCore", "ImageWrapper", } )
33 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "MessagingCommon", } )
40 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Messaging", } )
47 Если Target.bCompileAgainstEditor
49   Вызывает PublicDefinitions.Add("SLATE_REFLECTOR_HAS_SESSION_SERVICES=1")
51   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyEditor", "UnrealEd", "UMG", } )
59   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SessionServices", } )
65   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "SessionServices", } )
72 Иначе
73   Вызывает PublicDefinitions.Add("SLATE_REFLECTOR_HAS_SESSION_SERVICES=0")
77 Объявляет — bool IsDesktopPlatformType = Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Win64 || Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Mac || Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Linux;
80 Если Target.Type == TargetType.Editor || (Target.Type == TargetType.Program && IsDesktopPlatformType)
82   Вызывает PublicDefinitions.Add("SLATE_REFLECTOR_HAS_DESKTOP_PLATFORM=1")
84   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", } )
91 Иначе
92   Вызывает PublicDefinitions.Add("SLATE_REFLECTOR_HAS_DESKTOP_PLATFORM=0")
95 Если Target.Configuration != UnrealTargetConfiguration.Shipping
97   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
100 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
102 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-2831"></a>

## SourceCodeAccess

Source/Developer/SourceCodeAccess/SourceCodeAccess.Build.cs, строка 7 · method

```
SourceCodeAccess(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–23

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Settings", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Slate", "SlateCore", } )
```

<a id="sym-2832"></a>

## SourceControl

Source/Developer/SourceControl/SourceControl.Build.cs, строка 7 · method

```
SourceControl(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–79

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", } )
17 Если Target.bUsesSlate
19   Вызывает PublicDefinitions.Add("SOURCE_CONTROL_WITH_SLATE=1")
20   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SlateCore", } )
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "RenderCore", "RHI" } )
35 Иначе
36   Вызывает PublicDefinitions.Add("SOURCE_CONTROL_WITH_SLATE=0")
39 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry" } )
45 Если Target.bBuildEditor
47   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "Engine", "UnrealEd", } )
55   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools" } )
61   Вызывает CircularlyReferencedDependentModules.Add("UnrealEd")
64 Если Target.bBuildDeveloperTools
66   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", } )
73 Если Target.Configuration != UnrealTargetConfiguration.Shipping
75   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
78 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2833"></a>

## SourceControlCheckInPrompt

Source/Developer/SourceControlCheckInPrompt/SourceControlCheckInPrompt.Build.cs, строка 7 · method

```
SourceControlCheckInPrompt(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "Slate", "SlateCore", "SourceControl", "SourceControlWindows" } )
```

<a id="sym-2834"></a>

## SourceControlViewport

Source/Developer/SourceControlViewport/SourceControlViewport.Build.cs, строка 7 · method

```
SourceControlViewport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "InputCore", "LevelEditor", "Slate", "SlateCore", "SourceControl", "ToolMenus", "UnrealEd" } )
```

<a id="sym-2835"></a>

## StandaloneRenderer

Source/Developer/StandaloneRenderer/StandaloneRenderer.Build.cs, строка 7 · method

```
StandaloneRenderer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–46

```
9 Записывает в bRequiresPlatformSDK значение true
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "ImageWrapper", "InputCore", "SlateCore", "SlateNullRenderer", } )
23 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenGL")
25 Если Target.Platform == UnrealTargetPlatform.Win64
28   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "DX11")
30 Иначе
30   Если Target.Platform == UnrealTargetPlatform.Mac
32     Вызывает PublicFrameworks.AddRange(new string[] { "QuartzCore", "IOSurface" })
34   Иначе
34     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
36       Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SDL3")
38     Иначе
38       Если Target.IsInPlatformGroup(UnrealPlatformGroup.IOS)
40         Вызывает PublicFrameworks.AddRange(new string[] { "OpenGLES", "GLKit" })
42         Вызывает PublicWeakFrameworks.AddRange(new string[] { "QuartzCore" })
45 Вызывает RuntimeDependencies.Add("$(EngineDir)/Shaders/StandaloneRenderer/...", StagedFileType.UFS)
```

<a id="sym-2836"></a>

## StructUtilsTestSuite

Source/Developer/StructUtilsTestSuite/StructUtilsTestSuite.Build.cs, строка 9 · method

```
StructUtilsTestSuite(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–32

```
11 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
13 Вызывает PublicIncludePaths.AddRange( new string[] { } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "AIModule", "AITestSuite", } )
28 Если Target.bBuildEditor == true
30   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
```

<a id="sym-2837"></a>

## SubmitToolCore

Source/Developer/SubmitToolCore/SubmitToolCore.Build.cs, строка 6 · method

```
SubmitToolCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 6–23

```
8 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "TargetPlatform" } )
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "Core", "CoreUObject", "Json", "OutputLog" } )
```

<a id="sym-2838"></a>

## TargetDeviceServices

Source/Developer/TargetDeviceServices/TargetDeviceServices.Build.cs, строка 7 · method

```
TargetDeviceServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "TargetPlatform", "DesktopPlatform", })
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "MessagingCommon", })
```

<a id="sym-2839"></a>

## TargetPlatform

Source/Developer/TargetPlatform/TargetPlatform.Build.cs, строка 8 · method

```
TargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–96

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.Add("SlateCore")
12 Вызывает PrivateDependencyModuleNames.Add("Slate")
13 Вызывает PrivateDependencyModuleNames.Add("Projects")
14 Вызывает PrivateDependencyModuleNames.Add("RenderCore")
15 Вызывает PrivateDependencyModuleNames.Add("Json")
17 Вызывает PublicDependencyModuleNames.Add("DeveloperSettings")
18 Вызывает PublicDependencyModuleNames.Add("AudioPlatformConfiguration")
19 Вызывает PublicDependencyModuleNames.Add("DesktopPlatform")
20 Вызывает PublicDependencyModuleNames.Add("Analytics")
21 Вызывает PublicDependencyModuleNames.Add("RHI")
25 Вызывает PublicIncludePathModuleNames.Add("TextureFormat")
26 Вызывает PublicDependencyModuleNames.Add("TextureFormat")
28 Вызывает PrivateIncludePathModuleNames.Add("Engine")
29 Вызывает PrivateIncludePathModuleNames.Add("PhysicsCore")
31 Если Target.bCompileAgainstEngine
33   Вызывает PrivateDependencyModuleNames.Add("Engine")
36 Вызывает DynamicallyLoadedModuleNames.Add("TurnkeySupport")
37 Вызывает PrivateIncludePathModuleNames.Add("TurnkeySupport")
40 Если !Target.bBuildRequiresCookedData && Target.bBuildDeveloperTools
43   Вызывает DynamicallyLoadedModuleNames.Add("ShaderPreprocessor")
44   Вызывает DynamicallyLoadedModuleNames.Add("ShaderFormatOpenGL")
45   Вызывает DynamicallyLoadedModuleNames.Add("ShaderFormatVectorVM")
46   Вызывает DynamicallyLoadedModuleNames.Add("ImageWrapper")
49   Если Target.Platform == UnrealTargetPlatform.Win64
52     Вызывает DynamicallyLoadedModuleNames.Add("ShaderFormatD3D")
54     Вызывает DynamicallyLoadedModuleNames.Add("TextureFormatOodle")
55     Вызывает DynamicallyLoadedModuleNames.Add("TextureFormatUncompressed")
57     Если Target.bCompileAgainstEngine
59       Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatADPCM")
60       Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatOgg")
61       Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatOpus")
62       Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatBink")
63       Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatRad")
66   Иначе
66     Если Target.Platform == UnrealTargetPlatform.Mac
68       Вызывает DynamicallyLoadedModuleNames.Add("TextureFormatOodle")
69       Вызывает DynamicallyLoadedModuleNames.Add("TextureFormatUncompressed")
71       Если Target.bCompileAgainstEngine
73         Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatADPCM")
74         Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatOgg")
75         Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatOpus")
76         Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatBink")
77         Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatRad")
81     Иначе
81       Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
83         Вызывает DynamicallyLoadedModuleNames.Add("TextureFormatOodle")
84         Вызывает DynamicallyLoadedModuleNames.Add("TextureFormatUncompressed")
86         Если Target.bCompileAgainstEngine
88           Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatADPCM")
89           Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatOgg")
90           Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatOpus")
91           Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatBink")
92           Вызывает DynamicallyLoadedModuleNames.Add("AudioFormatRad")
```

<a id="sym-2840"></a>

## TextureBuild

Source/Developer/TextureBuild/TextureBuild.Build.cs, строка 7 · method

```
TextureBuild(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "Engine", })
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "DerivedDataCache", "ImageCore", "ImageWrapper", "TextureBuildUtilities", "TextureCompressor", "TextureFormat", })
```

<a id="sym-2841"></a>

## TextureBuildUtilities

Source/Developer/TextureBuildUtilities/TextureBuildUtilities.Build.cs, строка 7 · method

```
TextureBuildUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
12 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "TextureCompressor", "Engine" })
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ImageCore", "TextureFormat", } )
```

<a id="sym-2842"></a>

## TextureCompressor

Source/Developer/TextureCompressor/TextureCompressor.Build.cs, строка 7 · method

```
TextureCompressor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "Engine", })
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "ImageCore", "OpenColorIOWrapper", "TextureBuildUtilities", "TextureFormat", } )
```

<a id="sym-2843"></a>

## TextureFormat

Source/Developer/TextureFormat/TextureFormat.Build.cs, строка 7 · method

```
TextureFormat(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "TextureCompressor" })
```

<a id="sym-2844"></a>

## TextureFormatASTC

Source/Developer/TextureFormatASTC/TextureFormatASTC.Build.cs, строка 7 · method

```
TextureFormatASTC(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "TargetPlatform", "TextureCompressor", "TextureFormat", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "DerivedDataCache", // for FCacheBucket "ImageCore", "TextureBuild", "astcenc", })
```

<a id="sym-2845"></a>

## TextureFormatDXT

Source/Developer/TextureFormatDXT/TextureFormatDXT.Build.cs, строка 7 · method

```
TextureFormatDXT(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–25

```
9 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "DerivedDataCache", "Engine", "TextureCompressor", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "ImageCore", "ImageWrapper", "TextureBuild", })
24 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "nvTextureTools")
```

<a id="sym-2846"></a>

## TextureFormatETC2

Source/Developer/TextureFormatETC2/TextureFormatETC2.Build.cs, строка 7 · method

```
TextureFormatETC2(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "TextureCompressor", "TextureFormat", })
15 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "DerivedDataCache", "ImageCore", "TextureBuild", })
23 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "etc2comp")
```

<a id="sym-2847"></a>

## TextureFormatIntelISPCTexComp

Source/Developer/TextureFormatIntelISPCTexComp/TextureFormatIntelISPCTexComp.Build.cs, строка 7 · method

```
TextureFormatIntelISPCTexComp(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–31

```
9 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "DerivedDataCache", "TextureCompressor", "TextureFormat", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "ImageCore", "TextureBuild", })
23 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelISPCTexComp")
25 Если Target.Platform != UnrealTargetPlatform.Win64 && Target.Platform != UnrealTargetPlatform.Mac && Target.Platform != UnrealTargetPlatform.Linux
29   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
```

<a id="sym-2848"></a>

## SetDynamicLibNameStrings

Source/Developer/TextureFormatOodle/Source/TextureFormatOodle.Build.cs, строка 13 · method

```
SetDynamicLibNameStrings()
```

AST · строки 13–42

```
15 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
17   Записывает в DynamicLibNamePrefix значение (Target.Architecture == UnrealArch.Arm64) ? "oo2tex_winuwparm64_" : "oo2tex_win64_"
18   Записывает в DynamicLibNameSuffix значение ".dll"
20 Иначе
20   Если Target.Platform == UnrealTargetPlatform.Mac
22     Записывает в DynamicLibNamePrefix значение "liboo2texmac64."
23     Записывает в DynamicLibNameSuffix значение ".dylib"
25   Иначе
25     Если Target.Platform == UnrealTargetPlatform.Linux
27       Записывает в DynamicLibNamePrefix значение "liboo2texlinux64."
28       Записывает в DynamicLibNameSuffix значение ".so"
30     Иначе
30       Если Target.Platform == UnrealTargetPlatform.LinuxArm64
32         Записывает в DynamicLibNamePrefix значение "liboo2texlinuxarm64."
33         Записывает в DynamicLibNameSuffix значение ".so"
36       Иначе
37         Выбрасывает исключение — throw new BuildException("Platform {0} not supported in TextureFormatOodle.", Target.Platform);
40 Вызывает PublicDefinitions.Add("TFO_DLL_PREFIX=\"" + DynamicLibNamePrefix + "\"")
41 Вызывает PublicDefinitions.Add("TFO_DLL_SUFFIX=\"" + DynamicLibNameSuffix + "\"")
```

<a id="sym-2849"></a>

## AddDynamicLibsForVersion

Source/Developer/TextureFormatOodle/Source/TextureFormatOodle.Build.cs, строка 44 · method

```
AddDynamicLibsForVersion(string Version)
```

AST · строки 44–65

```
46 Объявляет — string PlatformDir = Target.Platform.ToString();
48 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
50   Записывает в PlatformDir значение (Target.Architecture == UnrealArch.Arm64) ? "WinArm64" : "Win64"
53 Объявляет — string DynamicLibName = DynamicLibNamePrefix + Version + DynamicLibNameSuffix;
54 Объявляет — string SdkBase = Path.Combine(ModuleDirectory, "..", "Sdks", Version);
55 Объявляет — string FullDynamicLibName = Path.Combine(SdkBase, "redist", PlatformDir, DynamicLibName);
57 Если !File.Exists(FullDynamicLibName)
59   Выбрасывает исключение — throw new BuildException("Platform {0} can't find dynamic lib for  TextureFormatOodle {1}.", Target.Platform, FullDynamicLibName);
62 Записывает в FullDynamicLibName значение "$(EngineDir)/" + UnrealBuildTool.Utils.MakePathRelativeTo(FullDynamicLibName, EngineDirectory)
64 Вызывает RuntimeDependencies.Add(Path.Combine("$(TargetOutputDir)", DynamicLibName), FullDynamicLibName, StagedFileType.NonUFS)
```

<a id="sym-2850"></a>

## TextureFormatOodle

Source/Developer/TextureFormatOodle/Source/TextureFormatOodle.Build.cs, строка 67 · method

```
TextureFormatOodle(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 67–124

```
69 Записывает в bRequiresPlatformSDK значение true
71 Если Target.Platform == UnrealTargetPlatform.Mac
73   Записывает в PCHUsage значение PCHUsageMode.NoPCHs
76 Записывает в IWYUSupport значение IWYUSupport.None
78 Записывает в ShortName значение "TextureFormatOodle"
80 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "CoreUObject", "Engine", "TargetPlatform", "TextureCompressor", })
88 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "DerivedDataCache", // for FCacheBucket "ImageCore", "TextureBuild", })
96 Вызывает SetDynamicLibNameStrings()
100 Объявляет — bool bIsWinArm64 = Target.IsInPlatformGroup(UnrealPlatformGroup.Windows) && (Target.Architecture == UnrealArch.Arm64);
102 Если !bIsWinArm64
104   Вызывает AddDynamicLibsForVersion("2.9.5")
105   Вызывает AddDynamicLibsForVersion("2.9.6")
106   Вызывает AddDynamicLibsForVersion("2.9.7")
107   Вызывает AddDynamicLibsForVersion("2.9.8")
108   Вызывает AddDynamicLibsForVersion("2.9.9")
109   Вызывает AddDynamicLibsForVersion("2.9.10")
110   Вызывает AddDynamicLibsForVersion("2.9.11")
111   Вызывает AddDynamicLibsForVersion("2.9.12")
112   Вызывает AddDynamicLibsForVersion("2.9.13")
114 Вызывает AddDynamicLibsForVersion("2.9.14")
115 Вызывает AddDynamicLibsForVersion("2.9.15")
116 Вызывает AddDynamicLibsForVersion("2.9.16")
118 Объявляет — string LatestOodleVersion = "2.9.16";
120 Объявляет — string IncludeDirectory = Path.Combine(ModuleDirectory, "..", "Sdks", LatestOodleVersion, "include");
121 Вызывает PrivateIncludePaths.Add(IncludeDirectory)
122 Вызывает PrivateIncludePaths.Add(Path.Combine(ModuleDirectory, "Private", "Jobify"))
```

<a id="sym-2851"></a>

## TextureFormatUncompressed

Source/Developer/TextureFormatUncompressed/TextureFormatUncompressed.Build.cs, строка 7 · method

```
TextureFormatUncompressed(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
9 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "DerivedDataCache", "TextureCompressor", "TextureFormat", })
16 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "ImageCore", "TextureBuild", })
```

<a id="sym-2852"></a>

## ToolMenus

Source/Developer/ToolMenus/ToolMenus.Build.cs, строка 7 · method

```
ToolMenus(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–22

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Slate", "SlateCore", "InputCore" } )
```

<a id="sym-2853"></a>

## ToolWidgets

Source/Developer/ToolWidgets/ToolWidgets.Build.cs, строка 7 · method

```
ToolWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–36

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "InputCore", "ToolMenus", "CoreUObject", "TypedElementFramework" } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "ApplicationCore" } )
35 Записывает в bDisableAutoRTFMInstrumentation значение true
```

<a id="sym-2854"></a>

## TraceAnalysis

Source/Developer/TraceAnalysis/TraceAnalysis.Build.cs, строка 7 · method

```
TraceAnalysis(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Asio", "Cbor", "Core", "OpenSSL", "Sockets", "TraceLog", } )
22 Если Target.bCompileAsioSSLSupport
24   Вызывает PublicDefinitions.Add("WITH_SHARED_ASIO_SSL_SUPPORT=1")
27 Иначе
28   Вызывает PublicDefinitions.Add("WITH_SHARED_ASIO_SSL_SUPPORT=0")
```

<a id="sym-2855"></a>

## TraceInsights

Source/Developer/TraceInsights/TraceInsights.Build.cs, строка 7 · method

```
TraceInsights(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–84

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AppFramework", // for SColorPicker, RestoreStarshipSuite() "ApplicationCore", "AssetRegistry", "AutomationDriver", "Cbor", "Core", "CoreUObject", "DesktopPlatform", "InputCore", "RenderCore", "RHI", "SessionServices", "Slate", "Sockets", "SourceCodeAccess", "TraceAnalysis", "TraceInsightsCore", "TraceLog", "TraceTools", "TraceServices", "WorkspaceMenuStructure", "XmlParser", } )
39 Если Target.Configuration != UnrealTargetConfiguration.Shipping && !Target.bBuildEditor
41   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationWorker", "AutomationController", "AutomationWindow", "SessionServices", } )
51 Если Target.bBuildEditor
53   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowser", "AssetDefinition", "Engine", "UnrealEd", } )
63 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ImageCore", "Json", "SlateCore", "ToolWidgets", "ToolMenus", } )
73 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Messaging", "MessageLog", } )
80 Если Target.bWithLiveCoding
82   Вызывает PrivateDependencyModuleNames.Add("LiveCoding")
```

<a id="sym-2856"></a>

## TraceInsightsCore

Source/Developer/TraceInsightsCore/TraceInsightsCore.Build.cs, строка 7 · method

```
TraceInsightsCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "DesktopPlatform", "InputCore", "Slate", "SlateCore", "ToolWidgets", "TraceServices", } )
```

<a id="sym-2857"></a>

## TraceInsightsFrontend

Source/Developer/TraceInsightsFrontend/TraceInsightsFrontend.Build.cs, строка 7 · method

```
TraceInsightsFrontend(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AppFramework", // for RestoreStarshipSuite() "ApplicationCore", "AutomationDriver", "Core", "CoreUObject", "DesktopPlatform", "InputCore", "Slate", "SlateCore", "Sockets", "TraceAnalysis", "TraceInsightsCore", "TraceServices", "WorkspaceMenuStructure", } )
30 Если Target.bBuildEditor
32   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", } )
40 Если !Target.bBuildEditor
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationWorker", "AutomationController", "AutomationWindow", "SessionServices", } )
```

<a id="sym-2858"></a>

## TraceServices

Source/Developer/TraceServices/TraceServices.Build.cs, строка 7 · method

```
TraceServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Cbor", "Core", "CoreUObject", "SymsLib", "TraceAnalysis", } )
```

<a id="sym-2859"></a>

## TraceTools

Source/Developer/TraceTools/TraceTools.build.cs, строка 7 · method

```
TraceTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "InputCore", "SessionServices", "Slate", "SlateCore", "Sockets", "TraceLog", } )
25 Если Target.bBuildEditor
27   Вызывает PrivateDependencyModuleNames.Add("SharedSettingsWidgets")
```

<a id="sym-2860"></a>

## TranslationEditor

Source/Developer/TranslationEditor/TranslationEditor.Build.cs, строка 7 · method

```
TranslationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–64

```
9 Вызывает PrivateIncludePathModuleNames.Add("LocalizationService")
11 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DesktopPlatform", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "EngineSettings", "InputCore", "Json", "Slate", "SlateCore", "SourceControl", "MessageLog", "LocalizationService", "ToolMenus", } )
32 Если Target.bBuildEditor
34   Вызывает PublicIncludePathModuleNames.Add("LevelEditor")
35   Вызывает PublicIncludePathModuleNames.Add("WorkspaceMenuStructure")
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyEditor", "EditorFramework", "UnrealEd", "GraphEditor", "Documentation", "LocalizationCommandletExecution", } )
48   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", "DesktopPlatform", } )
56 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Localization", } )
```

<a id="sym-2861"></a>

## TreeMap

Source/Developer/TreeMap/TreeMap.Build.cs, строка 7 · method

```
TreeMap(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–11

```
9 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "SlateCore" })
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Slate", "InputCore", "XmlParser" })
```

<a id="sym-2862"></a>

## TurnkeyIO

Source/Developer/TurnkeyIO/TurnkeyIO.Build.cs, строка 7 · method

```
TurnkeyIO(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–34

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Если Target.bBuildDeveloperTools
17   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Sockets", "Slate", "SlateCore", "Json", "ToolWidgets", } )
28   Вызывает PublicDefinitions.Add("WITH_TURNKEY_EDITOR_IO_SERVER=1")
31 Иначе
32   Вызывает PublicDefinitions.Add("WITH_TURNKEY_EDITOR_IO_SERVER=0")
```

<a id="sym-2863"></a>

## UbaCoordinatorHorde

Source/Developer/UbaCoordinatorHorde/UbaCoordinatorHorde.Build.cs, строка 9 · method

```
UbaCoordinatorHorde(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–35

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает StaticAnalyzerDisabledCheckers.Clear()
14 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "ApplicationCore", "Core", "DesktopPlatform", "Horde", "HTTP", "Json", "Sockets", "SSL", "OpenSSL", "XmlParser", })
28 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "HTTPServer", })
32 Объявляет — string UbaSourcePath = Path.Combine(EngineDirectory, "Source", "Programs", "UnrealBuildAccelerator");
33 Вызывает PublicIncludePaths.Add(Path.Combine(UbaSourcePath, "Core", "Public"))
34 Вызывает PublicIncludePaths.Add(Path.Combine(UbaSourcePath, "Common", "Public"))
```

<a id="sym-2864"></a>

## UncontrolledChangelists

Source/Developer/UncontrolledChangelists/UncontrolledChangelists.Build.cs, строка 7 · method

```
UncontrolledChangelists(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–39

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "InputCore", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Json", "SourceControl", "AssetRegistry", } )
28 Если Target.bBuildEditor
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "Engine", "PackagesDialog", } )
```

<a id="sym-2865"></a>

## UndoHistory

Source/Developer/UndoHistory/UndoHistory.Build.cs, строка 7 · method

```
UndoHistory(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CoreUObject", "InputCore", "Slate", "SlateCore", } )
```

<a id="sym-2866"></a>

## UnsavedAssetsTracker

Source/Developer/UnsavedAssetsTracker/Source/UnsavedAssetsTracker.Build.cs, строка 7 · method

```
UnsavedAssetsTracker(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "EditorSubsystem", "SourceControl", "UncontrolledChangelists", "TypedElementFramework", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "SlateCore", "Slate", "UnrealEd", } )
```

<a id="sym-2867"></a>

## Virtualization

Source/Developer/Virtualization/Virtualization.Build.cs, строка 8 · method

```
Virtualization(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PrivateIncludePathModuleNames.Add("Analytics")
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DerivedDataCache", "Projects", "SourceControl" } )
24 Если Target.bUsesSlate
26   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MessageLog", "Slate", "SlateCore" } )
34   Вызывает PublicDefinitions.Add("UE_VA_WITH_SLATE=1")
37 Иначе
38   Вызывает PublicDefinitions.Add("UE_VA_WITH_SLATE=0")
```

<a id="sym-2868"></a>

## VisualGraphUtils

Source/Developer/VisualGraphUtils/VisualGraphUtils.Build.cs, строка 7 · method

```
VisualGraphUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–26

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", } )
17 Если Target.bBuildEditor == true
19   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ApplicationCore", } )
```

<a id="sym-2869"></a>

## VulkanShaderFormat

Source/Developer/VulkanShaderFormat/VulkanShaderFormat.Build.cs, строка 7 · method

```
VulkanShaderFormat(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–38

```
9 Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
12 Вызывает PublicIncludePathModuleNames.Add("VulkanRHI")
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "ShaderCompilerCommon", "ShaderPreprocessor", "RHI", // @todo platplug: This would not be needed if we could move FDataDriveShaderPlatformInfo (and ERHIFeatureLevel) into RenderCore or maybe its own module? } )
24 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Linux
26   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "SPIRVReflect")
29 Если Target.Platform != UnrealTargetPlatform.Win64 && Target.Platform != UnrealTargetPlatform.Android && !Target.IsInPlatformGroup(UnrealPlatformGroup.Linux) && Target.Platform != UnrealTargetPlatform.Mac
34   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
37 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Vulkan")
```

<a id="sym-2870"></a>

## WidgetRegistration

Source/Developer/WidgetRegistration/WidgetRegistration.Build.cs, строка 7 · method

```
WidgetRegistration(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–24

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SlateCore", "Core", "Slate", "Engine", "ToolMenus", "CoreUObject", "EditorConfig" })
20 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "ToolMenus", })
```

<a id="sym-2871"></a>

## LiveCoding

Source/Developer/Windows/LiveCoding/LiveCoding.Build.cs, строка 10 · method

```
LiveCoding(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–69

```
12 Вызывает PrivateDependencyModuleNames.Add("Core")
13 Вызывает PrivateDependencyModuleNames.Add("CoreUObject")
14 Вызывает PrivateDependencyModuleNames.Add("Settings")
15 Вызывает PrivateDependencyModuleNames.Add("BuildSettings")
16 Вызывает PrivateDependencyModuleNames.Add("OodleDataCompression")
18 Если Target.bCompileAgainstEngine
20   Вызывает PrivateDependencyModuleNames.Add("Engine")
23 Если Target.bBuildEditor == true
25   Вызывает PrivateDependencyModuleNames.Add("UnrealEd")
26   Вызывает PrivateDependencyModuleNames.Add("Slate")
29 Если Target.bUseDebugLiveCodingConsole
31   Вызывает PrivateDefinitions.Add("USE_DEBUG_LIVE_CODING_CONSOLE=1")
34 Иначе
35   Вызывает PrivateDefinitions.Add("USE_DEBUG_LIVE_CODING_CONSOLE=0")
38 Объявляет — bool UseLiveCoding2ToNotGetCompileWarning = UseLiveCoding2;
40 Если Target.Architectures.bIsMultiArch || !Target.Architecture.bIsX64
42   Вызывает PrivateDefinitions.Add("LC_VERSION=0")
44 Иначе
44   Если UseLiveCoding2ToNotGetCompileWarning
46     Вызывает PrivateDefinitions.Add("LC_VERSION=2")
47     Вызывает PrivateIncludePaths.Add("ThirdParty/LivePlusPlus")
50   Иначе
51     Вызывает PrivateDefinitions.Add("LC_VERSION=1")
53     Если Target.Configuration == UnrealTargetConfiguration.Debug
55       Вызывает PrivateDefinitions.Add("LC_DEBUG=1")
58     Иначе
59       Вызывает PrivateDefinitions.Add("LC_DEBUG=0")
62     Если Target.Platform == UnrealTargetPlatform.Win64
64       Вызывает PrivateIncludePaths.Add("Developer/Windows/LiveCodingServer/Private/External")
67     Вызывает PublicAdditionalLibraries.Add(Path.Combine(ModuleDirectory, "Private", "External", "LC_JumpToSelf.lib"))
```

<a id="sym-2872"></a>

## LiveCodingServer

Source/Developer/Windows/LiveCodingServer/LiveCodingServer.Build.cs, строка 8 · method

```
LiveCodingServer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Вызывает PrivateDependencyModuleNames.Add("Core")
11 Вызывает PrivateDependencyModuleNames.Add("Json")
12 Вызывает PrivateDependencyModuleNames.Add("LiveCoding")
13 Вызывает PrivateDependencyModuleNames.Add("VisualStudioDTE")
15 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Distorm")
17 Если Target.Platform == UnrealTargetPlatform.Win64
19   Вызывает PrivateDefinitions.Add("LC_VERSION=1")
21   Вызывает PrivateIncludePaths.Add("Developer/Windows/LiveCoding/Private")
22   Вызывает PrivateIncludePaths.Add("Developer/Windows/LiveCoding/Private/External")
24   Вызывает PrivateDependencyModuleNames.Add("DiaSdk")
27 Если Target.Configuration == UnrealTargetConfiguration.Debug
29   Вызывает PrivateDefinitions.Add("LC_DEBUG=1")
32 Иначе
33   Вызывает PrivateDefinitions.Add("LC_DEBUG=0")
37 Если !Target.bGenerateProjectFiles
39   Записывает в PrecompileForTargets значение PrecompileTargetsType.None
```

<a id="sym-2873"></a>

## ShaderFormatD3D

Source/Developer/Windows/ShaderFormatD3D/ShaderFormatD3D.Build.cs, строка 8 · method

```
ShaderFormatD3D(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–52

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "D3D11RHI", "D3D12RHI", "Shaders", "TargetPlatform", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "RenderCore", "ShaderPreprocessor", "ShaderCompilerCommon", "HlslParser", } )
30 Если Target.Platform == UnrealTargetPlatform.Win64
32   Объявляет — string AmdAgsPath = Target.UEThirdPartySourceDirectory + "AMD/AMD_AGS/";
33   Вызывает PublicSystemIncludePaths.Add(AmdAgsPath + "inc/")
35   Вызывает RuntimeDependencies.Add(Path.Combine(Target.WindowsPlatform.DirectXDllDir, "d3dcompiler_47.dll"))
37   Объявляет — string ShaderConductorArchDir = Target.Architecture == UnrealArch.Arm64 ? "WinArm64" : "Win64";
38   Объявляет — string ShaderConductorDllsPath = Path.Combine(Target.UEThirdPartyBinariesDirectory, "ShaderConductor", ShaderConductorArchDir);
39   Вызывает RuntimeDependencies.Add(Path.Combine(ShaderConductorDllsPath, "dxcompiler.dll"))
40   Вызывает RuntimeDependencies.Add(Path.Combine(ShaderConductorDllsPath, "ShaderConductor.dll"))
41   Вызывает RuntimeDependencies.Add(Path.Combine(ShaderConductorDllsPath, "dxil.dll"))
43   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "ShaderConductor" )
48 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "AgilitySDK")
51 Вызывает PublicSystemIncludePaths.Add(Path.Combine(Target.UEThirdPartySourceDirectory, "ShaderConductor", "ShaderConductor", "External", "DirectXShaderCompiler", "include"))
```

<a id="sym-2874"></a>

## WindowsPlatformEditor

Source/Developer/Windows/WindowsPlatformEditor/WindowsPlatformEditor.Build.cs, строка 7 · method

```
WindowsPlatformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–29

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "WindowsTargetPlatformSettings", } )
18 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
24 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "GameProjectGeneration", } )
```

<a id="sym-2875"></a>

## WindowsTargetPlatformControls

Source/Developer/Windows/WindowsTargetPlatfomControls/WindowsTargetPlatformControls.Build.cs, строка 7 · method

```
WindowsTargetPlatformControls(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–51

```
9 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.Win64)
13 Записывает в ShortName значение "WinTPCon"
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "AudioPlatformConfiguration", "WindowsTargetPlatformSettings", } )
26 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", "WindowsTargetPlatformSettings" } )
33 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AudioPlatformConfiguration" } )
40 Если Target.bCompileAgainstEngine
42   Вызывает PublicIncludePathModuleNames.Add("Engine")
43   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RHI", "CookedEditor", } )
49   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
```

<a id="sym-2876"></a>

## WindowsTargetPlatform

Source/Developer/Windows/WindowsTargetPlatform/WindowsTargetPlatform.Build.cs, строка 7 · method

```
WindowsTargetPlatform(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает SDKVersionRelevantPlatforms.Add(UnrealTargetPlatform.Win64)
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "TargetPlatform", "DesktopPlatform", "WindowsTargetPlatformSettings", "WindowsTargetPlatformControls", } )
```

<a id="sym-2877"></a>

## WindowsTargetPlatformSettings

Source/Developer/Windows/WindowsTargetPlatformSettings/WindowsTargetPlatformSettings.Build.cs, строка 7 · method

```
WindowsTargetPlatformSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–47

```
11 Записывает в ShortName значение "WinTPSet"
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TargetPlatform", "DesktopPlatform", "AudioPlatformConfiguration", } )
23 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings" } )
29 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AudioPlatformConfiguration" } )
36 Если Target.bCompileAgainstEngine
38   Вызывает PublicIncludePathModuleNames.Add("Engine")
39   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RHI", "CookedEditor", } )
45   Вызывает PrivateIncludePathModuleNames.Add("TextureCompressor")
```

<a id="sym-2878"></a>

## Zen

Source/Developer/Zen/Zen.Build.cs, строка 9 · method

```
Zen(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–29

```
11 Записывает в bRequiresPlatformSDK значение true
13 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Sockets", "SSL", "Json", "DevHttp", "StudioTelemetry", "HTTP" })
14 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "DesktopPlatform", "Analytics" })
16 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows) && Target.WindowsPlatform.bUseXCurl
18   Вызывает PublicDependencyModuleNames.Add("XCurl")
21 Иначе
22   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "libcurl")
24 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "OpenSSL")
26 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
28 Вызывает PrivateDefinitions.Add("WITH_CURL=1")
```

<a id="sym-2879"></a>

## ZenOplogUtils

Source/Developer/ZenOplogUtils/ZenOplogUtils.Build.cs, строка 8 · method

```
ZenOplogUtils(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–13

```
10 Вызывает PrivateDependencyModuleNames.AddRange(new string[] { "Core", "Zen", "Json" })
11 Вызывает PrivateIncludePathModuleNames.AddRange(new string[] { "DesktopPlatform" })
12 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2880"></a>

## AIGraph

Source/Editor/AIGraph/AIGraph.Build.cs, строка 8 · method

```
AIGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–49

```
10 Записывает в OverridePackageType значение PackageOverrideType.EngineDeveloper
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", } )
20 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AIModule", "ApplicationCore", "BlueprintGraph", "Core", "GraphEditor", "InputCore", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
43 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", } )
```

<a id="sym-2881"></a>

## ActionableMessage

Source/Editor/ActionableMessage/ActionableMessage.build.cs, строка 8 · method

```
ActionableMessage(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–21

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd" } )
```

<a id="sym-2882"></a>

## ActorPickerMode

Source/Editor/ActorPickerMode/ActorPickerMode.Build.cs, строка 8 · method

```
ActorPickerMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "InteractiveToolsFramework", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "EditorInteractiveToolsFramework", } )
25 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "LevelEditor", } )
```

<a id="sym-2883"></a>

## AddContentDialog

Source/Editor/AddContentDialog/AddContentDialog.Build.cs, строка 8 · method

```
AddContentDialog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "ContentBrowser" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "DesktopPlatform", "DirectoryWatcher", "EditorFramework", "Engine", "ImageWrapper", "InputCore", "Json", "PakFile", "Slate", "SlateCore", "ToolWidgets", "UnrealEd", "WidgetCarousel" } )
```

<a id="sym-2884"></a>

## AdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/AdvancedPreviewScene.Build.cs, строка 8 · method

```
AdvancedPreviewScene(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "PropertyEditor", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CommonMenuExtensions", "Core", "CoreUObject", "Engine", "EditorInteractiveToolsFramework", "InputCore", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
```

<a id="sym-2885"></a>

## AnimGraph

Source/Editor/AnimGraph/AnimGraph.Build.cs, строка 9 · method

```
AnimGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–62

```
11 Записывает в OverridePackageType значение PackageOverrideType.EngineDeveloper
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "AnimGraphRuntime", "BlueprintGraph", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "InputCore", "SlateCore", "EditorFramework", "UnrealEd", "GraphEditor", "PropertyEditor", "ContentBrowser", "KismetWidgets", "ToolMenus", "KismetCompiler", "Kismet", "EditorWidgets", "ToolWidgets", "AnimationEditMode", "DeveloperSettings" } )
45 Вызывает CircularlyReferencedDependentModules.AddRange( [ "UnrealEd", "GraphEditor", "KismetCompiler", "Kismet", "BlueprintGraph", "ContentBrowser", "PropertyEditor", ] )
57 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AnimationBlueprintEditor", } )
```

<a id="sym-2886"></a>

## AnimationBlueprintEditor

Source/Editor/AnimationBlueprintEditor/AnimationBlueprintEditor.Build.cs, строка 8 · method

```
AnimationBlueprintEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–61

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "SkeletonEditor", "MessageLog" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "Core", "CoreUObject", "Slate", "SlateCore", "EditorStyle", "Engine", "UnrealEd", "GraphEditor", "InputCore", "KismetWidgets", "AnimGraph", "AnimGraphRuntime", "PropertyEditor", "EditorWidgets", "BlueprintGraph", "RHI", "KismetCompiler", "ToolMenus", "AnimGraphRuntime", } )
42 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "ContentBrowser", "Documentation", "MainFrame", "DesktopPlatform", "SkeletonEditor", "AssetTools", "AnimationEditor", } )
54 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Kismet", "Persona", "EditorFramework" } )
```

<a id="sym-2887"></a>

## AnimationBlueprintLibrary

Source/Editor/AnimationBlueprintLibrary/AnimationBlueprintLibrary.build.cs, строка 8 · method

```
AnimationBlueprintLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TimeManagement" } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AnimGraph", "Engine", "BlueprintGraph", "UnrealEd", } )
```

<a id="sym-2888"></a>

## AnimationEditMode

Source/Editor/AnimationEditMode/AnimationEditMode.Build.cs, строка 8 · method

```
AnimationEditMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–20

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "EditorInteractiveToolsFramework", "InteractiveToolsFramework", } )
```

<a id="sym-2889"></a>

## AnimationEditor

Source/Editor/AnimationEditor/AnimationEditor.Build.cs, строка 8 · method

```
AnimationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–49

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "Persona", "SkeletonEditor", "Kismet", "AnimGraph", "ToolMenus", "TypedElementRuntime" } )
30 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "PropertyEditor", "SequenceRecorder", } )
37 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Persona", } )
43 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PropertyEditor", "SequenceRecorder", } )
```

<a id="sym-2890"></a>

## AnimationEditorWidgets

Source/Editor/AnimationEditorWidgets/AnimationEditorWidgets.Build.cs, строка 8 · method

```
AnimationEditorWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "SlateCore", "InputCore", "ToolWidgets", "AnimationCore", "ApplicationCore", "PropertyEditor", "WidgetRegistration", "ToolMenus", } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "CoreUObject", "UnrealEd", "GraphEditor", } )
```

<a id="sym-2891"></a>

## AnimationModifiers

Source/Editor/AnimationModifiers/AnimationModifiers.Build.cs, строка 8 · method

```
AnimationModifiers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "MainFrame", "PropertyEditor", "AssetTools", "ClassViewer", "AssetRegistry", "AnimationBlueprintLibrary", "DeveloperSettings", "ContentBrowser", "ToolMenus" } )
```

<a id="sym-2892"></a>

## AnimationSettings

Source/Editor/AnimationSettings/AnimationSettings.Build.cs, строка 7 · method

```
AnimationSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–18

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string [] { "Core", "CoreUObject", "AssetRegistry", "Engine", "SharedSettingsWidgets" } )
```

<a id="sym-2893"></a>

## AssetDefinition

Source/Editor/AssetDefinition/AssetDefinition.Build.cs, строка 9 · method

```
AssetDefinition(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–33

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "AssetRegistry", "Engine", "InputCore", "Slate", "SlateCore", "EditorSubsystem" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { } )
29 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
```

<a id="sym-2894"></a>

## AssetTagsEditor

Source/Editor/AssetTagsEditor/AssetTagsEditor.Build.cs, строка 8 · method

```
AssetTagsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–19

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", } )
```

<a id="sym-2895"></a>

## AudioEditor

Source/Editor/AudioEditor/AudioEditor.Build.cs, строка 9 · method

```
AudioEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–133

```
11 Вызывает PrivateDependencyModuleNames.AddRange ( new string[] { "AudioExtensions", "AudioLinkEngine", "DeveloperSettings", "EditorSubsystem", "GameProjectGeneration", "ToolMenus", "ToolWidgets", "UMG", "UMGEditor", } )
27 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "ApplicationCore", "AssetDefinition", "AudioMixer", "ClassViewer", "ContentBrowser", "Core", "CoreUObject", "DetailCustomizations", "EditorFramework", "Engine", "GraphEditor", "InputCore", "Kismet", "Landscape", "LevelEditor", "PropertyEditor", "RenderCore", "SignalProcessing", "Slate", "SlateCore", "UnrealEd", } )
55 Вызывает PrivateIncludePathModuleNames.AddRange ( new string[] { "AssetTools", "WorkspaceMenuStructure", } )
65 Вызывает CircularlyReferencedDependentModules.AddRange ( new string[] { "DetailCustomizations", } )
73 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
75   Объявляет — string PlatformName = "Win64";
76   Если Target.Architecture == UnrealArch.Arm64
78     Обновляет PlatformName операцией += с "/arm64"
81   Объявляет — string LibSndFilePath = Target.UEThirdPartyBinariesDirectory + "libsndfile/";
82   Обновляет LibSndFilePath операцией += с PlatformName
84   Вызывает PublicAdditionalLibraries.Add(LibSndFilePath + "/libsndfile-1.lib")
85   Вызывает PublicDelayLoadDLLs.Add("libsndfile-1.dll")
86   Вызывает PublicIncludePathModuleNames.Add("UELibSampleRate")
88   Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/libsndfile/" + PlatformName + "/libsndfile-1.dll")
90   Если Target.Architecture == UnrealArch.Arm64
93     Вызывает PublicDelayLoadDLLs.Add("mpg123.dll")
94     Вызывает RuntimeDependencies.Add("$(EngineDir)/Binaries/ThirdParty/libsndfile/" + PlatformName + "/mpg123.dll")
97   Вызывает PublicDefinitions.Add("WITH_SNDFILE_IO=1")
98   Вызывает PublicDefinitions.Add("ENABLE_AUDIO_DEVICE_EDITOR_SETTINGS=1")
100 Иначе
100   Если Target.IsInPlatformGroup(UnrealPlatformGroup.Apple)
102     Объявляет — string PlatformName = "Mac/";
103     Объявляет — string LibFilename = "libsndfile.1.dylib";
104     Объявляет — string LibFolder = "libsndfile/";
105     Объявляет — string LibSndFilePath = Path.Combine(Target.UEThirdPartyBinariesDirectory, LibFolder, PlatformName, LibFilename);
107     Вызывает PublicDelayLoadDLLs.Add(LibSndFilePath)
108     Вызывает PublicIncludePathModuleNames.Add("UELibSampleRate")
109     Вызывает RuntimeDependencies.Add(LibSndFilePath)
111     Вызывает PublicDefinitions.Add("WITH_SNDFILE_IO=1")
112     Вызывает PublicDefinitions.Add("ENABLE_AUDIO_DEVICE_EDITOR_SETTINGS=0")
114   Иначе
114     Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
116       Объявляет — string PlatformName = "Linux/";
117       Объявляет — string LibFilename = "libsndfile.so.1";
118       Объявляет — string LibFolder = "libsndfile/";
119       Объявляет — string LibSndFilePath = Path.Combine(Target.UEThirdPartyBinariesDirectory, LibFolder, PlatformName, LibFilename);
121       Вызывает PublicDelayLoadDLLs.Add(LibSndFilePath)
122       Вызывает PublicIncludePathModuleNames.Add("UELibSampleRate")
123       Вызывает RuntimeDependencies.Add(LibSndFilePath)
125       Вызывает PublicDefinitions.Add("WITH_SNDFILE_IO=1")
126       Вызывает PublicDefinitions.Add("ENABLE_AUDIO_DEVICE_EDITOR_SETTINGS=0")
129     Иначе
130       Вызывает PublicDefinitions.Add("WITH_SNDFILE_IO=0")
131       Вызывает PublicDefinitions.Add("ENABLE_AUDIO_DEVICE_EDITOR_SETTINGS=0")
```

<a id="sym-2896"></a>

## BehaviorTreeEditor

Source/Editor/BehaviorTreeEditor/BehaviorTreeEditor.Build.cs, строка 8 · method

```
BehaviorTreeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–34

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AIGraph", "AIModule", "ApplicationCore", "AssetDefinition", "Core", "CoreUObject", "EditorWidgets", "Engine", "GraphEditor", "GameplayTags", "InputCore", "KismetWidgets", "PropertyEditor", "RewindDebuggerInterface", "Slate", "SlateCore", "ToolMenus", "TraceServices", "UnrealEd", } )
```

<a id="sym-2897"></a>

## BlueprintEditorLibrary

Source/Editor/BlueprintEditorLibrary/BlueprintEditorLibrary.Build.cs, строка 9 · method

```
BlueprintEditorLibrary(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–31

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "BlueprintGraph" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AnimGraph", "CoreUObject", "Engine", "Json", "JsonUtilities", "KismetCompiler", "UnrealEd", } )
```

<a id="sym-2898"></a>

## BlueprintGraph

Source/Editor/BlueprintGraph/BlueprintGraph.Build.cs, строка 9 · method

```
BlueprintGraph(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–50

```
11 Записывает в OverridePackageType значение PackageOverrideType.EngineDeveloper
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "DeveloperSettings" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "KismetCompiler", "EditorFramework", "UnrealEd", "GraphEditor", "SlateCore", "Kismet", "KismetWidgets", "PropertyEditor", "ToolMenus", "AssetTools", "EditorSubsystem", "UMG", } )
42 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "KismetCompiler", "UnrealEd", "GraphEditor", "Kismet", } )
```

<a id="sym-2899"></a>

## Blutility

Source/Editor/Blutility/Blutility.Build.cs, строка 8 · method

```
Blutility(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–54

```
10 Вызывает PrivateIncludePathModuleNames.Add("AssetTools")
12 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "EditorSubsystem", "MainFrame" })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationController", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "Kismet", "AssetDefinition", "AssetRegistry", "AssetTools", "WorkspaceMenuStructure", "ContentBrowser", "ContentBrowserData", "ClassViewer", "CollectionManager", "PropertyEditor", "BlueprintGraph", "Json", "JsonUtilities", "UMG", "UMGEditor", "KismetCompiler", "ToolMenus", "ToolWidgets", "RHI", "RenderCore", "ImageWrapper", "ImageWriteQueue", "DeveloperSettings", "EditorToolEvents" } )
```

<a id="sym-2900"></a>

## CSVtoSVG

Source/Editor/CSVtoSVG/CSVtoSVG.Build.cs, строка 8 · method

```
CSVtoSVG(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorConfig", } )
16 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "ContentBrowserData", "Settings", } )
37 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "EditorWidgets", } )
```

<a id="sym-2901"></a>

## ClassViewer

Source/Editor/ClassViewer/ClassViewer.Build.cs, строка 8 · method

```
ClassViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "EditorWidgets", "GameProjectGeneration", "WorkspaceMenuStructure" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "PropertyEditor", "ContentBrowserData", "Settings", } )
37 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "EditorWidgets", "GameProjectGeneration", } )
```

<a id="sym-2902"></a>

## ClothPainter

Source/Editor/ClothPainter/ClothPainter.Build.cs, строка 8 · method

```
ClothPainter(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "MainFrame", "PropertyEditor", "Kismet", "AssetTools", "ClassViewer", "SkeletalMeshEditor", "AssetRegistry", "MeshPaint", "ClothingSystemRuntimeCommon", "ClothingSystemRuntimeNv", "ClothingSystemRuntimeInterface", "ClothingSystemEditorInterface", "SkeletalMeshEditor", "AdvancedPreviewScene", "ToolMenus", "EditorWidgets", "ToolWidgets", } )
```

<a id="sym-2903"></a>

## ClothingSystemEditor

Source/Editor/ClothingSystemEditor/ClothingSystemEditor.Build.cs, строка 9 · method

```
ClothingSystemEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–42

```
11 Вызывает PublicIncludePathModuleNames.Add("UnrealEd")
12 Вызывает PublicIncludePathModuleNames.Add("ClothingSystemRuntimeInterface")
13 Вызывает PublicIncludePathModuleNames.Add("ClothingSystemRuntimeNv")
14 Вызывает PublicIncludePathModuleNames.Add("ClothingSystemEditorInterface")
15 Вызывает PublicIncludePathModuleNames.Add("Persona")
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "RenderCore" } )
25 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ClothingSystemRuntimeInterface", "ClothingSystemRuntimeCommon", "ClothingSystemRuntimeNv", "ContentBrowser", "EditorFramework", "UnrealEd", "SlateCore", "Slate", "ClothingSystemEditorInterface" } )
41 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-2904"></a>

## ClothingSystemEditorInterface

Source/Editor/ClothingSystemEditorInterface/ClothingSystemEditorInterface.Build.cs, строка 9 · method

```
ClothingSystemEditorInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–23

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject" } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ClothingSystemRuntimeInterface" } )
```

<a id="sym-2905"></a>

## CommonMenuExtensions

Source/Editor/CommonMenuExtensions/CommonMenuExtensions.Build.cs, строка 9 · method

```
CommonMenuExtensions(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–38

```
11 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
16 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "InputCore", "Slate", "SlateCore", "Engine", "UnrealEd", "ToolMenus", } )
33 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-2906"></a>

## ComponentVisualizers

Source/Editor/ComponentVisualizers/ComponentVisualizers.Build.cs, строка 8 · method

```
ComponentVisualizers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "LevelEditor", "PropertyEditor", "AIModule", "ViewportInteraction" } )
```

<a id="sym-2907"></a>

## ConfigEditor

Source/Editor/ConfigEditor/ConfigEditor.Build.cs, строка 8 · method

```
ConfigEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–52

```
10 Вызывает PublicIncludePaths.AddRange( new string[] { "Editor/ConfigEditor/Public/PropertyVisualization", } )
16 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "PropertyEditor", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PropertyEditor", "Slate", "SlateCore", "SourceControl", "TargetPlatform", } )
35 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "PropertyEditor", } )
43 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-2908"></a>

## ContentBrowser

Source/Editor/ContentBrowser/ContentBrowser.Build.cs, строка 8 · method

```
ContentBrowser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–71

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MainFrame", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AppFramework", "Core", "CoreUObject", "Documentation", "DeveloperSettings", "ApplicationCore", "InputCore", "EditorConfig", "Engine", "Slate", "SlateCore", "EditorStyle", "AssetTools", "ContentBrowserData", "SourceControl", "SourceControlWindows", "WorkspaceMenuStructure", "EditorFramework", "UnrealEd", "EditorWidgets", "Projects", "AddContentDialog", "DesktopPlatform", "AssetRegistry", "AssetTagsEditor", "ToolMenus", "StatusBar", "ToolWidgets", "TelemetryUtils", "TypedElementFramework" } )
54 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PropertyEditor", "PackagesDialog", "CollectionManager", "GameProjectGeneration", "MainFrame" } )
64 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AssetTools", "CollectionManager", "ContentBrowserData", } )
```

<a id="sym-2909"></a>

## ContentBrowserData

Source/Editor/ContentBrowserData/ContentBrowserData.Build.cs, строка 8 · method

```
ContentBrowserData(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–35

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "EditorSubsystem", "UnrealEd", "Projects", } )
23 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "CollectionManager", } )
29 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "SlateCore", } )
```

<a id="sym-2910"></a>

## CurveAssetEditor

Source/Editor/CurveAssetEditor/CurveAssetEditor.Build.cs, строка 8 · method

```
CurveAssetEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Вызывает PublicIncludePathModuleNames.Add("LevelEditor")
11 Вызывает PublicIncludePathModuleNames.Add("WorkspaceMenuStructure")
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CurveEditor", "Engine", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "InputCore", "TimeManagement", } )
28 Вызывает DynamicallyLoadedModuleNames.Add("WorkspaceMenuStructure")
```

<a id="sym-2911"></a>

## CurveEditor

Source/Editor/CurveEditor/CurveEditor.Build.cs, строка 8 · method

```
CurveEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AppFramework", "Core", "CoreUObject", "EditorFramework", "Engine", "InputCore", "PropertyEditor", "Slate", "SlateCore", "TimeManagement", "UMG", "UnrealEd", "ToolMenus", "TraceLog" } )
30 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "SequencerWidgets" } )
```

<a id="sym-2912"></a>

## CurveTableEditor

Source/Editor/CurveTableEditor/CurveTableEditor.Build.cs, строка 8 · method

```
CurveTableEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–29

```
10 Вызывает PublicIncludePathModuleNames.Add("LevelEditor")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CurveEditor", "EditorFramework", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "EditorWidgets", "ToolWidgets", } )
28 Вызывает DynamicallyLoadedModuleNames.Add("WorkspaceMenuStructure")
```

<a id="sym-2913"></a>

## DataHierarchyEditor

Source/Editor/DataHierarchyEditor/DataHierarchyEditor.Build.cs, строка 8 · method

```
DataHierarchyEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorWidgets", "SlateCore" } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Slate", "UnrealEd", "ToolMenus", "ToolWidgets", "InputCore" } )
```

<a id="sym-2914"></a>

## DataLayerEditor

Source/Editor/DataLayerEditor/DataLayerEditor.Build.cs, строка 8 · method

```
DataLayerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "EditorWidgets", "EditorSubsystem", "PropertyEditor", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "SceneOutliner", "ToolMenus", "AssetTools", "ContentBrowserData" } )
32 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-2915"></a>

## DataTableEditor

Source/Editor/DataTableEditor/DataTableEditor.Build.cs, строка 8 · method

```
DataTableEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Вызывает PublicIncludePathModuleNames.Add("LevelEditor")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "InputCore", "Slate", "SlateCore", "PropertyEditor", "EditorFramework", "UnrealEd", "Json", "DeveloperSettings", "ToolMenus" } )
30 Вызывает DynamicallyLoadedModuleNames.Add("WorkspaceMenuStructure")
```

<a id="sym-2916"></a>

## DerivedDataEditor

Source/Editor/DerivedDataEditor/DerivedDataEditor.Build.cs, строка 7 · method

```
DerivedDataEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–40

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "OutputLog", "DerivedDataCache", "EditorSubsystem", "WorkspaceMenuStructure", "MessageLog", "ToolWidgets", "DerivedDataWidgets" })
30 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", })
36 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
39 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2917"></a>

## DerivedDataWidgets

Source/Editor/DerivedDataWidgets/DerivedDataWidgets.Build.cs, строка 8 · method

```
DerivedDataWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "ToolMenus", "OutputLog", "DerivedDataCache", "EditorSubsystem", "WorkspaceMenuStructure", "MessageLog", "ToolWidgets" })
30 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", })
36 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
39 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2918"></a>

## DetailCustomizations

Source/Editor/DetailCustomizations/DetailCustomizations.Build.cs, строка 8 · method

```
DetailCustomizations(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–101

```
10 Вызывает PublicDependencyModuleNames.AddRange(new string[] { "Slate", "PropertyEditor" })
12 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AdvancedWidgets", "AppFramework", "Core", // "AudioEditor", "CoreUObject", "ApplicationCore", "DesktopWidgets", "Engine", "Landscape", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "EditorWidgets", "Kismet", "KismetWidgets", "MovieSceneCapture", "MovieSceneTools", "MovieSceneTracks", "Sequencer", "MovieScene", "TimeManagement", "SharedSettingsWidgets", "ContentBrowser", "BlueprintGraph", "GraphEditor", "AnimGraph", "PropertyEditor", "LevelEditor", "DesktopPlatform", "ClassViewer", "TargetPlatform", "ExternalImagePicker", "MoviePlayer", "SourceControl", "InternationalizationSettings", "SourceCodeAccess", "RHI", "HardwareTargeting", "NavigationSystem", "AIModule", "ConfigEditor", "CinematicCamera", "ComponentVisualizers", "SkeletonEditor", "LevelSequence", "AdvancedPreviewScene", "AudioSettingsEditor", "HeadMountedDisplay", "DataTableEditor", "ToolMenus", "PhysicsCore", "RenderCore", "ToolWidgets", "MaterialEditor", "VirtualTexturingEditor", "Json", "JsonUtilities", "SettingsEditor", "ShaderPlatformConfigEditor", } )
80 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Media", "LandscapeEditor", "Layers", "GameProjectGeneration", "MeshMergeUtilities", "MeshReductionInterface", "GeometryProcessingInterfaces" } )
92 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Layers", "GameProjectGeneration", "MeshMergeUtilities", "MeshReductionInterface", "GeometryProcessingInterfaces" } )
```

<a id="sym-2919"></a>

## DeviceProfileEditor

Source/Editor/DeviceProfileEditor/DeviceProfileEditor.Build.cs, строка 8 · method

```
DeviceProfileEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
10 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "UnrealEd" } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "WorkspaceMenuStructure", "PropertyEditor", "SourceControl", "TargetPlatform", "SharedSettingsWidgets", } )
32 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", } )
```

<a id="sym-2920"></a>

## DeviceProfileServices

Source/Editor/DeviceProfileServices/DeviceProfileServices.Build.cs, строка 9 · method

```
DeviceProfileServices(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–32

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "Json", "JsonUtilities", })
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "TargetPlatform", "DesktopPlatform", "EditorFramework", "UnrealEd", "PIEPreviewDeviceSpecification", })
29 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
```

<a id="sym-2921"></a>

## DistCurveEditor

Source/Editor/DistCurveEditor/DistCurveEditor.Build.cs, строка 8 · method

```
DistCurveEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–34

```
10 Вызывает PublicIncludePathModuleNames.Add("UnrealEd")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "Core", "CoreUObject", "Engine", "RenderCore", "InputCore", "Slate", "SlateCore", "LevelEditor", "EditorFramework", "UnrealEd" } )
28 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "PropertyEditor" } )
```

<a id="sym-2922"></a>

## Documentation

Source/Editor/Documentation/Documentation.Build.cs, строка 8 · method

```
Documentation(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–60

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "MainFrame" // ... add other public dependencies that you statically link with here ... } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "DeveloperSettings", "Projects", "EditorFramework", "UnrealEd", "Analytics", "SourceCodeAccess", "SourceControl", "ContentBrowser", "DesktopPlatform", "ToolWidgets", } )
41 Вызывает CircularlyReferencedDependentModules.AddRange( [ "ContentBrowser", "SourceControl", ])
47 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MessageLog" } )
54 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessageLog" } )
```

<a id="sym-2923"></a>

## EditorConfig

Source/Editor/EditorConfig/EditorConfig.Build.cs, строка 8 · method

```
EditorConfig(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–23

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorSubsystem", "Engine", "Json", "UnrealEd", } )
```

<a id="sym-2924"></a>

## EditorFramework

Source/Editor/EditorFramework/EditorFramework.Build.cs, строка 8 · method

```
EditorFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Slate", "SlateCore", "ToolMenus" } )
24 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorSubsystem", "InteractiveToolsFramework", "TypedElementFramework", "TypedElementRuntime", } )
```

<a id="sym-2925"></a>

## EditorSettingsViewer

Source/Editor/EditorSettingsViewer/EditorSettingsViewer.Build.cs, строка 8 · method

```
EditorSettingsViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "CurveEditor", "EditorFramework", "Engine", "GraphEditor", "InputBindingEditor", "MessageLog", "SettingsEditor", "Slate", "SlateCore", "UnrealEd", "InternationalizationSettings", "BlueprintGraph", "Analytics", "VREditor", "ToolMenus" } )
37 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
```

<a id="sym-2926"></a>

## EditorStyle

Source/Editor/EditorStyle/EditorStyle.Build.cs, строка 8 · method

```
EditorStyle(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–54

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Если !Target.bCompileAgainstEditor
15   Выбрасывает исключение — throw new BuildException("Unable to instantiate EditorStyle module for non-editor targets.");
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "UnrealEd", "EditorFramework" } )
34 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", "PropertyEditor" } )
42 Объявляет — bool IsDesktopPlatformType = Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Win64 || Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Mac || Target.Platform == UnrealBuildTool.UnrealTargetPlatform.Linux || Target.Platform == UnrealBuildTool.UnrealTargetPlatform.LinuxArm64;
46 Если Target.bCompileAgainstEditor || (Target.Type == TargetType.Program && IsDesktopPlatformType)
48   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", } )
```

<a id="sym-2927"></a>

## EditorSubsystem

Source/Editor/EditorSubsystem/EditorSubsystem.Build.cs, строка 8 · method

```
EditorSubsystem(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–17

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", })
```

<a id="sym-2928"></a>

## EditorToolEvents

Source/Editor/EditorToolEvents/EditorToolEvents.Build.cs, строка 8 · method

```
EditorToolEvents(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–51

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicIncludePaths.AddRange( new string[] { // ... add public include paths required here ... } )
19 Вызывает PrivateIncludePaths.AddRange( new string[] { // ... add other private include paths required here ... } )
26 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" // ... add other public dependencies that you statically link with here ... } )
35 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "SlateCore", "Slate", "Json" } )
45 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-2929"></a>

## EditorWidgets

Source/Editor/EditorWidgets/EditorWidgets.Build.cs, строка 8 · method

```
EditorWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PrivateIncludePathModuleNames.Add("AssetRegistry")
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "CoreUObject", "ToolWidgets", "EditorConfig", "AssetDefinition", } )
30 Вызывает DynamicallyLoadedModuleNames.Add("AssetRegistry")
```

<a id="sym-2930"></a>

## EnvironmentLightingViewer

Source/Editor/EnvironmentLightingViewer/EnvironmentLightingViewer.Build.cs, строка 8 · method

```
EnvironmentLightingViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "WorkspaceMenuStructure" } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "Settings", } )
29 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "EditorWidgets", } )
```

<a id="sym-2931"></a>

## EditorInteractiveToolsFramework

Source/Editor/Experimental/EditorInteractiveToolsFramework/EditorInteractiveToolsFramework.Build.cs, строка 8 · method

```
EditorInteractiveToolsFramework(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–53

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
15 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "InteractiveToolsFramework", "TypedElementFramework", "UnrealEd", // ... add other public dependencies that you statically link with here ... } )
26 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "DeveloperSettings", "Engine", "RenderCore", "Slate", "SlateCore", "InputCore", "EditorFramework", "ContentBrowser", "ApplicationCore", "Json", "JsonUtilities", "MeshDescription", "StaticMeshDescription", "EditorSubsystem", "PropertyEditor", "ToolWidgets", "TypedElementRuntime", "AnimationCore", "ViewportSnapping", // For ISnappingPolicy support "WorkspaceMenuStructure", // ... add private dependencies that you statically link with here ... } )
```

<a id="sym-2932"></a>

## FoliageEdit

Source/Editor/FoliageEdit/FoliageEdit.build.cs, строка 8 · method

```
FoliageEdit(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "EditorFramework", "EditorSubsystem", "UnrealEd", "Slate", "SlateCore", "RenderCore", "LevelEditor", "SceneOutliner", "Landscape", "PropertyEditor", "DetailCustomizations", "AssetTools", "Foliage", "DataLayerEditor", "EditorWidgets", "ToolWidgets", } )
```

<a id="sym-2933"></a>

## FontEditor

Source/Editor/FontEditor/FontEditor.Build.cs, строка 8 · method

```
FontEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–43

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "AssetRegistry", "Core", "CoreUObject", "ContentBrowser", "DesktopPlatform", "DesktopWidgets", "Engine", "InputCore", "RenderCore", "Slate", "SlateCore", "UnrealEd", "PropertyEditor", "EditorStyle", } )
30 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "EditorFramework", } )
36 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "WorkspaceMenuStructure", "MainFrame", } )
```

<a id="sym-2934"></a>

## GameProjectGeneration

Source/Editor/GameProjectGeneration/GameProjectGeneration.Build.cs, строка 8 · method

```
GameProjectGeneration(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–72

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "HardwareTargeting", } )
19 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "ContentBrowser", "MainFrame", } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "ApplicationCore", "AppFramework", "AssetTools", "ClassViewer", "Core", "CoreUObject", "Engine", "EngineSettings", "InputCore", "Projects", "RenderCore", "Slate", "SlateCore", "EditorWidgets", "ToolWidgets", "SourceControl", "TargetPlatform", "EditorFramework", "EditorSubsystem", "UnrealEd", "DesktopPlatform", "LauncherPlatform", "AddContentDialog", "AudioMixer", "AudioMixerCore", "ContentBrowserData" } )
59 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "ContentBrowser", "Documentation", "MainFrame", } )
68 Если Target.bWithLiveCoding
70   Вызывает PrivateIncludePathModuleNames.Add("LiveCoding")
```

<a id="sym-2935"></a>

## GameplayDebuggerEditor

Source/Editor/GameplayDebugger/GameplayDebuggerEditor.Build.cs, строка 8 · method

```
GameplayDebuggerEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–53

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", })
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RenderCore", "InputCore", "SlateCore", "Slate", "DeveloperSettings", })
26 Если Target.Configuration != UnrealTargetConfiguration.Shipping
28   Вызывает PrivateDependencyModuleNames.Add("DrawPrimitiveDebugger")
36 Если Target.bBuildEditor
38   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "LevelEditor", "PropertyEditor", "GameplayDebugger" })
49 Если Target.bUseGameplayDebuggerCore
51   Записывает в PrecompileForTargets значение PrecompileTargetsType.Any
```

<a id="sym-2936"></a>

## GameplayTasksEditor

Source/Editor/GameplayTasksEditor/GameplayTasksEditor.Build.cs, строка 8 · method

```
GameplayTasksEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–25

```
10 Записывает в OverridePackageType значение PackageOverrideType.EngineDeveloper
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { // ... add private dependencies that you statically link with here ... "Core", "CoreUObject", "Engine", "GameplayTasks", "BlueprintGraph", "KismetCompiler", "UnrealEd", } )
```

<a id="sym-2937"></a>

## GraphEditor

Source/Editor/GraphEditor/GraphEditor.Build.cs, строка 8 · method

```
GraphEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–64

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "ClassViewer", "StructViewer", "MaterialEditor" } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorWidgets", "EditorFramework", "UnrealEd", "AssetRegistry", "Kismet", "KismetCompiler", "KismetWidgets", "BlueprintGraph", "Documentation", "Persona", "PropertyEditor", "RenderCore", "RHI", "ToolMenus", "ToolWidgets", } )
49 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "ContentBrowser", "ClassViewer", "StructViewer", } )
58 Вызывает CircularlyReferencedDependentModules.AddRange( [ "Kismet", "Persona", ] )
```

<a id="sym-2938"></a>

## HardwareTargeting

Source/Editor/HardwareTargeting/HardwareTargeting.Build.cs, строка 8 · method

```
HardwareTargeting(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "InputCore", "SlateCore", "Slate", "EditorFramework", "UnrealEd", "EditorWidgets", "Settings", "EngineSettings", } )
```

<a id="sym-2939"></a>

## HierarchicalLODOutliner

Source/Editor/HierarchicalLODOutliner/HierarchicalLODOutliner.Build.cs, строка 8 · method

```
HierarchicalLODOutliner(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–51

```
10 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
12 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "InputCore", "CoreUObject", "RHI", "RenderCore", "Slate", "Engine", "UnrealEd", "PropertyEditor", "HierarchicalLODUtilities", } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
35 Если Target.bBuildEditor == true
37   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "SlateCore", "ToolMenus", } )
45   Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "UnrealEd" } )
```

<a id="sym-2940"></a>

## InputBindingEditor

Source/Editor/InputBindingEditor/InputBindingEditor.Build.cs, строка 8 · method

```
InputBindingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DeveloperSettings", "Slate", "SlateCore", "InputCore", "Engine", "EditorFramework", "UnrealEd", "PropertyEditor", "Settings", "SettingsEditor", } )
```

<a id="sym-2941"></a>

## InputBindingSettingsViewer

Source/Editor/InputBindingSettingsViewer/InputBindingSettingsViewer.Build.cs, строка 7 · method

```
InputBindingSettingsViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "EditorFramework", "SettingsEditor", "UnrealEd", "Slate", "SlateCore", } )
```

<a id="sym-2942"></a>

## InternationalizationSettings

Source/Editor/InternationalizationSettings/InternationalizationSettings.Build.cs, строка 8 · method

```
InternationalizationSettings(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–34

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", "AppFramework", "PropertyEditor", "Localization", } )
24 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
29 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "SettingsEditor" } )
```

<a id="sym-2943"></a>

## JsonUtilitiesEditor

Source/Editor/JsonUtilitiesEditor/JsonUtilitiesEditor.Build.cs, строка 7 · method

```
JsonUtilitiesEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–30

```
9 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "UnrealEd", "Slate", "SlateCore", "Json", "JsonUtilities", "BlueprintGraph", "AssetTools", } )
27 Вызывает PrivateIncludePaths.Add( System.IO.Path.Combine(GetModuleDirectory("JsonUtilities"), "Private") )
```

<a id="sym-2944"></a>

## Kismet

Source/Editor/Kismet/Kismet.Build.cs, строка 8 · method

```
Kismet(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–99

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "BlueprintRuntime", "ClassViewer", "Analytics", "LevelEditor", "GameProjectGeneration", "SourceCodeAccess", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "Core", "CoreUObject", "FieldNotification", "ApplicationCore", "Slate", "SlateCore", "EditorStyle", "EditorWidgets", "Engine", "Json", "Merge", "MessageLog", "EditorFramework", "UnrealEd", "GraphEditor", "KismetWidgets", "KismetCompiler", "BlueprintGraph", "BlueprintEditorLibrary", "AnimGraph", "PropertyEditor", "SourceControl", "SharedSettingsWidgets", "InputCore", "EngineSettings", "Projects", "JsonUtilities", "DesktopPlatform", "HotReload", "JsonObjectGraph", "UMGEditor", "UMG", // for SBlueprintDiff "WorkspaceMenuStructure", "DeveloperSettings", "ToolMenus", "Sockets", "SubobjectEditor", "SubobjectDataInterface", "ToolWidgets", "TraceLog", "GameplayTags", "InteractiveToolsFramework", "TypedElementRuntime" } )
75 Если Target.bWithLiveCoding
77   Вызывает PrivateDependencyModuleNames.Add("LiveCoding")
80 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "BlueprintRuntime", "ClassViewer", "Documentation", "GameProjectGeneration", } )
90 Вызывает CircularlyReferencedDependentModules.AddRange( [ "BlueprintGraph", "UMGEditor", "Merge", "KismetCompiler", "SubobjectEditor", ] )
```

<a id="sym-2945"></a>

## KismetCompiler

Source/Editor/KismetCompiler/KismetCompiler.Build.cs, строка 8 · method

```
KismetCompiler(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "FieldNotification", "InputCore", "EditorFramework", "UnrealEd", "MovieScene", //"MovieSceneTools", "BlueprintGraph", "AnimGraph", "MessageLog", "Kismet", "ScriptDisassembler", } )
```

<a id="sym-2946"></a>

## KismetWidgets

Source/Editor/KismetWidgets/KismetWidgets.Build.cs, строка 8 · method

```
KismetWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–48

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "BlueprintGraph", "ContentBrowserData", "ClassViewer", "ToolWidgets", "EditorWidgets", } )
28 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "ContentBrowser", "AssetTools", } )
35 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "ContentBrowser", "AssetTools", } )
43 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "BlueprintGraph", } )
```

<a id="sym-2947"></a>

## LandscapeEditor

Source/Editor/LandscapeEditor/LandscapeEditor.Build.cs, строка 8 · method

```
LandscapeEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–82

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json", "ApplicationCore", "Documentation", "Slate", "SlateCore", "Engine", "Landscape", "LandscapeEditorUtilities", "RenderCore", "RHI", "InputCore", "ImageCore", "EditorFramework", "UnrealEd", "PropertyEditor", "ImageWrapper", "EditorWidgets", "Foliage", "ToolMenus", "ToolWidgets", "SourceControl", "DirectoryWatcher", "DeveloperSettings", "PlacementMode", "CQTest", "NavigationSystem", "VirtualTexturingEditor", "EditorInteractiveToolsFramework", } )
46 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MainFrame", "DesktopPlatform", "AssetTools", "LevelEditor" } )
55 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "DesktopPlatform", } )
62 Если Target.Platform == UnrealTargetPlatform.Win64
67   Если Target.WindowsPlatform.bNeedsLegacyStdioDefinitionsLib
69     Вызывает PublicSystemLibraries.Add("legacy_stdio_definitions.lib")
74 Если Target.Platform == UnrealTargetPlatform.Win64 || Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
76   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "Kiss_FFT")
79 Иначе
80   Вызывает PublicDefinitions.Add("WITH_KISSFFT=0")
```

<a id="sym-2948"></a>

## LandscapeEditorUtilities

Source/Editor/LandscapeEditorUtilities/LandscapeEditorUtilities.Build.cs, строка 8 · method

```
LandscapeEditorUtilities(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–18

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "Landscape", } )
```

<a id="sym-2949"></a>

## Layers

Source/Editor/Layers/Layers.Build.cs, строка 8 · method

```
Layers(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–34

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "UnrealEd", "SceneOutliner", } )
23 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PropertyEditor", } )
29 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "UnrealEd", } )
```

<a id="sym-2950"></a>

## LevelEditor

Source/Editor/LevelEditor/LevelEditor.Build.cs, строка 8 · method

```
LevelEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–138

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "ClassViewer", "MainFrame", "PlacementMode", "SlateReflector", "PortalServices", "MergeActors", "Layers", "WorldBrowser", "NewLevelDialog", "LocalizationDashboard", "TurnkeySupport", } )
30 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "CommonMenuExtensions", "Settings", "ToolWidgets", "UnrealEd", "VREditor", } )
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LevelSequence", "Analytics", "ApplicationCore", "Core", "CoreUObject", "LauncherPlatform", "InputCore", "Slate", "SlateCore", "Engine", "MessageLog", "SourceControl", "SourceControlWindows", "StatsViewer", "EditorFramework", "UnrealEd", "DeviceProfileServices", "ContentBrowser", "SceneOutliner", "ActorPickerMode", "RHI", "Projects", "TypedElementFramework", "TypedElementRuntime", "EngineSettings", "PropertyEditor", "KismetWidgets", "Foliage", "HierarchicalLODOutliner", "HierarchicalLODUtilities", "MaterialShaderQualitySettings", "PixelInspectorModule", "CommonMenuExtensions", "ToolMenus", "StatusBar", "AppFramework", "EditorSubsystem", "EnvironmentLightingViewer", "DesktopPlatform", "DataLayerEditor", "TranslationEditor", "SubobjectEditor", "SubobjectDataInterface", "DerivedDataWidgets", "DerivedDataEditor", "ZenEditor", "EditorWidgets", "ToolWidgets", "UnsavedAssetsTracker", "UncontrolledChangelists", "RenderCore", "DeveloperSettings", "ActionableMessage", "Json", "JsonUtilities", "EditorInteractiveToolsFramework", "InteractiveToolsFramework" } )
102 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "ClassViewer", "DeviceManager", "SettingsEditor", "SlateReflector", "AutomationWindow", "Layers", "WorldBrowser", "WorldPartitionEditor", "AssetTools", "WorkspaceMenuStructure", "NewLevelDialog", "DeviceProfileEditor", "PlacementMode", "HeadMountedDisplay", "VREditor", "Persona", "MergeActors" } )
125 Если Target.bBuildTargetDeveloperTools
127   Вызывает DynamicallyLoadedModuleNames.Add("SessionFrontend")
130 Если Target.bWithLiveCoding
132   Вызывает PrivateIncludePathModuleNames.Add("LiveCoding")
137 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-2951"></a>

## LevelInstanceEditor

Source/Editor/LevelInstanceEditor/LevelInstanceEditor.Build.cs, строка 8 · method

```
LevelInstanceEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–52

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "LevelEditor", "ToolMenus", "PropertyEditor", "NewLevelDialog", "MainFrame", "ContentBrowser", "AssetTools", "ClassViewer", "MessageLog", "EditorWidgets", "DeveloperSettings", "SceneOutliner", "WorldPartitionEditor", "Kismet", "PropertyEditor", "InteractiveToolsFramework", "EditorInteractiveToolsFramework", "TypedElementFramework", "TypedElementRuntime", "SceneOutliner" } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { } )
```

<a id="sym-2952"></a>

## LocalizationCommandletExecution

Source/Editor/LocalizationCommandletExecution/LocalizationCommandletExecution.Build.cs, строка 8 · method

```
LocalizationCommandletExecution(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–33

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "Engine", "DesktopPlatform", "SourceControl", "Localization", } )
```

<a id="sym-2953"></a>

## LocalizationDashboard

Source/Editor/LocalizationDashboard/LocalizationDashboard.Build.cs, строка 8 · method

```
LocalizationDashboard(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–49

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "PropertyEditor", "Localization" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Engine", "Slate", "SlateCore", "InputCore", "EditorFramework", "UnrealEd", "DesktopPlatform", "TranslationEditor", "MainFrame", "SourceControl", "SharedSettingsWidgets", "LocalizationCommandletExecution", "LocalizationService", "InternationalizationSettings", "ToolMenus", "WorkspaceMenuStructure", } )
42 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "LocalizationService", "MainFrame", "TranslationEditor" } )
```

<a id="sym-2954"></a>

## MainFrame

Source/Editor/MainFrame/MainFrame.Build.cs, строка 8 · method

```
MainFrame(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–77

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Documentation", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "EngineSettings", "HTTP", "InputCore", "RHI", "RenderCore", "Slate", "SlateCore", "SourceControl", "SourceControlWindows", "TargetPlatform", "DesktopPlatform", "EditorFramework", "UnrealEd", "WorkspaceMenuStructure", "MessageLog", "UATHelper", "TranslationEditor", "Projects", "DeviceProfileEditor", "UndoHistoryEditor", "Analytics", "ToolMenus", "LauncherServices", "InterchangeCore", "InterchangeEngine", "ToolWidgets", "WebBrowser", } )
54 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "LauncherPlatform", "GameProjectGeneration", "ProjectTargetPlatformEditor", "LevelEditor", "Settings", "SourceCodeAccess", "HotReload", } )
66 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "GameProjectGeneration", "ProjectTargetPlatformEditor", "LevelEditor", "SourceCodeAccess", "HotReload", "LocalizationDashboard", // not required but causes circular depends issues on Linux/Mac } )
```

<a id="sym-2955"></a>

## MassEntityDebugger

Source/Editor/MassEntityDebugger/MassEntityDebugger.Build.cs, строка 8 · method

```
MassEntityDebugger(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "MassCore", "MassEntity", "SlateCore", "Slate", "WorkspaceMenuStructure", "Projects", "UMG" } )
28 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Json", "ToolWidgets" } )
36 Если Target.bBuildEditor == true
38   Вызывает PublicDependencyModuleNames.AddRange( new string[] { "UnrealEd" } )
```

<a id="sym-2956"></a>

## MassEntityEditor

Source/Editor/MassEntityEditor/MassEntityEditor.Build.cs, строка 8 · method

```
MassEntityEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–54

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
14 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MassEntity", "SlateCore", "UnrealEd", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AIGraph", "AssetTools", "ComponentVisualizers", "DetailCustomizations", "EditorSubsystem", "GraphEditor", "InputCore", "KismetWidgets", "MassCore", "MassDeveloper", "Projects", "PropertyEditor", "RenderCore", "RewindDebuggerInterface", "RewindDebuggerRuntimeInterface", "Slate", "ToolMenus", "TraceLog", "TraceServices", } )
49 Если Target.bBuildDeveloperTools == true
51   Вызывает PrivateDependencyModuleNames.Add("MessageLog")
52   Вызывает DynamicallyLoadedModuleNames.Add("MassEntityDebugger")
```

<a id="sym-2957"></a>

## MaterialEditor

Source/Editor/MaterialEditor/MaterialEditor.Build.cs, строка 8 · method

```
MaterialEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–66

```
10 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
15 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "EditorWidgets", "MessageLog", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "ContentBrowser", "ContentBrowserData", "Core", "CoreUObject", "ApplicationCore", "InputCore", "Engine", "Slate", "SlateCore", "EditorStyle", "RenderCore", "RHI", "MaterialUtilities", "PropertyEditor", "EditorFramework", "UnrealEd", "GraphEditor", "AdvancedPreviewScene", "Projects", "AssetRegistry", "ToolMenus", "ToolWidgets", "MainFrame", "Landscape", "Kismet", // for rich diffing machinery which was mostly implemented in the kismet module "SourceControl", "EditorSubsystem", "PhysicsCore" } )
58 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", "SceneOutliner", "ClassViewer", "WorkspaceMenuStructure" } )
```

<a id="sym-2958"></a>

## MergeActors

Source/Editor/MergeActors/MergeActors.Build.cs, строка 8 · method

```
MergeActors(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–50

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "ContentBrowser", "Documentation", "MeshUtilities", "PropertyEditor", "WorkspaceMenuStructure", "MeshReductionInterface", "MeshMergeUtilities", "GeometryProcessingInterfaces" } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "MaterialUtilities", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "ToolWidgets" } )
39 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "ContentBrowser", "Documentation", "MeshUtilities", "MeshMergeUtilities", "MeshReductionInterface", "GeometryProcessingInterfaces" } )
```

<a id="sym-2959"></a>

## MeshPaint

Source/Editor/MeshPaint/MeshPaint.Build.cs, строка 8 · method

```
MeshPaint(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–52

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "Core", "CoreUObject", "DesktopPlatform", "Engine", "InputCore", "RenderCore", "RHI", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "MeshDescription", "StaticMeshDescription", "SourceControl", "PropertyEditor", "MainFrame", } )
39 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "LevelEditor" })
46 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools" } )
```

<a id="sym-2960"></a>

## MirrorDataTableEditor

Source/Editor/MirrorDataTableEditor/MirrorDataTableEditor.Build.cs, строка 8 · method

```
MirrorDataTableEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "SlateCore", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "DataTableEditor", "ToolMenus", "UnrealEd", "AssetTools", "EditorStyle", "SkeletonEditor" } )
```

<a id="sym-2961"></a>

## MovieSceneCaptureDialog

Source/Editor/MovieSceneCaptureDialog/MovieSceneCaptureDialog.Build.cs, строка 8 · method

```
MovieSceneCaptureDialog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–34

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Json", "JsonUtilities", "MovieScene", "MovieSceneCapture", "MovieSceneTools", "PropertyEditor", "SessionServices", "Slate", "SlateCore", "EditorFramework", "UnrealEd", } )
30 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
```

<a id="sym-2962"></a>

## MovieSceneTools

Source/Editor/MovieSceneTools/MovieSceneTools.Build.cs, строка 8 · method

```
MovieSceneTools(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–102

```
10 Вызывает PrivateIncludePaths.AddRange( new string[] { System.IO.Path.Combine(GetModuleDirectory("UnrealEd"), "Private"), //compatibility for FBX importer } )
16 Записывает в OverridePackageType значение PackageOverrideType.EngineDeveloper
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "LevelSequence", "MovieSceneCapture", "UnrealEd", "Sequencer", "EditorWidgets", "SequencerCore", "Constraints" } )
34 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorPickerMode", "AnimationBlueprintLibrary", "AppFramework", "CinematicCamera", "ClassViewer", "DataLayerEditor", "CurveEditor", "DesktopPlatform", "Json", "EditorFramework", "EditorSubsystem", "JsonUtilities", "LiveLinkInterface", "MessageLog", "MovieScene", "MovieSceneTracks", "BlueprintGraph", "Kismet", "KismetCompiler", "GraphEditor", "ContentBrowser", "Slate", "SlateCore", "SceneOutliner", "EditorStyle", "PropertyEditor", "MaterialEditor", "RenderCore", "RHI", "SequenceRecorder", "SequencerCore", "TimeManagement", "ToolWidgets", "AnimationCore", "TimeManagement", "XmlParser", "ToolMenus", "AnimGraphRuntime" } )
77 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "Settings", "MainFrame", "Analytics", } )
87 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "MainFrame", } )
95 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "Sequencer", } )
101 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX")
```

<a id="sym-2963"></a>

## NNEEditor

Source/Editor/NNEEditor/NNEEditor.Build.cs, строка 9 · method

```
NNEEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–72

```
11 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "CoreUObject", "Engine" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DeveloperSettings", "Slate", "SlateCore", "UnrealEd", "AssetTools", "NNE" } )
32 Объявляет — string SharedLibPath = Path.Combine(ModuleDirectory, "Bin", Target.Platform.ToString());
34 Если Target.Platform == UnrealTargetPlatform.Win64
36   Объявляет — string ArchPath = (Target.Architecture == UnrealArch.Arm64) ? "arm64/" : "";
37   Объявляет — string SharedLibFileName = "NNEEditorOnnxTools.dll";
39   Вызывает PublicDelayLoadDLLs.Add(SharedLibFileName)
41   Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/"+ ArchPath + SharedLibFileName, Path.Combine(SharedLibPath, ArchPath + SharedLibFileName))
43   Вызывает PublicDefinitions.Add("NNEEDITORONNXTOOLS_SUPPORTED")
44   Вызывает PublicDefinitions.Add("NNEEDITORONNXTOOLS_SHAREDLIB_FILENAME=" + SharedLibFileName)
46 Иначе
46   Если Target.Platform == UnrealTargetPlatform.Linux
48     Объявляет — string SharedLibFileName = "libNNEEditorOnnxTools.so";
50     Вызывает PublicDelayLoadDLLs.Add(SharedLibFileName)
52     Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/" + SharedLibFileName, Path.Combine(SharedLibPath, SharedLibFileName))
54     Вызывает PublicDefinitions.Add("NNEEDITORONNXTOOLS_SUPPORTED")
55     Вызывает PublicDefinitions.Add("NNEEDITORONNXTOOLS_SHAREDLIB_FILENAME=" + SharedLibFileName)
57   Иначе
57     Если Target.Platform == UnrealTargetPlatform.Mac
59       Объявляет — string SharedLibFileName = "libNNEEditorOnnxTools.dylib";
65       Вызывает RuntimeDependencies.Add("$(TargetOutputDir)/" + SharedLibFileName, Path.Combine(SharedLibPath, SharedLibFileName))
67       Вызывает PublicDefinitions.Add("NNEEDITORONNXTOOLS_SUPPORTED")
68       Вызывает PublicDefinitions.Add("NNEEDITORONNXTOOLS_SHAREDLIB_FILENAME=" + SharedLibFileName)
71 Вызывает PublicDefinitions.Add("UE_NNEEDITORONNXTOOLS")
```

<a id="sym-2964"></a>

## NewLevelDialog

Source/Editor/NewLevelDialog/NewLevelDialog.Build.cs, строка 8 · method

```
NewLevelDialog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Slate", "SlateCore", "UnrealEd", "ToolWidgets", } )
```

<a id="sym-2965"></a>

## OverlayEditor

Source/Editor/OverlayEditor/OverlayEditor.Build.cs, строка 8 · method

```
OverlayEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–42

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Overlay", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "UnrealEd", "Engine", } )
26 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", } )
32 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", } )
38 Если Target.bBuildEditor
40   Вызывает PrivateIncludePathModuleNames.Add("TargetPlatform")
```

<a id="sym-2966"></a>

## PIEPreviewDeviceProfileSelector

Source/Editor/PIEPreviewDeviceProfileSelector/PIEPreviewDeviceProfileSelector.Build.cs, строка 8 · method

```
PIEPreviewDeviceProfileSelector(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Вызывает PrivateIncludePathModuleNames.Add("Engine")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Json", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PIEPreviewDeviceSpecification", "RHI", "JsonUtilities", "MaterialShaderQualitySettings", "Slate", "SlateCore", "ApplicationCore", "Engine", "EditorFramework", "UnrealEd", } )
```

<a id="sym-2967"></a>

## PIEPreviewDeviceSpecification

Source/Editor/PIEPreviewDeviceSpecification/PIEPreviewDeviceSpecification.Build.cs, строка 8 · method

```
PIEPreviewDeviceSpecification(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–17

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
```

<a id="sym-2968"></a>

## PListEditor

Source/Editor/PListEditor/PListEditor.Build.cs, строка 7 · method

```
PListEditor( ReadOnlyTargetRules Target )
```

Границы Ctags · строки 7–32

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", "DesktopPlatform", "XmlParser", } )
21 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", } )
27 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", } )
```

<a id="sym-2969"></a>

## PackagesDialog

Source/Editor/PackagesDialog/PackagesDialog.Build.cs, строка 8 · method

```
PackagesDialog(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–28

```
10 Вызывает PrivateIncludePathModuleNames.Add("AssetTools")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", "UnrealEd", "SourceControl", "AssetRegistry", "ToolWidgets", } )
27 Вызывает DynamicallyLoadedModuleNames.Add("AssetTools")
```

<a id="sym-2970"></a>

## Persona

Source/Editor/Persona/Persona.Build.cs, строка 8 · method

```
Persona(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–105

```
10 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Engine", "SkeletonEditor", "AnimationEditor", "AdvancedPreviewScene", } )
19 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AdvancedPreviewScene", "AnimationEditMode", "EditorInteractiveToolsFramework" } )
27 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "MainFrame", "DesktopPlatform", "AssetTools", "MeshReductionInterface", "SequenceRecorder", "AnimationBlueprintEditor", "EditorInteractiveToolsFramework", } )
40 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "AnimationModifiers", "AnimationBlueprintLibrary", "AudioEditor", "Core", "CoreUObject", "ApplicationCore", "Slate", "SlateCore", "ContentBrowserData", "EditorStyle", "Engine", "EditorFramework", "UnrealEd", "GraphEditor", "InputCore", "Kismet", "KismetWidgets", "AnimGraph", "PropertyEditor", "EditorWidgets", "DesktopWidgets", "BlueprintGraph", "RHI", "InterchangeEngine", "Json", "JsonUtilities", "ClothingSystemEditorInterface", "ClothingSystemRuntimeInterface", "ClothingSystemRuntimeCommon", "AnimGraphRuntime", "CommonMenuExtensions", "PinnedCommandList", "RenderCore", "SkeletalMeshUtilitiesCommon", "NaniteUtilities", "ToolMenus", "CurveEditor", "MirrorDataTableEditor", "SequencerWidgets", "TimeManagement", "Sequencer", "StatusBar", "ToolWidgets", "InteractiveToolsFramework", "ContentBrowser", "SkeletalMeshDescription", "TypedElementRuntime" } )
93 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Documentation", "MainFrame", "DesktopPlatform", "SkeletonEditor", "AssetTools", "AnimationEditor", "MeshReductionInterface", "SequenceRecorder", } )
```

<a id="sym-2971"></a>

## PhysicsAssetEditor

Source/Editor/PhysicsAssetEditor/PhysicsAssetEditor.Build.cs, строка 8 · method

```
PhysicsAssetEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–59

```
10 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "UnrealEd", "Persona" } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "RenderCore", "Slate", "SlateCore", "LevelEditor", "EditorFramework", "UnrealEd", "Kismet", "Persona", "SkeletonEditor", "GraphEditor", "AnimGraph", "AnimGraphRuntime", "AdvancedPreviewScene", "DetailCustomizations", "PinnedCommandList", "ToolMenus", "PhysicsCore", "PhysicsUtilities", "MeshUtilitiesCommon", "ApplicationCore", "EditorStyle", "ToolWidgets", "TypedElementRuntime", "EditorInteractiveToolsFramework", "InteractiveToolsFramework" } )
50 Вызывает SetupModulePhysicsSupport(Target)
52 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "PropertyEditor", "MeshUtilities", } )
```

<a id="sym-2972"></a>

## PinnedCommandList

Source/Editor/PinnedCommandList/PinnedCommandList.Build.cs, строка 8 · method

```
PinnedCommandList(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–20

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Slate", "SlateCore", "InputCore", } )
```

<a id="sym-2973"></a>

## PixelInspectorModule

Source/Editor/PixelInspector/PixelInspectorModule.Build.cs, строка 8 · method

```
PixelInspectorModule(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–52

```
10 Вызывает PublicDependencyModuleNames.AddRange ( new string[] { "Core", "InputCore", "CoreUObject", "RHI", "RenderCore", "Slate", "Engine", "UnrealEd", "PropertyEditor", } )
25 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Renderer", } )
31 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "LevelEditor" } )
37 Если Target.bBuildEditor == true
39   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "SlateCore", } )
46   Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "UnrealEd" } )
```

<a id="sym-2974"></a>

## PlacementMode

Source/Editor/PlacementMode/PlacementMode.Build.cs, строка 8 · method

```
PlacementMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Вызывает PrivateIncludePathModuleNames.Add("AssetTools")
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Engine", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "ContentBrowser", "ContentBrowserData", "CollectionManager", "LevelEditor", "AssetTools", "EditorWidgets", "ToolMenus", "TypedElementFramework", "TypedElementRuntime", "WidgetRegistration" } )
```

<a id="sym-2975"></a>

## PluginWarden

Source/Editor/PluginWarden/PluginWarden.Build.cs, строка 7 · method

```
PluginWarden(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–35

```
9 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { } )
14 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Analytics", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "PortalServices", "LauncherPlatform", } )
30 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "LauncherServices", } )
```

<a id="sym-2976"></a>

## ProjectSettingsViewer

Source/Editor/ProjectSettingsViewer/ProjectSettingsViewer.Build.cs, строка 8 · method

```
ProjectSettingsViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", } )
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "EngineSettings", "SettingsEditor", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "MoviePlayer", "NavigationSystem", "AIModule", "DeveloperToolSettings", } )
35 Если Target.bBuildTargetDeveloperTools
37   Вызывает PrivateDependencyModuleNames.Add("ProjectTargetPlatformEditor")
```

<a id="sym-2977"></a>

## ProjectTargetPlatformEditor

Source/Editor/ProjectTargetPlatformEditor/ProjectTargetPlatformEditor.Build.cs, строка 8 · method

```
ProjectTargetPlatformEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Slate", "SlateCore", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "DesktopPlatform", "Settings", "UnrealEd", "Projects", } )
29 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GameProjectGeneration", } )
35 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "GameProjectGeneration", } )
```

<a id="sym-2978"></a>

## PropertyEditor

Source/Editor/PropertyEditor/PropertyEditor.Build.cs, строка 8 · method

```
PropertyEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–76

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "EditorConfig", "EditorFramework", "UnrealEd", "ActorPickerMode", "SceneDepthPickerMode", } )
20 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MainFrame", "AssetRegistry", "AssetTools", "ClassViewer", "StructViewer", "ContentBrowser", } )
31 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "AssetDefinition", "Core", "CoreUObject", "ApplicationCore", "EditorStyle", "Engine", "InputCore", "Slate", "SlateCore", "EditorWidgets", "Documentation", "ConfigEditor", "SceneOutliner", "DesktopPlatform", "Projects", "PropertyPath", "ToolWidgets", "WidgetRegistration", "Json", "ToolMenus" } )
57 Если Target.WithAutomationTests
59   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CQTest", } )
66 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "ClassViewer", "StructViewer", "ContentBrowser", "MainFrame", } )
```

<a id="sym-2979"></a>

## RenderResourceViewer

Source/Editor/RenderResourceViewer/RenderResourceViewer.Build.cs, строка 8 · method

```
RenderResourceViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "WorkspaceMenuStructure", "ContentBrowser", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "SlateCore", "Slate", "RHI", "DeveloperSettings", "TreeMap", "UnrealEd" } )
```

<a id="sym-2980"></a>

## RewindDebuggerInterface

Source/Editor/RewindDebuggerInterface/RewindDebuggerInterface.Build.cs, строка 8 · method

```
RewindDebuggerInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–24

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Slate", "ToolWidgets", } )
```

<a id="sym-2981"></a>

## SVGDistanceField

Source/Editor/SVGDistanceField/SVGDistanceField.Build.cs, строка 8 · method

```
SVGDistanceField(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–19

```
10 Записывает в bRequiresPlatformSDK значение true
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine" } )
```

<a id="sym-2982"></a>

## SceneDepthPickerMode

Source/Editor/SceneDepthPickerMode/SceneDepthPickerMode.Build.cs, строка 8 · method

```
SceneDepthPickerMode(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", } )
```

<a id="sym-2983"></a>

## SceneOutliner

Source/Editor/SceneOutliner/SceneOutliner.Build.cs, строка 8 · method

```
SceneOutliner(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–39

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ApplicationCore", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "ToolMenus", "SourceControl", "EditorConfig", "SourceControlWindows", "UncontrolledChangelists", "EditorWidgets", "ToolWidgets", "UnsavedAssetsTracker", "AssetDefinition", "TypedElementFramework", "TypedElementRuntime", } )
```

<a id="sym-2984"></a>

## ScriptableEditorWidgets

Source/Editor/ScriptableEditorWidgets/ScriptableEditorWidgets.Build.cs, строка 8 · method

```
ScriptableEditorWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–24

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string [] { "Core", "Engine", "Slate", "SlateCore", } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", "UMG", } )
```

<a id="sym-2985"></a>

## SequenceRecorder

Source/Editor/SequenceRecorder/SequenceRecorder.Build.cs, строка 8 · method

```
SequenceRecorder(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–69

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TimeManagement", "SerializedRecorderInterface", "SequenceRuntimeRecorder" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SlateCore", "Slate", "InputCore", "Engine", "EditorFramework", "UnrealEd", "EditorStyle", "Projects", "LevelEditor", "WorkspaceMenuStructure", "PropertyEditor", "MovieScene", "MovieSceneTracks", "LevelSequence", "NetworkReplayStreaming", "AssetRegistry", "CinematicCamera", "EditorWidgets", "Kismet", "LiveLinkInterface", "SceneOutliner", "Sequencer" } )
50 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Persona", } )
57 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "Persona", } )
64 Если Target.Platform == UnrealTargetPlatform.Win64
67   Вызывает PublicDefinitions.Add("__WINDOWS_WASAPI__")
```

<a id="sym-2986"></a>

## SequenceRecorderSections

Source/Editor/SequenceRecorderSections/SequenceRecorderSections.Build.cs, строка 7 · method

```
SequenceRecorderSections(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–21

```
9 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "MovieScene", "MovieSceneTracks", "SequenceRecorder", "TimeManagement" } )
```

<a id="sym-2987"></a>

## Sequencer

Source/Editor/Sequencer/Sequencer.Build.cs, строка 8 · method

```
Sequencer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–102

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "TimeManagement", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ActorPickerMode", "AppFramework", "ApplicationCore", "AssetRegistry", "CinematicCamera", "Constraints", "ContentBrowser", "Core", "CoreUObject", "CurveEditor", "DeveloperSettings", "InputCore", "Engine", "EditorInteractiveToolsFramework", "Slate", "SlateCore", "SceneOutliner", "SequencerCore", "EditorStyle", "EditorFramework", "UnrealEd", "MovieScene", "MovieSceneTracks", "MovieSceneTools", "MovieSceneCapture", "MovieSceneCaptureDialog", "EditorWidgets", "SequencerWidgets", "BlueprintGraph", "LevelSequence", "GraphEditor", "PropertyEditor", "ViewportInteraction", "SerializedRecorderInterface", "SubobjectDataInterface", "ToolMenus", "ToolWidgets", "TypedElementFramework", "TypedElementRuntime", "UniversalObjectLocator", "UniversalObjectLocatorEditor", "RenderCore", "WorkspaceMenuStructure" } )
64 Если Target.bBuildEditor
66   Вызывает PrivateDependencyModuleNames.Add("WorkspaceMenuStructure")
69 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "ViewportInteraction", "MovieSceneCaptureDialog", "UniversalObjectLocatorEditor", } )
77 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "LevelEditor", "DesktopPlatform", } )
84 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "PropertyEditor", "SceneOutliner", "CurveEditor", "Analytics", "SequencerWidgets" } )
94 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "LevelEditor", "MainFrame", } )
101 Вызывает CircularlyReferencedDependentModules.Add("MovieSceneTools")
```

<a id="sym-2988"></a>

## SequencerCore

Source/Editor/SequencerCore/SequencerCore.Build.cs, строка 8 · method

```
SequencerCore(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "CurveEditor", "Engine", "GraphEditor", "InputCore", "Slate", "SlateCore", "TimeManagement", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "EditorFramework", "EditorStyle", "UnrealEd", } )
```

<a id="sym-2989"></a>

## SequencerWidgets

Source/Editor/SequencerWidgets/SequencerWidgets.Build.cs, строка 8 · method

```
SequencerWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–31

```
10 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "SequencerCore", } )
16 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "MovieScene", } )
22 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Slate", "SlateCore", } )
```

<a id="sym-2990"></a>

## SkeletalMeshEditor

Source/Editor/SkeletalMeshEditor/SkeletalMeshEditor.Build.cs, строка 8 · method

```
SkeletalMeshEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–50

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Persona", } )
16 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "EditorInteractiveToolsFramework", "UnrealEd", "SkeletonEditor", "Kismet", "KismetWidgets", "ActorPickerMode", "SceneDepthPickerMode", "MainFrame", "DesktopPlatform", "PropertyEditor", "RHI", "ClothingSystemRuntimeCommon", "ClothingSystemEditorInterface", "ClothingSystemRuntimeInterface", "SkeletalMeshUtilitiesCommon", "ToolMenus", "EditorSubsystem", "StatusBar", "PhysicsUtilities", "InterchangeCore", "InterchangeEngine", "WorkspaceMenuStructure", "TypedElementRuntime" } )
```

<a id="sym-2991"></a>

## SkeletonEditor

Source/Editor/SkeletonEditor/SkeletonEditor.Build.cs, строка 8 · method

```
SkeletonEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–57

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ApplicationCore", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "Persona", "AnimGraph", "AnimGraphRuntime", "ContentBrowser", "AssetRegistry", "BlueprintGraph", "Kismet", "PinnedCommandList", "ToolMenus", "EditorWidgets", "ToolWidgets", "AnimationCore", "AnimationWidgets", } )
37 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "Persona", "AnimationWidgets", } )
44 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "PropertyEditor", "MeshBoneReduction", } )
51 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PropertyEditor", "MeshBoneReduction", } )
```

<a id="sym-2992"></a>

## SourceControlWindowExtender

Source/Editor/SourceControlWindowExtender/SourceControlWindowExtender.Build.cs, строка 8 · method

```
SourceControlWindowExtender(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–23

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "ToolMenus", "SlateCore", "Slate", "SourceControl", "SourceControlWindows", "UnrealEd" } )
```

<a id="sym-2993"></a>

## SourceControlWindows

Source/Editor/SourceControlWindows/SourceControlWindows.Build.cs, строка 8 · method

```
SourceControlWindows(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–40

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "InputCore", "Engine", "Projects", "Slate", "SlateCore", "SourceControl", "UncontrolledChangelists", "UnsavedAssetsTracker", "AssetDefinition", "AssetTools", "ToolWidgets", "EditorFramework", "WorkspaceMenuStructure", "UnrealEd", // We need this dependency here because we use PackageTools. } )
31 Если Target.bBuildEditor == true
33   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ToolMenus" } )
```

<a id="sym-2994"></a>

## SparseVolumeTexture

Source/Editor/SparseVolumeTexture/SparseVolumeTexture.Build.cs, строка 8 · method

```
SparseVolumeTexture(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–89

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "Projects", "Engine", "Renderer", "RenderCore", "Slate", "SlateCore", "ApplicationCore", "ToolWidgets", } )
25 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "EditorWidgets", } )
33 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "RHI", "CoreUObject", "InputCore", "Settings", } )
42 Если Target.bBuildEditor
44   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "MainFrame", "EditorFramework", "UnrealEd" } )
54 Записывает в bDisableAutoRTFMInstrumentation значение true
57 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Windows)
59   Записывает в bUseRTTI значение true
60   Записывает в bEnableExceptions значение true
61   Вызывает PublicDefinitions.Add("OPENVDB_AVAILABLE=1")
63   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelTBB", "Blosc", "zlib", "Boost", "OpenVDB" )
71 Иначе
71   Если Target.Platform == UnrealTargetPlatform.Linux
73     Записывает в bUseRTTI значение false
74     Записывает в bEnableExceptions значение true
75     Вызывает PublicDefinitions.Add("OPENVDB_AVAILABLE=1")
77     Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "IntelTBB", "Blosc", "zlib", "Boost", "OpenVDB" )
86   Иначе
87     Вызывает PublicDefinitions.Add("OPENVDB_AVAILABLE=0")
```

<a id="sym-2995"></a>

## StaticMeshEditor

Source/Editor/StaticMeshEditor/StaticMeshEditor.Build.cs, строка 9 · method

```
StaticMeshEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–71

```
11 Вызывает PrivateIncludePaths.AddRange( new string[] { System.IO.Path.Combine(GetModuleDirectory("UnrealEd"), "Private"), } )
17 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "MeshReductionInterface", } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "Engine", "InputCore", "Slate", "SlateCore", "RenderCore", "RHI", "EditorFramework", "UnrealEd", "TargetPlatform", "RawMesh", "PropertyEditor", "MeshUtilities", "NaniteUtilities", "Json", "JsonUtilities", "AdvancedPreviewScene", "DesktopPlatform", "DesktopWidgets", "EditorSubsystem", "MeshDescription", "StaticMeshDescription", "CommonMenuExtensions", "ToolMenus", "DetailCustomizations", "StatusBar", "WorkspaceMenuStructure", "PhysicsUtilities", "EditorInteractiveToolsFramework", "InteractiveToolsFramework" } )
61 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "SceneOutliner", "ClassViewer", "ContentBrowser", "MeshReductionInterface", } )
70 Вызывает SetupModulePhysicsSupport(Target)
```

<a id="sym-2996"></a>

## StatsViewer

Source/Editor/StatsViewer/StatsViewer.Build.cs, строка 8 · method

```
StatsViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetRegistry", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "RHI", "EditorFramework", "UnrealEd", "Landscape" } )
26 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "PropertyEditor", } )
32 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PropertyEditor" } )
```

<a id="sym-2997"></a>

## StatusBar

Source/Editor/StatusBar/StatusBar.Build.cs, строка 8 · method

```
StatusBar(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–46

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorFramework", "EditorStyle", "EditorSubsystem", "Engine", "InputCore", "Slate", "SlateCore", "InputCore", "EditorFramework", "SourceControlWindows", "UnsavedAssetsTracker", "ToolMenus", "ToolWidgets", "UnrealEd", "AssetTools", "SourceControl" })
33 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "OutputLog", "ContentBrowser", })
40 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MainFrame", "OutputLog", "ContentBrowser", })
```

<a id="sym-2998"></a>

## StorageServerWidgets

Source/Editor/StorageServerWidgets/StorageServerWidgets.Build.cs, строка 8 · method

```
StorageServerWidgets(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "Core", "CoreUObject", "DesktopPlatform", "InputCore", "Json", "Projects", "Slate", "SlateCore", "ToolWidgets", "Zen" })
26 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-2999"></a>

## StringTableEditor

Source/Editor/StringTableEditor/StringTableEditor.Build.cs, строка 8 · method

```
StringTableEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "DesktopPlatform", "EditorFramework", "UnrealEd", "AssetTools", })
26 Вызывает DynamicallyLoadedModuleNames.Add("WorkspaceMenuStructure")
```

<a id="sym-3000"></a>

## StructUtilsEditor

Source/Editor/StructUtilsEditor/StructUtilsEditor.Build.cs, строка 8 · method

```
StructUtilsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–49

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
11 Записывает в bAllowUETypesInNamespaces значение true
13 Вызывает PublicIncludePaths.AddRange( new string[] { } )
18 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "AssetTools", "UnrealEd", "Slate", "SlateCore", "PropertyEditor", "AIModule", "DetailCustomizations", "ComponentVisualizers", "DataHierarchyEditor" } )
36 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "RenderCore", "GraphEditor", "KismetWidgets", "PropertyEditor", "AIGraph", "ToolMenus", "BlueprintGraph", "KismetCompiler" } )
```

