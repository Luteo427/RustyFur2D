# Записи 1113001–1114000

[По модулям](README.md) · [Предыдущий том](symbols-1113.md) · [Следующий том](symbols-1115.md)

<a id="sym-1113001"></a>

## UExternalActorsCommandlet::LoadWorld

Source/Editor/UnrealEd/Classes/Commandlets/ExternalActorsCommandlet.h, строка 22 · prototype

```
UWorld * UExternalActorsCommandlet::LoadWorld(const FString & LevelToLoad)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117569)

<a id="sym-1113002"></a>

## UFileServerCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/FileServerCommandlet.h, строка 29 · prototype

```
int32 UFileServerCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117581)

<a id="sym-1113003"></a>

## UFixConflictingLocalizationKeysCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/FixConflictingLocalizationKeys.h, строка 21 · prototype

```
int32 UFixConflictingLocalizationKeysCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117588)

<a id="sym-1113004"></a>

## UFixSoundWaveTimecodeInfoCommandlet::UFixSoundWaveTimecodeInfoCommandlet

Source/Editor/UnrealEd/Classes/Commandlets/FixSoundWaveTimecodeInfoCommandlet.h, строка 18 · prototype

```
UFixSoundWaveTimecodeInfoCommandlet::UFixSoundWaveTimecodeInfoCommandlet()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117591)

<a id="sym-1113005"></a>

## UFixSoundWaveTimecodeInfoCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/FixSoundWaveTimecodeInfoCommandlet.h, строка 20 · prototype

```
int32 UFixSoundWaveTimecodeInfoCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117592)

<a id="sym-1113006"></a>

## UFixupNeedsLoadForEditorGameCommandlet::InitializeResaveParameters

Source/Editor/UnrealEd/Classes/Commandlets/FixupNeedsLoadForEditorGameCommandlet.h, строка 21 · prototype

```
int32 UFixupNeedsLoadForEditorGameCommandlet::InitializeResaveParameters(const TArray<FString> & Tokens,TArray<FString> & MapPathNames)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117593)

Комментарий исходника

```
~ Begin UResavePackagesCommandlet Interface
```

<a id="sym-1113007"></a>

## UFixupNeedsLoadForEditorGameCommandlet::PerformPreloadOperations

Source/Editor/UnrealEd/Classes/Commandlets/FixupNeedsLoadForEditorGameCommandlet.h, строка 22 · prototype

```
void UFixupNeedsLoadForEditorGameCommandlet::PerformPreloadOperations(FLinkerLoad * PackageLinker,bool & bSavePackage)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117594)

<a id="sym-1113008"></a>

## UGatherTextCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandlet.h, строка 49 · prototype

```
int32 UGatherTextCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117597)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113009"></a>

## UGatherTextCommandlet::Execute

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandlet.h, строка 53 · prototype

```
int32 UGatherTextCommandlet::Execute(const FString & Params,const TSharedPtr<const FGatherTextCommandletEmbeddedContext> & InEmbeddedContext)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117598)

Комментарий исходника

```
Internal implementation of Main that can be used to provide additional options when running embedded within another process
```

<a id="sym-1113010"></a>

## UGatherTextCommandlet::ShouldRunInPreview

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandlet.h, строка 57 · function

```
bool UGatherTextCommandlet::ShouldRunInPreview(const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–61

```
60 Возвращает true
```

<a id="sym-1113011"></a>

## UGatherTextCommandlet::ScheduleGatherConfigs

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandlet.h, строка 66 · prototype

```
bool UGatherTextCommandlet::ScheduleGatherConfigs(const TArray<FString> & GatherTextConfigPaths,const TSharedPtr<FLocalizationSCC> & CommandletSourceControlInfo,const TArray<FString> & Tokens,const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117599)

Комментарий исходника

```
Schedule the steps within all gather configs into GatherTextPhases
```

<a id="sym-1113012"></a>

## UGatherTextCommandlet::ScheduleGatherConfig

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandlet.h, строка 69 · prototype

```
bool UGatherTextCommandlet::ScheduleGatherConfig(const FString & GatherTextConfigPath,const TSharedPtr<FLocalizationSCC> & CommandletSourceControlInfo,const TArray<FString> & Tokens,const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117601)

Комментарий исходника

```
Schedule the steps within this gather config into GatherTextPhases
```

<a id="sym-1113013"></a>

## UGatherTextCommandlet::ExecuteGatherTextPhases

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandlet.h, строка 72 · prototype

```
bool UGatherTextCommandlet::ExecuteGatherTextPhases(const TSharedPtr<FLocalizationSCC> & CommandletSourceControlInfo)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117604)

Комментарий исходника

```
Execute the work that was scheduled into GatherTextPhases
```

<a id="sym-1113014"></a>

## UGatherTextCommandlet::CleanupStalePlatformData

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandlet.h, строка 75 · prototype

```
void UGatherTextCommandlet::CleanupStalePlatformData()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117607)

Комментарий исходника

```
Clean-up any stale per-platform data in SplitPlatformConfigs
```

<a id="sym-1113015"></a>

## UGatherTextCommandlet::GetChangelistDescription

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandlet.h, строка 78 · prototype

```
FText UGatherTextCommandlet::GetChangelistDescription(const TArray<FString> & GatherTextConfigPaths) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117611)

Комментарий исходника

```
Helper function to generate a changelist description
```

<a id="sym-1113016"></a>

## FFuzzyPathMatcher::FFuzzyPathMatcher

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 51 · prototype

```
FFuzzyPathMatcher::FFuzzyPathMatcher(const TArray<FString> & InIncludePathFilters,const TArray<FString> & InExcludePathFilters)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117632)

<a id="sym-1113017"></a>

## FFuzzyPathMatcher::TestPath

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 53 · prototype

```
EPathMatch FFuzzyPathMatcher::TestPath(const FString & InPathToTest) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117635)

<a id="sym-1113018"></a>

## FFuzzyPathMatcher::CalculatePolicyForPath

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 66 · prototype

```
EPathTestPolicy FFuzzyPathMatcher::CalculatePolicyForPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117636)

<a id="sym-1113019"></a>

## FFuzzyPathMatcher::FFuzzyPath::FFuzzyPath

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 77 · prototype

```
FFuzzyPathMatcher::FFuzzyPath::FFuzzyPath(FString InPathFilter,const EPathType InPathType)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117631)

<a id="sym-1113020"></a>

## FGatherTextCommandletEmbeddedContext::IsThreadSafe

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 105 · function

```
bool FGatherTextCommandletEmbeddedContext::IsThreadSafe() const
```

AST · строки 105–108

```
107 Возвращает bIsThreadSafe || (!TickCallback && !WasAbortRequestedCallback)
```

<a id="sym-1113021"></a>

## FGatherTextCommandletEmbeddedContext::RunTick

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 110 · function

```
void FGatherTextCommandletEmbeddedContext::RunTick() const
```

AST · строки 110–116

```
112 Если (TickCallback)
114   Вызывает TickCallback()
```

<a id="sym-1113022"></a>

## FGatherTextCommandletEmbeddedContext::ShouldAbort

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 118 · function

```
bool FGatherTextCommandletEmbeddedContext::ShouldAbort() const
```

AST · строки 118–121

```
120 Возвращает WasAbortRequestedCallback && WasAbortRequestedCallback()
```

<a id="sym-1113023"></a>

## LexToString

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 193 · prototype

```
const TCHAR * LexToString(EGatherTextCommandletPhase Phase)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117613)

<a id="sym-1113024"></a>

## UGatherTextCommandletBase::ConfigurePhase

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 205 · function

```
bool UGatherTextCommandletBase::ConfigurePhase(const FString & Params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–205

```
205 Возвращает true
```

<a id="sym-1113025"></a>

## UGatherTextCommandletBase::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 207 · function

```
EGatherTextCommandletPhase UGatherTextCommandletBase::GetPhase() const
```

AST · строки 207–207

```
207 Возвращает EGatherTextCommandletPhase::Undefined
```

<a id="sym-1113026"></a>

## UGatherTextCommandletBase::CanParallelize

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 209 · function

```
bool UGatherTextCommandletBase::CanParallelize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 209–209

```
209 Возвращает false
```

<a id="sym-1113027"></a>

## UGatherTextCommandletBase::SetEmbeddedContext

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 211 · prototype

```
void UGatherTextCommandletBase::SetEmbeddedContext(const TSharedPtr<const FGatherTextCommandletEmbeddedContext> & InEmbeddedContext)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117616)

<a id="sym-1113028"></a>

## UGatherTextCommandletBase::Initialize

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 212 · prototype

```
void UGatherTextCommandletBase::Initialize(const TSharedRef<FLocTextHelper> & InGatherManifestHelper,const TSharedPtr<FLocalizationSCC> & InSourceControlInfo)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117617)

<a id="sym-1113029"></a>

## UGatherTextCommandletBase::BeginDestroy

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 213 · prototype

```
void UGatherTextCommandletBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117618)

<a id="sym-1113030"></a>

## UGatherTextCommandletBase::GetBoolFromConfig

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 216 · prototype

```
bool UGatherTextCommandletBase::GetBoolFromConfig(const TCHAR * Section,const TCHAR * Key,bool & OutValue,const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117624)

Комментарий исходника

```
Wrappers for extracting config values
```

<a id="sym-1113031"></a>

## UGatherTextCommandletBase::GetStringFromConfig

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 217 · prototype

```
bool UGatherTextCommandletBase::GetStringFromConfig(const TCHAR * Section,const TCHAR * Key,FString & OutValue,const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117625)

<a id="sym-1113032"></a>

## UGatherTextCommandletBase::GetPathFromConfig

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 218 · prototype

```
bool UGatherTextCommandletBase::GetPathFromConfig(const TCHAR * Section,const TCHAR * Key,FString & OutValue,const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117627)

<a id="sym-1113033"></a>

## UGatherTextCommandletBase::GetStringArrayFromConfig

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 219 · prototype

```
int32 UGatherTextCommandletBase::GetStringArrayFromConfig(const TCHAR * Section,const TCHAR * Key,TArray<FString> & OutArr,const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117628)

<a id="sym-1113034"></a>

## UGatherTextCommandletBase::GetPathArrayFromConfig

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 220 · prototype

```
int32 UGatherTextCommandletBase::GetPathArrayFromConfig(const TCHAR * Section,const TCHAR * Key,TArray<FString> & OutArr,const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117629)

<a id="sym-1113035"></a>

## UGatherTextCommandletBase::IsSplitPlatformName

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 223 · prototype

```
bool UGatherTextCommandletBase::IsSplitPlatformName(const FName InPlatformName) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117620)

Комментарий исходника

```
Utilities for split platform detection
```

<a id="sym-1113036"></a>

## UGatherTextCommandletBase::ShouldSplitPlatformForPath

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 224 · prototype

```
bool UGatherTextCommandletBase::ShouldSplitPlatformForPath(const FString & InPath,FName * OutPlatformName=nullptr) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117621)

<a id="sym-1113037"></a>

## UGatherTextCommandletBase::GetSplitPlatformNameFromPath

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 225 · prototype

```
FName UGatherTextCommandletBase::GetSplitPlatformNameFromPath(const FString & InPath) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117622)

<a id="sym-1113038"></a>

## UGatherTextCommandletBase::GetProjectBasePath

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 228 · prototype

```
const FString & UGatherTextCommandletBase::GetProjectBasePath()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117630)

Комментарий исходника

```
Utility to get the correct base path (engine or project) for the current environment
```

<a id="sym-1113039"></a>

## UGatherTextCommandletBase::ShouldRunInPreview

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 235 · function

```
bool UGatherTextCommandletBase::ShouldRunInPreview(const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–238

```
237 Возвращает false
```

<a id="sym-1113040"></a>

## UGatherTextCommandletBase::ResolveLocalizationPath

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 241 · prototype

```
void UGatherTextCommandletBase::ResolveLocalizationPath(FString & InOutPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117626)

<a id="sym-1113041"></a>

## UGatherTextCommandletBase::GetSplitPlatformNameFromPath_Static

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 243 · prototype

```
FName UGatherTextCommandletBase::GetSplitPlatformNameFromPath_Static(const FString & InPath,const TMap<FName,FString> & InSplitPlatforms)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117623)

<a id="sym-1113042"></a>

## UGatherTextCommandletBase::CreateCustomEngine

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextCommandletBase.h, строка 263 · prototype

```
void UGatherTextCommandletBase::CreateCustomEngine(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117619)

<a id="sym-1113043"></a>

## UGatherTextFromAssetsCommandlet::StartWorkers

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 92 · prototype

```
void UGatherTextFromAssetsCommandlet::StartWorkers(const int32 MinPackagesToUseWorkers)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117715)

<a id="sym-1113044"></a>

## UGatherTextFromAssetsCommandlet::AssignPackagesToWorkers

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 93 · prototype

```
void UGatherTextFromAssetsCommandlet::AssignPackagesToWorkers(TConstArrayView<FGuid> IdleWorkerIds)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117716)

<a id="sym-1113045"></a>

## UGatherTextFromAssetsCommandlet::IngestPackageResultFromWorker

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 94 · prototype

```
void UGatherTextFromAssetsCommandlet::IngestPackageResultFromWorker(const FGatherTextFromAssetsWorkerMessage_PackageResult & PackageResult,const bool bSendWorkIfIdle=false)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117717)

<a id="sym-1113046"></a>

## UGatherTextFromAssetsCommandlet::ProcessGatherableTextDataArray

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 96 · prototype

```
void UGatherTextFromAssetsCommandlet::ProcessGatherableTextDataArray(const TArray<FGatherableTextData> & GatherableTextDataArray)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117668)

<a id="sym-1113047"></a>

## UGatherTextFromAssetsCommandlet::CalculateDependenciesForPackagesPendingGather

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 98 · prototype

```
void UGatherTextFromAssetsCommandlet::CalculateDependenciesForPackagesPendingGather()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117670)

<a id="sym-1113048"></a>

## UGatherTextFromAssetsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 102 · prototype

```
int32 UGatherTextFromAssetsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117708)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113049"></a>

## UGatherTextFromAssetsCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 104 · function

```
EGatherTextCommandletPhase UGatherTextFromAssetsCommandlet::GetPhase() const
```

AST · строки 104–104

```
104 Возвращает EGatherTextCommandletPhase::UpdateManifests
```

<a id="sym-1113050"></a>

## UGatherTextFromAssetsCommandlet::GetConfigurationScript

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 106 · prototype

```
bool UGatherTextFromAssetsCommandlet::GetConfigurationScript(const TMap<FString,FString> & InCommandLineParameters,FString & OutFilePath,FString & OutStepSectionName)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117711)

<a id="sym-1113051"></a>

## UGatherTextFromAssetsCommandlet::ConfigureFromScript

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 107 · prototype

```
bool UGatherTextFromAssetsCommandlet::ConfigureFromScript(const FString & GatherTextConfigPath,const FString & SectionName)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117712)

<a id="sym-1113052"></a>

## UGatherTextFromAssetsCommandlet::ShouldRunInPreview

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 111 · prototype

```
bool UGatherTextFromAssetsCommandlet::ShouldRunInPreview(const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117674)

Комментарий исходника

```
~ End UCommandlet Interface
~ Begin UGatherTextCommandletBase  Interface
```

<a id="sym-1113053"></a>

## UGatherTextFromAssetsCommandlet::ParseCommandLineHelper

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 124 · prototype

```
bool UGatherTextFromAssetsCommandlet::ParseCommandLineHelper(const FString & InCommandLine)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117692)

Комментарий исходника

```
Parses the command line for the commandlet. Returns true if all required parameters are provided and are correct.
```

<a id="sym-1113054"></a>

## UGatherTextFromAssetsCommandlet::PerformFirstPassFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 129 · prototype

```
bool UGatherTextFromAssetsCommandlet::PerformFirstPassFilter(TArray<FAssetData> & OutAssetDataArray) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117688)

Комментарий исходника

```
Filtering of asset registry elements
Broadly, there is the first pass filter,the exact class filter and the include/exclude path filter that can be applied to filter out asset registry elements.
Look at Main() to see how the functions are applied to understand the logic.
```

<a id="sym-1113055"></a>

## UGatherTextFromAssetsCommandlet::ApplyFirstPassFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 130 · prototype

```
void UGatherTextFromAssetsCommandlet::ApplyFirstPassFilter(const FARFilter & InFilter,TArray<FAssetData> & InOutAssetDataArray) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117687)

<a id="sym-1113056"></a>

## UGatherTextFromAssetsCommandlet::BuildFirstPassFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 131 · prototype

```
bool UGatherTextFromAssetsCommandlet::BuildFirstPassFilter(FARFilter & InOutFilter) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117675)

<a id="sym-1113057"></a>

## UGatherTextFromAssetsCommandlet::BuildCollectionFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 132 · prototype

```
bool UGatherTextFromAssetsCommandlet::BuildCollectionFilter(FARFilter & InOutFilter,const TArray<FString> & Collections) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117676)

<a id="sym-1113058"></a>

## UGatherTextFromAssetsCommandlet::BuildPackagePathsFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 133 · prototype

```
bool UGatherTextFromAssetsCommandlet::BuildPackagePathsFilter(FARFilter & InOutFilter) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117677)

<a id="sym-1113059"></a>

## UGatherTextFromAssetsCommandlet::BuildExcludeDerivedClassesFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 134 · prototype

```
bool UGatherTextFromAssetsCommandlet::BuildExcludeDerivedClassesFilter(FARFilter & InOutFilter) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117678)

<a id="sym-1113060"></a>

## UGatherTextFromAssetsCommandlet::PerformExcludeExactClassesFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 135 · prototype

```
bool UGatherTextFromAssetsCommandlet::PerformExcludeExactClassesFilter(TArray<FAssetData> & InOutAssetDataArray) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117691)

<a id="sym-1113061"></a>

## UGatherTextFromAssetsCommandlet::BuildExcludeExactClassesFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 136 · prototype

```
bool UGatherTextFromAssetsCommandlet::BuildExcludeExactClassesFilter(FARFilter & InOutFilter) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117679)

<a id="sym-1113062"></a>

## UGatherTextFromAssetsCommandlet::ApplyExcludeExactClassesFilter

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 137 · prototype

```
void UGatherTextFromAssetsCommandlet::ApplyExcludeExactClassesFilter(const FARFilter & InFilter,TArray<FAssetData> & InOutAssetDataArray) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117689)

<a id="sym-1113063"></a>

## UGatherTextFromAssetsCommandlet::FilterAssetsBasedOnIncludeExcludePaths

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 138 · prototype

```
void UGatherTextFromAssetsCommandlet::FilterAssetsBasedOnIncludeExcludePaths(TArray<FAssetData> & InOutAssetDataArray) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117680)

<a id="sym-1113064"></a>

## UGatherTextFromAssetsCommandlet::DiscoverExternalPackages

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 140 · prototype

```
bool UGatherTextFromAssetsCommandlet::DiscoverExternalPackages(TArray<FAssetData> & InOutAssetDataArray)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117685)

<a id="sym-1113065"></a>

## UGatherTextFromAssetsCommandlet::RemoveExistingExternalPackages

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 141 · prototype

```
void UGatherTextFromAssetsCommandlet::RemoveExistingExternalPackages(TArray<FAssetData> & InOutAssetDataArray,const TSet<FName> * WorldPackageFilter,TSet<FName> & OutExternalActorsWorldPackageNames,TSet<FName> & OutGameFeatureDataPackageNames) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117682)

<a id="sym-1113066"></a>

## UGatherTextFromAssetsCommandlet::ExtractPackageNamesToGather

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 143 · prototype

```
void UGatherTextFromAssetsCommandlet::ExtractPackageNamesToGather(const TArray<FAssetData> & InAssetDataArray,TSet<FName> & OutPackageNames,TMap<FName,FName> & OutExternalToOuterPackages) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117694)

<a id="sym-1113067"></a>

## UGatherTextFromAssetsCommandlet::PopulatePackagesPendingGather

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 144 · prototype

```
void UGatherTextFromAssetsCommandlet::PopulatePackagesPendingGather(TSet<FName> PackageNamesToGather)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117695)

<a id="sym-1113068"></a>

## UGatherTextFromAssetsCommandlet::ProcessAndRemoveCachedPackages

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 145 · prototype

```
void UGatherTextFromAssetsCommandlet::ProcessAndRemoveCachedPackages(const TMap<FName,FName> & ExternalToOuterPackages,TMap<FName,TSet<FGuid>> & OutExternalActorsWithStaleOrMissingCaches,TMap<FName,TSet<FName>> & OutExternalPackagesWithStaleOrMissingCaches)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117696)

<a id="sym-1113069"></a>

## UGatherTextFromAssetsCommandlet::MergeInExternalPackagesWithStaleOrMissingCaches

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 146 · prototype

```
void UGatherTextFromAssetsCommandlet::MergeInExternalPackagesWithStaleOrMissingCaches(TMap<FName,TSet<FGuid>> & ExternalActorsWithStaleOrMissingCaches,TMap<FName,TSet<FName>> & ExternalPackagesWithStaleOrMissingCaches)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117699)

<a id="sym-1113070"></a>

## UGatherTextFromAssetsCommandlet::LoadAndProcessUncachedPackages

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 148 · prototype

```
bool UGatherTextFromAssetsCommandlet::LoadAndProcessUncachedPackages(TArray<FName> & OutPackagesWithStaleGatherCache)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117702)

<a id="sym-1113071"></a>

## UGatherTextFromAssetsCommandlet::ReportStaleGatherCache

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 150 · prototype

```
void UGatherTextFromAssetsCommandlet::ReportStaleGatherCache(TArray<FName> & InPackagesWithStaleGatherCache) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117705)

<a id="sym-1113072"></a>

## UGatherTextFromAssetsCommandlet::CalculatePackageLocCacheState

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 152 · prototype

```
EPackageLocCacheState UGatherTextFromAssetsCommandlet::CalculatePackageLocCacheState(const FPackageFileSummary & PackageFileSummary,const FName PackageName,bool bIsExternalActorPackage,bool bRequiresMetaDataGather) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117707)

Комментарий исходника

```
Determines the loc cache state for a package. This determines whether the package should be fully loaded for gathering.
```

<a id="sym-1113073"></a>

## UGatherTextFromAssetsCommandlet::AppendPackagePendingGather

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 188 · prototype

```
FPackagePendingGather * UGatherTextFromAssetsCommandlet::AppendPackagePendingGather(const FName PackageNameToGather)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117693)

Комментарий исходника

```
Adds a package to PackagesPendingGather and returns a pointer to the appended package.
```

<a id="sym-1113074"></a>

## UGatherTextFromAssetsWorkerCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 260 · prototype

```
int32 UGatherTextFromAssetsWorkerCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117718)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113075"></a>

## UGatherTextFromAssetsWorkerCommandlet::HandlePingMessage

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 264 · prototype

```
void UGatherTextFromAssetsWorkerCommandlet::HandlePingMessage(const FGatherTextFromAssetsWorkerMessage_Ping & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117719)

<a id="sym-1113076"></a>

## UGatherTextFromAssetsWorkerCommandlet::HandlePackageRequestMessage

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 265 · prototype

```
void UGatherTextFromAssetsWorkerCommandlet::HandlePackageRequestMessage(const FGatherTextFromAssetsWorkerMessage_PackageRequest & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117720)

<a id="sym-1113077"></a>

## FGatherTextFromAssetsWorkerDirector::FGatherTextFromAssetsWorkerDirector

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 356 · prototype

```
FGatherTextFromAssetsWorkerDirector::FGatherTextFromAssetsWorkerDirector()
```

Явное объявление · строки 356–356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1113078"></a>

## FGatherTextFromAssetsWorkerDirector::~FGatherTextFromAssetsWorkerDirector

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 359 · prototype

```
FGatherTextFromAssetsWorkerDirector::~FGatherTextFromAssetsWorkerDirector()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117721)

<a id="sym-1113079"></a>

## FGatherTextFromAssetsWorkerDirector::Get

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 364 · prototype

```
FGatherTextFromAssetsWorkerDirector & FGatherTextFromAssetsWorkerDirector::Get()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117722)

Комментарий исходника

```
Get the singleton director instance.
```

<a id="sym-1113080"></a>

## FGatherTextFromAssetsWorkerDirector::StartWorkers

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 376 · prototype

```
bool FGatherTextFromAssetsWorkerDirector::StartWorkers(const int32 NumWorkers,const bool bStopAdditionalWorkers=true,const int32 NumRestartAttemptsIfCrashed=0)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117723)

Комментарий исходника

```
Start the given number of worker processes.
@note This function will return immediately; call WaitForWorkersToStart if you need to wait for new workers to enter a state where they can accept work.

@param NumWorkers					The number of worker processes to use.
@param bStopAdditionalWorkers		True to stop any additional worker processes (>NumWorkers) that are already running.
@param NumRestartAttemptsIfCrashed	How many times should we attempt to restart the workers if they crash?

@return True if the workers could be started, false otherwise.
```

<a id="sym-1113081"></a>

## FGatherTextFromAssetsWorkerDirector::WaitForWorkersToStart

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 385 · prototype

```
bool FGatherTextFromAssetsWorkerDirector::WaitForWorkersToStart(const TOptional<FTimespan> Timeout={})
```

[Разбор связанной реализации](symbols-1118.md#sym-1117724)

Комментарий исходника

```
Block while any workers created by StartWorkers are in state where they can accept work.

@param Timeout Optional timeout to wait for, or unset to wait for an unlimited amount of time.

@return True if all workers started in the given timeout, false otherwise.
```

<a id="sym-1113082"></a>

## FGatherTextFromAssetsWorkerDirector::StopWorkers

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 390 · prototype

```
bool FGatherTextFromAssetsWorkerDirector::StopWorkers()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117725)

Комментарий исходника

```
Stop the current workers (if any), discarding any work that may currently be assigned to them.
```

<a id="sym-1113083"></a>

## FGatherTextFromAssetsWorkerDirector::HasWorkers

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 396 · prototype

```
bool FGatherTextFromAssetsWorkerDirector::HasWorkers() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117726)

Комментарий исходника

```
Does this director have workers?
@note They may be in any state and not ready to accept work (see GetAvailableWorkerIds).
```

<a id="sym-1113084"></a>

## FGatherTextFromAssetsWorkerDirector::TickWorkers

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 401 · prototype

```
void FGatherTextFromAssetsWorkerDirector::TickWorkers()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117727)

Комментарий исходника

```
Tick workers, to detect which have crashed or hung.
```

<a id="sym-1113085"></a>

## FGatherTextFromAssetsWorkerDirector::GetAvailableWorkerIds

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 410 · prototype

```
TArray<FGuid> FGatherTextFromAssetsWorkerDirector::GetAvailableWorkerIds(const TOptional<int32> IdleThreshold={}) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117728)

Комментарий исходника

```
Get the IDs of the available workers (that are ready to accept work), optionally only returning workers currently meet the given idle threshold (have <= IdleThreshold packages assigned).

@param IdleThreshold If set, only workers that have <= IdleThreshold packages assigned will be returned.

@return The available worker IDs, to be used with AssignPackageToWorker.
```

<a id="sym-1113086"></a>

## FGatherTextFromAssetsWorkerDirector::IsIdle

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 418 · prototype

```
bool FGatherTextFromAssetsWorkerDirector::IsIdle(int32 * OutNumPendingWorkerPackages=nullptr) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117729)

Комментарий исходника

```
Is this director idle?
@note Idle means that all workers have no pending work and there is there no work left to ingest into the main process

@return True if idle, false otherwise.
```

<a id="sym-1113087"></a>

## FGatherTextFromAssetsWorkerDirector::AssignPackageToWorker

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 428 · prototype

```
bool FGatherTextFromAssetsWorkerDirector::AssignPackageToWorker(const FGuid & WorkerId,const FGatherTextFromAssetsWorkerMessage_PackageRequest & PackageRequest)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117730)

Комментарий исходника

```
Assign the given package to the given worker.

@param WorkerId			ID of the worker to assign the package to (see GetAvailableWorkerIds).
@param PackageRequest	Information about the package to be assigned.

@return True if the assignment was possible (the worker exists), false otherwise.
```

<a id="sym-1113088"></a>

## FGatherTextFromAssetsWorkerDirector::SetWorkersCanReadAssetRegistryCache

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 433 · function

```
void FGatherTextFromAssetsWorkerDirector::SetWorkersCanReadAssetRegistryCache(const bool bValue)
```

Выполняет присваивание bWorkersCanReadAssetRegistryCache из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 433–436

```
435 Записывает в bWorkersCanReadAssetRegistryCache значение bValue
```

<a id="sym-1113089"></a>

## FGatherTextFromAssetsWorkerDirector::SetIngestPackageResultHandler

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 442 · prototype

```
void FGatherTextFromAssetsWorkerDirector::SetIngestPackageResultHandler(TFunction<bool (const FGatherTextFromAssetsWorkerMessage_PackageResult &)> && Handler)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117731)

Комментарий исходника

```
Set the handler used to automatically ingest package results as they arrive (from any thread), rather than add them to PackageResults for deferred processing via IngestPackageResult.
@note The handler may return false if it cannot handle a given result, at which point it will still be added to PackageResults.
```

<a id="sym-1113090"></a>

## FGatherTextFromAssetsWorkerDirector::ClearIngestPackageResultHandler

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 447 · prototype

```
void FGatherTextFromAssetsWorkerDirector::ClearIngestPackageResultHandler()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117732)

Комментарий исходника

```
Clear any currently set handler (@see SetIngestPackageResultHandler).
```

<a id="sym-1113091"></a>

## FGatherTextFromAssetsWorkerDirector::IngestPackageResult

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 454 · prototype

```
TOptional<FGatherTextFromAssetsWorkerMessage_PackageResult> FGatherTextFromAssetsWorkerDirector::IngestPackageResult()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117733)

Комментарий исходника

```
Ingest the next package result received from any worker, if any.

@return The package result, or an unset value.
```

<a id="sym-1113092"></a>

## FGatherTextFromAssetsWorkerDirector::IngestPackagesFromCrashedWorkers

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 461 · prototype

```
TArray<FName> FGatherTextFromAssetsWorkerDirector::IngestPackagesFromCrashedWorkers()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117734)

Комментарий исходника

```
Ingest the current queue of packages that failed to be processed due to their worker crashing.

@return The array of packages to handle within the main process.
```

<a id="sym-1113093"></a>

## FGatherTextFromAssetsWorkerDirector::GenerateWorkerCommandLine

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 466 · prototype

```
FString FGatherTextFromAssetsWorkerDirector::GenerateWorkerCommandLine(const FGuid & WorkerId)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117735)

<a id="sym-1113094"></a>

## FGatherTextFromAssetsWorkerDirector::StartWorker

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 467 · prototype

```
FProcHandle FGatherTextFromAssetsWorkerDirector::StartWorker(const FString & WorkerCommandLine)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117736)

<a id="sym-1113095"></a>

## FGatherTextFromAssetsWorkerDirector::HandleWorkerCrashed

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 468 · prototype

```
bool FGatherTextFromAssetsWorkerDirector::HandleWorkerCrashed(const FGuid & WorkerId,FWorkerInfo & WorkerInfo)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117737)

<a id="sym-1113096"></a>

## FGatherTextFromAssetsWorkerDirector::ResetWorkerDiscoveryAndTimeout

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 469 · prototype

```
void FGatherTextFromAssetsWorkerDirector::ResetWorkerDiscoveryAndTimeout(FWorkerInfo & WorkerInfo)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117738)

<a id="sym-1113097"></a>

## FGatherTextFromAssetsWorkerDirector::ResendWorkerPendingPackageRequests

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 470 · prototype

```
void FGatherTextFromAssetsWorkerDirector::ResendWorkerPendingPackageRequests(FWorkerInfo & WorkerInfo)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117739)

<a id="sym-1113098"></a>

## FGatherTextFromAssetsWorkerDirector::BroadcastPingMessage

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 472 · prototype

```
void FGatherTextFromAssetsWorkerDirector::BroadcastPingMessage(const bool bIgnoreDelay=false)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117740)

<a id="sym-1113099"></a>

## FGatherTextFromAssetsWorkerDirector::HandlePongMessage

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 474 · prototype

```
void FGatherTextFromAssetsWorkerDirector::HandlePongMessage(const FGatherTextFromAssetsWorkerMessage_Pong & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117741)

<a id="sym-1113100"></a>

## FGatherTextFromAssetsWorkerDirector::HandlePackageResultMessage

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromAssetsCommandlet.h, строка 475 · prototype

```
void FGatherTextFromAssetsWorkerDirector::HandlePackageResultMessage(const FGatherTextFromAssetsWorkerMessage_PackageResult & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117742)

<a id="sym-1113101"></a>

## UGatherTextFromMetaDataCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromMetadataCommandlet.h, строка 23 · prototype

```
int32 UGatherTextFromMetaDataCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117746)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113102"></a>

## UGatherTextFromMetaDataCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromMetadataCommandlet.h, строка 27 · function

```
EGatherTextCommandletPhase UGatherTextFromMetaDataCommandlet::GetPhase() const
```

AST · строки 27–27

```
27 Возвращает EGatherTextCommandletPhase::UpdateManifests
```

<a id="sym-1113103"></a>

## UGatherTextFromMetaDataCommandlet::ShouldRunInPreview

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromMetadataCommandlet.h, строка 28 · prototype

```
bool UGatherTextFromMetaDataCommandlet::ShouldRunInPreview(const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117745)

<a id="sym-1113104"></a>

## UGatherTextFromMetaDataCommandlet::GatherTextFromUObjects

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromMetadataCommandlet.h, строка 32 · prototype

```
void UGatherTextFromMetaDataCommandlet::GatherTextFromUObjects(const TArray<FString> & IncludePaths,const TArray<FString> & ExcludePaths)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117747)

<a id="sym-1113105"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EGatherTextSourceFileTypes)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1113106"></a>

## UGatherTextFromSourceCommandlet::FSourceLocation::FSourceLocation

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 48 · function

```
UGatherTextFromSourceCommandlet::FSourceLocation::FSourceLocation()
```

AST · строки 48–52

```
49 Инициализирует — : File() , Line(INDEX_NONE)
51 Пустое тело функции.
```

<a id="sym-1113107"></a>

## UGatherTextFromSourceCommandlet::FSourceLocation::FSourceLocation

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 54 · function

```
UGatherTextFromSourceCommandlet::FSourceLocation::FSourceLocation(FString InFile,const int32 InLine)
```

AST · строки 54–58

```
55 Инициализирует — : File(MoveTemp(InFile)) , Line(InLine)
57 Пустое тело функции.
```

<a id="sym-1113108"></a>

## UGatherTextFromSourceCommandlet::FSourceLocation::ToString

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 60 · function

```
FString UGatherTextFromSourceCommandlet::FSourceLocation::ToString() const
```

AST · строки 60–63

```
62 Возвращает (Line == INDEX_NONE) ? File : FString::Printf(TEXT("%s(%d)"), *File, Line)
```

<a id="sym-1113109"></a>

## UGatherTextFromSourceCommandlet::FParsedNestedMacro::FParsedNestedMacro

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 106 · function

```
UGatherTextFromSourceCommandlet::FParsedNestedMacro::FParsedNestedMacro()
```

AST · строки 106–107

```
107 Пустое тело функции.
```

<a id="sym-1113110"></a>

## UGatherTextFromSourceCommandlet::FParsedNestedMacro::FParsedNestedMacro

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 109 · function

```
UGatherTextFromSourceCommandlet::FParsedNestedMacro::FParsedNestedMacro(const FString & InMacroName,const FString & InMacroNameNested,const FString & InFilename,const FString & InContent,int32 InLineStart,int32 InLineCount)
```

AST · строки 109–116

```
110 Инициализирует — : MacroName(InMacroName) , MacroNameNested(InMacroNameNested) , Filename(InFilename) , Content(InContent) , LineStart(InLineStart) , LineCount(InLineCount)
116 Пустое тело функции.
```

<a id="sym-1113111"></a>

## UGatherTextFromSourceCommandlet::FParsedNestedMacro::operator ==

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 118 · function

```
bool UGatherTextFromSourceCommandlet::FParsedNestedMacro::operator ==(const FParsedNestedMacro & Other) const
```

AST · строки 118–125

```
121 Возвращает (MacroName == Other.MacroName && MacroNameNested == Other.MacroNameNested && Filename == Other.Filename && LineStart == Other.LineStart)
```

<a id="sym-1113112"></a>

## UGatherTextFromSourceCommandlet::FParsedNestedMacro::Size

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 127 · prototype

```
int32 UGatherTextFromSourceCommandlet::FParsedNestedMacro::Size(const FParsedNestedMacro & Result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1113113"></a>

## UGatherTextFromSourceCommandlet::FManifestEntryResult::FManifestEntryResult

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 138 · function

```
UGatherTextFromSourceCommandlet::FManifestEntryResult::FManifestEntryResult(const FLocKey & InNamespace,const FString & InSource,const FManifestContext & InContext,const FString & InDescription)
```

AST · строки 138–143

```
139 Инициализирует — : Namespace(InNamespace) , Source(InSource) , Context(InContext) , Description(InDescription)
143 Пустое тело функции.
```

<a id="sym-1113114"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::FMacroArgumentGatherer

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 149 · function

```
UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::FMacroArgumentGatherer()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1113115"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::Gather

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 151 · prototype

```
bool UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::Gather(const TCHAR * Arg,int32 Count)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117772)

<a id="sym-1113116"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::EndArgument

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 152 · prototype

```
bool UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::EndArgument()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117771)

<a id="sym-1113117"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::GetNumberOfArguments

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 155 · prototype

```
int32 UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::GetNumberOfArguments() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117770)

Комментарий исходника

```
Return the number of argument that are completely resolved.
```

<a id="sym-1113118"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::ExtractArguments

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 157 · prototype

```
void UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::ExtractArguments(TArray<FString> & Arguments)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117773)

<a id="sym-1113119"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::OpenDoubleQuotes

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 159 · function

```
void UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::OpenDoubleQuotes()
```

Выполняет присваивание bInDblQuotes из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в bInDblQuotes значение true
```

<a id="sym-1113120"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::CloseDoubleQuotes

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 164 · function

```
void UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::CloseDoubleQuotes()
```

Выполняет присваивание bInDblQuotes из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в bInDblQuotes значение false
```

<a id="sym-1113121"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::IsInDoubleQuotes

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 169 · function

```
bool UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::IsInDoubleQuotes() const
```

AST · строки 169–172

```
171 Возвращает bInDblQuotes
```

<a id="sym-1113122"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::OpenSingleQuotes

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 174 · function

```
void UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::OpenSingleQuotes()
```

Выполняет присваивание bInSglQuotes из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в bInSglQuotes значение true
```

<a id="sym-1113123"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::CloseSingleQuotes

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 179 · function

```
void UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::CloseSingleQuotes()
```

Выполняет присваивание bInSglQuotes из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в bInSglQuotes значение false
```

<a id="sym-1113124"></a>

## UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::IsInSingleQuotes

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 184 · function

```
bool UGatherTextFromSourceCommandlet::FMacroArgumentGatherer::IsInSingleQuotes() const
```

AST · строки 184–187

```
186 Возвращает bInSglQuotes
```

<a id="sym-1113125"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddManifestText

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 198 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddManifestText(const FString & Token,const FString & Namespace,const FString & SourceText,const FManifestContext & Context,bool IsNested)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117774)

<a id="sym-1113126"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::PushMacroBlock

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 200 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::PushMacroBlock(const FString & InBlockCtx)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117775)

<a id="sym-1113127"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::PopMacroBlock

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 202 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::PopMacroBlock()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117776)

<a id="sym-1113128"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::FlushMacroStack

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 204 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::FlushMacroStack()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117777)

<a id="sym-1113129"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::EvaluateEditorOnlyDefineState

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 206 · prototype

```
EEditorOnlyDefineState UGatherTextFromSourceCommandlet::FSourceFileParseContext::EvaluateEditorOnlyDefineState() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117778)

<a id="sym-1113130"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::SetDefine

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 208 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::SetDefine(const FString & InDefineCtx)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117779)

<a id="sym-1113131"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::RemoveDefine

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 210 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::RemoveDefine(const FString & InDefineCtx)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117780)

<a id="sym-1113132"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTable

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 212 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTable(const FName InTableId,const FString & InTableNamespace)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117784)

<a id="sym-1113133"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableFromFile

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 214 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableFromFile(const FName InTableId,const FString & InTableNamespace,const FString & InTableFilename,const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117785)

<a id="sym-1113134"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableEntry

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 216 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableEntry(const FName InTableId,const FString & InKey,const FString & InSourceString,const FString & InDevNotes)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117788)

<a id="sym-1113135"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableEntryMetaData

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 218 · prototype

```
void UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableEntryMetaData(const FName InTableId,const FString & InKey,const FName InMetaDataId,const FString & InMetaData)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117789)

<a id="sym-1113136"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::FSourceFileParseContext

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 249 · function

```
UGatherTextFromSourceCommandlet::FSourceFileParseContext::FSourceFileParseContext(const TMap<FName,FString> & inSplitPlatforms,TArray<FManifestEntryResult> & IoMainpassResults)
```

AST · строки 249–271

```
250 Инициализирует — : FileTypes(EGatherTextSourceFileTypes::None) , Filename() , LineIdx(0) , LineNumber(0) , FilePlatformName() , LineText() , Namespace() , ExcludedRegion(false) , EndParsingCurrentLine(false) , WithinBlockComment(false) , WithinLineComment(false) , WithinStringLiteral(false) , WithinNamespaceDefineLineNumber(INDEX_NONE) , WithinStartingLine(nullptr) , ShouldGatherFromEditorOnlyData(false) , Pass(EGatherSourcePasses::Prepass) , MainpassResults(IoMainpassResults) , MacroBlockStack() , CachedEditorOnlyDefineState() , SplitPlatforms(inSplitPlatforms)
270 Пустое тело функции.
```

<a id="sym-1113137"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableImpl

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 274 · prototype

```
bool UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableImpl(const FName InTableId,const FString & InTableNamespace)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117781)

<a id="sym-1113138"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableEntryImpl

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 275 · prototype

```
bool UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableEntryImpl(const FName InTableId,const FString & InKey,const FString & InSourceString,const FSourceLocation & InSourceLocation,const FName InPlatformName,const FString & InDevNotes)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117782)

<a id="sym-1113139"></a>

## UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableEntryMetaDataImpl

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 276 · prototype

```
bool UGatherTextFromSourceCommandlet::FSourceFileParseContext::AddStringTableEntryMetaDataImpl(const FName InTableId,const FString & InKey,const FName InMetaDataId,const FString & InMetaData,const FSourceLocation & InSourceLocation)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117783)

<a id="sym-1113140"></a>

## UGatherTextFromSourceCommandlet::FParsableDescriptor::~FParsableDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 288 · prototype

```
UGatherTextFromSourceCommandlet::FParsableDescriptor::~FParsableDescriptor()
```

Явное объявление · строки 288–288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1113141"></a>

## UGatherTextFromSourceCommandlet::FParsableDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 289 · prototype

```
const FString & UGatherTextFromSourceCommandlet::FParsableDescriptor::GetToken() const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1113142"></a>

## UGatherTextFromSourceCommandlet::FParsableDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 290 · prototype

```
void UGatherTextFromSourceCommandlet::FParsableDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1113143"></a>

## UGatherTextFromSourceCommandlet::FParsableDescriptor::IsApplicableFile

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 292 · function

```
bool UGatherTextFromSourceCommandlet::FParsableDescriptor::IsApplicableFile(const FString & InFilename) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 292–292

```
292 Возвращает true
```

<a id="sym-1113144"></a>

## UGatherTextFromSourceCommandlet::FParsableDescriptor::IsApplicableFileType

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 293 · function

```
bool UGatherTextFromSourceCommandlet::FParsableDescriptor::IsApplicableFileType(const EGatherTextSourceFileTypes InFileTypes) const
```

Возвращает результат EnumHasAnyFlags с аргументами ApplicableFileTypes, InFileTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает EnumHasAnyFlags(ApplicableFileTypes, InFileTypes)
```

<a id="sym-1113145"></a>

## UGatherTextFromSourceCommandlet::FParsableDescriptor::OverridesLongerTokens

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 294 · function

```
bool UGatherTextFromSourceCommandlet::FParsableDescriptor::OverridesLongerTokens() const
```

AST · строки 294–294

```
294 Возвращает bOverridesLongerTokens
```

<a id="sym-1113146"></a>

## UGatherTextFromSourceCommandlet::FPreProcessorDescriptor::FPreProcessorDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 304 · function

```
UGatherTextFromSourceCommandlet::FPreProcessorDescriptor::FPreProcessorDescriptor()
```

AST · строки 304–308

```
306 Записывает в ApplicableFileTypes значение EGatherTextSourceFileTypes::Cpp
307 Записывает в bOverridesLongerTokens значение true
```

<a id="sym-1113147"></a>

## UGatherTextFromSourceCommandlet::FDefineDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 324 · function

```
const FString & UGatherTextFromSourceCommandlet::FDefineDescriptor::GetToken() const
```

Границы Ctags · строки 324–324

```
324 Возвращает UGatherTextFromSourceCommandlet::DefineString
```

<a id="sym-1113148"></a>

## UGatherTextFromSourceCommandlet::FDefineDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 325 · prototype

```
void UGatherTextFromSourceCommandlet::FDefineDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117790)

<a id="sym-1113149"></a>

## UGatherTextFromSourceCommandlet::FUndefDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 331 · function

```
const FString & UGatherTextFromSourceCommandlet::FUndefDescriptor::GetToken() const
```

Границы Ctags · строки 331–331

```
331 Возвращает FPreProcessorDescriptor::UndefString
```

<a id="sym-1113150"></a>

## UGatherTextFromSourceCommandlet::FUndefDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 332 · prototype

```
void UGatherTextFromSourceCommandlet::FUndefDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117791)

<a id="sym-1113151"></a>

## UGatherTextFromSourceCommandlet::FIfDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 338 · function

```
const FString & UGatherTextFromSourceCommandlet::FIfDescriptor::GetToken() const
```

Границы Ctags · строки 338–338

```
338 Возвращает FPreProcessorDescriptor::IfString
```

<a id="sym-1113152"></a>

## UGatherTextFromSourceCommandlet::FIfDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 339 · prototype

```
void UGatherTextFromSourceCommandlet::FIfDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117792)

<a id="sym-1113153"></a>

## UGatherTextFromSourceCommandlet::FIfDefDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 345 · function

```
const FString & UGatherTextFromSourceCommandlet::FIfDefDescriptor::GetToken() const
```

Границы Ctags · строки 345–345

```
345 Возвращает FPreProcessorDescriptor::IfDefString
```

<a id="sym-1113154"></a>

## UGatherTextFromSourceCommandlet::FIfDefDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 346 · prototype

```
void UGatherTextFromSourceCommandlet::FIfDefDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117793)

<a id="sym-1113155"></a>

## UGatherTextFromSourceCommandlet::FElIfDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 352 · function

```
const FString & UGatherTextFromSourceCommandlet::FElIfDescriptor::GetToken() const
```

Границы Ctags · строки 352–352

```
352 Возвращает FPreProcessorDescriptor::ElIfString
```

<a id="sym-1113156"></a>

## UGatherTextFromSourceCommandlet::FElIfDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 353 · prototype

```
void UGatherTextFromSourceCommandlet::FElIfDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117794)

<a id="sym-1113157"></a>

## UGatherTextFromSourceCommandlet::FElseDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 359 · function

```
const FString & UGatherTextFromSourceCommandlet::FElseDescriptor::GetToken() const
```

Границы Ctags · строки 359–359

```
359 Возвращает FPreProcessorDescriptor::ElseString
```

<a id="sym-1113158"></a>

## UGatherTextFromSourceCommandlet::FElseDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 360 · prototype

```
void UGatherTextFromSourceCommandlet::FElseDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117795)

<a id="sym-1113159"></a>

## UGatherTextFromSourceCommandlet::FEndIfDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 366 · function

```
const FString & UGatherTextFromSourceCommandlet::FEndIfDescriptor::GetToken() const
```

Границы Ctags · строки 366–366

```
366 Возвращает FPreProcessorDescriptor::EndIfString
```

<a id="sym-1113160"></a>

## UGatherTextFromSourceCommandlet::FEndIfDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 367 · prototype

```
void UGatherTextFromSourceCommandlet::FEndIfDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117796)

<a id="sym-1113161"></a>

## UGatherTextFromSourceCommandlet::FMacroDescriptor::FMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 375 · function

```
UGatherTextFromSourceCommandlet::FMacroDescriptor::FMacroDescriptor(FString InName,int32 InMinArgumentNumber)
```

AST · строки 375–380

```
376 Инициализирует — : Name(MoveTemp(InName)) , MinArgumentNumber(InMinArgumentNumber)
379 Записывает в ApplicableFileTypes значение EGatherTextSourceFileTypes::Cpp
```

<a id="sym-1113162"></a>

## UGatherTextFromSourceCommandlet::FMacroDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 382 · function

```
const FString & UGatherTextFromSourceCommandlet::FMacroDescriptor::GetToken() const
```

Границы Ctags · строки 382–385

```
384 Возвращает Name
```

<a id="sym-1113163"></a>

## UGatherTextFromSourceCommandlet::FMacroDescriptor::GetMinNumberOfArgument

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 387 · function

```
int32 UGatherTextFromSourceCommandlet::FMacroDescriptor::GetMinNumberOfArgument() const
```

AST · строки 387–390

```
389 Возвращает MinArgumentNumber
```

<a id="sym-1113164"></a>

## UGatherTextFromSourceCommandlet::FMacroDescriptor::ParseArgsFromMacro

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 393 · prototype

```
bool UGatherTextFromSourceCommandlet::FMacroDescriptor::ParseArgsFromMacro(const FString & Text,TArray<FString> & Args,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117798)

<a id="sym-1113165"></a>

## UGatherTextFromSourceCommandlet::FMacroDescriptor::ParseArgsFromNextLines

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 394 · prototype

```
bool UGatherTextFromSourceCommandlet::FMacroDescriptor::ParseArgsFromNextLines(FMacroArgumentGatherer & ArgsGatherer,int32 & BracketStack,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117799)

<a id="sym-1113166"></a>

## UGatherTextFromSourceCommandlet::FMacroDescriptor::ParseArgumentString

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 395 · prototype

```
bool UGatherTextFromSourceCommandlet::FMacroDescriptor::ParseArgumentString(const FString & Text,const int32 OpenBracketIdx,int32 & BracketStack,const FSourceFileParseContext & Context,FMacroArgumentGatherer & ArgsGatherer) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117797)

<a id="sym-1113167"></a>

## UGatherTextFromSourceCommandlet::FMacroDescriptor::PrepareArgument

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 397 · prototype

```
bool UGatherTextFromSourceCommandlet::FMacroDescriptor::PrepareArgument(FString & Argument,bool IsAutoText,const FString & IdentForLogging,bool & OutHasQuotes)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117800)

<a id="sym-1113168"></a>

## UGatherTextFromSourceCommandlet::FUICommandMacroDescriptor::FUICommandMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 409 · function

```
UGatherTextFromSourceCommandlet::FUICommandMacroDescriptor::FUICommandMacroDescriptor()
```

AST · строки 409–412

```
410 Инициализирует — : FMacroDescriptor(MacroString_UI_COMMAND, 5)
411 Пустое тело функции.
```

<a id="sym-1113169"></a>

## UGatherTextFromSourceCommandlet::FUICommandMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 414 · prototype

```
void UGatherTextFromSourceCommandlet::FUICommandMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117802)

<a id="sym-1113170"></a>

## UGatherTextFromSourceCommandlet::FUICommandMacroDescriptor::FUICommandMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 417 · function

```
UGatherTextFromSourceCommandlet::FUICommandMacroDescriptor::FUICommandMacroDescriptor(FString InName,int32 InMinNumberOfArgument)
```

AST · строки 417–420

```
418 Инициализирует — : FMacroDescriptor(MoveTemp(InName), InMinNumberOfArgument)
419 Пустое тело функции.
```

<a id="sym-1113171"></a>

## UGatherTextFromSourceCommandlet::FUICommandMacroDescriptor::TryParseArgs

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 422 · prototype

```
void UGatherTextFromSourceCommandlet::FUICommandMacroDescriptor::TryParseArgs(const FString & Text,FSourceFileParseContext & Context,const TArray<FString> & Arguments,const int32 ArgIndexOffset) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117801)

<a id="sym-1113172"></a>

## UGatherTextFromSourceCommandlet::FUICommandExtMacroDescriptor::FUICommandExtMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 428 · function

```
UGatherTextFromSourceCommandlet::FUICommandExtMacroDescriptor::FUICommandExtMacroDescriptor()
```

AST · строки 428–431

```
429 Инициализирует — : FUICommandMacroDescriptor(MacroString_UI_COMMAND_EXT, 5)
430 Пустое тело функции.
```

<a id="sym-1113173"></a>

## UGatherTextFromSourceCommandlet::FUICommandExtMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 433 · prototype

```
void UGatherTextFromSourceCommandlet::FUICommandExtMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117803)

<a id="sym-1113174"></a>

## UGatherTextFromSourceCommandlet::FNestedMacroPrepassDescriptor::FNestedMacroPrepassDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 444 · function

```
UGatherTextFromSourceCommandlet::FNestedMacroPrepassDescriptor::FNestedMacroPrepassDescriptor(TArray<FParsedNestedMacro> & InPrepassResults)
```

AST · строки 444–448

```
445 Инициализирует — : FMacroDescriptor(UGatherTextFromSourceCommandlet::DefineString, INT_MAX) , PrepassResults(InPrepassResults)
447 Пустое тело функции.
```

<a id="sym-1113175"></a>

## UGatherTextFromSourceCommandlet::FNestedMacroPrepassDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 450 · prototype

```
void UGatherTextFromSourceCommandlet::FNestedMacroPrepassDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117804)

<a id="sym-1113176"></a>

## UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::FNestedMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 460 · function

```
UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::FNestedMacroDescriptor(FString InMacroName,FString InMacroNameNested,FString InFilename,FString InContent)
```

AST · строки 460–466

```
461 Инициализирует — : FMacroDescriptor(MoveTemp(InMacroName), 1) , MacroNameNested(MoveTemp(InMacroNameNested)) , Filename(MoveTemp(InFilename)) , Content(MoveTemp(InContent))
465 Пустое тело функции.
```

<a id="sym-1113177"></a>

## UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 468 · prototype

```
void UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117806)

<a id="sym-1113178"></a>

## UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::IsApplicableFile

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 470 · prototype

```
bool UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::IsApplicableFile(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117808)

<a id="sym-1113179"></a>

## UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::TestNestedMacroDescriptorParseArgs

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 472 · prototype

```
void UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::TestNestedMacroDescriptorParseArgs()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117824)

<a id="sym-1113180"></a>

## UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::TryParseArgs

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 475 · prototype

```
void UGatherTextFromSourceCommandlet::FNestedMacroDescriptor::TryParseArgs(const FString & MacroInnerParams,FString & ParamsNewAll)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117809)

<a id="sym-1113181"></a>

## UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FMacroArg::FMacroArg

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 498 · function

```
UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FMacroArg::FMacroArg(EMacroArgSemantic InSema,bool InIsAutoText)
```

AST · строки 498–498

```
498 Инициализирует — : Semantic(InSema), IsAutoText(InIsAutoText)
498 Пустое тело функции.
```

<a id="sym-1113182"></a>

## UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FStringMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 501 · function

```
UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FStringMacroDescriptor(FString InName,FMacroArg Arg0,FMacroArg Arg1,FMacroArg Arg2,FMacroArg Arg3)
```

AST · строки 501–508

```
501 Инициализирует — : FMacroDescriptor(InName, 4)
503 Записывает в ApplicableFileTypes значение EGatherTextSourceFileTypes::Cpp | EGatherTextSourceFileTypes::Ini
504 Вызывает Arguments.Add(Arg0)
505 Вызывает Arguments.Add(Arg1)
506 Вызывает Arguments.Add(Arg2)
507 Вызывает Arguments.Add(Arg3)
```

<a id="sym-1113183"></a>

## UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FStringMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 510 · function

```
UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FStringMacroDescriptor(FString InName,FMacroArg Arg0,FMacroArg Arg1,FMacroArg Arg2)
```

AST · строки 510–516

```
510 Инициализирует — : FMacroDescriptor(InName, 3)
512 Записывает в ApplicableFileTypes значение EGatherTextSourceFileTypes::Cpp | EGatherTextSourceFileTypes::Ini
513 Вызывает Arguments.Add(Arg0)
514 Вызывает Arguments.Add(Arg1)
515 Вызывает Arguments.Add(Arg2)
```

<a id="sym-1113184"></a>

## UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FStringMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 518 · function

```
UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FStringMacroDescriptor(FString InName,FMacroArg Arg0,FMacroArg Arg1)
```

AST · строки 518–523

```
518 Инициализирует — : FMacroDescriptor(InName, 2)
520 Записывает в ApplicableFileTypes значение EGatherTextSourceFileTypes::Cpp | EGatherTextSourceFileTypes::Ini
521 Вызывает Arguments.Add(Arg0)
522 Вызывает Arguments.Add(Arg1)
```

<a id="sym-1113185"></a>

## UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FStringMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 525 · function

```
UGatherTextFromSourceCommandlet::FStringMacroDescriptor::FStringMacroDescriptor(FString InName,FMacroArg Arg0)
```

AST · строки 525–529

```
525 Инициализирует — : FMacroDescriptor(InName, 1)
527 Записывает в ApplicableFileTypes значение EGatherTextSourceFileTypes::Cpp | EGatherTextSourceFileTypes::Ini
528 Вызывает Arguments.Add(Arg0)
```

<a id="sym-1113186"></a>

## UGatherTextFromSourceCommandlet::FStringMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 531 · prototype

```
void UGatherTextFromSourceCommandlet::FStringMacroDescriptor::TryParse(const FString & LineText,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117810)

<a id="sym-1113187"></a>

## UGatherTextFromSourceCommandlet::FStringTableMacroDescriptor::FStringTableMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 540 · function

```
UGatherTextFromSourceCommandlet::FStringTableMacroDescriptor::FStringTableMacroDescriptor()
```

AST · строки 540–543

```
541 Инициализирует — : FMacroDescriptor(TEXT("LOCTABLE_NEW"), 2)
542 Пустое тело функции.
```

<a id="sym-1113188"></a>

## UGatherTextFromSourceCommandlet::FStringTableMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 545 · prototype

```
void UGatherTextFromSourceCommandlet::FStringTableMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117811)

<a id="sym-1113189"></a>

## UGatherTextFromSourceCommandlet::FStringTableFromFileMacroDescriptor::FStringTableFromFileMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 551 · function

```
UGatherTextFromSourceCommandlet::FStringTableFromFileMacroDescriptor::FStringTableFromFileMacroDescriptor(FString InName,FString InRootPath)
```

AST · строки 551–552

```
552 Инициализирует — : FMacroDescriptor(MoveTemp(InName), 3), RootPath(MoveTemp(InRootPath))
552 Пустое тело функции.
```

<a id="sym-1113190"></a>

## UGatherTextFromSourceCommandlet::FStringTableFromFileMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 554 · prototype

```
void UGatherTextFromSourceCommandlet::FStringTableFromFileMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117812)

<a id="sym-1113191"></a>

## UGatherTextFromSourceCommandlet::FStringTableEntryMacroDescriptor::FStringTableEntryMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 563 · function

```
UGatherTextFromSourceCommandlet::FStringTableEntryMacroDescriptor::FStringTableEntryMacroDescriptor()
```

AST · строки 563–566

```
564 Инициализирует — : FMacroDescriptor(TEXT("LOCTABLE_SETSTRING"), 3)
565 Пустое тело функции.
```

<a id="sym-1113192"></a>

## UGatherTextFromSourceCommandlet::FStringTableEntryMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 568 · prototype

```
void UGatherTextFromSourceCommandlet::FStringTableEntryMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117813)

<a id="sym-1113193"></a>

## UGatherTextFromSourceCommandlet::FStringTableNotedEntryMacroDescriptor::FStringTableNotedEntryMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 574 · function

```
UGatherTextFromSourceCommandlet::FStringTableNotedEntryMacroDescriptor::FStringTableNotedEntryMacroDescriptor()
```

AST · строки 574–577

```
575 Инициализирует — : FMacroDescriptor(TEXT("LOCTABLE_SETNOTESTRING"), 4)
576 Пустое тело функции.
```

<a id="sym-1113194"></a>

## UGatherTextFromSourceCommandlet::FStringTableNotedEntryMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 579 · prototype

```
void UGatherTextFromSourceCommandlet::FStringTableNotedEntryMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117814)

<a id="sym-1113195"></a>

## UGatherTextFromSourceCommandlet::FStringTableEntryMetaDataMacroDescriptor::FStringTableEntryMetaDataMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 585 · function

```
UGatherTextFromSourceCommandlet::FStringTableEntryMetaDataMacroDescriptor::FStringTableEntryMetaDataMacroDescriptor()
```

AST · строки 585–588

```
586 Инициализирует — : FMacroDescriptor(TEXT("LOCTABLE_SETMETA"), 4)
587 Пустое тело функции.
```

<a id="sym-1113196"></a>

## UGatherTextFromSourceCommandlet::FStringTableEntryMetaDataMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 590 · prototype

```
void UGatherTextFromSourceCommandlet::FStringTableEntryMetaDataMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117815)

<a id="sym-1113197"></a>

## UGatherTextFromSourceCommandlet::FStructuredLogMacroDescriptor::CalculateMinimumArgumentCount

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 603 · prototype

```
int32 UGatherTextFromSourceCommandlet::FStructuredLogMacroDescriptor::CalculateMinimumArgumentCount(EFlags Flags)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117816)

<a id="sym-1113198"></a>

## UGatherTextFromSourceCommandlet::FStructuredLogMacroDescriptor::FStructuredLogMacroDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 605 · prototype

```
UGatherTextFromSourceCommandlet::FStructuredLogMacroDescriptor::FStructuredLogMacroDescriptor(const TCHAR * Name,EFlags Flags)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117817)

<a id="sym-1113199"></a>

## UGatherTextFromSourceCommandlet::FStructuredLogMacroDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 607 · prototype

```
void UGatherTextFromSourceCommandlet::FStructuredLogMacroDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117818)

<a id="sym-1113200"></a>

## UGatherTextFromSourceCommandlet::FRIEND_ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 613 · prototype

```
UGatherTextFromSourceCommandlet::FRIEND_ENUM_CLASS_FLAGS(FStructuredLogMacroDescriptor::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1113201"></a>

## UGatherTextFromSourceCommandlet::FDeclareErrorDescriptor::FDeclareErrorDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 618 · prototype

```
UGatherTextFromSourceCommandlet::FDeclareErrorDescriptor::FDeclareErrorDescriptor(const TCHAR * InMacroName,const TCHAR * InKeyParameterName,int32 InMinArguments,int32 InNamespaceIndex,int32 InKeyIndex,int32 InTextIndex)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117820)

<a id="sym-1113202"></a>

## UGatherTextFromSourceCommandlet::FDeclareErrorDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 620 · prototype

```
void UGatherTextFromSourceCommandlet::FDeclareErrorDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117821)

<a id="sym-1113203"></a>

## UGatherTextFromSourceCommandlet::FIniNamespaceDescriptor::FIniNamespaceDescriptor

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 632 · function

```
UGatherTextFromSourceCommandlet::FIniNamespaceDescriptor::FIniNamespaceDescriptor()
```

Выполняет присваивание ApplicableFileTypes из EGatherTextSourceFileTypes::Ini. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 632–635

```
634 Записывает в ApplicableFileTypes значение EGatherTextSourceFileTypes::Ini
```

<a id="sym-1113204"></a>

## UGatherTextFromSourceCommandlet::FIniNamespaceDescriptor::GetToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 637 · function

```
const FString & UGatherTextFromSourceCommandlet::FIniNamespaceDescriptor::GetToken() const
```

Границы Ctags · строки 637–637

```
637 Возвращает FPreProcessorDescriptor::IniNamespaceString
```

<a id="sym-1113205"></a>

## UGatherTextFromSourceCommandlet::FIniNamespaceDescriptor::TryParse

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 638 · prototype

```
void UGatherTextFromSourceCommandlet::FIniNamespaceDescriptor::TryParse(const FString & Text,FSourceFileParseContext & Context) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117822)

<a id="sym-1113206"></a>

## UGatherTextFromSourceCommandlet::GetFilesToProcess

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 649 · prototype

```
void UGatherTextFromSourceCommandlet::GetFilesToProcess(const TArray<FString> & SearchDirectoryPaths,const TArray<FString> & FileNameFilters,TArray<FString> & IncludePathFilters,TArray<FString> & ExcludePathFilters,TArray<FString> & FilesToProcess,bool bAdditionalGatherPaths) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117752)

<a id="sym-1113207"></a>

## UGatherTextFromSourceCommandlet::GetParsables

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 650 · prototype

```
void UGatherTextFromSourceCommandlet::GetParsables(TArray<FParsableDescriptor * > & Parsables,EGatherSourcePasses Pass,TArray<FParsedNestedMacro> & PrepassResults)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117758)

<a id="sym-1113208"></a>

## UGatherTextFromSourceCommandlet::RunPass

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 651 · prototype

```
void UGatherTextFromSourceCommandlet::RunPass(EGatherSourcePasses Pass,bool ShouldGatherFromEditorOnlyData,const TArray<FString> & FilesToProcess,const FString & GatheredSourceBasePath,TArray<FParsedNestedMacro> & PrepassResults)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117759)

<a id="sym-1113209"></a>

## UGatherTextFromSourceCommandlet::UnescapeLiteralCharacterEscapeSequences

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 653 · prototype

```
FString UGatherTextFromSourceCommandlet::UnescapeLiteralCharacterEscapeSequences(const FString & InString)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117761)

<a id="sym-1113210"></a>

## UGatherTextFromSourceCommandlet::RemoveStringFromTextMacro

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 654 · prototype

```
FString UGatherTextFromSourceCommandlet::RemoveStringFromTextMacro(const FString & TextMacro,const FString & IdentForLogging,bool & Error)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117762)

<a id="sym-1113211"></a>

## UGatherTextFromSourceCommandlet::StripCommentsFromToken

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 655 · prototype

```
FString UGatherTextFromSourceCommandlet::StripCommentsFromToken(const FString & InToken,FSourceFileParseContext & Context)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117763)

<a id="sym-1113212"></a>

## UGatherTextFromSourceCommandlet::ParseSourceText

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 656 · prototype

```
bool UGatherTextFromSourceCommandlet::ParseSourceText(const FString & Text,const TArray<FParsableDescriptor * > & Parsables,FSourceFileParseContext & ParseCtxt,TArray<FParsedNestedMacro> & PrepassResults)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117764)

<a id="sym-1113213"></a>

## UGatherTextFromSourceCommandlet::CountFileTypes

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 657 · prototype

```
void UGatherTextFromSourceCommandlet::CountFileTypes(const TArray<FString> & FilesToProcess,EGatherSourcePasses Pass)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117765)

<a id="sym-1113214"></a>

## UGatherTextFromSourceCommandlet::PrunePrepassResults

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 658 · prototype

```
void UGatherTextFromSourceCommandlet::PrunePrepassResults(TArray<FParsedNestedMacro> & Results)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117766)

<a id="sym-1113215"></a>

## UGatherTextFromSourceCommandlet::HandledInPrepass

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 659 · prototype

```
bool UGatherTextFromSourceCommandlet::HandledInPrepass(const TArray<FParsedNestedMacro> & Results,const FString & Filename,int32 LineNumber,int32 & AdvanceByLines)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117768)

<a id="sym-1113216"></a>

## UGatherTextFromSourceCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 663 · prototype

```
int32 UGatherTextFromSourceCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117751)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113217"></a>

## UGatherTextFromSourceCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 666 · function

```
EGatherTextCommandletPhase UGatherTextFromSourceCommandlet::GetPhase() const
```

AST · строки 666–666

```
666 Возвращает EGatherTextCommandletPhase::UpdateManifests
```

<a id="sym-1113218"></a>

## UGatherTextFromSourceCommandlet::ShouldRunInPreview

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 667 · prototype

```
bool UGatherTextFromSourceCommandlet::ShouldRunInPreview(const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117750)

<a id="sym-1113219"></a>

## UGatherTextFromSourceCommandlet::LogStats

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 670 · prototype

```
void UGatherTextFromSourceCommandlet::LogStats()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117769)

<a id="sym-1113220"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Commandlets/GatherTextFromSourceCommandlet.h, строка 674 · prototype

```
ENUM_CLASS_FLAGS(UGatherTextFromSourceCommandlet::FStructuredLogMacroDescriptor::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1113221"></a>

## UGenerateAssetManifestCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GenerateAssetManifestCommandlet.h, строка 16 · prototype

```
int32 UGenerateAssetManifestCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117827)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113222"></a>

## UGenerateBlueprintAPICommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GenerateBlueprintAPICommandlet.h, строка 17 · prototype

```
int32 UGenerateBlueprintAPICommandlet::Main(FString const & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117867)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113223"></a>

## UGenerateDistillFileSetsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GenerateDistillFileSetsCommandlet.h, строка 20 · prototype

```
int32 UGenerateDistillFileSetsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117874)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113224"></a>

## UGenerateGatherArchiveCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GenerateGatherArchiveCommandlet.h, строка 20 · prototype

```
int32 UGenerateGatherArchiveCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117882)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113225"></a>

## UGenerateGatherArchiveCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/GenerateGatherArchiveCommandlet.h, строка 22 · function

```
EGatherTextCommandletPhase UGenerateGatherArchiveCommandlet::GetPhase() const
```

AST · строки 22–22

```
22 Возвращает EGatherTextCommandletPhase::UpdateArchives
```

<a id="sym-1113226"></a>

## UGenerateGatherArchiveCommandlet::CanParallelize

Source/Editor/UnrealEd/Classes/Commandlets/GenerateGatherArchiveCommandlet.h, строка 23 · function

```
bool UGenerateGatherArchiveCommandlet::CanParallelize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1113227"></a>

## UGenerateGatherManifestCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GenerateGatherManifestCommandlet.h, строка 20 · prototype

```
int32 UGenerateGatherManifestCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117892)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113228"></a>

## UGenerateGatherManifestCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/GenerateGatherManifestCommandlet.h, строка 23 · function

```
EGatherTextCommandletPhase UGenerateGatherManifestCommandlet::GetPhase() const
```

AST · строки 23–23

```
23 Возвращает EGatherTextCommandletPhase::UpdateManifests
```

<a id="sym-1113229"></a>

## UGenerateGatherManifestCommandlet::ShouldRunInPreview

Source/Editor/UnrealEd/Classes/Commandlets/GenerateGatherManifestCommandlet.h, строка 24 · prototype

```
bool UGenerateGatherManifestCommandlet::ShouldRunInPreview(const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117893)

<a id="sym-1113230"></a>

## UGenerateTextLocalizationReportCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationReportCommandlet.h, строка 17 · prototype

```
int32 UGenerateTextLocalizationReportCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117896)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113231"></a>

## UGenerateTextLocalizationReportCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationReportCommandlet.h, строка 20 · function

```
EGatherTextCommandletPhase UGenerateTextLocalizationReportCommandlet::GetPhase() const
```

AST · строки 20–20

```
20 Возвращает EGatherTextCommandletPhase::Finalize
```

<a id="sym-1113232"></a>

## UGenerateTextLocalizationReportCommandlet::CanParallelize

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationReportCommandlet.h, строка 21 · function

```
bool UGenerateTextLocalizationReportCommandlet::CanParallelize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1113233"></a>

## UGenerateTextLocalizationReportCommandlet::ShouldRunInPreview

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationReportCommandlet.h, строка 23 · function

```
bool UGenerateTextLocalizationReportCommandlet::ShouldRunInPreview(const TArray<FString> & Switches,const TMap<FString,FString> & ParamVals) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-1113234"></a>

## UGenerateTextLocalizationReportCommandlet::ProcessWordCountReport

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationReportCommandlet.h, строка 34 · prototype

```
bool UGenerateTextLocalizationReportCommandlet::ProcessWordCountReport(const FString & SourcePath,const FString & DestinationPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117897)

Комментарий исходника

```
Collects word count info and writes out a report.
@param SourcePath - Source path to localization files.
@param DestinationPath - The destination folder the report will be write to.
@return True if successful; false oterwise.
```

<a id="sym-1113235"></a>

## UGenerateTextLocalizationReportCommandlet::ProcessConflictReport

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationReportCommandlet.h, строка 42 · prototype

```
bool UGenerateTextLocalizationReportCommandlet::ProcessConflictReport(const FString & DestinationPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117898)

Комментарий исходника

```
Writes out a report representing localization conflicts.  These are conflicts where the namespace
and key match but the source text differs.
@param DestinationPath - The destination folder the report will be write to.
@return True if successful; false oterwise.
```

<a id="sym-1113236"></a>

## UGenerateTextLocalizationResourceCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationResourceCommandlet.h, строка 21 · prototype

```
int32 UGenerateTextLocalizationResourceCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117901)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113237"></a>

## UGenerateTextLocalizationResourceCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationResourceCommandlet.h, строка 24 · function

```
EGatherTextCommandletPhase UGenerateTextLocalizationResourceCommandlet::GetPhase() const
```

AST · строки 24–24

```
24 Возвращает EGatherTextCommandletPhase::Compile
```

<a id="sym-1113238"></a>

## UGenerateTextLocalizationResourceCommandlet::CanParallelize

Source/Editor/UnrealEd/Classes/Commandlets/GenerateTextLocalizationResourceCommandlet.h, строка 25 · function

```
bool UGenerateTextLocalizationResourceCommandlet::CanParallelize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1113239"></a>

## UImportDialogueScriptCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ImportDialogueScriptCommandlet.h, строка 20 · prototype

```
int32 UImportDialogueScriptCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117919)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113240"></a>

## UImportDialogueScriptCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/ImportDialogueScriptCommandlet.h, строка 23 · function

```
EGatherTextCommandletPhase UImportDialogueScriptCommandlet::GetPhase() const
```

AST · строки 23–23

```
23 Возвращает EGatherTextCommandletPhase::Import
```

<a id="sym-1113241"></a>

## UImportDialogueScriptCommandlet::ImportDialogueScriptForCulture

Source/Editor/UnrealEd/Classes/Commandlets/ImportDialogueScriptCommandlet.h, строка 26 · prototype

```
bool UImportDialogueScriptCommandlet::ImportDialogueScriptForCulture(FLocTextHelper & InLocTextHelper,const FString & InDialogueScriptFileName,const FString & InCultureName,const bool bIsNativeCulture)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117920)

<a id="sym-1113242"></a>

## UImportLocalizedDialogueCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ImportLocalizedDialogueCommandlet.h, строка 24 · prototype

```
int32 UImportLocalizedDialogueCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117923)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113243"></a>

## UImportLocalizedDialogueCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/ImportLocalizedDialogueCommandlet.h, строка 27 · function

```
EGatherTextCommandletPhase UImportLocalizedDialogueCommandlet::GetPhase() const
```

AST · строки 27–27

```
27 Возвращает EGatherTextCommandletPhase::Import
```

<a id="sym-1113244"></a>

## UImportLocalizedDialogueCommandlet::ImportDialogueForCulture

Source/Editor/UnrealEd/Classes/Commandlets/ImportLocalizedDialogueCommandlet.h, строка 41 · prototype

```
bool UImportLocalizedDialogueCommandlet::ImportDialogueForCulture(FLocTextHelper & InLocTextHelper,UDialogueWave * const DialogueWave,const FString & DialogueWaveSubPath,const FCultureImportInfo & InCultureImportInfo,const bool bImportAsSource)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117924)

<a id="sym-1113245"></a>

## UImportLocalizedDialogueCommandlet::ConditionalImportSoundWave

Source/Editor/UnrealEd/Classes/Commandlets/ImportLocalizedDialogueCommandlet.h, строка 43 · prototype

```
USoundWave * UImportLocalizedDialogueCommandlet::ConditionalImportSoundWave(const FString & InSoundWavePackageName,const FString & InSoundWaveAssetName,const FString & InWavFilename) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117927)

<a id="sym-1113246"></a>

## UImportLocalizedDialogueCommandlet::ImportSoundWave

Source/Editor/UnrealEd/Classes/Commandlets/ImportLocalizedDialogueCommandlet.h, строка 44 · prototype

```
USoundWave * UImportLocalizedDialogueCommandlet::ImportSoundWave(const FString & InSoundWavePackageName,const FString & InSoundWaveAssetName,const FString & InWavFilename) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117929)

<a id="sym-1113247"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFileEntry::FLocalizationFileEntry

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 28 · function

```
UInternationalizationConditioningCommandlet::FLocalizationFileEntry::FLocalizationFileEntry(const FString & InFile,const FString & InNamespace,const FString & InKey,const FString & InSourceText,const FString & InTranslatedText)
```

AST · строки 28–36

```
29 Инициализирует — : File( InFile ) , Namespace( InNamespace ) , Key ( InKey ) , SourceText( InSourceText ) , TranslatedText( InTranslatedText )
34 Пустое тело функции.
```

<a id="sym-1113248"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::FLocalizationFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 76 · prototype

```
UInternationalizationConditioningCommandlet::FLocalizationFile::FLocalizationFile(const FString & InPath,FConfigFile * const InConfigFile)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117931)

Комментарий исходника

```
Standard constructor
```

<a id="sym-1113249"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::FLocalizationFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 79 · prototype

```
UInternationalizationConditioningCommandlet::FLocalizationFile::FLocalizationFile(const TSharedRef<FLocalizationFile> Other)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117932)

Комментарий исходника

```
Copy ctor
```

<a id="sym-1113250"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::~FLocalizationFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 82 · prototype

```
UInternationalizationConditioningCommandlet::FLocalizationFile::~FLocalizationFile()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117933)

Комментарий исходника

```
Dtor
```

<a id="sym-1113251"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::CompareToCounterpart

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 87 · prototype

```
void UInternationalizationConditioningCommandlet::FLocalizationFile::CompareToCounterpart(TSharedPtr<FLocalizationFile> Other)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117936)

Комментарий исходника

```
Compares the data in this loc file against the data in the specified counterpart file, placing the results in the various tracking arrays.
```

<a id="sym-1113252"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::GetFullName

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 90 · function

```
const FString UInternationalizationConditioningCommandlet::FLocalizationFile::GetFullName() const
```

AST · строки 90–90

```
90 Возвращает LocFilename
```

<a id="sym-1113253"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::GetDirectoryName

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 91 · function

```
const FString UInternationalizationConditioningCommandlet::FLocalizationFile::GetDirectoryName() const
```

Возвращает результат FPaths::GetPath с аргументами LocFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает FPaths::GetPath(LocFilename)
```

<a id="sym-1113254"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::GetFilename

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 92 · function

```
const FString UInternationalizationConditioningCommandlet::FLocalizationFile::GetFilename() const
```

Возвращает результат FPaths::GetBaseFilename с аргументами LocFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает FPaths::GetBaseFilename(LocFilename)
```

<a id="sym-1113255"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::GetExtension

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 93 · function

```
const FString UInternationalizationConditioningCommandlet::FLocalizationFile::GetExtension() const
```

Возвращает результат FPaths::GetExtension с аргументами LocFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает FPaths::GetExtension(LocFilename)
```

<a id="sym-1113256"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::GetFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 94 · function

```
class:FConfigFile * UInternationalizationConditioningCommandlet::FLocalizationFile::GetFile() const
```

AST · строки 94–94

```
94 Возвращает LocFile
```

<a id="sym-1113257"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::GetIdenticalProperties

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 99 · prototype

```
void UInternationalizationConditioningCommandlet::FLocalizationFile::GetIdenticalProperties(TArray<FLocalizationFileEntry> & OutProperties) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117934)

Комментарий исходника

```
Appends all the entries that have matching primary language and translated text to the passed in array.
```

<a id="sym-1113258"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFile::GetTranslatedProperties

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 104 · prototype

```
void UInternationalizationConditioningCommandlet::FLocalizationFile::GetTranslatedProperties(TArray<FLocalizationFileEntry> & OutProperties) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117935)

Комментарий исходника

```
Appends all the entries that have non-empty translated text to the passed in array.  Note this will not get entries where the primary language text is the same as the translated text, use GetIdenticalProperties() instead.
```

<a id="sym-1113259"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::FLocalizationFilePair

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 116 · function

```
UInternationalizationConditioningCommandlet::FLocalizationFilePair::FLocalizationFilePair()
```

AST · строки 116–116

```
116 Инициализирует — : NativeFile(NULL), ForeignFile(NULL)
116 Пустое тело функции.
```

<a id="sym-1113260"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::~FLocalizationFilePair

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 117 · prototype

```
UInternationalizationConditioningCommandlet::FLocalizationFilePair::~FLocalizationFilePair()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117937)

<a id="sym-1113261"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::CompareFiles

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 122 · prototype

```
void UInternationalizationConditioningCommandlet::FLocalizationFilePair::CompareFiles()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117938)

Комментарий исходника

```
Compares the two loc files against each other.
```

<a id="sym-1113262"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::GetIdenticalProperties

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 127 · prototype

```
void UInternationalizationConditioningCommandlet::FLocalizationFilePair::GetIdenticalProperties(TArray<FLocalizationFileEntry> & Properties)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117940)

Комментарий исходника

```
Adds any identical entries to an array.
```

<a id="sym-1113263"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::GetTranslatedProperties

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 132 · prototype

```
void UInternationalizationConditioningCommandlet::FLocalizationFilePair::GetTranslatedProperties(TArray<FLocalizationFileEntry> & Properties)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117939)

Комментарий исходника

```
Adds entries that differ and are non-empty to an array.
```

<a id="sym-1113264"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::SetNativeFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 137 · prototype

```
bool UInternationalizationConditioningCommandlet::FLocalizationFilePair::SetNativeFile(const FString & NativeFilename,FConfigFile * const NativeConfigFile)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117941)

Комментарий исходника

```
Assigns the native version of the loc file pair.
```

<a id="sym-1113265"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::SetForeignFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 142 · prototype

```
bool UInternationalizationConditioningCommandlet::FLocalizationFilePair::SetForeignFile(const FString & ForeignFilename,FConfigFile * const ForeignConfigFile)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117942)

Комментарий исходника

```
Assigns the foreign version of this loc file pair.
```

<a id="sym-1113266"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::GetFilename

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 145 · prototype

```
const FString UInternationalizationConditioningCommandlet::FLocalizationFilePair::GetFilename()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117943)

Комментарий исходника

```
returns the filename (without path or extension info) for this file pair
```

<a id="sym-1113267"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::HasNativeFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 147 · prototype

```
bool UInternationalizationConditioningCommandlet::FLocalizationFilePair::HasNativeFile()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117944)

<a id="sym-1113268"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::HasForeignFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 149 · prototype

```
bool UInternationalizationConditioningCommandlet::FLocalizationFilePair::HasForeignFile()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117945)

<a id="sym-1113269"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::HasNativeFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 151 · prototype

```
bool UInternationalizationConditioningCommandlet::FLocalizationFilePair::HasNativeFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117946)

<a id="sym-1113270"></a>

## UInternationalizationConditioningCommandlet::FLocalizationFilePair::HasForeignFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 153 · prototype

```
bool UInternationalizationConditioningCommandlet::FLocalizationFilePair::HasForeignFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117947)

<a id="sym-1113271"></a>

## UInternationalizationConditioningCommandlet::FindNativeIndex

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 162 · prototype

```
int32 UInternationalizationConditioningCommandlet::FindNativeIndex(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117949)

Комментарий исходника

```
Returns the index of the loc file pair that contains the native version of the specified filename, or INDEX_NONE if it isn't found
```

<a id="sym-1113272"></a>

## UInternationalizationConditioningCommandlet::FindForeignIndex

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 167 · prototype

```
int32 UInternationalizationConditioningCommandlet::FindForeignIndex(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117950)

Комментарий исходника

```
Returns the index of the loc file pair that contains the native version of the specified filename, or INDEX_NONE if it isn't found
```

<a id="sym-1113273"></a>

## UInternationalizationConditioningCommandlet::AddNativeFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 172 · prototype

```
void UInternationalizationConditioningCommandlet::AddNativeFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117951)

Комментарий исходника

```
Adds the specified file as the native version for a loc file pair
```

<a id="sym-1113274"></a>

## UInternationalizationConditioningCommandlet::AddForeignFile

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 177 · prototype

```
void UInternationalizationConditioningCommandlet::AddForeignFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117952)

Комментарий исходника

```
Adds the specified file as the foreign version for a loc file pair
```

<a id="sym-1113275"></a>

## UInternationalizationConditioningCommandlet::ReadLocFiles

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 182 · prototype

```
void UInternationalizationConditioningCommandlet::ReadLocFiles(const TArray<FString> & NativeFilenames,const TArray<FString> & ForeignFilenames)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117953)

Комментарий исходника

```
Initializes the LocPairs arrays using the list of filenames provided.
```

<a id="sym-1113276"></a>

## UInternationalizationConditioningCommandlet::ProcessManifest

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 184 · prototype

```
bool UInternationalizationConditioningCommandlet::ProcessManifest(const FString & PrimaryLangExt,const FString & SourcePath,const FString & DestinationPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117954)

<a id="sym-1113277"></a>

## UInternationalizationConditioningCommandlet::ProcessArchive

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 186 · prototype

```
bool UInternationalizationConditioningCommandlet::ProcessArchive(const FString & PrimaryLangExt,const FString & SourcePath,const FString & DestinationPath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117956)

<a id="sym-1113278"></a>

## UInternationalizationConditioningCommandlet::LoadLegacyLocalizationFiles

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 188 · prototype

```
void UInternationalizationConditioningCommandlet::LoadLegacyLocalizationFiles(const FString & SourcePath,const FString & NativeLanguage,const TArray<FString> & LanguagesToProcess)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117958)

<a id="sym-1113279"></a>

## UInternationalizationConditioningCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationConditioningCommandlet.h, строка 192 · prototype

```
int32 UInternationalizationConditioningCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117959)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113280"></a>

## UInternationalizationExportCommandlet::UInternationalizationExportCommandlet

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationExportCommandlet.h, строка 19 · function

```
UInternationalizationExportCommandlet::UInternationalizationExportCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–21

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-1113281"></a>

## UInternationalizationExportCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationExportCommandlet.h, строка 24 · prototype

```
int32 UInternationalizationExportCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117961)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113282"></a>

## UInternationalizationExportCommandlet::ConfigurePhase

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationExportCommandlet.h, строка 27 · prototype

```
bool UInternationalizationExportCommandlet::ConfigurePhase(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117962)

<a id="sym-1113283"></a>

## UInternationalizationExportCommandlet::GetPhase

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationExportCommandlet.h, строка 28 · prototype

```
EGatherTextCommandletPhase UInternationalizationExportCommandlet::GetPhase() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117963)

<a id="sym-1113284"></a>

## UInternationalizationExportCommandlet::CanParallelize

Source/Editor/UnrealEd/Classes/Commandlets/InternationalizationExportCommandlet.h, строка 29 · function

```
bool UInternationalizationExportCommandlet::CanParallelize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1113285"></a>

## UIoStoreCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/IoStoreCommandlet.h, строка 20 · prototype

```
int32 UIoStoreCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117965)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113286"></a>

## UIoStoreCommandlet::StaticMain

Source/Editor/UnrealEd/Classes/Commandlets/IoStoreCommandlet.h, строка 23 · prototype

```
int32 UIoStoreCommandlet::StaticMain(const FString & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1113287"></a>

## ULandscapeGrassTypeCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/LandscapeGrassTypeCommandlet.h, строка 18 · prototype

```
int32 ULandscapeGrassTypeCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117251)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113288"></a>

## UListMaterialsUsedWithMeshEmittersCommandlet::ProcessParticleSystem

Source/Editor/UnrealEd/Classes/Commandlets/ListMaterialsUsedWithMeshEmittersCommandlet.h, строка 18 · prototype

```
void UListMaterialsUsedWithMeshEmittersCommandlet::ProcessParticleSystem(UParticleSystem * ParticleSystem,TArray<FString> & OutMaterials)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117244)

Комментарий исходника

```
Process the given particle system. For mesh emitters, output material paths that don't have bUsedWithParticleSprites flagged.
```

<a id="sym-1113289"></a>

## UListMaterialsUsedWithMeshEmittersCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ListMaterialsUsedWithMeshEmittersCommandlet.h, строка 21 · prototype

```
int32 UListMaterialsUsedWithMeshEmittersCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117245)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113290"></a>

## UListStaticMeshesImportedFromSpeedTreesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ListStaticMeshesImportedFromSpeedTreesCommandlet.h, строка 16 · prototype

```
int32 UListStaticMeshesImportedFromSpeedTreesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117247)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113291"></a>

## ULoadPackageCommandlet::ParseLoadListFile

Source/Editor/UnrealEd/Classes/Commandlets/LoadPackageCommandlet.h, строка 22 · prototype

```
bool ULoadPackageCommandlet::ParseLoadListFile(FString & LoadListFilename,TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118002)

Комментарий исходника

```
Parse the given load list file, placing the entries in the given Tokens array.

@param	LoadListFilename	The name of the load list file
@param	Tokens				The array to place the entries into.

@return	bool				true if successful and non-empty, false otherwise
```

<a id="sym-1113292"></a>

## ULoadPackageCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/LoadPackageCommandlet.h, строка 25 · prototype

```
int32 ULoadPackageCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118003)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113293"></a>

## UMakeBinaryConfigCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/MakeBinaryConfigCommandlet.h, строка 18 · prototype

```
int32 UMakeBinaryConfigCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117967)

<a id="sym-1113294"></a>

## UMaterialLayerUsageCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/MaterialLayerUsageCommandlet.h, строка 15 · prototype

```
int32 UMaterialLayerUsageCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117971)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113295"></a>

## UMergeShaderPipelineCachesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/MergeShaderPipelineCachesCommandlet.h, строка 17 · prototype

```
int32 UMergeShaderPipelineCachesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117974)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113296"></a>

## UParticleSystemAuditCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ParticleSystemAuditCommandlet.h, строка 60 · prototype

```
int32 UParticleSystemAuditCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118020)

Комментарий исходника

```
Entry point
```

<a id="sym-1113297"></a>

## UParticleSystemAuditCommandlet::ProcessParticleSystems

Source/Editor/UnrealEd/Classes/Commandlets/ParticleSystemAuditCommandlet.h, строка 63 · prototype

```
bool UParticleSystemAuditCommandlet::ProcessParticleSystems()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118021)

Комментарий исходника

```
Process all referenced particle systems
```

<a id="sym-1113298"></a>

## UParticleSystemAuditCommandlet::DumpResults

Source/Editor/UnrealEd/Classes/Commandlets/ParticleSystemAuditCommandlet.h, строка 66 · prototype

```
void UParticleSystemAuditCommandlet::DumpResults()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118022)

Комментарий исходника

```
Dump the results of the audit
```

<a id="sym-1113299"></a>

## UParticleSystemAuditCommandlet::DumpSimplePSysSet

Source/Editor/UnrealEd/Classes/Commandlets/ParticleSystemAuditCommandlet.h, строка 76 · prototype

```
bool UParticleSystemAuditCommandlet::DumpSimplePSysSet(TSet<FString> & InPSysSet,const TCHAR * InShortFilename,const TCHAR * OptionalHeader=nullptr)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118023)

Комментарий исходника

```
Dump the give list of particle systems to an audit CSV file...

@param	InPSysSet		The particle system set to dump
@param	InFilename		The name for the output file (short name)

@return	bool			true if successful, false if not
```

<a id="sym-1113300"></a>

## UParticleSystemAuditCommandlet::DumpSimpleSet

Source/Editor/UnrealEd/Classes/Commandlets/ParticleSystemAuditCommandlet.h, строка 79 · prototype

```
bool UParticleSystemAuditCommandlet::DumpSimpleSet(TSet<FString> & InSet,const TCHAR * InShortFilename,const TCHAR * InObjectClassName,const TCHAR * OptionalHeader=nullptr)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118024)

Комментарий исходника

```
Generic function to handle dumping values to a CSV file
```

<a id="sym-1113301"></a>

## UParticleSystemAuditCommandlet::GetOutputFile

Source/Editor/UnrealEd/Classes/Commandlets/ParticleSystemAuditCommandlet.h, строка 82 · prototype

```
FArchive * UParticleSystemAuditCommandlet::GetOutputFile(const TCHAR * InShortFilename)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118025)

Комментарий исходника

```
Gets an archive to write to an output file
```

<a id="sym-1113302"></a>

## UPkgInfoCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/PkgInfoCommandlet.h, строка 15 · prototype

```
int32 UPkgInfoCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118011)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113303"></a>

## UPopulateDialogueWaveFromCharacterSheetCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/PopulateDialogueWaveFromCharacterSheetCommandlet.h, строка 17 · prototype

```
int32 UPopulateDialogueWaveFromCharacterSheetCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118027)

<a id="sym-1113304"></a>

## UReplaceActorCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ReplaceActorCommandlet.h, строка 16 · prototype

```
int32 UReplaceActorCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118017)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113305"></a>

## UReplaceAssetsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ReplaceAssetsCommandlet.h, строка 16 · prototype

```
int32 UReplaceAssetsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118034)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113306"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogContentCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category should be accessible by derived classes
```

<a id="sym-1113307"></a>

## UResavePackagesCommandlet::InitializeResaveParameters

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 183 · prototype

```
int32 UResavePackagesCommandlet::InitializeResaveParameters(const TArray<FString> & Tokens,TArray<FString> & MapPathNames)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117202)

Комментарий исходника

```
Evaluates the command-line to determine which maps to check.  By default all maps are checked
Provides child classes with a chance to initialize any variables, parse the command line, etc.

@param	Tokens			the list of tokens that were passed to the commandlet
@param	MapPathNames	receives the list of path names for the maps that will be checked.

@return	0 to indicate that the commandlet should continue; otherwise, the error code that should be returned by Main()
```

<a id="sym-1113308"></a>

## UResavePackagesCommandlet::ParseSourceControlOptions

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 185 · prototype

```
void UResavePackagesCommandlet::ParseSourceControlOptions(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117204)

<a id="sym-1113309"></a>

## UResavePackagesCommandlet::OnAddResaveOnDemandPackage

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 187 · prototype

```
void UResavePackagesCommandlet::OnAddResaveOnDemandPackage(FName SystemName,FName PackageName)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117205)

<a id="sym-1113310"></a>

## UResavePackagesCommandlet::LoadAndSaveOnePackage

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 190 · prototype

```
void UResavePackagesCommandlet::LoadAndSaveOnePackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117209)

Комментарий исходника

```
Loads and saves a single package
```

<a id="sym-1113311"></a>

## UResavePackagesCommandlet::ShouldSkipPackage

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 193 · prototype

```
bool UResavePackagesCommandlet::ShouldSkipPackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117208)

Комментарий исходника

```
Checks to see if a package should be skipped
```

<a id="sym-1113312"></a>

## UResavePackagesCommandlet::DeleteOnePackage

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 196 · prototype

```
void UResavePackagesCommandlet::DeleteOnePackage(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117211)

Комментарий исходника

```
Deletes a single package
```

<a id="sym-1113313"></a>

## UResavePackagesCommandlet::PerformPreloadOperations

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 205 · prototype

```
void UResavePackagesCommandlet::PerformPreloadOperations(FLinkerLoad * PackageLinker,bool & bSavePackage)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117214)

Комментарий исходника

```
Allow the commandlet to perform any operations on the export/import table of the package before all objects in the package are loaded.

@param	PackageLinker	the linker for the package about to be loaded
@param	bSavePackage	[in]	indicates whether the package is currently going to be saved
						[out]	set to true to resave the package
```

<a id="sym-1113314"></a>

## UResavePackagesCommandlet::PerformAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 214 · prototype

```
void UResavePackagesCommandlet::PerformAdditionalOperations(class UObject * Object,bool & bSavePackage)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117228)

Комментарий исходника

```
Allows the commandlet to perform any additional operations on the object before it is resaved.

@param	Object			the object in the current package that is currently being processed
@param	bSavePackage	[in]	indicates whether the package is currently going to be saved
						[out]	set to true to resave the package
```

<a id="sym-1113315"></a>

## UResavePackagesCommandlet::PerformAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 223 · prototype

```
void UResavePackagesCommandlet::PerformAdditionalOperations(class UPackage * Package,bool & bSavePackage)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117229)

Комментарий исходника

```
Allows the commandlet to perform any additional operations on the package before it is resaved.

@param	Package			the package that is currently being processed
@param	bSavePackage	[in]	indicates whether the package is currently going to be saved
						[out]	set to true to resave the package
```

<a id="sym-1113316"></a>

## UResavePackagesCommandlet::PerformAdditionalOperations

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 232 · prototype

```
void UResavePackagesCommandlet::PerformAdditionalOperations(class UWorld * World,bool & bSavePackage)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117221)

Комментарий исходника

```
Allows the commandlet to perform any additional operations on the world before it is resaved.

@param	World			the world that is currently being processed
@param	bSavePackage	[in]	indicates whether the package is currently going to be saved
						[out]	set to true to resave the package
```

<a id="sym-1113317"></a>

## UResavePackagesCommandlet::CleanClassesFromContentPackages

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 241 · prototype

```
bool UResavePackagesCommandlet::CleanClassesFromContentPackages(class UPackage * Package)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117230)

Комментарий исходника

```
Removes any UClass exports from packages which aren't script packages.

@param	Package			the package that is currently being processed

@return	true to resave the package
```

<a id="sym-1113318"></a>

## UResavePackagesCommandlet::GetChangelistDescription

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 244 · prototype

```
FText UResavePackagesCommandlet::GetChangelistDescription() const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117213)

Комментарий исходника

```
Get the changelist description to use if automatically checking packages out
```

<a id="sym-1113319"></a>

## UResavePackagesCommandlet::CheckoutFile

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 246 · prototype

```
bool UResavePackagesCommandlet::CheckoutFile(const FString & Filename,bool bAddFile=false,bool bIgnoreAlreadyCheckedOut=false)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117215)

<a id="sym-1113320"></a>

## UResavePackagesCommandlet::RevertFile

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 247 · prototype

```
bool UResavePackagesCommandlet::RevertFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117216)

<a id="sym-1113321"></a>

## UResavePackagesCommandlet::CanCheckoutFile

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 248 · prototype

```
bool UResavePackagesCommandlet::CanCheckoutFile(const FString & Filename,FString & CheckedOutUser)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117217)

<a id="sym-1113322"></a>

## UResavePackagesCommandlet::CheckoutAndSavePackage

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 249 · prototype

```
void UResavePackagesCommandlet::CheckoutAndSavePackage(UPackage * Package,TArray<FString> & SublevelFilenames,bool bIgnoreAlreadyCheckedOut=false)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117218)

<a id="sym-1113323"></a>

## UResavePackagesCommandlet::CheckInFiles

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 250 · prototype

```
void UResavePackagesCommandlet::CheckInFiles(const TArray<FString> & InFilesToSubmit,const FText & InDescription) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117219)

<a id="sym-1113324"></a>

## UResavePackagesCommandlet::TryVirtualization

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 251 · prototype

```
bool UResavePackagesCommandlet::TryVirtualization(const TArray<FString> & FilesToSubmit,FText & InOutDescription)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117220)

<a id="sym-1113325"></a>

## UResavePackagesCommandlet::CreateTempFilename

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 258 · prototype

```
FString UResavePackagesCommandlet::CreateTempFilename()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117232)

Комментарий исходника

```
Creates and returns a unique filename in the temporary file directory.

@return	A unique temporary filename
```

<a id="sym-1113326"></a>

## UResavePackagesCommandlet::GetTempFilesDirectory

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 266 · prototype

```
FString UResavePackagesCommandlet::GetTempFilesDirectory()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117234)

Комментарий исходника

```
Returns the path of the directory we use to store all temporary files for
this commandlet.

@return Path to the temporary file directory
```

<a id="sym-1113327"></a>

## UResavePackagesCommandlet::CleanTempFiles

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 271 · prototype

```
void UResavePackagesCommandlet::CleanTempFiles()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117233)

Комментарий исходника

```
Delete the remaining files in the temporary files directory for the commandlet.
```

<a id="sym-1113328"></a>

## UResavePackagesCommandlet::VerboseMessage

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 274 · prototype

```
void UResavePackagesCommandlet::VerboseMessage(const FString & Message)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117231)

Комментарий исходника

```
Print out a message only if running in very verbose mode
```

<a id="sym-1113329"></a>

## UResavePackagesCommandlet::ParseResaveOnDemandSystems

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 277 · prototype

```
TSet<FName> UResavePackagesCommandlet::ParseResaveOnDemandSystems()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117206)

Комментарий исходника

```
Parse commandline to decide whether resaveondemand is activated for the given system.
```

<a id="sym-1113330"></a>

## UResavePackagesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ResavePackagesCommandlet.h, строка 281 · prototype

```
int32 UResavePackagesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117212)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113331"></a>

## USavePackageUtilitiesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/SavePackageUtilitiesCommandlet.h, строка 22 · prototype

```
int32 USavePackageUtilitiesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118038)

<a id="sym-1113332"></a>

## UShaderCodeLibraryToolsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ShaderCodeLibraryToolsCommandlet.h, строка 17 · prototype

```
int32 UShaderCodeLibraryToolsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118041)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113333"></a>

## UShaderCodeLibraryToolsCommandlet::StaticMain

Source/Editor/UnrealEd/Classes/Commandlets/ShaderCodeLibraryToolsCommandlet.h, строка 20 · prototype

```
int32 UShaderCodeLibraryToolsCommandlet::StaticMain(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118042)

<a id="sym-1113334"></a>

## UShaderPipelineCacheToolsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/ShaderPipelineCacheToolsCommandlet.h, строка 17 · prototype

```
int32 UShaderPipelineCacheToolsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118106)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113335"></a>

## UShaderPipelineCacheToolsCommandlet::StaticMain

Source/Editor/UnrealEd/Classes/Commandlets/ShaderPipelineCacheToolsCommandlet.h, строка 20 · prototype

```
int32 UShaderPipelineCacheToolsCommandlet::StaticMain(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118107)

<a id="sym-1113336"></a>

## UStabilizeLocalizationKeysCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/StabilizeLocalizationKeys.h, строка 17 · prototype

```
int32 UStabilizeLocalizationKeysCommandlet::Main(const FString & Params)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1119.md#sym-1118120) · [вариант 2](symbols-1119.md#sym-1118122)

<a id="sym-1113337"></a>

## UStaticMeshMinLodCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/StaticMeshMinLodCommandlet.h, строка 18 · prototype

```
int32 UStaticMeshMinLodCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117249)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113338"></a>

## USubstrateCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/SubstrateCommandlet.h, строка 16 · prototype

```
int32 USubstrateCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118125)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113339"></a>

## USummarizeTraceCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceCommandlet.h, строка 22 · prototype

```
int32 USummarizeTraceCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118187)

<a id="sym-1113340"></a>

## USummarizeTraceCommandlet::OpenCSVFile

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceCommandlet.h, строка 26 · prototype

```
TUniquePtr<IFileHandle> USummarizeTraceCommandlet::OpenCSVFile(const FString & Name)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118193)

<a id="sym-1113341"></a>

## USummarizeTraceCommandlet::GenerateScopesCSV

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceCommandlet.h, строка 27 · prototype

```
bool USummarizeTraceCommandlet::GenerateScopesCSV(const TArray<FSummarizeScope> & SortedScopes)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118194)

<a id="sym-1113342"></a>

## USummarizeTraceCommandlet::GenerateCountersCSV

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceCommandlet.h, строка 28 · prototype

```
bool USummarizeTraceCommandlet::GenerateCountersCSV(const class FSummarizeCountersProvider & CountersProvider)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118195)

<a id="sym-1113343"></a>

## USummarizeTraceCommandlet::GenerateBookmarksCSV

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceCommandlet.h, строка 29 · prototype

```
bool USummarizeTraceCommandlet::GenerateBookmarksCSV(const class FSummarizeBookmarksProvider & BookmarksProvider)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118196)

<a id="sym-1113344"></a>

## USummarizeTraceCommandlet::GenerateTelemetryCSV

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceCommandlet.h, строка 30 · prototype

```
bool USummarizeTraceCommandlet::GenerateTelemetryCSV(const FString & TestName,bool bAllTelemetry,const TArray<FSummarizeScope> & SortedScopes,const FSummarizeCountersProvider & CountersProvider,const FSummarizeBookmarksProvider & BookmarksProvider,bool SkipBaseline)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118197)

<a id="sym-1113345"></a>

## USummarizeTraceEditorWorkflowsCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceEditorWorkflowsCommandlet.h, строка 17 · prototype

```
int32 USummarizeTraceEditorWorkflowsCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118209)

<a id="sym-1113346"></a>

## USummarizeTraceEditorWorkflowsCommandlet::ClipScopes

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceEditorWorkflowsCommandlet.h, строка 22 · prototype

```
TPair<int32,TArray<int32>> USummarizeTraceEditorWorkflowsCommandlet::ClipScopes(const TArray<const FSummarizeScope * > & Scopes,double BeginTime,double EndTime)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118211)

<a id="sym-1113347"></a>

## USummarizeTraceEditorWorkflowsCommandlet::OpenCSVFile

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceEditorWorkflowsCommandlet.h, строка 23 · prototype

```
TUniquePtr<IFileHandle> USummarizeTraceEditorWorkflowsCommandlet::OpenCSVFile(const FString & Path)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118212)

<a id="sym-1113348"></a>

## USummarizeTraceEditorWorkflowsCommandlet::GenerateTimeCSV

Source/Editor/UnrealEd/Classes/Commandlets/SummarizeTraceEditorWorkflowsCommandlet.h, строка 24 · prototype

```
bool USummarizeTraceEditorWorkflowsCommandlet::GenerateTimeCSV(const FString & Path,const TArray<FSummarizeScope> & Scopes,double BeginTime,double EndTime)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118213)

<a id="sym-1113349"></a>

## USwapSoundForDialogueInCuesCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/SwapSoundForDialogueInCuesCommandlet.h, строка 17 · prototype

```
int32 USwapSoundForDialogueInCuesCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118315)

<a id="sym-1113350"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/Commandlets/TextAssetCommandlet.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextAsset,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1113351"></a>

## UTextAssetCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/TextAssetCommandlet.h, строка 47 · prototype

```
int32 UTextAssetCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118330)

<a id="sym-1113352"></a>

## UTextAssetCommandlet::DoTextAssetProcessing

Source/Editor/UnrealEd/Classes/Commandlets/TextAssetCommandlet.h, строка 50 · prototype

```
bool UTextAssetCommandlet::DoTextAssetProcessing(const FString & InCommandLine)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118328)

Комментарий исходника

```
~ End UCommandlet Interface
```

<a id="sym-1113353"></a>

## UTextAssetCommandlet::DoTextAssetProcessing

Source/Editor/UnrealEd/Classes/Commandlets/TextAssetCommandlet.h, строка 51 · prototype

```
bool UTextAssetCommandlet::DoTextAssetProcessing(const FProcessingArgs & InArgs)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118329)

<a id="sym-1113354"></a>

## UUnrealPakCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/UnrealPakCommandlet.h, строка 15 · prototype

```
int32 UUnrealPakCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118333)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113355"></a>

## UUpdateGameProjectCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/UpdateGameProjectCommandlet.h, строка 16 · prototype

```
int32 UUpdateGameProjectCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118336)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113356"></a>

## UWorldPartitionBuilderCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionBuilderCommandlet.h, строка 19 · prototype

```
int32 UWorldPartitionBuilderCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118339)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113357"></a>

## UWorldPartitionBuilderCommandlet::GatherMapsFromCollection

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionBuilderCommandlet.h, строка 23 · prototype

```
TArray<FString> UWorldPartitionBuilderCommandlet::GatherMapsFromCollection(ICollectionContainer & CollectionContainer,FName CollectionName,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118342)

<a id="sym-1113358"></a>

## UWorldPartitionBuilderCommandlet::RunBuilder

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionBuilderCommandlet.h, строка 24 · prototype

```
bool UWorldPartitionBuilderCommandlet::RunBuilder(TSubclassOf<UWorldPartitionBuilder> InBuilderClass,const FString & InWorldPackageName)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118343)

<a id="sym-1113359"></a>

## UWorldPartitionBuilderCommandlet::OnFilesModified

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionBuilderCommandlet.h, строка 26 · prototype

```
bool UWorldPartitionBuilderCommandlet::OnFilesModified(const TArray<FString> & InModifiedFiles,const FString & InChangeDescription)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118344)

<a id="sym-1113360"></a>

## UWorldPartitionBuilderCommandlet::AutoSubmitModifiedFiles

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionBuilderCommandlet.h, строка 27 · prototype

```
bool UWorldPartitionBuilderCommandlet::AutoSubmitModifiedFiles() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118345)

<a id="sym-1113361"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldPartitionConvertCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1113362"></a>

## FHLODLayerActorMapping::GENERATED_USTRUCT_BODY

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 25 · prototype

```
FHLODLayerActorMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1113363"></a>

## UWorldPartitionConvertCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 41 · prototype

```
int32 UWorldPartitionConvertCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118390)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113364"></a>

## UWorldPartitionConvertCommandlet::GetConversionSuffix

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 44 · prototype

```
const FString UWorldPartitionConvertCommandlet::GetConversionSuffix(const bool bInOnlyMergeSubLevels)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118404)

<a id="sym-1113365"></a>

## UWorldPartitionConvertCommandlet::GatherAndPrepareSubLevelsToConvert

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 47 · prototype

```
void UWorldPartitionConvertCommandlet::GatherAndPrepareSubLevelsToConvert(ULevel * Level,TArray<ULevel * > & SubLevels)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118366)

<a id="sym-1113366"></a>

## UWorldPartitionConvertCommandlet::GetAdditionalLevelsToConvert

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 50 · prototype

```
bool UWorldPartitionConvertCommandlet::GetAdditionalLevelsToConvert(ULevel * Level,TArray<ULevel * > & SubLevels)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118368)

<a id="sym-1113367"></a>

## UWorldPartitionConvertCommandlet::PrepareStreamingLevelForConversion

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 51 · prototype

```
bool UWorldPartitionConvertCommandlet::PrepareStreamingLevelForConversion(ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118367)

<a id="sym-1113368"></a>

## UWorldPartitionConvertCommandlet::ShouldConvertStreamingLevel

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 52 · prototype

```
bool UWorldPartitionConvertCommandlet::ShouldConvertStreamingLevel(ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118405)

<a id="sym-1113369"></a>

## UWorldPartitionConvertCommandlet::ShouldDeleteActor

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 53 · prototype

```
bool UWorldPartitionConvertCommandlet::ShouldDeleteActor(AActor * Actor,bool bMainLevel) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118369)

<a id="sym-1113370"></a>

## UWorldPartitionConvertCommandlet::PerformAdditionalWorldCleanup

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 54 · prototype

```
void UWorldPartitionConvertCommandlet::PerformAdditionalWorldCleanup(UWorld * World) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118370)

<a id="sym-1113371"></a>

## UWorldPartitionConvertCommandlet::PerformAdditionalActorChanges

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 55 · function

```
void UWorldPartitionConvertCommandlet::PerformAdditionalActorChanges(AActor * Actor) const
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1113372"></a>

## UWorldPartitionConvertCommandlet::OutputConversionReport

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 56 · prototype

```
void UWorldPartitionConvertCommandlet::OutputConversionReport() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118371)

<a id="sym-1113373"></a>

## UWorldPartitionConvertCommandlet::OnWorldLoaded

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 57 · prototype

```
void UWorldPartitionConvertCommandlet::OnWorldLoaded(UWorld * World)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118389)

<a id="sym-1113374"></a>

## UWorldPartitionConvertCommandlet::ReadAdditionalTokensAndSwitches

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 58 · function

```
void UWorldPartitionConvertCommandlet::ReadAdditionalTokensAndSwitches(const TArray<FString> & Tokens,const TArray<FString> & Switches)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1113375"></a>

## UWorldPartitionConvertCommandlet::CreateWorldPartition

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 60 · prototype

```
UWorldPartition * UWorldPartitionConvertCommandlet::CreateWorldPartition(class AWorldSettings * MainWorldSettings)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118365)

<a id="sym-1113376"></a>

## UWorldPartitionConvertCommandlet::LoadWorld

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 61 · prototype

```
UWorld * UWorldPartitionConvertCommandlet::LoadWorld(const FString & LevelToLoad)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118363)

<a id="sym-1113377"></a>

## UWorldPartitionConvertCommandlet::InitWorld

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 62 · prototype

```
ULevel * UWorldPartitionConvertCommandlet::InitWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118364)

<a id="sym-1113378"></a>

## UWorldPartitionConvertCommandlet::ChangeObjectOuter

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 64 · prototype

```
void UWorldPartitionConvertCommandlet::ChangeObjectOuter(UObject * Object,UObject * NewOuter)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118375)

<a id="sym-1113379"></a>

## UWorldPartitionConvertCommandlet::FixupSoftObjectPaths

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 65 · prototype

```
void UWorldPartitionConvertCommandlet::FixupSoftObjectPaths(UPackage * OuterPackage)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118376)

<a id="sym-1113380"></a>

## UWorldPartitionConvertCommandlet::DetachDependantLevelPackages

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 67 · prototype

```
bool UWorldPartitionConvertCommandlet::DetachDependantLevelPackages(ULevel * Level)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118383)

<a id="sym-1113381"></a>

## UWorldPartitionConvertCommandlet::ClearHierarchicalLODSetup

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 68 · prototype

```
void UWorldPartitionConvertCommandlet::ClearHierarchicalLODSetup(ULevel * Level)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118384)

<a id="sym-1113382"></a>

## UWorldPartitionConvertCommandlet::RenameWorldPackageWithSuffix

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 69 · prototype

```
bool UWorldPartitionConvertCommandlet::RenameWorldPackageWithSuffix(UWorld * World)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118385)

<a id="sym-1113383"></a>

## UWorldPartitionConvertCommandlet::SetupHLOD

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 71 · prototype

```
void UWorldPartitionConvertCommandlet::SetupHLOD()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118386)

<a id="sym-1113384"></a>

## UWorldPartitionConvertCommandlet::SetupHLODLayerAssets

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 72 · prototype

```
void UWorldPartitionConvertCommandlet::SetupHLODLayerAssets()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118387)

<a id="sym-1113385"></a>

## UWorldPartitionConvertCommandlet::SetActorGuid

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 74 · prototype

```
void UWorldPartitionConvertCommandlet::SetActorGuid(AActor * Actor,const FGuid & NewGuid)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118388)

<a id="sym-1113386"></a>

## UWorldPartitionConvertCommandlet::CreateWorldMiniMapTexture

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionConvertCommandlet.h, строка 75 · prototype

```
void UWorldPartitionConvertCommandlet::CreateWorldMiniMapTexture(UWorld * World)
```

Реализация для этой записи пока не установлена.

<a id="sym-1113387"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 50 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataLayerToAssetCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1113388"></a>

## UDataLayerConversionInfo::IsConverting

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 67 · function

```
bool UDataLayerConversionInfo::IsConverting() const
```

Результат определяет оператор != для левого операнда DataLayerToConvert и правого операнда nullptr.

AST · строки 67–67

```
67 Возвращает DataLayerToConvert != nullptr
```

<a id="sym-1113389"></a>

## UDataLayerConversionInfo::IsAPreviousConversion

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 68 · function

```
bool UDataLayerConversionInfo::IsAPreviousConversion() const
```

Результат определяет оператор != для левого операнда CurrentConvertingInfo и правого операнда nullptr.

AST · строки 68–68

```
68 Возвращает CurrentConvertingInfo != nullptr
```

<a id="sym-1113390"></a>

## UDataLayerConversionInfo::IsConverted

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 69 · function

```
bool UDataLayerConversionInfo::IsConverted() const
```

AST · строки 69–69

```
69 Возвращает DataLayerInstance != nullptr && PreviousConversionsInfo.IsEmpty()
```

<a id="sym-1113391"></a>

## UDataLayerConversionInfo::GetPreviousConversions

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 71 · function

```
TArray<TWeakObjectPtr<UDataLayerConversionInfo>> const & UDataLayerConversionInfo::GetPreviousConversions() const
```

Границы Ctags · строки 71–71

```
71 Возвращает PreviousConversionsInfo
```

<a id="sym-1113392"></a>

## UDataLayerConversionInfo::GetCurrentConversion

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 72 · function

```
const TWeakObjectPtr<UDataLayerConversionInfo> & UDataLayerConversionInfo::GetCurrentConversion() const
```

Границы Ctags · строки 72–72

```
72 Возвращает CurrentConvertingInfo
```

<a id="sym-1113393"></a>

## UDataLayerConversionInfo::SetDataLayerToConvert

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 75 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDataLayerConversionInfo::SetDataLayerToConvert(const UDeprecatedDataLayerInstance * InDataLayerToConvert)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118407)

<a id="sym-1113394"></a>

## UDataLayerConversionInfo::SetDataLayerInstance

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 77 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDataLayerConversionInfo::SetDataLayerInstance(UDataLayerInstanceWithAsset * InDataLayerInstance)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118408)

<a id="sym-1113395"></a>

## UDataLayerToAssetCommandletContext::GetDataLayerConversionInfos

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 104 · function

```
const TArray<TObjectPtr<UDataLayerConversionInfo>> & UDataLayerToAssetCommandletContext::GetDataLayerConversionInfos() const
```

Границы Ctags · строки 104–104

```
104 Возвращает DataLayerConversionInfo
```

<a id="sym-1113396"></a>

## UDataLayerToAssetCommandletContext::GetConvertingDataLayerConversionInfo

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 105 · function

```
const TArray<TWeakObjectPtr<UDataLayerConversionInfo>> & UDataLayerToAssetCommandletContext::GetConvertingDataLayerConversionInfo() const
```

Границы Ctags · строки 105–105

```
105 Возвращает ConvertingDataLayerInfo
```

<a id="sym-1113397"></a>

## UDataLayerToAssetCommandletContext::GetDataLayerConversionInfo

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 108 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDataLayerConversionInfo * UDataLayerToAssetCommandletContext::GetDataLayerConversionInfo(const UDeprecatedDataLayerInstance * DataLayer) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118410)

<a id="sym-1113398"></a>

## UDataLayerToAssetCommandletContext::GetDataLayerConversionInfo

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 110 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UDataLayerConversionInfo * UDataLayerToAssetCommandletContext::GetDataLayerConversionInfo(const UDataLayerAsset * DataLayerAsset) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118412)

<a id="sym-1113399"></a>

## UDataLayerToAssetCommandletContext::GetDataLayerConversionInfo

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 111 · prototype

```
UDataLayerConversionInfo * UDataLayerToAssetCommandletContext::GetDataLayerConversionInfo(const UDataLayerInstanceWithAsset * DataLayerInstance) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118414)

<a id="sym-1113400"></a>

## UDataLayerToAssetCommandletContext::GetDataLayerConversionInfo

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 114 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDataLayerConversionInfo * UDataLayerToAssetCommandletContext::GetDataLayerConversionInfo(const FActorDataLayer & ActorDataLayer) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118416)

<a id="sym-1113401"></a>

## UDataLayerToAssetCommandletContext::StoreExistingDataLayer

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 117 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UDataLayerConversionInfo * UDataLayerToAssetCommandletContext::StoreExistingDataLayer(FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118418)

<a id="sym-1113402"></a>

## UDataLayerToAssetCommandletContext::StoreDataLayerAssetConversion

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 119 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDataLayerConversionInfo * UDataLayerToAssetCommandletContext::StoreDataLayerAssetConversion(const UDeprecatedDataLayerInstance * DataLayerToConvert,UDataLayerAsset * NewDataLayerAsset)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118419)

<a id="sym-1113403"></a>

## UDataLayerToAssetCommandletContext::StoreDataLayerInstanceConversion

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 121 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UDataLayerConversionInfo * UDataLayerToAssetCommandletContext::StoreDataLayerInstanceConversion(const UDataLayerAsset * DataLayerAsset,UDataLayerInstanceWithAsset * NewDataLayerInstance)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118420)

<a id="sym-1113404"></a>

## UDataLayerToAssetCommandletContext::SetPreviousConversions

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 123 · prototype

```
bool UDataLayerToAssetCommandletContext::SetPreviousConversions(UDataLayerConversionInfo * CurrentConversion,TArray<TWeakObjectPtr<UDataLayerConversionInfo>> && PreviousConversions)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118421)

<a id="sym-1113405"></a>

## UDataLayerToAssetCommandletContext::FindDataLayerConversionInfos

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 125 · prototype

```
bool UDataLayerToAssetCommandletContext::FindDataLayerConversionInfos(FName DataLayerAssetName,TArray<TWeakObjectPtr<UDataLayerConversionInfo>> & OutConversionInfos) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118422)

<a id="sym-1113406"></a>

## UDataLayerToAssetCommandletContext::LogConversionInfos

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 127 · prototype

```
void UDataLayerToAssetCommandletContext::LogConversionInfos() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118423)

<a id="sym-1113407"></a>

## UDataLayerToAssetCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 153 · prototype

```
int32 UDataLayerToAssetCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118426)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113408"></a>

## UDataLayerToAssetCommandlet::PerformProjectSpecificConversions

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 157 · function

```
bool UDataLayerToAssetCommandlet::PerformProjectSpecificConversions(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–157

```
157 Возвращает true
```

<a id="sym-1113409"></a>

## UDataLayerToAssetCommandlet::PerformAdditionalActorConversions

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 158 · function

```
bool UDataLayerToAssetCommandlet::PerformAdditionalActorConversions(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,AActor * Actor)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–158

```
158 Возвращает true
```

<a id="sym-1113410"></a>

## UDataLayerToAssetCommandlet::InitializeFromCommandLine

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 161 · prototype

```
bool UDataLayerToAssetCommandlet::InitializeFromCommandLine(TArray<FString> & Tokens,TArray<FString> const & Switches,TMap<FString,FString> const & Params)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118427)

<a id="sym-1113411"></a>

## UDataLayerToAssetCommandlet::BuildConversionInfos

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 163 · prototype

```
bool UDataLayerToAssetCommandlet::BuildConversionInfos(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118428)

<a id="sym-1113412"></a>

## UDataLayerToAssetCommandlet::CreateConversionFromDataLayer

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 165 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UDataLayerToAssetCommandlet::CreateConversionFromDataLayer(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,const UDeprecatedDataLayerInstance * DataLayer,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118429)

<a id="sym-1113413"></a>

## UDataLayerToAssetCommandlet::GetOrCreateDataLayerAssetForConversion

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 167 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TObjectPtr<UDataLayerAsset> UDataLayerToAssetCommandlet::GetOrCreateDataLayerAssetForConversion(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,FName DataLayerName)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118430)

<a id="sym-1113414"></a>

## UDataLayerToAssetCommandlet::ResolvePreviousConversionsToCurrent

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 169 · prototype

```
bool UDataLayerToAssetCommandlet::ResolvePreviousConversionsToCurrent(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118431)

<a id="sym-1113415"></a>

## UDataLayerToAssetCommandlet::CreateDataLayerInstances

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 171 · prototype

```
bool UDataLayerToAssetCommandlet::CreateDataLayerInstances(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118437)

<a id="sym-1113416"></a>

## UDataLayerToAssetCommandlet::RebuildDataLayerHierarchies

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 172 · prototype

```
bool UDataLayerToAssetCommandlet::RebuildDataLayerHierarchies(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118438)

<a id="sym-1113417"></a>

## UDataLayerToAssetCommandlet::RemapActorDataLayersToAssets

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 174 · prototype

```
bool UDataLayerToAssetCommandlet::RemapActorDataLayersToAssets(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118432)

<a id="sym-1113418"></a>

## UDataLayerToAssetCommandlet::RemapActorDataLayers

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 175 · prototype

```
uint32 UDataLayerToAssetCommandlet::RemapActorDataLayers(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,AActor * Actor)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118435)

<a id="sym-1113419"></a>

## UDataLayerToAssetCommandlet::RemapDataLayersAssetsFromPreviousConversions

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 176 · prototype

```
uint32 UDataLayerToAssetCommandlet::RemapDataLayersAssetsFromPreviousConversions(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,AActor * Actor)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118436)

<a id="sym-1113420"></a>

## UDataLayerToAssetCommandlet::DeletePreviousConversionsData

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 178 · prototype

```
bool UDataLayerToAssetCommandlet::DeletePreviousConversionsData(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118439)

<a id="sym-1113421"></a>

## UDataLayerToAssetCommandlet::CommitConversion

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 180 · prototype

```
bool UDataLayerToAssetCommandlet::CommitConversion(TStrongObjectPtr<UDataLayerToAssetCommandletContext> & CommandletContext,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118440)

<a id="sym-1113422"></a>

## UDataLayerToAssetCommandlet::GetConversionFolder

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 182 · prototype

```
FString UDataLayerToAssetCommandlet::GetConversionFolder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1113423"></a>

## UDataLayerToAssetCommandlet::IsAssetInConversionFolder

Source/Editor/UnrealEd/Classes/Commandlets/WorldPartitionDataLayerToAssetCommandLet.h, строка 183 · prototype

```
bool UDataLayerToAssetCommandlet::IsAssetInConversionFolder(const FSoftObjectPath & DataLayerAsset)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118441)

<a id="sym-1113424"></a>

## UWrangleContentCommandlet::Main

Source/Editor/UnrealEd/Classes/Commandlets/WrangleContentCommandlet.h, строка 15 · prototype

```
int32 UWrangleContentCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117242)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1113425"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCook,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1113426"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCookStats,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1113427"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCookStatus,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
LogCookStatus: Logs should be hidden by default but enabled on the build machines so they can be forwarded to stdout
```

<a id="sym-1113428"></a>

## UE::Cook::CalculateGlobalDependenciesHash

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 46 · prototype

```
void UE::Cook::CalculateGlobalDependenciesHash(const ITargetPlatform * Platform,const UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119957)

<a id="sym-1113429"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 82 · prototype

```
ENUM_CLASS_FLAGS(ECookInitializationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1113430"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 109 · prototype

```
ENUM_CLASS_FLAGS(ECookByTheBookOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1113431"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 116 · prototype

```
ENUM_CLASS_FLAGS(ECookListOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1113432"></a>

## IsCookByTheBookMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 135 · function

```
bool IsCookByTheBookMode(ECookMode::Type CookMode)
```

AST · строки 135–138

```
137 Возвращает CookMode == ECookMode::CookByTheBookFromTheEditor || CookMode == ECookMode::CookByTheBook
```

<a id="sym-1113433"></a>

## IsRealtimeMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 139 · function

```
bool IsRealtimeMode(ECookMode::Type CookMode)
```

AST · строки 139–142

```
141 Возвращает CookMode == ECookMode::CookByTheBookFromTheEditor || CookMode == ECookMode::CookOnTheFlyFromTheEditor
```

<a id="sym-1113434"></a>

## IsCookingInEditor

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 143 · function

```
bool IsCookingInEditor(ECookMode::Type CookMode)
```

AST · строки 143–146

```
145 Возвращает CookMode == ECookMode::CookByTheBookFromTheEditor || CookMode == ECookMode::CookOnTheFlyFromTheEditor
```

<a id="sym-1113435"></a>

## IsCookOnTheFlyMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 147 · function

```
bool IsCookOnTheFlyMode(ECookMode::Type CookMode)
```

AST · строки 147–150

```
149 Возвращает CookMode == ECookMode::CookOnTheFly || CookMode == ECookMode::CookOnTheFlyFromTheEditor
```

<a id="sym-1113436"></a>

## IsCookWorkerMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 151 · function

```
bool IsCookWorkerMode(ECookMode::Type CookMode)
```

Результат определяет оператор == для левого операнда CookMode и правого операнда ECookMode::CookWorker.

AST · строки 151–154

```
153 Возвращает CookMode == ECookMode::CookWorker
```

<a id="sym-1113437"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 163 · prototype

```
ENUM_CLASS_FLAGS(ECookTickFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1113438"></a>

## UE::Cook::FStatHistoryInt::Initialize

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 245 · prototype

```
void UE::Cook::FStatHistoryInt::Initialize(int64 InitialValue)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118728)

<a id="sym-1113439"></a>

## UE::Cook::FStatHistoryInt::AddInstance

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 246 · prototype

```
void UE::Cook::FStatHistoryInt::AddInstance(int64 CurrentValue)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118729)

<a id="sym-1113440"></a>

## UE::Cook::FStatHistoryInt::GetMinimum

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 247 · function

```
int64 UE::Cook::FStatHistoryInt::GetMinimum() const
```

AST · строки 247–247

```
247 Возвращает Minimum
```

<a id="sym-1113441"></a>

## UE::Cook::FStatHistoryInt::GetMaximum

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 248 · function

```
int64 UE::Cook::FStatHistoryInt::GetMaximum() const
```

AST · строки 248–248

```
248 Возвращает Maximum
```

<a id="sym-1113442"></a>

## UCookOnTheFlyServer::UCookOnTheFlyServer

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 268 · prototype

```
UCookOnTheFlyServer::UCookOnTheFlyServer(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1119.md#sym-1118637)

<a id="sym-1113443"></a>

## UCookOnTheFlyServer::UCookOnTheFlyServer

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 269 · prototype

```
UCookOnTheFlyServer::UCookOnTheFlyServer(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118638)

<a id="sym-1113444"></a>

## UCookOnTheFlyServer::FPollable::FPollable

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 282 · prototype

```
UCookOnTheFlyServer::FPollable::FPollable(const TCHAR * InDebugName,float InPeriodSeconds,float InPeriodIdleSeconds,FPollFunction && InFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1113445"></a>

## UCookOnTheFlyServer::FPollable::FPollable

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 283 · prototype

```
UCookOnTheFlyServer::FPollable::FPollable(const TCHAR * InDebugName,EManualTrigger,FPollFunction && InFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1113446"></a>

## UCookOnTheFlyServer::FPollable::Trigger

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 287 · prototype

```
void UCookOnTheFlyServer::FPollable::Trigger(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118715)

Комментарий исходника

```
Trigger the pollable to execute on the next PumpPollables
```

<a id="sym-1113447"></a>

## UCookOnTheFlyServer::FPollable::RunNow

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 292 · prototype

```
void UCookOnTheFlyServer::FPollable::RunNow(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118718)

Комментарий исходника

```
Run the pollable's callback function now. Note this means running it outside of its normal location which is not valid for all pollables.
PumpPollables is not thread safe, so this must be called on the scheduler thread.
```

<a id="sym-1113448"></a>

## UCookOnTheFlyServer::FPollable::RunDuringPump

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 304 · prototype

```
void UCookOnTheFlyServer::FPollable::RunDuringPump(UE::Cook::FTickStackData & StackData,double & OutNewCurrentTime,double & OutNextTimeSeconds)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118721)

Комментарий исходника

```
Run the pollable's callback function, from PumpPollables. Calculate the new time and store it in the output.
```

<a id="sym-1113449"></a>

## UCookOnTheFlyServer::FPollable::TriggerInternal

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 306 · prototype

```
void UCookOnTheFlyServer::FPollable::TriggerInternal(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118716)

Комментарий исходника

```
Update the position of this in the Pollables queue, called from Trigger or for a deferred Trigger.
```

<a id="sym-1113450"></a>

## UCookOnTheFlyServer::FPollable::RunNowInternal

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 308 · prototype

```
void UCookOnTheFlyServer::FPollable::RunNowInternal(UCookOnTheFlyServer & COTFS,double LastTimeRun)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118719)

Комментарий исходника

```
Update the position of this in the Pollables queue, called from RunNow or for a deferred RunNow.
```

<a id="sym-1113451"></a>

## UCookOnTheFlyServer::FPollableQueueKey::FPollableQueueKey

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 314 · prototype

```
UCookOnTheFlyServer::FPollableQueueKey::FPollableQueueKey()
```

Явное объявление · строки 314–314

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1113452"></a>

## UCookOnTheFlyServer::FPollableQueueKey::FPollableQueueKey

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 315 · prototype

```
UCookOnTheFlyServer::FPollableQueueKey::FPollableQueueKey(FPollable * InPollable)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118712)

<a id="sym-1113453"></a>

## UCookOnTheFlyServer::FPollableQueueKey::FPollableQueueKey

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 316 · prototype

```
UCookOnTheFlyServer::FPollableQueueKey::FPollableQueueKey(const TRefCountPtr<FPollable> & InPollable)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118713)

<a id="sym-1113454"></a>

## UCookOnTheFlyServer::FPollableQueueKey::FPollableQueueKey

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 317 · prototype

```
UCookOnTheFlyServer::FPollableQueueKey::FPollableQueueKey(TRefCountPtr<FPollable> && InPollable)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118714)

<a id="sym-1113455"></a>

## UCookOnTheFlyServer::FPollableQueueKey::operator <

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 318 · function

```
bool UCookOnTheFlyServer::FPollableQueueKey::operator <(const FPollableQueueKey & Other) const
```

Результат определяет оператор < для левого операнда NextTimeSeconds и правого операнда Other.NextTimeSeconds.

AST · строки 318–321

```
320 Возвращает NextTimeSeconds < Other.NextTimeSeconds
```

<a id="sym-1113456"></a>

## UCookOnTheFlyServer::TickPrecacheObjectsForPlatforms

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 454 · prototype

```
void UCookOnTheFlyServer::TickPrecacheObjectsForPlatforms(const float TimeSlice,const TArray<const ITargetPlatform * > & TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118791)

<a id="sym-1113457"></a>

## UCookOnTheFlyServer::OnRequestClusterCompleted

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 477 · prototype

```
void UCookOnTheFlyServer::OnRequestClusterCompleted(const UE::Cook::FRequestCluster & RequestCluster)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118869)

<a id="sym-1113458"></a>

## UCookOnTheFlyServer::OnTargetPlatformChangedSupportedFormats

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 484 · prototype

```
void UCookOnTheFlyServer::OnTargetPlatformChangedSupportedFormats(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118920)

Комментарий исходника

```
OnTargetPlatformChangedSupportedFormats
called when target platform changes the return value of supports shader formats 
used to reset the cached cooked shaders
```

<a id="sym-1113459"></a>

## UCookOnTheFlyServer::AddCookOnTheFlyPlatformFromGameThread

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 487 · prototype

```
void UCookOnTheFlyServer::AddCookOnTheFlyPlatformFromGameThread(ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118649)

Комментарий исходника

```
Initializing Platforms must be done on the tickloop thread; Platform data is read only on other threads
```

<a id="sym-1113460"></a>

## UCookOnTheFlyServer::StartCookOnTheFlySessionFromGameThread

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 489 · prototype

```
void UCookOnTheFlyServer::StartCookOnTheFlySessionFromGameThread(ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118650)

Комментарий исходника

```
Start the session for the given platform in response to the first client connection.
```

<a id="sym-1113461"></a>

## UCookOnTheFlyServer::OnTargetPlatformsInvalidated

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 492 · prototype

```
void UCookOnTheFlyServer::OnTargetPlatformsInvalidated()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118651)

Комментарий исходника

```
Callback to recalculate all ITargetPlatform* pointers when they change due to modules reloading
```

<a id="sym-1113462"></a>

## UCookOnTheFlyServer::TickNetwork

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 495 · prototype

```
void UCookOnTheFlyServer::TickNetwork()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118765)

Комментарий исходника

```
Update polled fields used by CookOnTheFly's network request handlers
```

<a id="sym-1113463"></a>

## UCookOnTheFlyServer::TickMainCookLoop

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 498 · prototype

```
void UCookOnTheFlyServer::TickMainCookLoop(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118701)

Комментарий исходника

```
Tick the cook for the current cook mode: request, load, save, finish.
```

<a id="sym-1113464"></a>

## UCookOnTheFlyServer::TickCookStatus

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 501 · prototype

```
void UCookOnTheFlyServer::TickCookStatus(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118702)

Комментарий исходника

```
Execute operations that need to be done after each Scheduler task, such as checking for new external requests.
```

<a id="sym-1113465"></a>

## UCookOnTheFlyServer::SetSaveBusy

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 502 · prototype

```
void UCookOnTheFlyServer::SetSaveBusy(bool bInSaveBusy,int32 NumAsyncWorkRetired)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118703)

<a id="sym-1113466"></a>

## UCookOnTheFlyServer::SetLoadBusy

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 503 · prototype

```
void UCookOnTheFlyServer::SetLoadBusy(bool bInLoadBusy)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118706)

<a id="sym-1113467"></a>

## UCookOnTheFlyServer::SetIdleStatus

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 510 · prototype

```
void UCookOnTheFlyServer::SetIdleStatus(UE::Cook::FTickStackData & StackData,EIdleStatus InStatus)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118707)

<a id="sym-1113468"></a>

## UCookOnTheFlyServer::UpdateDisplay

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 511 · prototype

```
void UCookOnTheFlyServer::UpdateDisplay(UE::Cook::FTickStackData & StackData,bool bForceDisplay)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118708)

<a id="sym-1113469"></a>

## UCookOnTheFlyServer::GetCookSettingsForMemoryLogText

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 512 · prototype

```
FString UCookOnTheFlyServer::GetCookSettingsForMemoryLogText() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118709)

<a id="sym-1113470"></a>

## UCookOnTheFlyServer::DecideNextCookAction

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 528 · prototype

```
ECookAction UCookOnTheFlyServer::DecideNextCookAction(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118745)

Комментарий исходника

```
Inspect all tasks the scheduler could do and return which one it should do.
```

<a id="sym-1113471"></a>

## UCookOnTheFlyServer::NumMultiprocessLocalWorkerAssignments

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 530 · prototype

```
int32 UCookOnTheFlyServer::NumMultiprocessLocalWorkerAssignments() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118746)

Комментарий исходника

```
How many packages are assigned to the CookOnTheFlyServer for saving/loading? Returns 0 if the current process is not a CookDirector.
```

<a id="sym-1113472"></a>

## UCookOnTheFlyServer::PumpExternalRequests

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 532 · prototype

```
void UCookOnTheFlyServer::PumpExternalRequests(const UE::Cook::FCookerTimer & CookerTimer)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118747)

Комментарий исходника

```
Execute any existing external callbacks and push any existing external cook requests into new RequestClusters.
```

<a id="sym-1113473"></a>

## UCookOnTheFlyServer::TryCreateRequestCluster

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 534 · prototype

```
bool UCookOnTheFlyServer::TryCreateRequestCluster(UE::Cook::FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118748)

Комментарий исходника

```
Send the PackageData back to request state to create a request cluster, if it has not yet been explored.
```

<a id="sym-1113474"></a>

## UCookOnTheFlyServer::PumpRequests

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 536 · prototype

```
void UCookOnTheFlyServer::PumpRequests(UE::Cook::FTickStackData & StackData,int32 & OutNumPushed)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118749)

Комментарий исходника

```
Inspect the next package in the RequestQueue and push it on to its next state. Report the number of PackageDatas that were pushed to load.
```

<a id="sym-1113475"></a>

## UCookOnTheFlyServer::AssignRequests

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 541 · prototype

```
void UCookOnTheFlyServer::AssignRequests(TArrayView<UE::Cook::FPackageData * > Requests,UE::Cook::FRequestQueue & RequestQueue,TMap<UE::Cook::FPackageData *,TArray<UE::Cook::FPackageData * >> && RequestGraph)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118750)

Комментарий исходника

```
Assign the requests found in PumpRequests; either pushing them to ReadyRequests if SingleProcess Cook or
to CookWorkers if MultiProcess. Input Requests have been sorted by leaf to root load order.
```

<a id="sym-1113476"></a>

## UCookOnTheFlyServer::NotifyRemovedFromWorker

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 547 · prototype

```
void UCookOnTheFlyServer::NotifyRemovedFromWorker(UE::Cook::FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118751)

Комментарий исходника

```
Multiprocess cook: Notify the CookDirector that a package it assigned to a worker was demoted
due to e.g. cancelled cook and should be removed from the CookWorker.
```

<a id="sym-1113477"></a>

## UCookOnTheFlyServer::PumpLoads

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 550 · prototype

```
void UCookOnTheFlyServer::PumpLoads(UE::Cook::FTickStackData & StackData,uint32 DesiredQueueLength,int32 & OutNumPushed,bool & bOutBusy)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118755)

Комментарий исходника

```
Load packages in the LoadQueue until it's time to break. Report the number of loads that were pushed to save.
```

<a id="sym-1113478"></a>

## UCookOnTheFlyServer::LoadPackageInQueue

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 556 · prototype

```
void UCookOnTheFlyServer::LoadPackageInQueue(UE::Cook::FPackageData & PackageData,uint32 & ResultFlags,int32 & OutNumPushed)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118756)

Комментарий исходника

```
Load the given PackageData that was in the load queue and send it on to its next state.
Report the number of PackageDatas that were pushed to save (0 or 1)
```

<a id="sym-1113479"></a>

## UCookOnTheFlyServer::RejectPackageToLoad

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 558 · prototype

```
void UCookOnTheFlyServer::RejectPackageToLoad(UE::Cook::FPackageData & PackageData,const TCHAR * ReasonText,UE::Cook::ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118757)

Комментарий исходника

```
Mark that the given PackageData failed to load and return it to idle.
```

<a id="sym-1113480"></a>

## UCookOnTheFlyServer::PumpSaves

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 565 · prototype

```
void UCookOnTheFlyServer::PumpSaves(UE::Cook::FTickStackData & StackData,uint32 DesiredQueueLength,int32 & OutNumPushed,bool & bOutBusy,int32 & OutNumAsyncWorkRetired)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118783)

Комментарий исходника

```
Try to save all packages in the SaveQueue until it's time to break.
Report the number of requests that were completed (either skipped or successfully saved or failed to save)
```

<a id="sym-1113481"></a>

## UCookOnTheFlyServer::PumpRuntimeSaves

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 567 · prototype

```
void UCookOnTheFlyServer::PumpRuntimeSaves(UE::Cook::FTickStackData & StackData,uint32 DesiredQueueLength,int32 & OutNumPushed,bool & bOutBusy,int32 & OutNumAsyncWorkRetired)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118784)

<a id="sym-1113482"></a>

## UCookOnTheFlyServer::PumpBuildDependencySaves

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 569 · prototype

```
void UCookOnTheFlyServer::PumpBuildDependencySaves(UE::Cook::FTickStackData & StackData,uint32 DesiredQueueLength,int32 & OutNumPushed,bool & bOutBusy,int32 & OutNumAsyncWorkRetired)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118785)

<a id="sym-1113483"></a>

## UCookOnTheFlyServer::KickBuildDependencies

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 573 · prototype

```
void UCookOnTheFlyServer::KickBuildDependencies(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118788)

Комментарий исходника

```
Find all packages that are build dependencies and request them for cook.
```

<a id="sym-1113484"></a>

## UCookOnTheFlyServer::InsertPhaseTransitionFence

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 579 · prototype

```
void UCookOnTheFlyServer::InsertPhaseTransitionFence()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118786)

Комментарий исходника

```
Send a fence to CookWorkers, and record its number for use by PumpPhaseTransitionFence. Noop if not
in MPCook or not on Director.
```

<a id="sym-1113485"></a>

## UCookOnTheFlyServer::PumpPhaseTransitionFence

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 585 · prototype

```
void UCookOnTheFlyServer::PumpPhaseTransitionFence(bool & bOutComplete)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118787)

Комментарий исходника

```
Check whether the fence inserted by the last InsertPhaseTransitionFence has been passed if it exists.
Return bOutCompleted=true only when the fence does not exist or has been passed.
Noop if not MPCook or not on director; no fence is used and the function sets bOutComplete=true whenever called.
```

<a id="sym-1113486"></a>

## UCookOnTheFlyServer::QueueDiscoveredPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 592 · prototype

```
void UCookOnTheFlyServer::QueueDiscoveredPackage(UE::Cook::FPackageData & PackageData,UE::Cook::FInstigator && Instigator,UE::Cook::FDiscoveredPlatformSet && ReachablePlatforms,UE::Cook::EUrgency Urgency,UE::Cook::FGenerationHelper * ParentGenerationHelper=nullptr)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118760)

Комментарий исходника

```
Inspect the given package and queue it for saving if necessary.

@param PackageData			The PackageData to be considered for saving.
```

<a id="sym-1113487"></a>

## UCookOnTheFlyServer::QueueDiscoveredPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 595 · prototype

```
void UCookOnTheFlyServer::QueueDiscoveredPackage(UE::Cook::FPackageData & PackageData,UE::Cook::FInstigator && Instigator,UE::Cook::FDiscoveredPlatformSet && ReachablePlatforms)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118759)

<a id="sym-1113488"></a>

## UCookOnTheFlyServer::QueueDiscoveredPackageOnDirector

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 597 · prototype

```
void UCookOnTheFlyServer::QueueDiscoveredPackageOnDirector(UE::Cook::FPackageData & PackageData,UE::Cook::FInstigator && Instigator,UE::Cook::FDiscoveredPlatformSet && ReachablePlatforms,UE::Cook::EUrgency Urgency)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118761)

<a id="sym-1113489"></a>

## UCookOnTheFlyServer::DemoteToIdle

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 601 · prototype

```
void UCookOnTheFlyServer::DemoteToIdle(UE::Cook::FPackageData & PackageData,UE::Cook::ESendFlags SendFlags,UE::Cook::ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118752)

Комментарий исходника

```
Called when a package is cancelled and returned to idle. Notifies CookDirector when on a CookWorker.
```

<a id="sym-1113490"></a>

## UCookOnTheFlyServer::DemoteToRequest

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 606 · prototype

```
void UCookOnTheFlyServer::DemoteToRequest(UE::Cook::FPackageData & PackageData,UE::Cook::ESendFlags SendFlags,UE::Cook::ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118753)

Комментарий исходника

```
Called when a package is sent back to requestcluster for a change in request data. Notifies CookDirector when
on a CookWorker.
```

<a id="sym-1113491"></a>

## UCookOnTheFlyServer::PromoteToSaveComplete

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 608 · prototype

```
void UCookOnTheFlyServer::PromoteToSaveComplete(UE::Cook::FPackageData & PackageData,UE::Cook::ESendFlags SendFlags)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118754)

Комментарий исходника

```
Called when a package completes its save and returns to idle. Notifies the CookDirector when on a CookWorker.
```

<a id="sym-1113492"></a>

## UCookOnTheFlyServer::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 615 · prototype

```
void UCookOnTheFlyServer::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform,int32 RemovedIndex)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118762)

Комментарий исходника

```
Remove all request data about the given platform from any data in the CookOnTheFlyServer.
Called when a platform is removed from the list of session platforms e.g. because it has not been recently
used by CookOnTheFly. Does not modify Cooked platforms.
```

<a id="sym-1113493"></a>

## UCookOnTheFlyServer::OnBeforePlatformAddedToSession

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 617 · prototype

```
void UCookOnTheFlyServer::OnBeforePlatformAddedToSession(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118763)

Комментарий исходника

```
Update structures that have data per platfrom when COTF adds a new SessionPlatform.
```

<a id="sym-1113494"></a>

## UCookOnTheFlyServer::OnPlatformAddedToSession

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 618 · prototype

```
void UCookOnTheFlyServer::OnPlatformAddedToSession(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118764)

<a id="sym-1113495"></a>

## UCookOnTheFlyServer::InitializePollables

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 620 · prototype

```
void UCookOnTheFlyServer::InitializePollables()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118733)

<a id="sym-1113496"></a>

## UCookOnTheFlyServer::PumpPollables

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 621 · prototype

```
void UCookOnTheFlyServer::PumpPollables(UE::Cook::FTickStackData & StackData,bool bIsIdle)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118722)

<a id="sym-1113497"></a>

## UCookOnTheFlyServer::PollFlushRenderingCommands

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 622 · prototype

```
void UCookOnTheFlyServer::PollFlushRenderingCommands()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118723)

<a id="sym-1113498"></a>

## UCookOnTheFlyServer::CreatePollableLLM

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 623 · prototype

```
TRefCountPtr<FPollable> UCookOnTheFlyServer::CreatePollableLLM()
```

Реализация для этой записи пока не установлена.

<a id="sym-1113499"></a>

## UCookOnTheFlyServer::CreatePollableTriggerGC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 624 · prototype

```
TRefCountPtr<FPollable> UCookOnTheFlyServer::CreatePollableTriggerGC()
```

Реализация для этой записи пока не установлена.

<a id="sym-1113500"></a>

## UCookOnTheFlyServer::PollGarbageCollection

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 625 · prototype

```
void UCookOnTheFlyServer::PollGarbageCollection(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119596)

<a id="sym-1113501"></a>

## UCookOnTheFlyServer::PollQueuedCancel

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 626 · prototype

```
void UCookOnTheFlyServer::PollQueuedCancel(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118911)

<a id="sym-1113502"></a>

## UCookOnTheFlyServer::WaitForAsync

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 627 · prototype

```
void UCookOnTheFlyServer::WaitForAsync(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118744)

<a id="sym-1113503"></a>

## UCookOnTheFlyServer::TickRecompileShaderRequestsPrivate

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 628 · prototype

```
void UCookOnTheFlyServer::TickRecompileShaderRequestsPrivate(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123095)

<a id="sym-1113504"></a>

## UCookOnTheFlyServer::~UCookOnTheFlyServer

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 691 · prototype

```
UCookOnTheFlyServer::~UCookOnTheFlyServer()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118639)

<a id="sym-1113505"></a>

## UCookOnTheFlyServer::GetStatId

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 694 · prototype

```
TStatId UCookOnTheFlyServer::GetStatId() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118642)

Комментарий исходника

```
FTickableEditorObject interface used by cook on the side
```

<a id="sym-1113506"></a>

## UCookOnTheFlyServer::Tick

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 695 · prototype

```
void UCookOnTheFlyServer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118640)

<a id="sym-1113507"></a>

## UCookOnTheFlyServer::IsTickable

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 696 · prototype

```
bool UCookOnTheFlyServer::IsTickable() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118641)

<a id="sym-1113508"></a>

## UCookOnTheFlyServer::GetCookMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 697 · function

```
ECookMode::Type UCookOnTheFlyServer::GetCookMode() const
```

AST · строки 697–697

```
697 Возвращает CurrentCookMode
```

<a id="sym-1113509"></a>

## UCookOnTheFlyServer::GetCookFlags

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 698 · function

```
ECookInitializationFlags UCookOnTheFlyServer::GetCookFlags() const
```

AST · строки 698–698

```
698 Возвращает CookFlags
```

<a id="sym-1113510"></a>

## UCookOnTheFlyServer::GetInstigator

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 701 · prototype

```
UE::Cook::FInstigator UCookOnTheFlyServer::GetInstigator(FName PackageName) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118830)

Комментарий исходника

```
ICookInfo interface
```

<a id="sym-1113511"></a>

## UCookOnTheFlyServer::GetInstigatorChain

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 702 · prototype

```
TArray<UE::Cook::FInstigator> UCookOnTheFlyServer::GetInstigatorChain(FName PackageName) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118832)

<a id="sym-1113512"></a>

## UCookOnTheFlyServer::GetCookType

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 703 · prototype

```
UE::Cook::ECookType UCookOnTheFlyServer::GetCookType() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118833)

<a id="sym-1113513"></a>

## UCookOnTheFlyServer::GetCookingDLC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 704 · prototype

```
UE::Cook::ECookingDLC UCookOnTheFlyServer::GetCookingDLC() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118834)

<a id="sym-1113514"></a>

## UCookOnTheFlyServer::GetDLCName

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 705 · prototype

```
FString UCookOnTheFlyServer::GetDLCName() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118835)

<a id="sym-1113515"></a>

## UCookOnTheFlyServer::GetBasedOnReleaseVersion

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 706 · prototype

```
FString UCookOnTheFlyServer::GetBasedOnReleaseVersion() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118836)

<a id="sym-1113516"></a>

## UCookOnTheFlyServer::GetCreateReleaseVersion

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 707 · prototype

```
FString UCookOnTheFlyServer::GetCreateReleaseVersion() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118837)

<a id="sym-1113517"></a>

## UCookOnTheFlyServer::GetProcessType

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 708 · prototype

```
UE::Cook::EProcessType UCookOnTheFlyServer::GetProcessType() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118838)

<a id="sym-1113518"></a>

## UCookOnTheFlyServer::GetCookValidationOptions

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 709 · prototype

```
UE::Cook::ECookValidationOptions UCookOnTheFlyServer::GetCookValidationOptions() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118839)

<a id="sym-1113519"></a>

## UCookOnTheFlyServer::IsIncremental

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 710 · prototype

```
bool UCookOnTheFlyServer::IsIncremental() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118840)

<a id="sym-1113520"></a>

## UCookOnTheFlyServer::GetSessionPlatforms

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 711 · prototype

```
TArray<const ITargetPlatform * > UCookOnTheFlyServer::GetSessionPlatforms() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118841)

<a id="sym-1113521"></a>

## UCookOnTheFlyServer::GetCookOutputFolder

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 712 · prototype

```
FString UCookOnTheFlyServer::GetCookOutputFolder(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118842)

<a id="sym-1113522"></a>

## UCookOnTheFlyServer::GetCookMetadataOutputFolder

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 713 · prototype

```
FString UCookOnTheFlyServer::GetCookMetadataOutputFolder(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118844)

<a id="sym-1113523"></a>

## UCookOnTheFlyServer::GetEnabledPlugins

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 714 · prototype

```
const TSet<IPlugin * > * UCookOnTheFlyServer::GetEnabledPlugins(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118936)

<a id="sym-1113524"></a>

## UCookOnTheFlyServer::RegisterCollector

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 716 · prototype

```
void UCookOnTheFlyServer::RegisterCollector(UE::Cook::IMPCollector * Collector,UE::Cook::EProcessType ProcessType=UE::Cook::EProcessType::AllMPCook)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118845)

<a id="sym-1113525"></a>

## UCookOnTheFlyServer::UnregisterCollector

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 718 · prototype

```
void UCookOnTheFlyServer::UnregisterCollector(UE::Cook::IMPCollector * Collector)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118846)

<a id="sym-1113526"></a>

## UCookOnTheFlyServer::RegisterArtifact

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 719 · prototype

```
void UCookOnTheFlyServer::RegisterArtifact(UE::Cook::ICookArtifact * Artifact)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118847)

<a id="sym-1113527"></a>

## UCookOnTheFlyServer::UnregisterArtifact

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 720 · prototype

```
void UCookOnTheFlyServer::UnregisterArtifact(UE::Cook::ICookArtifact * Artifact)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118848)

<a id="sym-1113528"></a>

## UCookOnTheFlyServer::GetCulturesToCook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 722 · prototype

```
void UCookOnTheFlyServer::GetCulturesToCook(TArray<FString> & OutCulturesToCook) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118849)

<a id="sym-1113529"></a>

## UCookOnTheFlyServer::CookerBeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 726 · prototype

```
EPackageWriterResult UCookOnTheFlyServer::CookerBeginCacheForCookedPlatformData(UE::PackageWriter::Private::FBeginCacheForCookedPlatformDataInfo & Info)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118850)

Комментарий исходника

```
UE::PackageWriter::Private::ICookerInterface
```

<a id="sym-1113530"></a>

## UCookOnTheFlyServer::RegisterDeterminismHelper

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 728 · prototype

```
void UCookOnTheFlyServer::RegisterDeterminismHelper(ICookedPackageWriter * PackageWriter,UObject * SourceObject,const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118851)

<a id="sym-1113531"></a>

## UCookOnTheFlyServer::IsDeterminismDebug

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 730 · prototype

```
bool UCookOnTheFlyServer::IsDeterminismDebug() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118852)

<a id="sym-1113532"></a>

## UCookOnTheFlyServer::WriteFileOnCookDirector

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 731 · prototype

```
void UCookOnTheFlyServer::WriteFileOnCookDirector(const UE::PackageWriter::Private::FWriteFileData & FileData,FMD5 & AccumulatedHash,const TRefCountPtr<FPackageHashes> & PackageHashes,IPackageWriter::EWriteOptions WriteOptions)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118853)

<a id="sym-1113533"></a>

## UCookOnTheFlyServer::GetCookSandbox

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 734 · prototype

```
UE::Cook::ICookSandbox * UCookOnTheFlyServer::GetCookSandbox()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118855)

<a id="sym-1113534"></a>

## UCookOnTheFlyServer::DumpStats

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 738 · prototype

```
void UCookOnTheFlyServer::DumpStats()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118856)

Комментарий исходника

```
Dumps cooking stats to the log. Run from the exec command "Cook stats".
```

<a id="sym-1113535"></a>

## UCookOnTheFlyServer::Initialize

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 741 · prototype

```
void UCookOnTheFlyServer::Initialize(ECookMode::Type DesiredCookMode,ECookInitializationFlags InCookInitializationFlags,const FString & OutputDirectoryOverride=FString ())
```

[Разбор связанной реализации](symbols-1119.md#sym-1118815)

Комментарий исходника

```
Initialize *this so that either CookOnTheFly or CookByTheBook can be started and ticked
```

<a id="sym-1113536"></a>

## UCookOnTheFlyServer::StartCookOnTheFly

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 751 · prototype

```
bool UCookOnTheFlyServer::StartCookOnTheFly(FCookOnTheFlyStartupOptions InCookOnTheFlyOptions)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118643)

Комментарий исходника

```
Initialize cook on the fly server

@param InCookOnTheFlyOptions Cook on the fly startup options

@return true on success, false otherwise.
```

<a id="sym-1113537"></a>

## UCookOnTheFlyServer::BroadcastFileserverPresence

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 754 · prototype

```
bool UCookOnTheFlyServer::BroadcastFileserverPresence(const FGuid & InstanceId)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118652)

Комментарий исходника

```
Broadcast the fileserver's presence on the network
```

<a id="sym-1113538"></a>

## UCookOnTheFlyServer::ShutdownCookOnTheFly

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 757 · prototype

```
void UCookOnTheFlyServer::ShutdownCookOnTheFly()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118800)

Комментарий исходника

```
Shutdown *this from running in CookOnTheFly mode
```

<a id="sym-1113539"></a>

## UCookOnTheFlyServer::StartCookByTheBook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 763 · prototype

```
void UCookOnTheFlyServer::StartCookByTheBook(const FCookByTheBookStartupOptions & CookByTheBookStartupOptions)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118942)

Комментарий исходника

```
Start a cook by the book session
Cook on the fly can't run at the same time as cook by the book
```

<a id="sym-1113540"></a>

## UCookOnTheFlyServer::QueueCancelCookByTheBook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 766 · prototype

```
void UCookOnTheFlyServer::QueueCancelCookByTheBook()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118910)

Комментарий исходника

```
Queue a cook by the book cancel (can be called from any thread)
```

<a id="sym-1113541"></a>

## UCookOnTheFlyServer::CancelCookByTheBook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 769 · prototype

```
void UCookOnTheFlyServer::CancelCookByTheBook()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118912)

Комментарий исходника

```
Cancel the currently running cook by the book (needs to be called from the game thread)
```

<a id="sym-1113542"></a>

## UCookOnTheFlyServer::TryInitializeCookWorker

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 772 · prototype

```
bool UCookOnTheFlyServer::TryInitializeCookWorker()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118827)

Комментарий исходника

```
Connect to the CookDirector host, Initialize this UCOTFS, and start the CookWorker session
```

<a id="sym-1113543"></a>

## UCookOnTheFlyServer::LogCookWorkerStats

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 775 · prototype

```
void UCookOnTheFlyServer::LogCookWorkerStats()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118953)

Комментарий исходника

```
Log stats for the CookWorker; this is called before the connection to the director is terminated.
```

<a id="sym-1113544"></a>

## UCookOnTheFlyServer::ShutdownCookAsCookWorker

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 778 · prototype

```
void UCookOnTheFlyServer::ShutdownCookAsCookWorker()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118957)

Комментарий исходника

```
Terminate the CookWorker session
```

<a id="sym-1113545"></a>

## UCookOnTheFlyServer::IsInSession

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 784 · prototype

```
bool UCookOnTheFlyServer::IsInSession() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118799)

Комментарий исходника

```
Is the local CookOnTheFlyServer in a cook session in any CookMode?
Used to restrict operations when cooking and reduce cputime when not cooking.
```

<a id="sym-1113546"></a>

## UCookOnTheFlyServer::IsCookByTheBookRunning

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 786 · prototype

```
bool UCookOnTheFlyServer::IsCookByTheBookRunning() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118887)

Комментарий исходника

```
Is the local CookOnTheFlyServer in a cook session in CookByTheBook Mode?
```

<a id="sym-1113547"></a>

## UCookOnTheFlyServer::PostLoadPackageFixup

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 789 · prototype

```
void UCookOnTheFlyServer::PostLoadPackageFixup(UE::Cook::FPackageData & PackageData,UPackage * Package)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118790)

Комментарий исходника

```
Execute class-specific special case cook postloads and reference discovery on a given package.
```

<a id="sym-1113548"></a>

## UCookOnTheFlyServer::ValidateSourcePackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 792 · prototype

```
EDataValidationResult UCookOnTheFlyServer::ValidateSourcePackage(UE::Cook::FPackageData & PackageData,UPackage * Package)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118758)

Комментарий исходника

```
Execute validation on a loaded source package.
```

<a id="sym-1113549"></a>

## UCookOnTheFlyServer::TickCookByTheBook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 795 · prototype

```
uint32 UCookOnTheFlyServer::TickCookByTheBook(const float TimeSlice,ECookTickFlags TickFlags=ECookTickFlags::None)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118695)

Комментарий исходника

```
Tick CBTB until it finishes or needs to yield. Should only be called when in CookByTheBook Mode.
```

<a id="sym-1113550"></a>

## UCookOnTheFlyServer::TickCookOnTheFly

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 797 · prototype

```
uint32 UCookOnTheFlyServer::TickCookOnTheFly(const float TimeSlice,ECookTickFlags TickFlags=ECookTickFlags::None)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118699)

Комментарий исходника

```
Tick COTF until it finishes or needs to yield. Should only be called when in CookOnTheFly Mode.
```

<a id="sym-1113551"></a>

## UCookOnTheFlyServer::TickCookWorker

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 799 · prototype

```
uint32 UCookOnTheFlyServer::TickCookWorker()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118700)

Комментарий исходника

```
Tick CookWorker until it finishes or needs to yield. Should only be called when in CookWorker Mode.
```

<a id="sym-1113552"></a>

## UCookOnTheFlyServer::RunCookList

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 801 · prototype

```
void UCookOnTheFlyServer::RunCookList(ECookListOptions CookListOptions)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118696)

Комментарий исходника

```
Log a list of all of the transitively requested packages.
```

<a id="sym-1113553"></a>

## UCookOnTheFlyServer::ClearAllCookedData

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 804 · prototype

```
void UCookOnTheFlyServer::ClearAllCookedData()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118914)

Комментарий исходника

```
Clear all the previously cooked data all cook requests from now on will be considered recook requests
```

<a id="sym-1113554"></a>

## UCookOnTheFlyServer::CancelAllQueues

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 807 · prototype

```
void UCookOnTheFlyServer::CancelAllQueues()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118915)

Комментарий исходника

```
Demote PackageDatas in any queue back to Idle, and eliminate pending requests. Used when canceling a cook.
```

<a id="sym-1113555"></a>

## UCookOnTheFlyServer::ClearCachedCookedPlatformDataForPlatform

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 814 · prototype

```
void UCookOnTheFlyServer::ClearCachedCookedPlatformDataForPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118919)

Комментарий исходника

```
Clear any cached cooked platform data for a platform and call ClearCachedCookedPlatformData on all UObjects.

@param TargetPlatform platform to clear all the cached data for
```

<a id="sym-1113556"></a>

## UCookOnTheFlyServer::ClearPlatformCookedData

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 821 · prototype

```
void UCookOnTheFlyServer::ClearPlatformCookedData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118916)

Комментарий исходника

```
Clear all the previously cooked data for the platform passed in 

@param TargetPlatform the platform to clear the cooked packages for
```

<a id="sym-1113557"></a>

## UCookOnTheFlyServer::ResetCook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 829 · prototype

```
void UCookOnTheFlyServer::ResetCook(TConstArrayView<TPair<const ITargetPlatform *,bool>> TargetPlatforms)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118917)

Комментарий исходника

```
Clear platforms' explored flags for all PackageDatas and optionally clear the cookresult flags.

@param TargetPlatforms List of pairs with targetplatforms to reset and bool bResetResults indicating whether
       the platform should clear CookResults in addition to clearing IsExplored.
```

<a id="sym-1113558"></a>

## UCookOnTheFlyServer::RecompileChangedShaders

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 837 · prototype

```
bool UCookOnTheFlyServer::RecompileChangedShaders(const TArray<const ITargetPlatform * > & TargetPlatforms)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123125)

Комментарий исходника

```
Recompile any global shader changes 
if any are detected then clear the cooked platform data so that they can be rebuilt

@return return true if shaders were recompiled
```

<a id="sym-1113559"></a>

## UCookOnTheFlyServer::StopAndClearCookedData

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 843 · prototype

```
void UCookOnTheFlyServer::StopAndClearCookedData()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118913)

Комментарий исходника

```
Force stop whatever pending cook requests are going on and clear all the cooked data
Note CookOnTheFly clients may not be able to recover from this if they are waiting on a cook request to complete
```

<a id="sym-1113560"></a>

## UCookOnTheFlyServer::TickRequestManager

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 845 · prototype

```
void UCookOnTheFlyServer::TickRequestManager()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118805)

<a id="sym-1113561"></a>

## UCookOnTheFlyServer::HasRemainingWork

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 851 · prototype

```
bool UCookOnTheFlyServer::HasRemainingWork() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118692)

Комментарий исходника

```
Return whether the tick needs to take any action for the current session. If not, the session is done.
Used for external managers of the cooker to know when to tick it.
```

<a id="sym-1113562"></a>

## UCookOnTheFlyServer::WaitForRequests

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 852 · prototype

```
void UCookOnTheFlyServer::WaitForRequests(int TimeoutMs)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118691)

<a id="sym-1113563"></a>

## UCookOnTheFlyServer::NumConnections

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 854 · prototype

```
uint32 UCookOnTheFlyServer::NumConnections() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118857)

<a id="sym-1113564"></a>

## UCookOnTheFlyServer::IsCookingInEditor

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 857 · prototype

```
bool UCookOnTheFlyServer::IsCookingInEditor() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118663)

Комментарий исходника

```
Is the local CookOnTheFlyServer running in the editor?
```

<a id="sym-1113565"></a>

## UCookOnTheFlyServer::IsRealtimeMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 860 · prototype

```
bool UCookOnTheFlyServer::IsRealtimeMode() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118664)

Комментарий исходника

```
Is the local CookOnTheFlyServer initialized to run in real time mode (respects the timeslice), (e.g. in Editor)?
```

<a id="sym-1113566"></a>

## UCookOnTheFlyServer::IsCookByTheBookMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 863 · prototype

```
bool UCookOnTheFlyServer::IsCookByTheBookMode() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118665)

Комментарий исходника

```
Is the local CookOnTheFlyServer initialized to run CookByTheBook (find all required packages and cook them)?
```

<a id="sym-1113567"></a>

## UCookOnTheFlyServer::IsDirectorCookByTheBook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 868 · prototype

```
bool UCookOnTheFlyServer::IsDirectorCookByTheBook() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118666)

Комментарий исходника

```
Is the CookDirector (local CookOnTheFlyServer for SPCook or MPDirector, or the remote MPDirector for a
CookWorker) initialized to run CookByTheBook?
```

<a id="sym-1113568"></a>

## UCookOnTheFlyServer::IsUsingShaderCodeLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 874 · prototype

```
bool UCookOnTheFlyServer::IsUsingShaderCodeLibrary() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123093)

Комментарий исходника

```
Is the local CookOnTheFlyServer in a mode that uses ShaderCodeLibraries rather than storing shaders in
the Packages that use them?
```

<a id="sym-1113569"></a>

## UCookOnTheFlyServer::IsUsingZenStore

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 880 · prototype

```
bool UCookOnTheFlyServer::IsUsingZenStore() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118667)

Комментарий исходника

```
Is the local CookOnTheFlyServer using ZenStore (cooked packages are stored in Zen's Cache storage rather
than as loose files on disk)?
```

<a id="sym-1113570"></a>

## UCookOnTheFlyServer::IsUsingIoStore

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 882 · prototype

```
bool UCookOnTheFlyServer::IsUsingIoStore() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118668)

Комментарий исходника

```
Is the databuild using IoStore (cooked packages will be stored in iostore containers rather than pak files)?
```

<a id="sym-1113571"></a>

## UCookOnTheFlyServer::IsCookOnTheFlyMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 888 · prototype

```
bool UCookOnTheFlyServer::IsCookOnTheFlyMode() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118669)

Комментарий исходника

```
Is the local CookOnTheFlyServer initialized to run CookOnTheFly (accept connections from game executables,
cook what they ask for)?
```

<a id="sym-1113572"></a>

## UCookOnTheFlyServer::IsDirectorCookOnTheFly

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 893 · prototype

```
bool UCookOnTheFlyServer::IsDirectorCookOnTheFly() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118670)

Комментарий исходника

```
Is the CookDirector (local CookOnTheFlyServer for SPCook or MPDirector, or the remote MPDirector for a
CookWorker) initialized to run CookOnTheFly?
```

<a id="sym-1113573"></a>

## UCookOnTheFlyServer::IsCookWorkerMode

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 899 · prototype

```
bool UCookOnTheFlyServer::IsCookWorkerMode() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118671)

Комментарий исходника

```
Is the local CookOnTheFlyServer initialized to run as a CookWorker (connect to a Director cooker cooking
CBTB or COTF, cook what it assigns to us)?
```

<a id="sym-1113574"></a>

## UCookOnTheFlyServer::BeginDestroy

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 901 · prototype

```
void UCookOnTheFlyServer::BeginDestroy()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118804)

<a id="sym-1113575"></a>

## UCookOnTheFlyServer::GetPackagesPerGC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 904 · prototype

```
uint32 UCookOnTheFlyServer::GetPackagesPerGC() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118801)

Комментарий исходника

```
Returns the configured number of packages to process before GC
```

<a id="sym-1113576"></a>

## UCookOnTheFlyServer::GetPackagesPerPartialGC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 907 · prototype

```
uint32 UCookOnTheFlyServer::GetPackagesPerPartialGC() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118802)

Комментарий исходника

```
Returns the configured number of packages to process before partial GC
```

<a id="sym-1113577"></a>

## UCookOnTheFlyServer::GetIdleTimeToGC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 910 · prototype

```
double UCookOnTheFlyServer::GetIdleTimeToGC() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118803)

Комментарий исходника

```
Returns the configured amount of idle time before forcing a GC
```

<a id="sym-1113578"></a>

## UCookOnTheFlyServer::HasExceededMaxMemory

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 913 · function

```
bool UCookOnTheFlyServer::HasExceededMaxMemory()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 913–913

```
913 Возвращает false
```

<a id="sym-1113579"></a>

## UCookOnTheFlyServer::SetGarbageCollectType

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 914 · prototype

```
void UCookOnTheFlyServer::SetGarbageCollectType(uint32 ResultFlagsFromTick)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119600)

<a id="sym-1113580"></a>

## UCookOnTheFlyServer::ClearGarbageCollectType

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 915 · prototype

```
void UCookOnTheFlyServer::ClearGarbageCollectType()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119601)

<a id="sym-1113581"></a>

## UCookOnTheFlyServer::OnCookerStartCollectGarbage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 917 · prototype

```
void UCookOnTheFlyServer::OnCookerStartCollectGarbage(uint32 & ResultFlagsFromTick)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119617)

<a id="sym-1113582"></a>

## UCookOnTheFlyServer::OnCookerEndCollectGarbage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 918 · prototype

```
void UCookOnTheFlyServer::OnCookerEndCollectGarbage(uint32 & ResultFlagsFromTick)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119618)

<a id="sym-1113583"></a>

## UCookOnTheFlyServer::NumLoadedPackages

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 919 · prototype

```
int32 UCookOnTheFlyServer::NumLoadedPackages() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119619)

<a id="sym-1113584"></a>

## UCookOnTheFlyServer::EvaluateGarbageCollectionResults

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 920 · prototype

```
void UCookOnTheFlyServer::EvaluateGarbageCollectionResults(bool bWasDueToOOM,bool bWasPartialGC,uint32 ResultFlags,int32 NumObjectsBeforeGC,const FPlatformMemoryStats & MemStatsBeforeGC,int32 NumPackagesBeforeGC,const FGenericMemoryStats & AllocatorStatsBeforeGC,int32 NumObjectsAfterGC,const FPlatformMemoryStats & MemStatsAfterGC,int32 NumPackagesAfterGC,const FGenericMemoryStats & AllocatorStatsAfterGC,float GCDurationSeconds)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119620)

<a id="sym-1113585"></a>

## UCookOnTheFlyServer::NeedsDiagnosticSecondGC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 926 · prototype

```
bool UCookOnTheFlyServer::NeedsDiagnosticSecondGC() const
```

[Разбор связанной реализации](symbols-1120.md#sym-1119616)

<a id="sym-1113586"></a>

## UCookOnTheFlyServer::IsStalled

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 928 · prototype

```
bool UCookOnTheFlyServer::IsStalled()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119016)

<a id="sym-1113587"></a>

## UCookOnTheFlyServer::RequestPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 937 · prototype

```
bool UCookOnTheFlyServer::RequestPackage(const FName & StandardFileName,const TArrayView<const ITargetPlatform * const> & TargetPlatforms,const bool bForceFrontOfQueue)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118693)

Комментарий исходника

```
RequestPackage to be cooked

@param StandardFileName FileName of the package in standard format as returned by FPaths::MakeStandardFilename
@param TargetPlatforms The TargetPlatforms we want this package cooked for
@param bForceFrontOfQueue should package go to front of the cook queue (next to be processed) or the end
```

<a id="sym-1113588"></a>

## UCookOnTheFlyServer::RequestPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 947 · prototype

```
bool UCookOnTheFlyServer::RequestPackage(const FName & StandardPackageFName,const bool bForceFrontOfQueue)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118694)

Комментарий исходника

```
RequestPackage to be cooked
This function can only be called while the cooker is in cook by the book mode

@param StandardPackageFName name of the package in standard format as returned by FPaths::MakeStandardFilename
@param bForceFrontOfQueue should package go to front of the cook queue (next to be processed) or the end
```

<a id="sym-1113589"></a>

## UCookOnTheFlyServer::OnObjectModified

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 954 · prototype

```
void UCookOnTheFlyServer::OnObjectModified(UObject * ObjectMoving)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118792)

<a id="sym-1113590"></a>

## UCookOnTheFlyServer::OnObjectPropertyChanged

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 955 · prototype

```
void UCookOnTheFlyServer::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118793)

<a id="sym-1113591"></a>

## UCookOnTheFlyServer::OnObjectUpdated

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 956 · prototype

```
void UCookOnTheFlyServer::OnObjectUpdated(UObject * Object)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118795)

<a id="sym-1113592"></a>

## UCookOnTheFlyServer::OnObjectSaved

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 957 · prototype

```
void UCookOnTheFlyServer::OnObjectSaved(UObject * ObjectSaved,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118794)

<a id="sym-1113593"></a>

## UCookOnTheFlyServer::MarkPackageDirtyForCooker

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 963 · prototype

```
void UCookOnTheFlyServer::MarkPackageDirtyForCooker(UPackage * Package,bool bAllowInSession=false)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118796)

Комментарий исходника

```
Marks a package as dirty for cook
causes package to be recooked on next request (and all dependent packages which are currently cooked)
```

<a id="sym-1113594"></a>

## UCookOnTheFlyServer::MarkPackageDirtyForCookerFromSchedulerThread

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 969 · prototype

```
void UCookOnTheFlyServer::MarkPackageDirtyForCookerFromSchedulerThread(const FName & PackageName)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118798)

Комментарий исходника

```
Helper function for MarkPackageDirtyForCooker. Executes the MarkPackageDirtyForCooker operations that are
only safe to execute from the scheduler's designated point for handling external requests.
```

<a id="sym-1113595"></a>

## UCookOnTheFlyServer::MaybeMarkPackageAsAlreadyLoaded

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 978 · prototype

```
void UCookOnTheFlyServer::MaybeMarkPackageAsAlreadyLoaded(UPackage * Package)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118982)

Комментарий исходника

```
MaybeMarkPackageAsAlreadyLoaded
Mark the package as already loaded if we have already cooked the package for all requested target platforms
this hints to the objects on load that we don't need to load all our bulk data

@param Package to mark as not requiring reload
```

<a id="sym-1113596"></a>

## UCookOnTheFlyServer::PreGarbageCollect

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 981 · prototype

```
void UCookOnTheFlyServer::PreGarbageCollect()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119602)

Комментарий исходника

```
Callbacks from UObject globals
```

<a id="sym-1113597"></a>

## UCookOnTheFlyServer::CookerAddReferencedObjects

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 982 · prototype

```
void UCookOnTheFlyServer::CookerAddReferencedObjects(FReferenceCollector & Ar)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119609)

<a id="sym-1113598"></a>

## UCookOnTheFlyServer::PostGarbageCollect

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 983 · prototype

```
void UCookOnTheFlyServer::PostGarbageCollect()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119610)

<a id="sym-1113599"></a>

## UCookOnTheFlyServer::GetShaderLibraryPaths

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 986 · prototype

```
void UCookOnTheFlyServer::GetShaderLibraryPaths(const ITargetPlatform * TargetPlatform,FString & OutShaderCodeDir,FString & OutMetaDataPath,bool bUseProjectDirForDLC=false)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123118)

Комментарий исходника

```
Calculate the ShaderLibrary codedir and metadatadir
```

<a id="sym-1113600"></a>

## UCookOnTheFlyServer::PrintDetailedCookStats

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 990 · prototype

```
void UCookOnTheFlyServer::PrintDetailedCookStats()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118906)

Комментарий исходника

```
Print detailed stats from the cook.
```

<a id="sym-1113601"></a>

## UCookOnTheFlyServer::IsCookingDLC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 993 · prototype

```
bool UCookOnTheFlyServer::IsCookingDLC() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118676)

Комментарий исходника

```
Is the local CookOnTheFlyServer cooking a DLC plugin rather than a Project+Engine+EmbeddedPlugins?
```

<a id="sym-1113602"></a>

## UCookOnTheFlyServer::IsCookingDLCPluginOnly

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 996 · prototype

```
bool UCookOnTheFlyServer::IsCookingDLCPluginOnly() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118677)

Комментарий исходника

```
Is the local CookOnTheFlyServer ONLY cooking a DLC plugin, ignoring all references outside the plugin path?
```

<a id="sym-1113603"></a>

## UCookOnTheFlyServer::ShouldVerifyEDLCookInfo

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 999 · prototype

```
bool UCookOnTheFlyServer::ShouldVerifyEDLCookInfo() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118974)

Комментарий исходника

```
Return whether EDLCookInfo verification has NOT been rendered useless by settings such as CookFilter.
```

<a id="sym-1113604"></a>

## UCookOnTheFlyServer::Exec_Editor

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1003 · prototype

```
bool UCookOnTheFlyServer::Exec_Editor(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118829)

Комментарий исходника

```
FExec interface used in the editor
```

<a id="sym-1113605"></a>

## UCookOnTheFlyServer::GetInstigator

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1007 · prototype

```
UE::Cook::FInstigator UCookOnTheFlyServer::GetInstigator(FName PackageName,UE::Cook::EReachability Reachability) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118831)

<a id="sym-1113606"></a>

## UCookOnTheFlyServer::PumpHasExceededMaxMemory

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1008 · prototype

```
bool UCookOnTheFlyServer::PumpHasExceededMaxMemory(uint32 & OutResultFlags)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119597)

<a id="sym-1113607"></a>

## UCookOnTheFlyServer::IsUsingLegacyCookOnTheFlyScheduling

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1014 · prototype

```
bool UCookOnTheFlyServer::IsUsingLegacyCookOnTheFlyScheduling() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118674)

Комментарий исходника

```
Is the local CookOnTheFlyServer initialized to run in CookOnTheFly AND using the legacy scheduling method
that predates COTF2?
```

<a id="sym-1113608"></a>

## UCookOnTheFlyServer::IsDebugRecordUnsolicited

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1015 · prototype

```
bool UCookOnTheFlyServer::IsDebugRecordUnsolicited() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118813)

<a id="sym-1113609"></a>

## UCookOnTheFlyServer::BeginCookEditorSystems

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1018 · prototype

```
void UCookOnTheFlyServer::BeginCookEditorSystems()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118966)

Комментарий исходника

```
Update accumulators of editor data and consume editor changes after last cook when starting cooks in the editor.
```

<a id="sym-1113610"></a>

## UCookOnTheFlyServer::BeginCookPackageWriters

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1019 · prototype

```
void UCookOnTheFlyServer::BeginCookPackageWriters(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118963)

<a id="sym-1113611"></a>

## UCookOnTheFlyServer::BeginCookDirector

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1020 · prototype

```
void UCookOnTheFlyServer::BeginCookDirector(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118967)

<a id="sym-1113612"></a>

## UCookOnTheFlyServer::InitializeAtFirstSession

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1026 · prototype

```
void UCookOnTheFlyServer::InitializeAtFirstSession()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118817)

Комментарий исходника

```
Initialization for systems that persist across CookSessions but that are not available during Initialize(which
can occur during EngineStartup if !bDisableCookInEditor). We initialize these as late as possible: at the
beginning of the first session, or for CookOnTheFly at the first cook request.
```

<a id="sym-1113613"></a>

## UCookOnTheFlyServer::InitializeSession

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1028 · prototype

```
void UCookOnTheFlyServer::InitializeSession()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118828)

Комментарий исходника

```
Initialize steps that are reexecuted at the beginning of every cook session.
```

<a id="sym-1113614"></a>

## UCookOnTheFlyServer::BlockOnPrebootCookGate

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1032 · prototype

```
const FCookByTheBookStartupOptions & UCookOnTheFlyServer::BlockOnPrebootCookGate(bool & bOutAbortCook,const FCookByTheBookStartupOptions & CookByTheBookStartupOptions,TOptional<FCookByTheBookStartupOptions> & ModifiedStartupOptions)
```

Комментарий исходника

```

cook by the book specific functions
```

<a id="sym-1113615"></a>

## UCookOnTheFlyServer::CreateBeginCookByTheBookContext

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1036 · prototype

```
FBeginCookContext UCookOnTheFlyServer::CreateBeginCookByTheBookContext(const FCookByTheBookStartupOptions & StartupOptions)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118949)

Комментарий исходника

```
Construct the on-stack data for StartCook functions, based on the arguments to StartCookByTheBook
```

<a id="sym-1113616"></a>

## UCookOnTheFlyServer::SelectSessionPlatforms

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1038 · prototype

```
void UCookOnTheFlyServer::SelectSessionPlatforms(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118964)

Комментарий исходника

```
Set the PlatformManager's session platforms and finish filling out the BeginContext for StartCookByTheBook
```

<a id="sym-1113617"></a>

## UCookOnTheFlyServer::CalculateGlobalDependenciesHashes

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1041 · prototype

```
void UCookOnTheFlyServer::CalculateGlobalDependenciesHashes()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118965)

Комментарий исходника

```
Calculate the global dependencies hashes for every platform being cooked. This needs to be called after SelectSessionPlatforms.
```

<a id="sym-1113618"></a>

## UCookOnTheFlyServer::GenerateInitialRequests

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1044 · prototype

```
void UCookOnTheFlyServer::GenerateInitialRequests(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118959)

Комментарий исходника

```
CollectFilesToCook and add them as external requests.
```

<a id="sym-1113619"></a>

## UCookOnTheFlyServer::RecordDLCPackagesFromBaseGame

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1046 · prototype

```
void UCookOnTheFlyServer::RecordDLCPackagesFromBaseGame(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118960)

Комментарий исходника

```
If cooking DLC, initialize cooked PackageDatas for all of the packages cooked by the base release.
```

<a id="sym-1113620"></a>

## UCookOnTheFlyServer::RegisterCookByTheBookDelegates

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1047 · prototype

```
void UCookOnTheFlyServer::RegisterCookByTheBookDelegates()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118976)

<a id="sym-1113621"></a>

## UCookOnTheFlyServer::UnregisterCookByTheBookDelegates

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1048 · prototype

```
void UCookOnTheFlyServer::UnregisterCookByTheBookDelegates()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118978)

<a id="sym-1113622"></a>

## UCookOnTheFlyServer::BeginCookEDLCookInfo

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1050 · prototype

```
void UCookOnTheFlyServer::BeginCookEDLCookInfo(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118975)

Комментарий исходника

```
Start the collection of EDL diagnostics for the cook, if applicable.
```

<a id="sym-1113623"></a>

## UCookOnTheFlyServer::CollectFilesToCook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1053 · prototype

```
void UCookOnTheFlyServer::CollectFilesToCook(TArray<FName> & FilesInPath,TMap<FName,UE::Cook::FInstigator> & Instigators,const TArray<FString> & CookMaps,const TArray<FString> & CookDirectories,const TArray<FString> & IniMapSections,ECookByTheBookOptions FilesToCookFlags,const TArrayView<const ITargetPlatform * const> & TargetPlatforms,const TMap<FName,TArray<FName>> & GameDefaultObjects)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118882)

Комментарий исходника

```
Collect all the files which need to be cooked for a cook by the book session
```

<a id="sym-1113624"></a>

## UCookOnTheFlyServer::GetGameDefaultObjects

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1060 · prototype

```
void UCookOnTheFlyServer::GetGameDefaultObjects(const TArray<ITargetPlatform * > & TargetPlatforms,TMap<FName,TArray<FName>> & GameDefaultObjectsOut)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118885)

Комментарий исходника

```
Gets all game default objects for all platforms.
```

<a id="sym-1113625"></a>

## UCookOnTheFlyServer::GetNeverCookPackageNames

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1068 · prototype

```
TArray<FName> UCookOnTheFlyServer::GetNeverCookPackageNames(TArrayView<const FString> ExtraNeverCookDirectories=TArrayView<const FString> ()) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118979)

Комментарий исходника

```
Collect filespackages that should not be cooked from ini settings and commandline.
Does not include checking UAssetManager, which has to be queried later
This function is const because it is not always called and should avoid side effects
```

<a id="sym-1113626"></a>

## UCookOnTheFlyServer::AddFileToCook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1072 · prototype

```
void UCookOnTheFlyServer::AddFileToCook(TArray<FName> & InOutFilesToCook,TMap<FName,UE::Cook::FInstigator> & InOutInstigators,const FString & InFilename,const UE::Cook::FInstigator & Instigator) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118880)

Комментарий исходника

```
AddFileToCook add file to cook list
```

<a id="sym-1113627"></a>

## UCookOnTheFlyServer::AddFlexPathToCook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1075 · prototype

```
void UCookOnTheFlyServer::AddFlexPathToCook(TArray<FName> & InOutFilesToCook,TMap<FName,UE::Cook::FInstigator> & InOutInstigators,const FString & InFlexPath,const UE::Cook::FInstigator & Instigator) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118879)

Комментарий исходника

```
AddFileToCook add file to cook list
```

<a id="sym-1113628"></a>

## UCookOnTheFlyServer::RegisterValidationCookArtifact

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1078 · prototype

```
void UCookOnTheFlyServer::RegisterValidationCookArtifact()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118881)

<a id="sym-1113629"></a>

## UCookOnTheFlyServer::GetProjectShaderLibraryName

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1081 · prototype

```
FString UCookOnTheFlyServer::GetProjectShaderLibraryName() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123109)

Комментарий исходника

```
Return the name to use for the project's global shader library
```

<a id="sym-1113630"></a>

## UCookOnTheFlyServer::RegisterShaderLibraryIncrementalCookArtifact

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1083 · prototype

```
void UCookOnTheFlyServer::RegisterShaderLibraryIncrementalCookArtifact(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123105)

<a id="sym-1113631"></a>

## UCookOnTheFlyServer::BeginCookStartShaderCodeLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1086 · prototype

```
void UCookOnTheFlyServer::BeginCookStartShaderCodeLibrary(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123106)

Комментарий исходника

```
Invokes the necessary FShaderCodeLibrary functions to start cooking the shader code library.
```

<a id="sym-1113632"></a>

## UCookOnTheFlyServer::BeginCookFinishShaderCodeLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1091 · prototype

```
void UCookOnTheFlyServer::BeginCookFinishShaderCodeLibrary(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123107)

Комментарий исходника

```
Finishes async operations from ShaderCodeLibraryBeginCookStart, saves initial data to disk,
and opens the library for the rest of the cook
```

<a id="sym-1113633"></a>

## UCookOnTheFlyServer::OpenGlobalShaderLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1094 · prototype

```
void UCookOnTheFlyServer::OpenGlobalShaderLibrary()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123112)

Комментарий исходника

```
Opens Global shader library. Global shaderlib is a special case - no chunks and not connected to assets.
```

<a id="sym-1113634"></a>

## UCookOnTheFlyServer::SaveAndCloseGlobalShaderLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1097 · prototype

```
void UCookOnTheFlyServer::SaveAndCloseGlobalShaderLibrary()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123117)

Комментарий исходника

```
Saves Global shader library. Global shaderlib is a special case - no chunks and not connected to assets.
```

<a id="sym-1113635"></a>

## UCookOnTheFlyServer::OpenShaderLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1100 · prototype

```
void UCookOnTheFlyServer::OpenShaderLibrary(FString const & Name)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123113)

Комментарий исходника

```
Invokes the necessary FShaderCodeLibrary functions to open a named code library.
```

<a id="sym-1113636"></a>

## UCookOnTheFlyServer::FinishPopulateShaderLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1106 · prototype

```
void UCookOnTheFlyServer::FinishPopulateShaderLibrary(const ITargetPlatform * TargetPlatform,FString const & Name,bool bInitializeReferenceTracking)
```

Комментарий исходника

```
Finishes collection of data that should be in the named code library (e.g. load data from previous
incremental cook)
```

<a id="sym-1113637"></a>

## UCookOnTheFlyServer::PruneShaderLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1111 · prototype

```
void UCookOnTheFlyServer::PruneShaderLibrary(const ITargetPlatform * TargetPlatform,const FString & Name)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123120)

Комментарий исходника

```
Prune the named ShaderLibrary of any data no longer referenced by assets in the current cook or
IncrementalCook oplog.
```

<a id="sym-1113638"></a>

## UCookOnTheFlyServer::SaveShaderLibrary

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1114 · prototype

```
void UCookOnTheFlyServer::SaveShaderLibrary(const ITargetPlatform * TargetPlatform,FString const & Name)
```

Комментарий исходника

```
Invokes the necessary FShaderCodeLibrary functions to save and close a named code library.
```

<a id="sym-1113639"></a>

## UCookOnTheFlyServer::ShutdownShaderLibraryCookerAndCompilers

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1117 · prototype

```
void UCookOnTheFlyServer::ShutdownShaderLibraryCookerAndCompilers(const FString & ProjectShaderLibraryName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123122)

Комментарий исходника

```
Called during CookByTheBookFinished.
```

<a id="sym-1113640"></a>

## UCookOnTheFlyServer::DumpShaderTypeStats

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1120 · prototype

```
void UCookOnTheFlyServer::DumpShaderTypeStats(const ITargetPlatform * TargetPlatform,const FString & PlatformNameString)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123123)

Комментарий исходника

```
Log shader stats during CookByTheBookFinished.
```

<a id="sym-1113641"></a>

## UCookOnTheFlyServer::CreatePipelineCache

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1126 · prototype

```
void UCookOnTheFlyServer::CreatePipelineCache(const ITargetPlatform * TargetPlatform,const FString & LibraryName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123114)

Комментарий исходника

```
Calls the ShaderPipelineCacheToolsCommandlet to build a upipelinecache file from the stable pipeline cache
(.spc, in the past textual .stablepc.csv) file, if any
```

<a id="sym-1113642"></a>

## UCookOnTheFlyServer::RegisterShaderChunkDataGenerator

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1128 · prototype

```
void UCookOnTheFlyServer::RegisterShaderChunkDataGenerator()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123108)

<a id="sym-1113643"></a>

## UCookOnTheFlyServer::CookByTheBookFinished

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1131 · prototype

```
void UCookOnTheFlyServer::CookByTheBookFinished()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118900)

Комментарий исходника

```
Called at the end of CookByTheBook to write aggregated data such as AssetRegistry and shaders.
```

<a id="sym-1113644"></a>

## UCookOnTheFlyServer::CookByTheBookFinishedInternal

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1132 · prototype

```
void UCookOnTheFlyServer::CookByTheBookFinishedInternal()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118901)

<a id="sym-1113645"></a>

## UCookOnTheFlyServer::IsForceNoFilterAssetsFromAssetRegistry

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1133 · prototype

```
bool UCookOnTheFlyServer::IsForceNoFilterAssetsFromAssetRegistry()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118903)

<a id="sym-1113646"></a>

## UCookOnTheFlyServer::ShutdownCookSession

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1136 · prototype

```
void UCookOnTheFlyServer::ShutdownCookSession()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118904)

Комментарий исходника

```
Clears session-lifetime data from COTFS and CookPackageDatas.
```

<a id="sym-1113647"></a>

## UCookOnTheFlyServer::PrintFinishStats

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1139 · prototype

```
void UCookOnTheFlyServer::PrintFinishStats()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118905)

Комментарий исходника

```
Print some stats when finishing or cancelling CookByTheBook
```

<a id="sym-1113648"></a>

## UCookOnTheFlyServer::GetAllPackageFilenamesFromAssetRegistry

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1150 · prototype

```
bool UCookOnTheFlyServer::GetAllPackageFilenamesFromAssetRegistry(const FString & AssetRegistryPath,bool bVerifyPackagesExist,bool bSkipUncookedPackages,TArray<UE::Cook::FConstructPackageData> & OutPackageDatas) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118985)

Комментарий исходника

```
Get all the packages which are listed in asset registry passed in.  

@param AssetRegistryPath path of the assetregistry.bin file to read
@param bVerifyPackagesExist whether to verify the packages exist on disk.
@param bSkipUncookedPackages whether to skip over packages that are in the AR but were not cooked/saved
@param OutPackageDatas out list of packagename/filenames for packages contained in the asset registry file
@return true if successfully read false otherwise
```

<a id="sym-1113649"></a>

## UCookOnTheFlyServer::BuildMapDependencyGraph

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1154 · prototype

```
TMap<FName,TSet<FName>> UCookOnTheFlyServer::BuildMapDependencyGraph(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118907)

Комментарий исходника

```
Build a map of the package dependencies used by each Map Package.
```

<a id="sym-1113650"></a>

## UCookOnTheFlyServer::WriteMapDependencyGraph

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1157 · prototype

```
void UCookOnTheFlyServer::WriteMapDependencyGraph(const ITargetPlatform * TargetPlatform,TMap<FName,TSet<FName>> & MapDependencyGraph)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118908)

Комментарий исходника

```
Write a MapDependencyGraph to a metadata file in the sandbox for the given platform.
```

<a id="sym-1113651"></a>

## UCookOnTheFlyServer::GenerateCachedEditorThumbnails

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1160 · prototype

```
void UCookOnTheFlyServer::GenerateCachedEditorThumbnails()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118909)

Комментарий исходника

```
Generates the CachedEditorThumbnails.bin file
```

<a id="sym-1113652"></a>

## UCookOnTheFlyServer::InitializeAllCulturesToCook

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1162 · prototype

```
void UCookOnTheFlyServer::InitializeAllCulturesToCook(TConstArrayView<FString> CookCultures)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118996)

<a id="sym-1113653"></a>

## UCookOnTheFlyServer::CompileDLCLocalization

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1163 · prototype

```
void UCookOnTheFlyServer::CompileDLCLocalization(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118997)

<a id="sym-1113654"></a>

## UCookOnTheFlyServer::GenerateLocalizationReferences

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1165 · prototype

```
void UCookOnTheFlyServer::GenerateLocalizationReferences()
```

[Разбор связанной реализации](symbols-1119.md#sym-1119000)

Комментарий исходника

```
Find localization dependencies for all packages, used to add required localization files as soft references.
```

<a id="sym-1113655"></a>

## UCookOnTheFlyServer::RegisterLocalizationChunkDataGenerator

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1166 · prototype

```
void UCookOnTheFlyServer::RegisterLocalizationChunkDataGenerator()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119002)

<a id="sym-1113656"></a>

## UCookOnTheFlyServer::CreateBeginCookOnTheFlyContext

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1172 · prototype

```
FBeginCookContext UCookOnTheFlyServer::CreateBeginCookOnTheFlyContext(const FCookOnTheFlyStartupOptions & Options)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118950)

Комментарий исходника

```
Construct the on-stack data for StartCook functions, based on the arguments to StartCookOnTheFly
```

<a id="sym-1113657"></a>

## UCookOnTheFlyServer::CreateAddPlatformContext

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1174 · prototype

```
FBeginCookContext UCookOnTheFlyServer::CreateAddPlatformContext(ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118951)

Комментарий исходника

```
Construct the on-stack data for StartCook functions, based on the arguments when adding a COTF platform
```

<a id="sym-1113658"></a>

## UCookOnTheFlyServer::GetCookOnTheFlyUnsolicitedFiles

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1175 · prototype

```
void UCookOnTheFlyServer::GetCookOnTheFlyUnsolicitedFiles(const ITargetPlatform * TargetPlatform,const FString & PlatformName,TArray<FString> & UnsolicitedFiles,const FString & Filename,bool bIsCookable)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118984)

<a id="sym-1113659"></a>

## UCookOnTheFlyServer::StartCookAsCookWorker

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1181 · prototype

```
void UCookOnTheFlyServer::StartCookAsCookWorker()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118952)

Комментарий исходника

```
Start a CookWorker Session
```

<a id="sym-1113660"></a>

## UCookOnTheFlyServer::CreateCookWorkerContext

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1183 · prototype

```
FBeginCookContext UCookOnTheFlyServer::CreateCookWorkerContext()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118958)

Комментарий исходника

```
Construct the on-stack data for StartCook functions, based on the CookWorker's configuration
```

<a id="sym-1113661"></a>

## UCookOnTheFlyServer::CookAsCookWorkerFinished

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1184 · prototype

```
void UCookOnTheFlyServer::CookAsCookWorkerFinished()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118954)

<a id="sym-1113662"></a>

## UCookOnTheFlyServer::GetPackagesToRetract

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1186 · prototype

```
void UCookOnTheFlyServer::GetPackagesToRetract(int32 NumToRetract,TArray<FName> & OutRetractionPackages)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118955)

Комментарий исходника

```
Return the best packages to retract and give to other workers -the ones with least effort spent so far.
```

<a id="sym-1113663"></a>

## UCookOnTheFlyServer::ProcessUnsolicitedPackages

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1192 · prototype

```
void UCookOnTheFlyServer::ProcessUnsolicitedPackages(TArray<FName> * OutDiscoveredPackageNames=nullptr,TMap<FName,UE::Cook::FInstigator> * OutInstigators=nullptr)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118781)

Комментарий исходника

```
Perform any special processing for freshly loaded packages
```

<a id="sym-1113664"></a>

## UCookOnTheFlyServer::LoadPackageForCooking

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1205 · prototype

```
bool UCookOnTheFlyServer::LoadPackageForCooking(UE::Cook::FPackageData & PackageData,UPackage * & OutPackage,UE::Cook::FPackageData * ReportingPackageData=nullptr)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118780)

Комментарий исходника

```
Loads a package and prepares it for cooking
 this is the same as a normal load but also ensures that the sublevels are loaded if they are streaming sublevels

@param BuildFilename long package name of the package to load 
@param OutPackage UPackage of the package loaded, non-null on success, may be non-null on failure if
       the UPackage existed but had another failure
@param ReportingPackageData PackageData which caused the load, for e.g. generated packages
@return Whether LoadPackage was completely successful and the package can be cooked
```

<a id="sym-1113665"></a>

## UCookOnTheFlyServer::LoadBeginCookIncrementalFlags

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1212 · prototype

```
void UCookOnTheFlyServer::LoadBeginCookIncrementalFlags(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118930)

Комментарий исходника

```
Read information about the previous cook from disk and set whether the current cook is incremental based on
previous cook, config, and commandline.
```

<a id="sym-1113666"></a>

## UCookOnTheFlyServer::LoadBeginCookIncrementalFlagsLocal

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1214 · prototype

```
void UCookOnTheFlyServer::LoadBeginCookIncrementalFlagsLocal(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118931)

Комментарий исходника

```
const because it is not always calledand should avoid sideeffects
```

<a id="sym-1113667"></a>

## UCookOnTheFlyServer::BeginCookSandbox

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1216 · prototype

```
void UCookOnTheFlyServer::BeginCookSandbox(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118932)

Комментарий исходника

```
Initialize the sandbox for a new cook session
```

<a id="sym-1113668"></a>

## UCookOnTheFlyServer::LoadInitializeConfigSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1219 · prototype

```
void UCookOnTheFlyServer::LoadInitializeConfigSettings(const FString & InOutputDirectoryOverride)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118818)

Комментарий исходника

```
Set parameters that rely on config settings from startup and don't depend on StartCook* functions.
```

<a id="sym-1113669"></a>

## UCookOnTheFlyServer::SetInitializeConfigSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1220 · prototype

```
void UCookOnTheFlyServer::SetInitializeConfigSettings(UE::Cook::FInitializeConfigSettings && Settings)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118823)

<a id="sym-1113670"></a>

## UCookOnTheFlyServer::ParseCookFilters

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1221 · prototype

```
void UCookOnTheFlyServer::ParseCookFilters()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118825)

<a id="sym-1113671"></a>

## UCookOnTheFlyServer::ParseCookFilters

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1222 · prototype

```
void UCookOnTheFlyServer::ParseCookFilters(const TCHAR * Parameter,const TCHAR * Message,TSet<FName> & OutFilterClasses)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118826)

<a id="sym-1113672"></a>

## UCookOnTheFlyServer::LoadBeginCookConfigSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1225 · prototype

```
void UCookOnTheFlyServer::LoadBeginCookConfigSettings(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118922)

Комментарий исходника

```
Set parameters that rely on config and CookByTheBook settings.
```

<a id="sym-1113673"></a>

## UCookOnTheFlyServer::SetBeginCookConfigSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1226 · prototype

```
void UCookOnTheFlyServer::SetBeginCookConfigSettings(FBeginCookContext & BeginContext,UE::Cook::FBeginCookConfigSettings && Settings)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118927)

<a id="sym-1113674"></a>

## UCookOnTheFlyServer::SetNeverCookPackageConfigSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1227 · prototype

```
void UCookOnTheFlyServer::SetNeverCookPackageConfigSettings(FBeginCookContext & BeginContext,UE::Cook::FBeginCookConfigSettings & Settings)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118929)

<a id="sym-1113675"></a>

## UCookOnTheFlyServer::FinalizePackageStore

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1230 · prototype

```
void UCookOnTheFlyServer::FinalizePackageStore(const ITargetPlatform * TargetPlatform,const TSet<FName> & CookedPackageNames)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118938)

Комментарий исходника

```
Finalize the package store
```

<a id="sym-1113676"></a>

## UCookOnTheFlyServer::CalculateReferencedPlugins

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1235 · prototype

```
void UCookOnTheFlyServer::CalculateReferencedPlugins(const ITargetPlatform * TargetPlatform,const TSet<FName> & CookedPackageNames,ICookedPackageWriter::FReferencedPluginsInfo & OutReferencedPluginsInfo)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118939)

Комментарий исходника

```
Calculate which Plugins (and also /Game and /Engine) had packages referenced in the current session,
this is important to know for DLC cooks.
```

<a id="sym-1113677"></a>

## UCookOnTheFlyServer::ClearPackageStoreContexts

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1238 · prototype

```
void UCookOnTheFlyServer::ClearPackageStoreContexts()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118940)

Комментарий исходника

```
Empties SavePackageContexts and deletes the contents
```

<a id="sym-1113678"></a>

## UCookOnTheFlyServer::InitializeShadersForCookOnTheFly

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1241 · prototype

```
void UCookOnTheFlyServer::InitializeShadersForCookOnTheFly(const TArrayView<ITargetPlatform * const> & NewTargetPlatforms)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118648)

Комментарий исходника

```
Initialize shaders for the specified platforms when running cook on the fly.
```

<a id="sym-1113679"></a>

## UCookOnTheFlyServer::DiscoverPlatformSpecificNeverCookPackages

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1248 · prototype

```
void UCookOnTheFlyServer::DiscoverPlatformSpecificNeverCookPackages(const TArrayView<const ITargetPlatform * const> & TargetPlatforms,const TArray<FString> & UBTPlatformStrings,UE::Cook::FBeginCookConfigSettings & Settings) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118941)

Комментарий исходника

```
Some content plugins does not support all target platforms.
Build up a map of unsupported packages per platform that can be checked before saving.
const because it is not always called and should avoid side effects
```

<a id="sym-1113680"></a>

## UCookOnTheFlyServer::GetDependentPackages

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1259 · prototype

```
void UCookOnTheFlyServer::GetDependentPackages(const TSet<UPackage * > & Packages,TSet<FName> & Found)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118659)

Комментарий исходника

```
GetDependentPackages
get package dependencies according to the asset registry

@param Packages List of packages to use as the root set for dependency checking
@param Found return value, all objects which package is dependent on
```

<a id="sym-1113681"></a>

## UCookOnTheFlyServer::GetDependentPackages

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1268 · prototype

```
void UCookOnTheFlyServer::GetDependentPackages(const TSet<FName> & RootPackages,TSet<FName> & FoundPackages)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118660)

Комментарий исходника

```
GetDependentPackages
get package dependencies according to the asset registry

@param Root set of packages to use when looking for dependencies
@param FoundPackages list of packages which were found
```

<a id="sym-1113682"></a>

## UCookOnTheFlyServer::ContainsMap

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1277 · prototype

```
bool UCookOnTheFlyServer::ContainsMap(const FName & PackageName) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118661)

Комментарий исходника

```
ContainsWorld
use the asset registry to determine if a Package contains a UWorld or ULevel object

@param PackageName to return if it contains the a UWorld object or a ULevel
@return true if the Package contains a UWorld or ULevel false otherwise
```

<a id="sym-1113683"></a>

## UCookOnTheFlyServer::ContainsRedirector

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1287 · prototype

```
bool UCookOnTheFlyServer::ContainsRedirector(const FName & PackageName,TMap<FSoftObjectPath,FSoftObjectPath> & RedirectedPaths) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118662)

Комментарий исходника

```
Returns true if this package contains a redirector, and fills in paths

@param PackageName to return if it contains a redirector
@param RedirectedPaths map of original to redirected object paths
@return true if the Package contains a redirector false otherwise
```

<a id="sym-1113684"></a>

## UCookOnTheFlyServer::PrepareSave

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1304 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::PrepareSave(UE::Cook::FPackageData & PackageData,UE::Cook::FCookerTimer & Timer,bool bPrecaching,UE::Cook::ESuppressCookReason & OutDemotionRequestedReason)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118774)

Комментарий исходника

```
Prepares save by calling BeginCacheForCookedPlatformData on all UObjects in the package. 
Also splits the package if an object of this package has its class registered to a corresponding 
FRegisteredCookPackageSplitter and an instance of this splitter class returns true ShouldSplitPackage 
for this UObject.

@param PackageData the PackageData used to gather all uobjects from
@param bIsPrecaching true if called for precaching
@param OutDemotionRequestedReason Value is ESuppressCookReason::NotSuppressed if no suppression is requested,
       or if returned PollStatus is not InComplete. It can be set to a different value, requesting suppression,
       and returned PollStatus will be InComplete. If caller handles demotion, the caller should
       demote the package with the given reason. It is valid to call PrepareSave again later if caller does not
       handle demotion.
@return false if time slice was reached, true if all objects have had BeginCacheForCookedPlatformData called
```

<a id="sym-1113685"></a>

## UCookOnTheFlyServer::PrepareSaveInternal

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1306 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::PrepareSaveInternal(UE::Cook::FPackageData & PackageData,UE::Cook::FCookerTimer & Timer,bool bPrecaching,UE::Cook::ESuppressCookReason & OutDemotionRequestedReason)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118775)

<a id="sym-1113686"></a>

## UCookOnTheFlyServer::CallBeginCacheOnObjects

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1309 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::CallBeginCacheOnObjects(UE::Cook::FPackageData & PackageData,UPackage * Package,TArray<UE::Cook::FCachedObjectInOuter> & Objects,int32 & NextIndex,UE::Cook::FCookerTimer & Timer)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118776)

Комментарий исходника

```
Call BeginCacheForCookedPlatformData on all objects currently found in the PackageData.
```

<a id="sym-1113687"></a>

## UCookOnTheFlyServer::ReleaseCookedPlatformData

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1321 · prototype

```
void UCookOnTheFlyServer::ReleaseCookedPlatformData(UE::Cook::FPackageData & PackageData,UE::Cook::EStateChangeReason ReleaseSaveReason,UE::Cook::EPackageState NewState)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118777)

Комментарий исходника

```
Frees all the memory used to call BeginCacheForCookedPlatformData on all the objects in PackageData.
If the calls were incomplete because the PackageData's save was cancelled, handles canceling them and
leaving any required CancelManagers in PendingCookedPlatformDatas

@param bCompletedSave If false, data that can not be efficiently recomputed will be preserved to try
       the save again. If true, all data will be wiped.
@param ReleaseSaveReason Why the save data is being released, allows specifying how much to tear down
```

<a id="sym-1113688"></a>

## UCookOnTheFlyServer::TickCancels

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1329 · prototype

```
void UCookOnTheFlyServer::TickCancels()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118779)

Комментарий исходника

```
Poll the PendingCookedPlatformDatas and release their resources when they are complete.
This is done inside of PumpSaveQueue, but is also required after a cancelled cook so that references to
the pending objects will be eventually dropped.
```

<a id="sym-1113689"></a>

## UCookOnTheFlyServer::GetCurrentIniVersionStrings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1337 · prototype

```
bool UCookOnTheFlyServer::GetCurrentIniVersionStrings(const ITargetPlatform * TargetPlatform,UE::Cook::FIniSettingContainer & IniVersionStrings) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118862)

Комментарий исходника

```
GetCurrentIniVersionStrings gets the current ini version strings for compare against previous cook

@param IniVersionStrings return list of the important current ini version strings
@return false if function fails (should assume all platforms are out of date)
```

<a id="sym-1113690"></a>

## UCookOnTheFlyServer::GetCookedIniVersionStrings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1346 · prototype

```
bool UCookOnTheFlyServer::GetCookedIniVersionStrings(const ITargetPlatform * TargetPlatform,UE::Cook::FIniSettingContainer & IniVersionStrings,TMap<FString,FString> & AdditionalStrings) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118863)

Комментарий исходника

```
GetCookedIniVersionStrings gets the ini version strings used in previous cook for specified target platform

@param IniVersionStrings return list of the previous cooks ini version strings
@return false if function fails to find the ini version strings
```

<a id="sym-1113691"></a>

## UCookOnTheFlyServer::GetCookSettingsFileName

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1350 · prototype

```
FString UCookOnTheFlyServer::GetCookSettingsFileName(const ITargetPlatform * TargetPlatform,const FString & ArtifactName) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118864)

Комментарий исходника

```
Get the path to the CookSettings file for the given artifact in the output directory for the given platform.
```

<a id="sym-1113692"></a>

## UCookOnTheFlyServer::LoadCookSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1352 · prototype

```
FConfigFile UCookOnTheFlyServer::LoadCookSettings(const ITargetPlatform * TargetPlatform,const FString & ArtifactName)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118865)

Комментарий исходника

```
Load the CookSettings configfile for the given ArtifactName from output directory for the given platform.
```

<a id="sym-1113693"></a>

## UCookOnTheFlyServer::SaveCookSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1354 · prototype

```
void UCookOnTheFlyServer::SaveCookSettings(const FConfigFile & ConfigFile,const ITargetPlatform * TargetPlatform,const FString & ArtifactName) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118866)

Комментарий исходника

```
Save the CookSettings configfile for the given ArtifactName to the output directory for the given platform.
```

<a id="sym-1113694"></a>

## UCookOnTheFlyServer::ClearCookInProgressFlagFromGlobalCookSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1356 · prototype

```
void UCookOnTheFlyServer::ClearCookInProgressFlagFromGlobalCookSettings(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122596)

Комментарий исходника

```
Load the global CookSettings written at beginning of cook and rewrite them with CookInProgress flag removed.
```

<a id="sym-1113695"></a>

## UCookOnTheFlyServer::ConvertToFullSandboxPath

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1362 · prototype

```
FString UCookOnTheFlyServer::ConvertToFullSandboxPath(const FString & FileName,bool bForWrite=false) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118889)

Комментарий исходника

```
Convert a path to a full sandbox path. Is effected by the cooking dlc settings.
This function should be used instead of calling the FSandbox Sandbox->ConvertToSandboxPath functions.
```

<a id="sym-1113696"></a>

## UCookOnTheFlyServer::ConvertToFullSandboxPath

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1363 · prototype

```
FString UCookOnTheFlyServer::ConvertToFullSandboxPath(const FString & FileName,bool bForWrite,const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118890)

<a id="sym-1113697"></a>

## UCookOnTheFlyServer::GetSandboxAssetRegistryFilename

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1370 · prototype

```
FString UCookOnTheFlyServer::GetSandboxAssetRegistryFilename()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118891)

Комментарий исходника

```
GetSandboxAssetRegistryFilename

@return full path of the asset registry in the sandbox
```

<a id="sym-1113698"></a>

## UCookOnTheFlyServer::GetCookedAssetRegistryFilename

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1372 · prototype

```
FString UCookOnTheFlyServer::GetCookedAssetRegistryFilename(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118892)

<a id="sym-1113699"></a>

## UCookOnTheFlyServer::GetCookMetadataOutputFolderInternal

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1373 · prototype

```
FString UCookOnTheFlyServer::GetCookMetadataOutputFolderInternal(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118843)

<a id="sym-1113700"></a>

## UCookOnTheFlyServer::GetCookedCookMetadataFilename

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1376 · prototype

```
FString UCookOnTheFlyServer::GetCookedCookMetadataFilename(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118893)

Комментарий исходника

```
Return the filename to use for the cook metadata file, adjusted for DLC, sandbox, and platform.
```

<a id="sym-1113701"></a>

## UCookOnTheFlyServer::WriteCookMetadata

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1377 · prototype

```
void UCookOnTheFlyServer::WriteCookMetadata(const ITargetPlatform * InTargetPlatform,uint64 InDevelopmentAssetRegistryHash)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118895)

<a id="sym-1113702"></a>

## UCookOnTheFlyServer::WriteReferencedSet

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1378 · prototype

```
void UCookOnTheFlyServer::WriteReferencedSet(const ITargetPlatform * InTargetPlatform,TArray<FName> && CookedPackageNames)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118898)

<a id="sym-1113703"></a>

## UCookOnTheFlyServer::GetSandboxCachedEditorThumbnailsFilename

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1381 · prototype

```
FString UCookOnTheFlyServer::GetSandboxCachedEditorThumbnailsFilename()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118894)

Комментарий исходника

```
@return Full path of the CachedEditorThumbnails.bin file in the sandbox
```

<a id="sym-1113704"></a>

## UCookOnTheFlyServer::GetSandboxDirectory

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1387 · prototype

```
FString UCookOnTheFlyServer::GetSandboxDirectory(const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118888)

Комментарий исходника

```
Get the sandbox root directory for that platform. Is effected by the CookingDlc settings.
This should be used instead of calling the Sandbox function.
```

<a id="sym-1113705"></a>

## UCookOnTheFlyServer::GetAsyncIODelete

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1390 · prototype

```
FAsyncIODelete & UCookOnTheFlyServer::GetAsyncIODelete()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118870)

Комментарий исходника

```
Create the delete-old-cooked-directory helper.
```

<a id="sym-1113706"></a>

## UCookOnTheFlyServer::IsCookingAgainstFixedBase

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1393 · prototype

```
bool UCookOnTheFlyServer::IsCookingAgainstFixedBase() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118678)

Комментарий исходника

```
Is the local CookOnTheFlyServer cooking a Project+Engine+EmbeddedPlugin Patch based on a previous Release?
```

<a id="sym-1113707"></a>

## UCookOnTheFlyServer::ShouldPopulateFullAssetRegistry

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1396 · prototype

```
bool UCookOnTheFlyServer::ShouldPopulateFullAssetRegistry() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118679)

Комментарий исходника

```
Returns whether or not we should populate the Asset Registry using the main game content
```

<a id="sym-1113708"></a>

## UCookOnTheFlyServer::GetBaseDirectoryForDLC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1403 · prototype

```
FString UCookOnTheFlyServer::GetBaseDirectoryForDLC() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118680)

Комментарий исходника

```
GetBaseDirectoryForDLC

@return return the path to the DLC
```

<a id="sym-1113709"></a>

## UCookOnTheFlyServer::GetContentDirectoryForDLC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1405 · prototype

```
FString UCookOnTheFlyServer::GetContentDirectoryForDLC() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118683)

<a id="sym-1113710"></a>

## UCookOnTheFlyServer::GetMountedAssetPathForDLC

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1407 · prototype

```
FString UCookOnTheFlyServer::GetMountedAssetPathForDLC() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118681)

<a id="sym-1113711"></a>

## UCookOnTheFlyServer::GetMountedAssetPathForPlugin

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1409 · prototype

```
FString UCookOnTheFlyServer::GetMountedAssetPathForPlugin(const FString & InPluginName)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118682)

<a id="sym-1113712"></a>

## UCookOnTheFlyServer::GetMetadataDirectory

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1411 · prototype

```
FString UCookOnTheFlyServer::GetMetadataDirectory() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118684)

<a id="sym-1113713"></a>

## UCookOnTheFlyServer::IsCreatingReleaseVersion

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1417 · prototype

```
bool UCookOnTheFlyServer::IsCreatingReleaseVersion()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118675)

Комментарий исходника

```
Is the local CookOnTheFlyServer cooking a Project+Engine+EmbeddedPlugin Release that can be used as a
base for future DLC or Patches?
```

<a id="sym-1113714"></a>

## UCookOnTheFlyServer::IniSettingsOutOfDate

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1425 · prototype

```
bool UCookOnTheFlyServer::IniSettingsOutOfDate(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118867)

Комментарий исходника

```
Checks if important ini settings have changed since last cook for each target platform 

@param TargetPlatforms to check if out of date
@param OutOfDateTargetPlatforms return list of out of date target platforms which should be cleaned
```

<a id="sym-1113715"></a>

## UCookOnTheFlyServer::SaveCurrentIniSettings

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1432 · prototype

```
bool UCookOnTheFlyServer::SaveCurrentIniSettings(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118868)

Комментарий исходника

```
Saves ini settings which are in the memory cache to the hard drive in ini files

@param TargetPlatforms to save
```

<a id="sym-1113716"></a>

## UCookOnTheFlyServer::IsCookFlagSet

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1437 · function

```
bool UCookOnTheFlyServer::IsCookFlagSet(const ECookInitializationFlags & InCookFlags) const
```

AST · строки 1437–1440

```
1439 Возвращает (CookFlags & InCookFlags) != ECookInitializationFlags::None
```

<a id="sym-1113717"></a>

## UCookOnTheFlyServer::RouteBeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1442 · prototype

```
void UCookOnTheFlyServer::RouteBeginCacheForCookedPlatformData(UE::Cook::FPackageData & PackageData,UObject * Obj,const ITargetPlatform * TargetPlatform,UE::Cook::ECachedCookedPlatformDataEvent * ExistingEvent)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119004)

<a id="sym-1113718"></a>

## UCookOnTheFlyServer::RouteIsCachedCookedPlatformDataLoaded

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1444 · prototype

```
bool UCookOnTheFlyServer::RouteIsCachedCookedPlatformDataLoaded(UE::Cook::FPackageData & PackageData,UObject * Obj,const ITargetPlatform * TargetPlatform,UE::Cook::ECachedCookedPlatformDataEvent * ExistingEvent)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119005)

<a id="sym-1113719"></a>

## UCookOnTheFlyServer::SavePackageBeginCacheForCookedPlatformData

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1446 · prototype

```
EPackageWriterResult UCookOnTheFlyServer::SavePackageBeginCacheForCookedPlatformData(FName PackageName,const ITargetPlatform * TargetPlatform,TConstArrayView<UObject * > SaveableObjects,uint32 SaveFlags)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119006)

<a id="sym-1113720"></a>

## UCookOnTheFlyServer::SaveCookedPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1450 · prototype

```
void UCookOnTheFlyServer::SaveCookedPackage(UE::Cook::FSaveCookedPackageContext & Context)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121568)

Комментарий исходника

```
Cook (save) a package and process the results
```

<a id="sym-1113721"></a>

## UCookOnTheFlyServer::CommitUncookedPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1451 · prototype

```
void UCookOnTheFlyServer::CommitUncookedPackage(UE::Cook::FSaveCookedPackageContext & Context)
```

[Разбор связанной реализации](symbols-1122.md#sym-1121570)

<a id="sym-1113722"></a>

## UCookOnTheFlyServer::RecordExternalActorDependencies

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1453 · prototype

```
void UCookOnTheFlyServer::RecordExternalActorDependencies(TConstArrayView<FName> ExternalActorDependencies)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118814)

Комментарий исходника

```
Helper for package saves using ExternalActors: record ExternalActors for incremental builds.
```

<a id="sym-1113723"></a>

## UCookOnTheFlyServer::SaveGlobalShaderMapFiles

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1460 · prototype

```
void UCookOnTheFlyServer::SaveGlobalShaderMapFiles(const TArrayView<const ITargetPlatform * const> & Platforms,ODSCRecompileCommand RecompileCommand)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123097)

Комментарий исходника

```
Save the global shader map

@param Platforms List of platforms to make global shader maps for
```

<a id="sym-1113724"></a>

## UCookOnTheFlyServer::CreateSandboxFile

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1465 · prototype

```
void UCookOnTheFlyServer::CreateSandboxFile(FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118921)

Комментарий исходника

```
Create sandbox file in directory using current settings supplied
```

<a id="sym-1113725"></a>

## UCookOnTheFlyServer::GetOutputDirectoryOverride

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1467 · prototype

```
FString UCookOnTheFlyServer::GetOutputDirectoryOverride(FBeginCookContext & BeginContext) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118858)

Комментарий исходника

```
Gets the output directory respecting any command line overrides
```

<a id="sym-1113726"></a>

## UCookOnTheFlyServer::PopulateCookedPackages

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1473 · prototype

```
void UCookOnTheFlyServer::PopulateCookedPackages(const TConstArrayView<const ITargetPlatform * > TargetPlatforms)
```

Комментарий исходника

```
Populate cooked packages from the PackageWriter's previous manifest and assetregistry of cooked output.
Delete any out of date packages from the PackageWriter's manifest.
```

<a id="sym-1113727"></a>

## UCookOnTheFlyServer::BlockOnAssetRegistry

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1476 · prototype

```
void UCookOnTheFlyServer::BlockOnAssetRegistry(TConstArrayView<FString> CommandlinePackages)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118876)

Комментарий исходника

```
Waits for the AssetRegistry to complete so that we know any missing assets are missing on disk
```

<a id="sym-1113728"></a>

## UCookOnTheFlyServer::RefreshPlatformAssetRegistries

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1479 · prototype

```
void UCookOnTheFlyServer::RefreshPlatformAssetRegistries(const TArrayView<const ITargetPlatform * const> & TargetPlatforms)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118877)

Комментарий исходника

```
Construct or refresh-for-filechanges the platform-specific asset registry for the given platforms
```

<a id="sym-1113729"></a>

## UCookOnTheFlyServer::GenerateLongPackageNames

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1482 · prototype

```
void UCookOnTheFlyServer::GenerateLongPackageNames(TArray<FName> & FilesInPath,TMap<FName,UE::Cook::FInstigator> & Instigators)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118878)

Комментарий исходника

```
Generates long package names for all files to be cooked
```

<a id="sym-1113730"></a>

## UCookOnTheFlyServer::QueueGeneratedPackages

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1485 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::QueueGeneratedPackages(UE::Cook::FGenerationHelper & GenerationHelper,UE::Cook::FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118766)

Комментарий исходника

```
Generate the list of cook-time-created packages created by the generator package.
```

<a id="sym-1113731"></a>

## UCookOnTheFlyServer::PrepareSaveGenerationPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1488 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::PrepareSaveGenerationPackage(UE::Cook::FGenerationHelper & GenerationHelper,UE::Cook::FPackageData & PackageData,UE::Cook::FCookerTimer & Timer,bool bPrecaching)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118767)

Комментарий исходника

```
Run additional steps in PrepareSave required when the package is a Generator or a GeneratedPackage.
```

<a id="sym-1113732"></a>

## UCookOnTheFlyServer::BeginCacheObjectsToMove

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1494 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::BeginCacheObjectsToMove(UE::Cook::FGenerationHelper & GenerationHelper,UE::Cook::FCookGenerationInfo & Info,UE::Cook::FCookerTimer & Timer,TArray<ICookPackageSplitter::FGeneratedPackageForPopulate> & GeneratedPackagesForPopulate)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118768)

Комментарий исходника

```
Call BeginCacheForCookedPlatformData on objects the CookPackageSplitter plans to move
into its main UPackage.
```

<a id="sym-1113733"></a>

## UCookOnTheFlyServer::PreSaveGeneratorPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1498 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::PreSaveGeneratorPackage(UE::Cook::FPackageData & PackageData,UE::Cook::FGenerationHelper & GenerationHelper,UE::Cook::FCookGenerationInfo & Info,TArray<ICookPackageSplitter::FGeneratedPackageForPopulate> & GeneratedPackagesForPopulate)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118769)

Комментарий исходника

```
Call the CookPackageSplitter's PreSaveGeneratorPackage to create/move objects into its main UPackage.
```

<a id="sym-1113734"></a>

## UCookOnTheFlyServer::TryConstructGeneratedPackagesForPopulate

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1502 · prototype

```
bool UCookOnTheFlyServer::TryConstructGeneratedPackagesForPopulate(UE::Cook::FPackageData & PackageData,UE::Cook::FGenerationHelper & GenerationHelper,TArray<ICookPackageSplitter::FGeneratedPackageForPopulate> & GeneratedPackagesForPopulate)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118770)

Комментарий исходника

```
Construct the list of generated packages that is required for some CookPackageSplitter interface calls.
```

<a id="sym-1113735"></a>

## UCookOnTheFlyServer::BeginCachePostMove

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1509 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::BeginCachePostMove(UE::Cook::FGenerationHelper & GenerationHelper,UE::Cook::FCookGenerationInfo & Info,UE::Cook::FCookerTimer & Timer)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118771)

Комментарий исходника

```
Call BeginCacheForCookedPlatformData on any undeclared objects in the CookPackageSplitter's main UPackage
after the move.
```

<a id="sym-1113736"></a>

## UCookOnTheFlyServer::TryPreSaveGeneratedPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1513 · prototype

```
UE::Cook::EPollStatus UCookOnTheFlyServer::TryPreSaveGeneratedPackage(UE::Cook::FGenerationHelper & GenerationHelper,UE::Cook::FCookGenerationInfo & GeneratedInfo)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118773)

Комментарий исходника

```
Try calling the CookPackageSplitter's PreSave hook on the package.
```

<a id="sym-1113737"></a>

## UCookOnTheFlyServer::FindOrCreateCookArtifactReader

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1516 · prototype

```
UE::Cook::ICookArtifactReader & UCookOnTheFlyServer::FindOrCreateCookArtifactReader(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118989)

<a id="sym-1113738"></a>

## UCookOnTheFlyServer::FindCookArtifactReader

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1517 · prototype

```
const UE::Cook::ICookArtifactReader * UCookOnTheFlyServer::FindCookArtifactReader(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118990)

<a id="sym-1113739"></a>

## UCookOnTheFlyServer::FindOrCreatePackageWriter

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1518 · prototype

```
ICookedPackageWriter & UCookOnTheFlyServer::FindOrCreatePackageWriter(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118991)

<a id="sym-1113740"></a>

## UCookOnTheFlyServer::FindPackageWriter

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1519 · prototype

```
const ICookedPackageWriter * UCookOnTheFlyServer::FindPackageWriter(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118992)

<a id="sym-1113741"></a>

## UCookOnTheFlyServer::FindOrCreateSaveContexts

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1520 · prototype

```
void UCookOnTheFlyServer::FindOrCreateSaveContexts(TConstArrayView<const ITargetPlatform * > TargetPlatforms)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118993)

<a id="sym-1113742"></a>

## UCookOnTheFlyServer::FindOrCreateSaveContext

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1521 · prototype

```
UE::Cook::FCookSavePackageContext & UCookOnTheFlyServer::FindOrCreateSaveContext(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118994)

<a id="sym-1113743"></a>

## UCookOnTheFlyServer::FindSaveContext

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1522 · prototype

```
const UE::Cook::FCookSavePackageContext * UCookOnTheFlyServer::FindSaveContext(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118995)

<a id="sym-1113744"></a>

## UCookOnTheFlyServer::CreateSaveContext

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1524 · prototype

```
UE::Cook::FCookSavePackageContext * UCookOnTheFlyServer::CreateSaveContext(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118934)

Комментарий исходника

```
Allocate a new FCookSavePackageContext and ICookedPackageWriter for the given platform.
```

<a id="sym-1113745"></a>

## UCookOnTheFlyServer::DeleteOutputForPackage

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1529 · prototype

```
void UCookOnTheFlyServer::DeleteOutputForPackage(FName PackageName,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118937)

Комментарий исходника

```
Delete files that exist for the package in the PackageWriter from a previous cook. Used when packages are
detected as invalidated for incremental cook after cook startup (e.g. generated packages).
```

<a id="sym-1113746"></a>

## UCookOnTheFlyServer::OnDiscoveredPackageDebug

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1532 · prototype

```
void UCookOnTheFlyServer::OnDiscoveredPackageDebug(FName PackageName,const UE::Cook::FInstigator & Instigator)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119007)

Комментарий исходника

```
Callback for analytics when a new UPackage is loaded.
```

<a id="sym-1113747"></a>

## UCookOnTheFlyServer::OnObjectHandleReadDebug

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1534 · prototype

```
void UCookOnTheFlyServer::OnObjectHandleReadDebug(const TArrayView<const UObject * const> & ReadObjects)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119009)

Комментарий исходника

```
Callback for analytics when a TObjectPtr is read.
```

<a id="sym-1113748"></a>

## UCookOnTheFlyServer::ReportHiddenDependency

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1536 · prototype

```
void UCookOnTheFlyServer::ReportHiddenDependency(FName Referencer,FName Dependency)
```

[Разбор связанной реализации](symbols-1120.md#sym-1119012)

Комментарий исходника

```
Send warnings/telemetry when a discovered or read package is found to be a hidden dependency.
```

<a id="sym-1113749"></a>

## UCookOnTheFlyServer::BroadcastCookStarted

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1537 · prototype

```
void UCookOnTheFlyServer::BroadcastCookStarted()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119014)

<a id="sym-1113750"></a>

## UCookOnTheFlyServer::BroadcastCookFinished

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1538 · prototype

```
void UCookOnTheFlyServer::BroadcastCookFinished()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119015)

<a id="sym-1113751"></a>

## UCookOnTheFlyServer::GetCookPhase

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1541 · prototype

```
UE::Cook::ECookPhase UCookOnTheFlyServer::GetCookPhase() const
```

[Разбор связанной реализации](symbols-1119.md#sym-1118672)

Комментарий исходника

```
Returns the current Phase of the cook; this is separate axis of behavior from CookMode. @see ECookPhase.
```

<a id="sym-1113752"></a>

## UCookOnTheFlyServer::SetCookPhase

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1543 · prototype

```
void UCookOnTheFlyServer::SetCookPhase(UE::Cook::ECookPhase TargetPhase)
```

[Разбор связанной реализации](symbols-1119.md#sym-1118673)

Комментарий исходника

```
Sets the current phase of the cook to the TargetPhase, and updates per-state data.
```

<a id="sym-1113753"></a>

## UCookOnTheFlyServer::ClearGCData

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1546 · prototype

```
void UCookOnTheFlyServer::ClearGCData()
```

[Разбор связанной реализации](symbols-1120.md#sym-1119615)

Комментарий исходника

```
Clear temporary data that is allocated during GarbageCollect for use by AddReferencedObjects and PostGC evaluation.
```

<a id="sym-1113754"></a>

## UE::Cook::IsDependencyTrackingEnabled

Source/Editor/UnrealEd/Classes/CookOnTheSide/CookOnTheFlyServer.h, строка 1796 · prototype

```
bool UE::Cook::IsDependencyTrackingEnabled()
```

[Разбор связанной реализации](symbols-1119.md#sym-1118925)

Комментарий исходника

```
Public function for systems that track dependencies for the cooker and need to disable the tracking as early as
possible for performance when commandline or config settings disable CookIncremental dependency tracking. If this
function returns false, systems can turn off dependency tracking or reporting to the cooker.
```

<a id="sym-1113755"></a>

## UAssetGuideline::IsPostLoadThreadSafe

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 75 · prototype

```
bool UAssetGuideline::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116477)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-1113756"></a>

## UAssetGuideline::PostLoad

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 76 · prototype

```
void UAssetGuideline::PostLoad()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116478)

<a id="sym-1113757"></a>

## UAssetGuideline::BeginDestroy

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 77 · prototype

```
void UAssetGuideline::BeginDestroy()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116482)

<a id="sym-1113758"></a>

## UAssetGuideline::EnableAssetGuidelines

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 80 · function

```
void UAssetGuideline::EnableAssetGuidelines(bool isEnabled)
```

Выполняет присваивание bAssetGuidelinesEnabled из isEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в bAssetGuidelinesEnabled значение isEnabled
```

<a id="sym-1113759"></a>

## UAssetGuideline::AreAssetGuidelinesEnabled

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 81 · function

```
bool UAssetGuideline::AreAssetGuidelinesEnabled()
```

AST · строки 81–81

```
81 Возвращает bAssetGuidelinesEnabled
```

<a id="sym-1113760"></a>

## UAssetGuideline::TryDetectIniBranchFromFilename

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 84 · prototype

```
bool UAssetGuideline::TryDetectIniBranchFromFilename(const FString & Filename,FString & OutIniBranch)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116483)

<a id="sym-1113761"></a>

## UAssetGuideline::EnableMissingGuidelines

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 86 · prototype

```
void UAssetGuideline::EnableMissingGuidelines(TArray<FString> IncorrectPlugins,TArray<FIniStringValue> IncorrectProjectSettings)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116484)

<a id="sym-1113762"></a>

## UAssetGuideline::DismissNotifications

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 87 · prototype

```
void UAssetGuideline::DismissNotifications()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116486)

<a id="sym-1113763"></a>

## UAssetGuideline::RemoveAssetGuideline

Source/Editor/UnrealEd/Classes/Editor/AssetGuideline.h, строка 88 · prototype

```
void UAssetGuideline::RemoveAssetGuideline()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116487)

<a id="sym-1113764"></a>

## IAssetReferenceFilter::~IAssetReferenceFilter

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFilter.h, строка 15 · prototype

```
IAssetReferenceFilter::~IAssetReferenceFilter()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1113765"></a>

## IAssetReferenceFilter::PassesFilter

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFilter.h, строка 17 · prototype

```
bool IAssetReferenceFilter::PassesFilter(const FAssetData & AssetData,FText * OutOptionalFailureReason=nullptr) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1113766"></a>

## IAssetReferenceFilter::DoesAssetDowngradeReferenceErrorsToWarnings

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFilter.h, строка 20 · function

```
bool IAssetReferenceFilter::DoesAssetDowngradeReferenceErrorsToWarnings(const FAssetData & AssetData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-1113767"></a>

## IAssetReferenceFilter::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFilter.h, строка 25 · prototype

```
IAssetReferenceFilter::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnIsCrossPluginReferenceAllowed,const FAssetData &,const FAssetData &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsCrossPluginReferenceAllowed,const FAssetData &,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1113768"></a>

## IAssetReferenceFilter::OnIsCrossPluginReferenceAllowed

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFilter.h, строка 28 · function

```
FOnIsCrossPluginReferenceAllowed & IAssetReferenceFilter::OnIsCrossPluginReferenceAllowed()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnIsCrossPluginReferenceAllowedDelegate
```

<a id="sym-1113769"></a>

## IAssetReferenceFilter::IsCrossPluginReferenceAllowed

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFilter.h, строка 31 · prototype

```
bool IAssetReferenceFilter::IsCrossPluginReferenceAllowed(const FAssetData & ReferencingAssetData,const FAssetData & ReferencedAssetData)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116513)

<a id="sym-1113770"></a>

## IAssetReferenceFixer::~IAssetReferenceFixer

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFixer.h, строка 17 · prototype

```
IAssetReferenceFixer::~IAssetReferenceFixer()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1113771"></a>

## IAssetReferenceFixer::CreateFixer

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFixer.h, строка 20 · prototype

```
TSharedPtr<UE::DataValidation::IFixer> IAssetReferenceFixer::CreateFixer(const FAssetData & AssetData) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1113772"></a>

## IAssetReferenceFixer::GetFixerLabel

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFixer.h, строка 23 · function

```
FText IAssetReferenceFixer::GetFixerLabel(const FAssetData & AssetData) const
```

AST · строки 23–31

```
25 Объявляет — FText FixerLabel = GetFixerLabelImpl(AssetData);
26 Если (FixerLabel.IsEmpty())
28   Записывает в FixerLabel значение FText::FromName(AssetData.AssetName)
30 Возвращает FixerLabel
```

<a id="sym-1113773"></a>

## IAssetReferenceFixer::GetFixerLabelImpl

Source/Editor/UnrealEd/Classes/Editor/AssetReferenceFixer.h, строка 34 · function

```
FText IAssetReferenceFixer::GetFixerLabelImpl(const FAssetData & AssetData) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FText()
```

<a id="sym-1113774"></a>

## FCopySelectedInfo::FCopySelectedInfo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 117 · function

```
GENERATED_USTRUCT_BODY () FCopySelectedInfo::FCopySelectedInfo()
```

AST · строки 117–123

```
118 Инициализирует — : bHasSelectedActors( false ) , bAllActorsInSameLevel( true ) , LevelAllActorsAreIn( NULL ) , bHasSelectedSurfaces( false ) , LevelWithSelectedSurface( NULL )
123 Пустое тело функции.
```

<a id="sym-1113775"></a>

## FCopySelectedInfo::CanPerformQuickCopy

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 144 · function

```
bool FCopySelectedInfo::CanPerformQuickCopy() const
```

AST · строки 144–160

```
148 Объявляет — bool bCanPerformQuickCopy = false;
149 Если ( LevelAllActorsAreIn && LevelWithSelectedSurface )
151   Записывает в bCanPerformQuickCopy значение ( LevelWithSelectedSurface == LevelAllActorsAreIn )
155 Иначе
157   Записывает в bCanPerformQuickCopy значение (LevelWithSelectedSurface != NULL && !bHasSelectedActors) || (LevelAllActorsAreIn != NULL && !bHasSelectedSurfaces)
159 Возвращает bCanPerformQuickCopy
```

<a id="sym-1113776"></a>

## FCachedActorLabels::FCachedActorLabels

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 167 · prototype

```
FCachedActorLabels::FCachedActorLabels()
```

[Разбор связанной реализации](symbols-1125.md#sym-1124002)

Комментарий исходника

```
Default constructor - does not populate the array
```

<a id="sym-1113777"></a>

## FCachedActorLabels::FCachedActorLabels

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 170 · prototype

```
FCachedActorLabels::FCachedActorLabels(UWorld * World,const TSet<AActor * > & IgnoredActors=TSet<AActor * > ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124003)

Комментарий исходника

```
Constructor that populates the set of actor names
```

<a id="sym-1113778"></a>

## FCachedActorLabels::Populate

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 173 · prototype

```
void FCachedActorLabels::Populate(UWorld * World,const TSet<AActor * > & IgnoredActors=TSet<AActor * > ())
```

[Разбор связанной реализации](symbols-1125.md#sym-1124004)

Комментарий исходника

```
Populate the set of actor names
```

<a id="sym-1113779"></a>

## FCachedActorLabels::Add

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 176 · function

```
void FCachedActorLabels::Add(const FString & InLabel)
```

Передаёт управление ActorLabels.Add с аргументами InLabel. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает ActorLabels.Add(InLabel)
```

<a id="sym-1113780"></a>

## FCachedActorLabels::Remove

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 182 · function

```
void FCachedActorLabels::Remove(const FString & InLabel)
```

Передаёт управление ActorLabels.Remove с аргументами InLabel. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает ActorLabels.Remove(InLabel)
```

<a id="sym-1113781"></a>

## FCachedActorLabels::Contains

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 188 · function

```
bool FCachedActorLabels::Contains(const FString & InLabel) const
```

Возвращает результат ActorLabels.Contains с аргументами InLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает ActorLabels.Contains(InLabel)
```

<a id="sym-1113782"></a>

## FPreviewPlatformInfo::FPreviewPlatformInfo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 216 · function

```
FPreviewPlatformInfo::FPreviewPlatformInfo()
```

AST · строки 216–226

```
217 Инициализирует — : PreviewFeatureLevel(ERHIFeatureLevel::Num) , ShaderPlatform(EShaderPlatform::SP_NumPlatforms) , PreviewPlatformName(NAME_None) , PreviewShaderFormatName(NAME_None) , bPreviewShaderPlatformActive(false) , PreviewShaderPlatformName(NAME_None) , PreviewShaderPlatformFriendlyName() , ConstrainedAspectRatio(0.0f) , SafeZones(FVector4f(0))
226 Пустое тело функции.
```

<a id="sym-1113783"></a>

## FPreviewPlatformInfo::FPreviewPlatformInfo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 228 · function

```
FPreviewPlatformInfo::FPreviewPlatformInfo(ERHIFeatureLevel::Type InFeatureLevel,EShaderPlatform InShaderPlatform=EShaderPlatform::SP_NumPlatforms,FName InPreviewPlatformName=NAME_None,FName InPreviewShaderFormatName=NAME_None,FName InDeviceProfileName=NAME_None,bool InbPreviewShaderPlatformActive=false,FName InShaderPlatformName=NAME_None,FText InPreviewShaderPlatformFriendlyName=FText (),float InConstrainedAspectRatio=0.0f,FVector4f InSafeZones=FVector4f::Zero ())
```

AST · строки 228–251

```
239 Инициализирует — : PreviewFeatureLevel(InFeatureLevel) , ShaderPlatform(InShaderPlatform) , PreviewPlatformName(InPreviewPlatformName) , PreviewShaderFormatName(InPreviewShaderFormatName) , DeviceProfileName(InDeviceProfileName) , bPreviewShaderPlatformActive(InbPreviewShaderPlatformActive) , PreviewShaderPlatformName(InShaderPlatformName) , PreviewShaderPlatformFriendlyName(InPreviewShaderPlatformFriendlyName) , ConstrainedAspectRatio(InConstrainedAspectRatio) , SafeZones(InSafeZones)
250 Вызывает InternalSetFriendlyName()
```

<a id="sym-1113784"></a>

## FPreviewPlatformInfo::Matches

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 275 · function

```
bool FPreviewPlatformInfo::Matches(const FPreviewPlatformInfo & Other) const
```

AST · строки 275–278

```
277 Возвращает PreviewFeatureLevel == Other.PreviewFeatureLevel && ShaderPlatform == Other.ShaderPlatform && PreviewPlatformName == Other.PreviewPlatformName && PreviewShaderFormatName == Other.PreviewShaderFormatName && DeviceProfileName == Other.DeviceProfileName && PreviewShaderPlatformName == Other.PreviewShaderPlatformName
```

<a id="sym-1113785"></a>

## FPreviewPlatformInfo::GetEffectivePreviewPlatformName

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 281 · function

```
FName FPreviewPlatformInfo::GetEffectivePreviewPlatformName() const
```

Выбирает возвращаемое выражение по условию bPreviewShaderPlatformActive. При истинном условии вычисляется PreviewPlatformName, при ложном — NAME_None.

AST · строки 281–284

```
283 Возвращает bPreviewShaderPlatformActive ? PreviewPlatformName : NAME_None
```

<a id="sym-1113786"></a>

## FPreviewPlatformInfo::GetConstrainedAspectRatio

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 287 · function

```
float FPreviewPlatformInfo::GetConstrainedAspectRatio()
```

AST · строки 287–290

```
289 Возвращает ConstrainedAspectRatio
```

<a id="sym-1113787"></a>

## FPreviewPlatformInfo::GetSafeZones

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 293 · function

```
FVector4f FPreviewPlatformInfo::GetSafeZones()
```

AST · строки 293–296

```
295 Возвращает SafeZones
```

<a id="sym-1113788"></a>

## FPreviewPlatformInfo::GetEffectivePreviewFeatureLevel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 299 · prototype

```
ERHIFeatureLevel::Type FPreviewPlatformInfo::GetEffectivePreviewFeatureLevel() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125108)

Комментарий исходника

```
returns the preview feature level if active, or GMaxRHIFeatureLevel otherwise
```

<a id="sym-1113789"></a>

## FPreviewPlatformInfo::GetFriendlyName

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 302 · function

```
FText FPreviewPlatformInfo::GetFriendlyName() const
```

AST · строки 302–302

```
302 Возвращает PreviewShaderPlatformFriendlyName
```

<a id="sym-1113790"></a>

## FPreviewPlatformInfo::GetShaderPlatform

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 305 · prototype

```
EShaderPlatform FPreviewPlatformInfo::GetShaderPlatform() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125109)

Комментарий исходника

```
Returns the Shader Platform of the Preview
```

<a id="sym-1113791"></a>

## FPreviewPlatformInfo::InternalSetFriendlyName

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 316 · prototype

```
void FPreviewPlatformInfo::InternalSetFriendlyName()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125110)

<a id="sym-1113792"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 325 · prototype

```
ENUM_CLASS_FLAGS(EAssetReferenceFilterProperties)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1113793"></a>

## FAssetReferenceFilterReferencerInfo::FAssetReferenceFilterReferencerInfo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 332 · function

```
FAssetReferenceFilterReferencerInfo::FAssetReferenceFilterReferencerInfo()
```

AST · строки 332–332

```
332 Инициализирует — : Properties(EAssetReferenceFilterProperties::None)
332 Пустое тело функции.
```

<a id="sym-1113794"></a>

## FAssetReferenceFilterReferencerInfo::FAssetReferenceFilterReferencerInfo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 333 · function

```
FAssetReferenceFilterReferencerInfo::FAssetReferenceFilterReferencerInfo(const FAssetData & InData)
```

AST · строки 333–333

```
333 Инициализирует — : Data(InData), Properties(EAssetReferenceFilterProperties::None)
333 Пустое тело функции.
```

<a id="sym-1113795"></a>

## FAssetReferenceFilterReferencerInfo::FAssetReferenceFilterReferencerInfo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 334 · function

```
FAssetReferenceFilterReferencerInfo::FAssetReferenceFilterReferencerInfo(const FAssetData & InData,EAssetReferenceFilterProperties InProperties)
```

AST · строки 334–334

```
334 Инициализирует — : Data(InData), Properties(InProperties)
334 Пустое тело функции.
```

<a id="sym-1113796"></a>

## FAssetReferenceFilterReferencerInfo::operator ==

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 335 · function

```
bool FAssetReferenceFilterReferencerInfo::operator ==(const FAssetReferenceFilterReferencerInfo & Other) const
```

AST · строки 335–338

```
337 Возвращает Data == Other.Data && Properties == Other.Properties
```

<a id="sym-1113797"></a>

## FAssetReferenceFilterReferencerInfo::operator !=

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 340 · function

```
bool FAssetReferenceFilterReferencerInfo::operator !=(const FAssetReferenceFilterReferencerInfo & Other) const
```

AST · строки 340–343

```
342 Возвращает !(*this == Other)
```

<a id="sym-1113798"></a>

## ENUM_CLASS_FLAGS

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 353 · prototype

```
ENUM_CLASS_FLAGS(EAssetReferenceFilterRole)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1113799"></a>

## FAssetReferenceFilterContext::AddReferencingAsset

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 358 · prototype

```
void FAssetReferenceFilterContext::AddReferencingAsset(const UObject * InReferencingAsset,FAssetData::ECreationFlags InCreationFlags=FAssetData::ECreationFlags::None,EAssetReferenceFilterProperties InProperties=EAssetReferenceFilterProperties::None)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125111)

<a id="sym-1113800"></a>

## FAssetReferenceFilterContext::AddReferencingAsset

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 359 · prototype

```
void FAssetReferenceFilterContext::AddReferencingAsset(const FAssetData & InReferencingAsset,EAssetReferenceFilterProperties InProperties=EAssetReferenceFilterProperties::None)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125112)

<a id="sym-1113801"></a>

## FAssetReferenceFilterContext::AddReferencingAssets

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 360 · prototype

```
void FAssetReferenceFilterContext::AddReferencingAssets(TConstArrayView<UObject * > InReferencingAssets,FAssetData::ECreationFlags InCreationFlags=FAssetData::ECreationFlags::None,EAssetReferenceFilterProperties InProperties=EAssetReferenceFilterProperties::None)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125113)

<a id="sym-1113802"></a>

## FAssetReferenceFilterContext::AddReferencingAssets

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 361 · prototype

```
void FAssetReferenceFilterContext::AddReferencingAssets(const TArray<FAssetData> & InReferencingAssets,EAssetReferenceFilterProperties InProperties=EAssetReferenceFilterProperties::None)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125114)

<a id="sym-1113803"></a>

## FAssetReferenceFilterContext::AddReferencingAssetsFromPropertyHandle

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 362 · prototype

```
void FAssetReferenceFilterContext::AddReferencingAssetsFromPropertyHandle(const TSharedPtr<class IPropertyHandle> & PropertyHandle,FAssetData::ECreationFlags InCreationFlags=FAssetData::ECreationFlags::None)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125115)

<a id="sym-1113804"></a>

## FAssetReferenceFilterContext::GetReferencingAssets

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 364 · function

```
const TArray<FAssetReferenceFilterReferencerInfo> & FAssetReferenceFilterContext::GetReferencingAssets() const
```

Границы Ctags · строки 364–364

```
364 Возвращает ReferencingAssetInfo
```

<a id="sym-1113805"></a>

## FAssetReferenceFilterContext::AddRole

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 369 · function

```
void FAssetReferenceFilterContext::AddRole(const EAssetReferenceFilterRole InRole)
```

Передаёт управление EnumAddFlags с аргументами Role, InRole. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает EnumAddFlags(Role, InRole)
```

<a id="sym-1113806"></a>

## FAssetReferenceFilterContext::RemoveRole

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 374 · function

```
void FAssetReferenceFilterContext::RemoveRole(const EAssetReferenceFilterRole InRole)
```

Передаёт управление EnumRemoveFlags с аргументами Role, InRole. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает EnumRemoveFlags(Role, InRole)
```

<a id="sym-1113807"></a>

## FAssetReferenceFilterContext::HasRole

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 379 · function

```
bool FAssetReferenceFilterContext::HasRole(const EAssetReferenceFilterRole InRole) const
```

Возвращает результат EnumHasAnyFlags с аргументами Role, InRole. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает EnumHasAnyFlags(Role, InRole)
```

<a id="sym-1113808"></a>

## FAssetReferenceFilterContext::GetRole

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 384 · function

```
EAssetReferenceFilterRole FAssetReferenceFilterContext::GetRole() const
```

AST · строки 384–387

```
386 Возвращает Role
```

<a id="sym-1113809"></a>

## UEditorEngine::UEditorEngine

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 406 · prototype

```
UEditorEngine::UEditorEngine(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125116)

<a id="sym-1113810"></a>

## UEditorEngine::GetSelectedMovementLockedItemsQuery

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 652 · prototype

```
UE::Editor::DataStorage::QueryHandle UEditorEngine::GetSelectedMovementLockedItemsQuery() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125216)

Комментарий исходника

```
Reads FTypedElementWorldColumn for items that have FTypedElementSelectionColumn and FTypedElementLockTransformTag
```

<a id="sym-1113811"></a>

## UEditorEngine::GetSelectedItemsQuery

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 655 · prototype

```
UE::Editor::DataStorage::QueryHandle UEditorEngine::GetSelectedItemsQuery() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125217)

Комментарий исходника

```
Reads FTypedElementWorldColumn column for items that have FTypedElementSelectionColumn
```

<a id="sym-1113812"></a>

## UEditorEngine::UnregisterTEDSQueries

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 657 · prototype

```
void UEditorEngine::UnregisterTEDSQueries()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125218)

<a id="sym-1113813"></a>

## UEditorEngine::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 675 · prototype

```
UEditorEngine::DECLARE_MULTICAST_DELEGATE_OneParam(FPreviewFeatureLevelChanged,ERHIFeatureLevel::Type)
```

Явное объявление · строки 675–675

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreviewFeatureLevelChanged,ERHIFeatureLevel::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1113814"></a>

## UEditorEngine::DECLARE_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 682 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UEditorEngine::DECLARE_MULTICAST_DELEGATE(FPreviewPlatformChanged)
```

Явное объявление · строки 682–682

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreviewPlatformChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1113815"></a>

## UEditorEngine::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 688 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UEditorEngine::DECLARE_MULTICAST_DELEGATE_OneParam(FPreviewShaderPlatformChanged,EShaderPlatform)
```

Явное объявление · строки 688–688

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreviewShaderPlatformChanged,EShaderPlatform). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1113816"></a>

## UEditorEngine::DECLARE_DELEGATE_RetVal

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 692 · prototype

```
UEditorEngine::DECLARE_DELEGATE_RetVal(bool,FShouldDisableCPUThrottling)
```

Явное объявление · строки 692–692

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldDisableCPUThrottling). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1113817"></a>

## UEditorEngine::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 696 · prototype

```
UEditorEngine::DECLARE_MULTICAST_DELEGATE_TwoParams(FPostBugItGoCalled,const FVector & Loc,const FRotator & Rot)
```

Явное объявление · строки 696–696

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostBugItGoCalled,const FVector & Loc,const FRotator & Rot). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1113818"></a>

## UEditorEngine::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 699 · prototype

```
UEditorEngine::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSoundBasePreview,TObjectPtr<USoundBase>)
```

Явное объявление · строки 699–699

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSoundBasePreview,TObjectPtr<USoundBase>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1113819"></a>

## UEditorEngine::GetAllViewportClients

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 718 · function

```
const TArray<class FEditorViewportClient * > & UEditorEngine::GetAllViewportClients()
```

Границы Ctags · строки 718–718

```
718 Возвращает AllViewportClients
```

<a id="sym-1113820"></a>

## UEditorEngine::GetAllViewportClients

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 719 · function

```
const TArray<class FEditorViewportClient * > & UEditorEngine::GetAllViewportClients() const
```

Границы Ctags · строки 719–719

```
719 Возвращает AllViewportClients
```

<a id="sym-1113821"></a>

## UEditorEngine::DECLARE_EVENT

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 722 · prototype

```
UEditorEngine::DECLARE_EVENT(UEditorEngine,FViewportClientListChangedEvent)
```

Явное объявление · строки 722–722

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FViewportClientListChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1113822"></a>

## UEditorEngine::OnViewportClientListChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 723 · function

```
FViewportClientListChangedEvent & UEditorEngine::OnViewportClientListChanged()
```

Границы Ctags · строки 723–723

```
723 Возвращает ViewportClientListChangedEvent
```

<a id="sym-1113823"></a>

## UEditorEngine::AddViewportClients

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 729 · prototype

```
int32 UEditorEngine::AddViewportClients(FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125162)

Комментарий исходника

```
Add a viewport client.
@return Index to the new item
```

<a id="sym-1113824"></a>

## UEditorEngine::RemoveViewportClients

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 732 · prototype

```
void UEditorEngine::RemoveViewportClients(FEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125163)

Комментарий исходника

```
Remove a viewport client
```

<a id="sym-1113825"></a>

## UEditorEngine::GetLevelViewportClients

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 735 · function

```
const TArray<class FLevelEditorViewportClient * > & UEditorEngine::GetLevelViewportClients()
```

Границы Ctags · строки 735–735

```
735 Возвращает LevelViewportClients
```

<a id="sym-1113826"></a>

## UEditorEngine::GetLevelViewportClients

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 736 · function

```
const TArray<class FLevelEditorViewportClient * > & UEditorEngine::GetLevelViewportClients() const
```

Границы Ctags · строки 736–736

```
736 Возвращает LevelViewportClients
```

<a id="sym-1113827"></a>

## UEditorEngine::AddLevelViewportClients

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 742 · prototype

```
int32 UEditorEngine::AddLevelViewportClients(FLevelEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125164)

Комментарий исходника

```
Add a viewport client.
@return Index to the new item
```

<a id="sym-1113828"></a>

## UEditorEngine::RemoveLevelViewportClients

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 745 · prototype

```
void UEditorEngine::RemoveLevelViewportClients(FLevelEditorViewportClient * ViewportClient)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125165)

Комментарий исходника

```
Remove a level editor viewport client
```

<a id="sym-1113829"></a>

## UEditorEngine::OnLevelViewportClientListChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 748 · function

```
FViewportClientListChangedEvent & UEditorEngine::OnLevelViewportClientListChanged()
```

Границы Ctags · строки 748–748

```
748 Возвращает LevelViewportClientListChangedEvent
```

<a id="sym-1113830"></a>

## UEditorEngine::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 754 · prototype

```
UEditorEngine::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FBlueprintPreCompileEvent,UBlueprint *)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Called prior to a Blueprint compile
```

<a id="sym-1113831"></a>

## UEditorEngine::OnBlueprintPreCompile

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 755 · function

```
FBlueprintPreCompileEvent & UEditorEngine::OnBlueprintPreCompile()
```

Границы Ctags · строки 755–755

```
755 Возвращает BlueprintPreCompileEvent
```

<a id="sym-1113832"></a>

## UEditorEngine::BroadcastBlueprintPreCompile

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 758 · function

```
void UEditorEngine::BroadcastBlueprintPreCompile(UBlueprint * BlueprintToCompile)
```

Передаёт управление BlueprintPreCompileEvent.Broadcast с аргументами BlueprintToCompile. Сам вызов записан как отдельная инструкция.

AST · строки 758–758

```
758 Вызывает BlueprintPreCompileEvent.Broadcast(BlueprintToCompile)
```

<a id="sym-1113833"></a>

## UEditorEngine::DECLARE_TS_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 761 · prototype

```
UEditorEngine::DECLARE_TS_MULTICAST_DELEGATE(FBlueprintCompiledEvent)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Called when a Blueprint compile is completed.
```

<a id="sym-1113834"></a>

## UEditorEngine::OnBlueprintCompiled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 762 · function

```
FBlueprintCompiledEvent & UEditorEngine::OnBlueprintCompiled()
```

Границы Ctags · строки 762–762

```
762 Возвращает BlueprintCompiledEvent
```

<a id="sym-1113835"></a>

## UEditorEngine::BroadcastBlueprintCompiled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 765 · function

```
void UEditorEngine::BroadcastBlueprintCompiled()
```

Передаёт управление BlueprintCompiledEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 765–765

```
765 Вызывает BlueprintCompiledEvent.Broadcast()
```

<a id="sym-1113836"></a>

## UEditorEngine::DECLARE_TS_MULTICAST_DELEGATE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 768 · prototype

```
UEditorEngine::DECLARE_TS_MULTICAST_DELEGATE(FBlueprintReinstanced)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Called by the blueprint compiler after a blueprint has been compiled and all instances replaced, but prior to garbage collection.
```

<a id="sym-1113837"></a>

## UEditorEngine::OnBlueprintReinstanced

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 769 · function

```
FBlueprintReinstanced & UEditorEngine::OnBlueprintReinstanced()
```

Границы Ctags · строки 769–769

```
769 Возвращает BlueprintReinstanced
```

<a id="sym-1113838"></a>

## UEditorEngine::BroadcastBlueprintReinstanced

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 772 · function

```
void UEditorEngine::BroadcastBlueprintReinstanced()
```

Передаёт управление BlueprintReinstanced.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 772–772

```
772 Вызывает BlueprintReinstanced.Broadcast()
```

<a id="sym-1113839"></a>

## UEditorEngine::DECLARE_EVENT

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 775 · prototype

```
UEditorEngine::DECLARE_EVENT(UEditorEngine,FClassPackageLoadedOrUnloadedEvent)
```

Явное объявление · строки 775–775

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FClassPackageLoadedOrUnloadedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1113840"></a>

## UEditorEngine::OnClassPackageLoadedOrUnloaded

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 776 · function

```
FClassPackageLoadedOrUnloadedEvent & UEditorEngine::OnClassPackageLoadedOrUnloaded()
```

Границы Ctags · строки 776–776

```
776 Возвращает ClassPackageLoadedOrUnloadedEvent
```

<a id="sym-1113841"></a>

## UEditorEngine::BroadcastClassPackageLoadedOrUnloaded

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 779 · function

```
void UEditorEngine::BroadcastClassPackageLoadedOrUnloaded()
```

Передаёт управление ClassPackageLoadedOrUnloadedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 779–779

```
779 Вызывает ClassPackageLoadedOrUnloadedEvent.Broadcast()
```

<a id="sym-1113842"></a>

## UEditorEngine::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 782 · prototype

```
UEditorEngine::DECLARE_EVENT_OneParam(UEditorEngine,FOnBeginTransformObject,UObject &)
```

Явное объявление · строки 782–782

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FOnBeginTransformObject,UObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1113843"></a>

## UEditorEngine::OnBeginObjectMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 783 · function

```
FOnBeginTransformObject & UEditorEngine::OnBeginObjectMovement()
```

Границы Ctags · строки 783–783

```
783 Возвращает OnBeginObjectTransformEvent
```

<a id="sym-1113844"></a>

## UEditorEngine::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 786 · prototype

```
UEditorEngine::DECLARE_EVENT_OneParam(UEditorEngine,FOnEndTransformObject,UObject &)
```

Явное объявление · строки 786–786

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FOnEndTransformObject,UObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1113845"></a>

## UEditorEngine::OnEndObjectMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 787 · function

```
FOnEndTransformObject & UEditorEngine::OnEndObjectMovement()
```

Границы Ctags · строки 787–787

```
787 Возвращает OnEndObjectTransformEvent
```

<a id="sym-1113846"></a>

## UEditorEngine::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 790 · prototype

```
UEditorEngine::DECLARE_EVENT_OneParam(UEditorEngine,FOnActorsMoved,TArray<AActor * > &)
```

Явное объявление · строки 790–790

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FOnActorsMoved,TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1113847"></a>

## UEditorEngine::OnActorsMoved

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 791 · function

```
FOnActorsMoved & UEditorEngine::OnActorsMoved()
```

Границы Ctags · строки 791–791

```
791 Возвращает OnActorsMovedEvent
```

<a id="sym-1113848"></a>

## UEditorEngine::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 794 · prototype

```
UEditorEngine::DECLARE_EVENT_OneParam(UEditorEngine,FOnBeginTransformCamera,UObject &)
```

Явное объявление · строки 794–794

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FOnBeginTransformCamera,UObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1113849"></a>

## UEditorEngine::OnBeginCameraMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 795 · function

```
FOnBeginTransformCamera & UEditorEngine::OnBeginCameraMovement()
```

Границы Ctags · строки 795–795

```
795 Возвращает OnBeginCameraTransformEvent
```

<a id="sym-1113850"></a>

## UEditorEngine::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 798 · prototype

```
UEditorEngine::DECLARE_EVENT_OneParam(UEditorEngine,FOnEndTransformCamera,UObject &)
```

Явное объявление · строки 798–798

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FOnEndTransformCamera,UObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1113851"></a>

## UEditorEngine::OnEndCameraMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 799 · function

```
FOnEndTransformCamera & UEditorEngine::OnEndCameraMovement()
```

Границы Ctags · строки 799–799

```
799 Возвращает OnEndCameraTransformEvent
```

<a id="sym-1113852"></a>

## UEditorEngine::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 802 · prototype

```
UEditorEngine::DECLARE_EVENT_TwoParams(UEngine,FHLODActorMovedEvent,const AActor *,const AActor *)
```

Явное объявление · строки 802–802

```
Объявляет событие. Аргументы объявления — (UEngine,FHLODActorMovedEvent,const AActor *,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1113853"></a>

## UEditorEngine::OnHLODActorMoved

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 803 · function

```
FHLODActorMovedEvent & UEditorEngine::OnHLODActorMoved()
```

Границы Ctags · строки 803–803

```
803 Возвращает HLODActorMovedEvent
```

<a id="sym-1113854"></a>

## UEditorEngine::BroadcastHLODActorMoved

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 806 · function

```
void UEditorEngine::BroadcastHLODActorMoved(const AActor * InActor,const AActor * ParentActor)
```

Передаёт управление HLODActorMovedEvent.Broadcast с аргументами InActor, ParentActor. Сам вызов записан как отдельная инструкция.

AST · строки 806–806

```
806 Вызывает HLODActorMovedEvent.Broadcast(InActor, ParentActor)
```

<a id="sym-1113855"></a>

## UEditorEngine::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 809 · prototype

```
UEditorEngine::DECLARE_EVENT_OneParam(UEngine,FHLODMeshBuildEvent,const class ALODActor *)
```

Явное объявление · строки 809–809

```
Объявляет событие. Аргументы объявления — (UEngine,FHLODMeshBuildEvent,const class ALODActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1113856"></a>

## UEditorEngine::OnHLODMeshBuild

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 810 · function

```
FHLODMeshBuildEvent & UEditorEngine::OnHLODMeshBuild()
```

Границы Ctags · строки 810–810

```
810 Возвращает HLODMeshBuildEvent
```

<a id="sym-1113857"></a>

## UEditorEngine::BroadcastHLODMeshBuild

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 813 · function

```
void UEditorEngine::BroadcastHLODMeshBuild(const class ALODActor * InActor)
```

Передаёт управление HLODMeshBuildEvent.Broadcast с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 813–813

```
813 Вызывает HLODMeshBuildEvent.Broadcast(InActor)
```

<a id="sym-1113858"></a>

## UEditorEngine::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 816 · prototype

```
UEditorEngine::DECLARE_EVENT_TwoParams(UEngine,FHLODActorAddedEvent,const AActor *,const AActor *)
```

Явное объявление · строки 816–816

```
Объявляет событие. Аргументы объявления — (UEngine,FHLODActorAddedEvent,const AActor *,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1113859"></a>

## UEditorEngine::OnHLODActorAdded

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 817 · function

```
FHLODActorAddedEvent & UEditorEngine::OnHLODActorAdded()
```

Границы Ctags · строки 817–817

```
817 Возвращает HLODActorAddedEvent
```

<a id="sym-1113860"></a>

## UEditorEngine::BroadcastHLODActorAdded

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 820 · function

```
void UEditorEngine::BroadcastHLODActorAdded(const AActor * InActor,const AActor * ParentActor)
```

Передаёт управление HLODActorAddedEvent.Broadcast с аргументами InActor, ParentActor. Сам вызов записан как отдельная инструкция.

AST · строки 820–820

```
820 Вызывает HLODActorAddedEvent.Broadcast(InActor, ParentActor)
```

<a id="sym-1113861"></a>

## UEditorEngine::DECLARE_EVENT

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 823 · prototype

```
UEditorEngine::DECLARE_EVENT(UEngine,FHLODTransitionScreenSizeChangedEvent)
```

Явное объявление · строки 823–823

```
Объявляет событие. Аргументы объявления — (UEngine,FHLODTransitionScreenSizeChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1113862"></a>

## UEditorEngine::OnHLODTransitionScreenSizeChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 824 · function

```
FHLODTransitionScreenSizeChangedEvent & UEditorEngine::OnHLODTransitionScreenSizeChanged()
```

Границы Ctags · строки 824–824

```
824 Возвращает HLODTransitionScreenSizeChangedEvent
```

<a id="sym-1113863"></a>

## UEditorEngine::BroadcastHLODTransitionScreenSizeChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 827 · function

```
void UEditorEngine::BroadcastHLODTransitionScreenSizeChanged()
```

Передаёт управление HLODTransitionScreenSizeChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 827–827

```
827 Вызывает HLODTransitionScreenSizeChangedEvent.Broadcast()
```

<a id="sym-1113864"></a>

## UEditorEngine::DECLARE_EVENT

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 830 · prototype

```
UEditorEngine::DECLARE_EVENT(UEngine,FHLODLevelsArrayChangedEvent)
```

Явное объявление · строки 830–830

```
Объявляет событие. Аргументы объявления — (UEngine,FHLODLevelsArrayChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1113865"></a>

## UEditorEngine::OnHLODLevelsArrayChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 831 · function

```
FHLODLevelsArrayChangedEvent & UEditorEngine::OnHLODLevelsArrayChanged()
```

Границы Ctags · строки 831–831

```
831 Возвращает HLODLevelsArrayChangedEvent
```

<a id="sym-1113866"></a>

## UEditorEngine::BroadcastHLODLevelsArrayChanged

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 834 · function

```
void UEditorEngine::BroadcastHLODLevelsArrayChanged()
```

Передаёт управление HLODLevelsArrayChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 834–834

```
834 Вызывает HLODLevelsArrayChangedEvent.Broadcast()
```

<a id="sym-1113867"></a>

## UEditorEngine::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 836 · prototype

```
UEditorEngine::DECLARE_EVENT_TwoParams(UEngine,FHLODActorRemovedFromClusterEvent,const AActor *,const AActor *)
```

Явное объявление · строки 836–836

```
Объявляет событие. Аргументы объявления — (UEngine,FHLODActorRemovedFromClusterEvent,const AActor *,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1113868"></a>

## UEditorEngine::OnHLODActorRemovedFromCluster

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 837 · function

```
FHLODActorRemovedFromClusterEvent & UEditorEngine::OnHLODActorRemovedFromCluster()
```

Границы Ctags · строки 837–837

```
837 Возвращает HLODActorRemovedFromClusterEvent
```

<a id="sym-1113869"></a>

## UEditorEngine::BroadcastHLODActorRemovedFromCluster

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 840 · function

```
void UEditorEngine::BroadcastHLODActorRemovedFromCluster(const AActor * InActor,const AActor * ParentActor)
```

Передаёт управление HLODActorRemovedFromClusterEvent.Broadcast с аргументами InActor, ParentActor. Сам вызов записан как отдельная инструкция.

AST · строки 840–840

```
840 Вызывает HLODActorRemovedFromClusterEvent.Broadcast(InActor, ParentActor)
```

<a id="sym-1113870"></a>

## UEditorEngine::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 843 · prototype

```
UEditorEngine::DECLARE_EVENT_OneParam(UEditorEngine,FExecParticleInvoked,const TCHAR *)
```

Явное объявление · строки 843–843

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FExecParticleInvoked,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1113871"></a>

## UEditorEngine::OnExecParticleInvoked

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 844 · function

```
FExecParticleInvoked & UEditorEngine::OnExecParticleInvoked()
```

Границы Ctags · строки 844–844

```
844 Возвращает ExecParticleInvokedEvent
```

<a id="sym-1113872"></a>

## UEditorEngine::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 847 · prototype

```
UEditorEngine::DECLARE_EVENT_OneParam(UEditorEngine,FSelectUnloadedActorsEvent,const TArray<FGuid> &)
```

Явное объявление · строки 847–847

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FSelectUnloadedActorsEvent,const TArray<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1113873"></a>

## UEditorEngine::OnSelectUnloadedActorsEvent

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 848 · function

```
FSelectUnloadedActorsEvent & UEditorEngine::OnSelectUnloadedActorsEvent()
```

Границы Ctags · строки 848–848

```
848 Возвращает SelectUnloadedActorsEvent
```

<a id="sym-1113874"></a>

## UEditorEngine::BroadcastSelectUnloadedActors

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 850 · function

```
void UEditorEngine::BroadcastSelectUnloadedActors(const TArray<FGuid> & ActorGuids) const
```

Передаёт управление SelectUnloadedActorsEvent.Broadcast с аргументами ActorGuids. Сам вызов записан как отдельная инструкция.

AST · строки 850–850

```
850 Вызывает SelectUnloadedActorsEvent.Broadcast(ActorGuids)
```

<a id="sym-1113875"></a>

## UEditorEngine::BroadcastBeginObjectMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 857 · function

```
void UEditorEngine::BroadcastBeginObjectMovement(UObject & Object) const
```

Передаёт управление OnBeginObjectTransformEvent.Broadcast с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 857–857

```
857 Вызывает OnBeginObjectTransformEvent.Broadcast(Object)
```

<a id="sym-1113876"></a>

## UEditorEngine::BroadcastEndObjectMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 864 · function

```
void UEditorEngine::BroadcastEndObjectMovement(UObject & Object) const
```

Передаёт управление OnEndObjectTransformEvent.Broadcast с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 864–864

```
864 Вызывает OnEndObjectTransformEvent.Broadcast(Object)
```

<a id="sym-1113877"></a>

## UEditorEngine::BroadcastActorsMoved

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 871 · function

```
void UEditorEngine::BroadcastActorsMoved(TArray<AActor * > & Actors) const
```

Передаёт управление OnActorsMovedEvent.Broadcast с аргументами Actors. Сам вызов записан как отдельная инструкция.

AST · строки 871–871

```
871 Вызывает OnActorsMovedEvent.Broadcast(Actors)
```

<a id="sym-1113878"></a>

## UEditorEngine::BroadcastBeginCameraMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 878 · function

```
void UEditorEngine::BroadcastBeginCameraMovement(UObject & Object) const
```

Передаёт управление OnBeginCameraTransformEvent.Broadcast с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 878–878

```
878 Вызывает OnBeginCameraTransformEvent.Broadcast(Object)
```

<a id="sym-1113879"></a>

## UEditorEngine::BroadcastEndCameraMovement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 885 · function

```
void UEditorEngine::BroadcastEndCameraMovement(UObject & Object) const
```

Передаёт управление OnEndCameraTransformEvent.Broadcast с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 885–885

```
885 Вызывает OnEndCameraTransformEvent.Broadcast(Object)
```

<a id="sym-1113880"></a>

## UEditorEngine::BroadcastObjectReimported

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 888 · prototype

```
void UEditorEngine::BroadcastObjectReimported(UObject * InObject)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125166)

Комментарий исходника

```
Broadcasts that an object has been reimported. THIS SHOULD NOT BE PUBLIC
```

<a id="sym-1113881"></a>

## UEditorEngine::LoadDefaultEditorModules

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 894 · prototype

```
void UEditorEngine::LoadDefaultEditorModules()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125167)

Комментарий исходника

```
Load the editor module that are loaded by default in the editor even when the target doesn't have an dependency on those 
Note: This is useful for the commandlets that may depend on those modules.
```

<a id="sym-1113882"></a>

## UEditorEngine::FinishDestroy

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 897 · prototype

```
void UEditorEngine::FinishDestroy()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125169)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1113883"></a>

## UEditorEngine::PostEditChangeProperty

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 898 · prototype

```
void UEditorEngine::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125182)

<a id="sym-1113884"></a>

## UEditorEngine::AddReferencedObjects

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 899 · prototype

```
void UEditorEngine::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125170)

<a id="sym-1113885"></a>

## UEditorEngine::Init

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 904 · prototype

```
void UEditorEngine::Init(IEngineLoop * InEngineLoop)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125155)

<a id="sym-1113886"></a>

## UEditorEngine::PreExit

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 905 · prototype

```
void UEditorEngine::PreExit()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125168)

<a id="sym-1113887"></a>

## UEditorEngine::GetMaxTickRate

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 906 · prototype

```
float UEditorEngine::GetMaxTickRate(float DeltaTime,bool bAllowFrameRateSmoothing=true) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125175)

<a id="sym-1113888"></a>

## UEditorEngine::Tick

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 907 · prototype

```
void UEditorEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125171)

<a id="sym-1113889"></a>

## UEditorEngine::ShouldDrawBrushWireframe

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 908 · prototype

```
bool UEditorEngine::ShouldDrawBrushWireframe(AActor * InActor)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125153)

<a id="sym-1113890"></a>

## UEditorEngine::NotifyToolsOfObjectReplacement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 909 · prototype

```
void UEditorEngine::NotifyToolsOfObjectReplacement(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125274)

<a id="sym-1113891"></a>

## UEditorEngine::ShouldThrottleCPUUsage

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 910 · prototype

```
bool UEditorEngine::ShouldThrottleCPUUsage() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125278)

<a id="sym-1113892"></a>

## UEditorEngine::GetPropertyColorationMatch

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 911 · prototype

```
bool UEditorEngine::GetPropertyColorationMatch(class UObject * Object)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125858)

<a id="sym-1113893"></a>

## UEditorEngine::WorldIsPIEInNewViewport

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 912 · prototype

```
bool UEditorEngine::WorldIsPIEInNewViewport(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131796)

<a id="sym-1113894"></a>

## UEditorEngine::FocusNextPIEWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 913 · prototype

```
void UEditorEngine::FocusNextPIEWorld(UWorld * CurrentPieWorld,bool previous=false)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131798)

<a id="sym-1113895"></a>

## UEditorEngine::ResetPIEAudioSetting

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 914 · prototype

```
void UEditorEngine::ResetPIEAudioSetting(UWorld * CurrentPieWorld)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131799)

<a id="sym-1113896"></a>

## UEditorEngine::GetNextPIEViewport

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 915 · prototype

```
class:UGameViewportClient * UEditorEngine::GetNextPIEViewport(UGameViewportClient * CurrentViewport)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131800)

<a id="sym-1113897"></a>

## UEditorEngine::CreatePIEWorldByDuplication

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 916 · prototype

```
UWorld * UEditorEngine::CreatePIEWorldByDuplication(FWorldContext & WorldContext,UWorld * InWorld,FString & PlayWorldMapName)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131793)

<a id="sym-1113898"></a>

## UEditorEngine::PostCreatePIEWorld

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 917 · prototype

```
void UEditorEngine::PostCreatePIEWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131794)

<a id="sym-1113899"></a>

## UEditorEngine::GetMapBuildCancelled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 918 · function

```
bool UEditorEngine::GetMapBuildCancelled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 918–918

```
918 Возвращает false
```

<a id="sym-1113900"></a>

## UEditorEngine::SetMapBuildCancelled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 919 · function

```
void UEditorEngine::SetMapBuildCancelled(bool InCancelled)
```

AST · строки 919–919

```
919 Пустое тело функции.
```

<a id="sym-1113901"></a>

## UEditorEngine::HandleNetworkFailure

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 920 · prototype

```
void UEditorEngine::HandleNetworkFailure(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125318)

<a id="sym-1113902"></a>

## UEditorEngine::GetDefaultWorldFeatureLevel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 921 · function

```
ERHIFeatureLevel::Type UEditorEngine::GetDefaultWorldFeatureLevel() const
```

AST · строки 921–921

```
921 Возвращает DefaultWorldFeatureLevel
```

<a id="sym-1113903"></a>

## UEditorEngine::GetPreviewPlatformName

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 922 · prototype

```
bool UEditorEngine::GetPreviewPlatformName(FName & PlatformName) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125344)

<a id="sym-1113904"></a>

## UEditorEngine::InitializeObjectReferences

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 925 · prototype

```
void UEditorEngine::InitializeObjectReferences()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125152)

<a id="sym-1113905"></a>

## UEditorEngine::ProcessToggleFreezeCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 926 · prototype

```
void UEditorEngine::ProcessToggleFreezeCommand(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125198)

<a id="sym-1113906"></a>

## UEditorEngine::ProcessToggleFreezeStreamingCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 927 · prototype

```
void UEditorEngine::ProcessToggleFreezeStreamingCommand(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125199)

<a id="sym-1113907"></a>

## UEditorEngine::HandleBrowseToDefaultMapFailure

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 928 · prototype

```
void UEditorEngine::HandleBrowseToDefaultMapFailure(FWorldContext & Context,const FString & TextURL,const FString & Error)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125305)

<a id="sym-1113908"></a>

## UEditorEngine::RemapGamepadControllerIdForPIE

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 930 · prototype

```
void UEditorEngine::RemapGamepadControllerIdForPIE(class UGameViewportClient * GameViewport,int32 & ControllerId)
```

[Разбор связанной реализации](symbols-1132.md#sym-1131801)

<a id="sym-1113909"></a>

## UEditorEngine::GetGameViewportWidget

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 931 · prototype

```
TSharedPtr<SViewport> UEditorEngine::GetGameViewportWidget() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125263)

<a id="sym-1113910"></a>

## UEditorEngine::TriggerStreamingDataRebuild

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 932 · prototype

```
void UEditorEngine::TriggerStreamingDataRebuild()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125306)

<a id="sym-1113911"></a>

## UEditorEngine::NetworkRemapPath

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 934 · prototype

```
bool UEditorEngine::NetworkRemapPath(UNetConnection * Connection,FString & Str,bool bReading=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125300)

<a id="sym-1113912"></a>

## UEditorEngine::NetworkRemapPath

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 935 · prototype

```
bool UEditorEngine::NetworkRemapPath(UPendingNetGame * PendingNetGame,FString & Str,bool bReading=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125301)

<a id="sym-1113913"></a>

## UEditorEngine::AreEditorAnalyticsEnabled

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 937 · prototype

```
bool UEditorEngine::AreEditorAnalyticsEnabled() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125813)

<a id="sym-1113914"></a>

## UEditorEngine::CreateStartupAnalyticsAttributes

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 938 · prototype

```
void UEditorEngine::CreateStartupAnalyticsAttributes(TArray<FAnalyticsEventAttribute> & StartSessionAttributes) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125814)

<a id="sym-1113915"></a>

## UEditorEngine::CheckAndHandleStaleWorldObjectReferences

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 939 · prototype

```
void UEditorEngine::CheckAndHandleStaleWorldObjectReferences(FWorldContext * InWorldContext)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125302)

<a id="sym-1113916"></a>

## UEditorEngine::UpdateIsVanillaProduct

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 942 · prototype

```
void UEditorEngine::UpdateIsVanillaProduct()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125303)

Комментарий исходника

```
Called during editor init and whenever the vanilla status might have changed, to set the flag on the base class
```

<a id="sym-1113917"></a>

## UEditorEngine::CreateVolumeFactoriesForNewClasses

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 945 · prototype

```
void UEditorEngine::CreateVolumeFactoriesForNewClasses(const TArray<UClass * > & NewClasses)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125160)

Комментарий исходника

```
Called when hotreload adds a new class to create volume factories
```

<a id="sym-1113918"></a>

## UEditorEngine::Exec_Editor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 950 · prototype

```
bool UEditorEngine::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125898)

<a id="sym-1113919"></a>

## UEditorEngine::CommandIsDeprecated

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 954 · prototype

```
bool UEditorEngine::CommandIsDeprecated(const TCHAR * CommandStr,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125901)

<a id="sym-1113920"></a>

## UEditorEngine::HandleCallbackCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 959 · prototype

```
bool UEditorEngine::HandleCallbackCommand(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125899)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1113921"></a>

## UEditorEngine::HandleTestPropsCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 960 · prototype

```
bool UEditorEngine::HandleTestPropsCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125900)

<a id="sym-1113922"></a>

## UEditorEngine::HandleMapCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 961 · prototype

```
bool UEditorEngine::HandleMapCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125902)

<a id="sym-1113923"></a>

## UEditorEngine::HandleSelectCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 962 · prototype

```
bool UEditorEngine::HandleSelectCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125903)

<a id="sym-1113924"></a>

## UEditorEngine::HandleDeleteCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 963 · prototype

```
bool UEditorEngine::HandleDeleteCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125904)

<a id="sym-1113925"></a>

## UEditorEngine::HandleLightmassDebugCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 964 · prototype

```
bool UEditorEngine::HandleLightmassDebugCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125905)

<a id="sym-1113926"></a>

## UEditorEngine::HandleLightmassStatsCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 965 · prototype

```
bool UEditorEngine::HandleLightmassStatsCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125906)

<a id="sym-1113927"></a>

## UEditorEngine::HandleSwarmDistributionCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 966 · prototype

```
bool UEditorEngine::HandleSwarmDistributionCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125907)

<a id="sym-1113928"></a>

## UEditorEngine::HandleLightmassImmediateImportCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 967 · prototype

```
bool UEditorEngine::HandleLightmassImmediateImportCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125908)

<a id="sym-1113929"></a>

## UEditorEngine::HandleLightmassImmediateProcessCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 968 · prototype

```
bool UEditorEngine::HandleLightmassImmediateProcessCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125909)

<a id="sym-1113930"></a>

## UEditorEngine::HandleLightmassSortCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 969 · prototype

```
bool UEditorEngine::HandleLightmassSortCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125910)

<a id="sym-1113931"></a>

## UEditorEngine::HandleLightmassDebugMaterialCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 970 · prototype

```
bool UEditorEngine::HandleLightmassDebugMaterialCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125911)

<a id="sym-1113932"></a>

## UEditorEngine::HandleLightmassPaddingCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 971 · prototype

```
bool UEditorEngine::HandleLightmassPaddingCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125912)

<a id="sym-1113933"></a>

## UEditorEngine::HandleLightmassDebugPaddingCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 972 · prototype

```
bool UEditorEngine::HandleLightmassDebugPaddingCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125913)

<a id="sym-1113934"></a>

## UEditorEngine::HandleLightmassProfileCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 973 · prototype

```
bool UEditorEngine::HandleLightmassProfileCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125914)

<a id="sym-1113935"></a>

## UEditorEngine::HandleSelectNameCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 974 · prototype

```
bool UEditorEngine::HandleSelectNameCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125915)

<a id="sym-1113936"></a>

## UEditorEngine::HandleDumpPublicCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 975 · prototype

```
bool UEditorEngine::HandleDumpPublicCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125916)

<a id="sym-1113937"></a>

## UEditorEngine::HandleJumpToCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 976 · prototype

```
bool UEditorEngine::HandleJumpToCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125917)

<a id="sym-1113938"></a>

## UEditorEngine::HandleBugItGoCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 977 · prototype

```
bool UEditorEngine::HandleBugItGoCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125919)

<a id="sym-1113939"></a>

## UEditorEngine::HandleBugItCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 978 · prototype

```
bool UEditorEngine::HandleBugItCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125918)

<a id="sym-1113940"></a>

## UEditorEngine::HandleTagSoundsCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 979 · prototype

```
bool UEditorEngine::HandleTagSoundsCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125920)

<a id="sym-1113941"></a>

## UEditorEngine::HandlecheckSoundsCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 980 · prototype

```
bool UEditorEngine::HandlecheckSoundsCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125921)

<a id="sym-1113942"></a>

## UEditorEngine::HandleFixupBadAnimNotifiersCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 981 · prototype

```
bool UEditorEngine::HandleFixupBadAnimNotifiersCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125923)

<a id="sym-1113943"></a>

## UEditorEngine::HandleSetDetailModeCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 982 · prototype

```
bool UEditorEngine::HandleSetDetailModeCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125924)

<a id="sym-1113944"></a>

## UEditorEngine::HandleSetDetailModeViewCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 983 · prototype

```
bool UEditorEngine::HandleSetDetailModeViewCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125925)

<a id="sym-1113945"></a>

## UEditorEngine::HandleCleanBSPMaterialCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 984 · prototype

```
bool UEditorEngine::HandleCleanBSPMaterialCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125926)

<a id="sym-1113946"></a>

## UEditorEngine::HandleAutoMergeStaticMeshCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 985 · prototype

```
bool UEditorEngine::HandleAutoMergeStaticMeshCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125927)

<a id="sym-1113947"></a>

## UEditorEngine::HandleAddSelectedCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 986 · prototype

```
bool UEditorEngine::HandleAddSelectedCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125928)

<a id="sym-1113948"></a>

## UEditorEngine::HandleToggleSocketGModeCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 987 · prototype

```
bool UEditorEngine::HandleToggleSocketGModeCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125929)

<a id="sym-1113949"></a>

## UEditorEngine::HandleListMapPackageDependenciesCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 988 · prototype

```
bool UEditorEngine::HandleListMapPackageDependenciesCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125930)

<a id="sym-1113950"></a>

## UEditorEngine::HandleRebuildVolumesCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 989 · prototype

```
bool UEditorEngine::HandleRebuildVolumesCommand(const TCHAR * Str,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125931)

<a id="sym-1113951"></a>

## UEditorEngine::HandleRemoveArchtypeFlagCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 990 · prototype

```
bool UEditorEngine::HandleRemoveArchtypeFlagCommand(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125932)

<a id="sym-1113952"></a>

## UEditorEngine::HandleStartMovieCaptureCommand

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 991 · prototype

```
bool UEditorEngine::HandleStartMovieCaptureCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125933)

<a id="sym-1113953"></a>

## UEditorEngine::HandleBuildMaterialTextureStreamingData

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 992 · prototype

```
bool UEditorEngine::HandleBuildMaterialTextureStreamingData(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125934)

<a id="sym-1113954"></a>

## UEditorEngine::InitEditor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 997 · prototype

```
void UEditorEngine::InitEditor(IEngineLoop * InEngineLoop)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125142)

Комментарий исходника

```
Initializes the Editor.
```

<a id="sym-1113955"></a>

## UEditorEngine::InitBuilderBrush

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1004 · prototype

```
void UEditorEngine::InitBuilderBrush(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125161)

Комментарий исходника

```
Constructs a default cube builder brush, this function MUST be called at the AFTER UEditorEngine::Init in order to guarantee builder brush and other required subsystems exist.

@param		InWorld			World in which to create the builder brush.
```

<a id="sym-1113956"></a>

## UEditorEngine::IsRealTimeAudioMuted

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1007 · prototype

```
bool UEditorEngine::IsRealTimeAudioMuted() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125176)

Комментарий исходника

```
Access user setting for audio mute.
```

<a id="sym-1113957"></a>

## UEditorEngine::MuteRealTimeAudio

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1010 · prototype

```
void UEditorEngine::MuteRealTimeAudio(bool bMute)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125177)

Комментарий исходника

```
Set user setting for audio mute.
```

<a id="sym-1113958"></a>

## UEditorEngine::GetRealTimeAudioVolume

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1013 · prototype

```
float UEditorEngine::GetRealTimeAudioVolume() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125178)

Комментарий исходника

```
Access user setting for audio level. Fractional volume 0.0->1.0
```

<a id="sym-1113959"></a>

## UEditorEngine::SetRealTimeAudioVolume

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1016 · prototype

```
void UEditorEngine::SetRealTimeAudioVolume(float VolumeLevel)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125179)

Комментарий исходника

```
Set user setting for audio mute. Fractional volume 0.0->1.0
```

<a id="sym-1113960"></a>

## UEditorEngine::UpdateSingleViewportClient

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1026 · prototype

```
bool UEditorEngine::UpdateSingleViewportClient(FEditorViewportClient * InViewportClient,const bool bInAllowNonRealtimeViewportToDraw,bool bLinkedOrthoMovement,bool * bOutViewportDrawn=nullptr)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125180)

Комментарий исходника

```
Updates a single viewport
@param Viewport - the viewport that we're trying to draw
@param bInAllowNonRealtimeViewportToDraw - whether or not to allow non-realtime viewports to update
@param bLinkedOrthoMovement	True if orthographic viewport movement is linked
@param bOutViewportDrawn If non-null, will be set to true if the viewport was drawn in this call.
@return - Whether a NON-realtime viewport has updated in this call.  Used to help time-slice canvas redraws
```

<a id="sym-1113961"></a>

## UEditorEngine::SafeExec

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1042 · prototype

```
bool UEditorEngine::SafeExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125796)

Комментарий исходника

```
Execute a command that is safe for rebuilds.
```

<a id="sym-1113962"></a>

## UEditorEngine::Exec_StaticMesh

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1044 · prototype

```
bool UEditorEngine::Exec_StaticMesh(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125797)

Комментарий исходника

```
Process an incoming network message meant for the editor server
```

<a id="sym-1113963"></a>

## UEditorEngine::Exec_Brush

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1045 · prototype

```
bool UEditorEngine::Exec_Brush(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125800)

<a id="sym-1113964"></a>

## UEditorEngine::Exec_Poly

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1046 · prototype

```
bool UEditorEngine::Exec_Poly(UWorld * InWorld,const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125867)

<a id="sym-1113965"></a>

## UEditorEngine::Exec_Obj

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1047 · prototype

```
bool UEditorEngine::Exec_Obj(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125868)

<a id="sym-1113966"></a>

## UEditorEngine::Exec_Camera

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1048 · prototype

```
bool UEditorEngine::Exec_Camera(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125890)

<a id="sym-1113967"></a>

## UEditorEngine::Exec_Transaction

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1049 · prototype

```
bool UEditorEngine::Exec_Transaction(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125891)

<a id="sym-1113968"></a>

## UEditorEngine::Exec_Particle

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1050 · prototype

```
bool UEditorEngine::Exec_Particle(const TCHAR * Str,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125893)

<a id="sym-1113969"></a>

## UEditorEngine::ExecFile

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1059 · prototype

```
void UEditorEngine::ExecFile(UWorld * InWorld,const TCHAR * InFilename,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125894)

Комментарий исходника

```
Executes each line of text in a file sequentially, as if each were a separate command

@param InWorld	World context
@param InFilename The name of the file to load and execute
@param Ar Output device
```

<a id="sym-1113970"></a>

## UEditorEngine::BeginTransaction

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1062 · prototype

```
int32 UEditorEngine::BeginTransaction(const TCHAR * TransactionContext,const FText & Description,UObject * PrimaryObject)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125801)

Комментарий исходника

```
~ Begin Transaction Interfaces.
```

<a id="sym-1113971"></a>

## UEditorEngine::BeginTransaction

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1063 · prototype

```
int32 UEditorEngine::BeginTransaction(const FText & Description)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125802)

<a id="sym-1113972"></a>

## UEditorEngine::CanTransact

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1064 · prototype

```
bool UEditorEngine::CanTransact()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125803)

<a id="sym-1113973"></a>

## UEditorEngine::EndTransaction

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1065 · prototype

```
int32 UEditorEngine::EndTransaction()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125804)

<a id="sym-1113974"></a>

## UEditorEngine::CancelTransaction

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1066 · prototype

```
void UEditorEngine::CancelTransaction(int32 Index)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125805)

<a id="sym-1113975"></a>

## UEditorEngine::ResetTransaction

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1067 · prototype

```
void UEditorEngine::ResetTransaction(const FText & Reason)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125806)

<a id="sym-1113976"></a>

## UEditorEngine::UndoTransaction

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1068 · prototype

```
bool UEditorEngine::UndoTransaction(bool bCanRedo=true)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125818)

<a id="sym-1113977"></a>

## UEditorEngine::RedoTransaction

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1069 · prototype

```
bool UEditorEngine::RedoTransaction()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125819)

<a id="sym-1113978"></a>

## UEditorEngine::IsTransactionActive

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1070 · prototype

```
bool UEditorEngine::IsTransactionActive() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125820)

<a id="sym-1113979"></a>

## UEditorEngine::GetTransactionName

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1071 · prototype

```
FText UEditorEngine::GetTransactionName() const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125821)

<a id="sym-1113980"></a>

## UEditorEngine::IsObjectInTransactionBuffer

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1072 · prototype

```
bool UEditorEngine::IsObjectInTransactionBuffer(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125822)

<a id="sym-1113981"></a>

## UEditorEngine::RebuildMap

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1090 · prototype

```
void UEditorEngine::RebuildMap(UWorld * RebuildMap,EMapRebuildType RebuildType)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125827)

Комментарий исходника

```
Rebuilds the map.

@param RebuildMap	The map to be rebuilt
@param RebuildType	Allows to filter which of the map's level should be rebuilt
```

<a id="sym-1113982"></a>

## UEditorEngine::RebuildLevel

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1097 · prototype

```
void UEditorEngine::RebuildLevel(ULevel & Level)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125828)

Комментарий исходника

```
Quickly rebuilds a single level (no bounds build, visibility testing or Bsp tree optimization).

@param Level	The level to be rebuilt.
```

<a id="sym-1113983"></a>

## UEditorEngine::RebuildModelFromBrushes

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1106 · prototype

```
void UEditorEngine::RebuildModelFromBrushes(UModel * Model,bool bSelectedBrushesOnly,bool bTreatMovableBrushesAsStatic=false)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125829)

Комментарий исходника

```
Builds up a model from a set of brushes. Used by RebuildLevel.

@param Model					The model to be rebuilt.
@param bSelectedBrushesOnly	Use all brushes in the current level or just the selected ones?.
@param bTreatMovableBrushesAsStatic	Treat moveable brushes as static?.
```

<a id="sym-1113984"></a>

## UEditorEngine::RebuildModelFromBrushes

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1115 · prototype

```
void UEditorEngine::RebuildModelFromBrushes(TArray<ABrush * > & BrushesToBuild,UModel * Model)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125830)

Комментарий исходника

```
Builds up a model from a given set of brushes. Used by BspConversionTool to build brushes before converting them
to static meshes.

@param BrushesToBuild	List of brushes to build.
@param Model				Model into which to put the output.
```

<a id="sym-1113985"></a>

## UEditorEngine::RebuildAlteredBSP

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1120 · prototype

```
void UEditorEngine::RebuildAlteredBSP()
```

[Разбор связанной реализации](symbols-1126.md#sym-1125831)

Комментарий исходника

```
Rebuilds levels containing currently selected brushes and should be invoked after a brush has been modified
```

<a id="sym-1113986"></a>

## UEditorEngine::BSPIntersectionHelper

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1123 · prototype

```
void UEditorEngine::BSPIntersectionHelper(UWorld * InWorld,ECsgOper Operation)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125832)

Комментарий исходника

```
Helper method for executing the de/intersect CSG operation
```

<a id="sym-1113987"></a>

## UEditorEngine::SelectNamedActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1128 · prototype

```
AActor * UEditorEngine::SelectNamedActor(const TCHAR * TargetActorName)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125869)

Комментарий исходника

```
@return	A pointer to the named actor or NULL if not found.
```

<a id="sym-1113988"></a>

## UEditorEngine::MoveActorInFrontOfCamera

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1140 · prototype

```
void UEditorEngine::MoveActorInFrontOfCamera(AActor & InActor,const FVector & InCameraOrigin,const FVector & InCameraDirection)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125887)

Комментарий исходника

```
Moves an actor in front of a camera specified by the camera's origin and direction.
The distance the actor is in front of the camera depends on the actors bounding cylinder
or a default value if no bounding cylinder exists.

@param InActor			The actor to move
@param InCameraOrigin	The location of the camera in world space
@param InCameraDirection	The normalized direction vector of the camera
```

<a id="sym-1113989"></a>

## UEditorEngine::MoveViewportCamerasToActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1147 · prototype

```
void UEditorEngine::MoveViewportCamerasToActor(AActor & Actor,bool bActiveViewportOnly)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125871)

Комментарий исходника

```
Moves all viewport cameras to the target actor.
@param	Actor					Target actor.
@param	bActiveViewportOnly		If true, move/reorient only the active viewport.
```

<a id="sym-1113990"></a>

## UEditorEngine::MoveViewportCamerasToActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1155 · prototype

```
void UEditorEngine::MoveViewportCamerasToActor(const TArray<AActor * > & Actors,bool bActiveViewportOnly)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125872)

Комментарий исходника

```
Moves all viewport cameras to focus on the provided array of actors.
@param	Actors					Target actors.

@param	bActiveViewportOnly		If true, move/reorient only the active viewport.
```

<a id="sym-1113991"></a>

## UEditorEngine::MoveViewportCamerasToActor

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1163 · prototype

```
void UEditorEngine::MoveViewportCamerasToActor(const TArray<AActor * > & Actors,const TArray<UPrimitiveComponent * > & Components,bool bActiveViewportOnly)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125877)

Комментарий исходника

```
Moves all viewport cameras to focus on the provided array of actors.
@param	Actors					Target actors.
@param	Components				Target components (used of actors array is empty)
@param	bActiveViewportOnly		If true, move/reorient only the active viewport.
```

<a id="sym-1113992"></a>

## UEditorEngine::MoveViewportCamerasToComponent

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1170 · prototype

```
void UEditorEngine::MoveViewportCamerasToComponent(const USceneComponent * Component,bool bActiveViewportOnly)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125881)

Комментарий исходника

```
Moves all viewport cameras to focus on the provided component.
@param	Component				Target component
@param	bActiveViewportOnly		If true, move/reorient only the active viewport.
```

<a id="sym-1113993"></a>

## UEditorEngine::MoveViewportCamerasToElement

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1177 · prototype

```
void UEditorEngine::MoveViewportCamerasToElement(const UTypedElementSelectionSet * SelectionSet,bool bActiveViewportOnly) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125882)

Комментарий исходника

```
Moves all viewport cameras to focus on the provided set of elements.
@param	SelectionSet			Target elements
@param	bActiveViewportOnly		If true, move/reorient only the active viewport.
```

<a id="sym-1113994"></a>

## UEditorEngine::MoveViewportCamerasToBox

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1185 · prototype

```
void UEditorEngine::MoveViewportCamerasToBox(const FBox & BoundingBox,bool bActiveViewportOnly,float DrawDebugBoxTimeInSeconds=0.f) const
```

[Разбор связанной реализации](symbols-1126.md#sym-1125885)

Комментарий исходника

```
Moves all viewport cameras to focus on the provided bounding box.
@param	BoundingBox					Target box
@param	bActiveViewportOnly			If true, move/reorient only the active viewport.
@param	DrawDebubBoxTimeInSeconds	If greater than 0 a debug box is drawn representing the bounding box.It will be drawn for specified time.
```

<a id="sym-1113995"></a>

## UEditorEngine::SnapElementTo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1197 · prototype

```
bool UEditorEngine::SnapElementTo(const FTypedElementHandle & InElementHandle,const bool InAlign,const bool InUseLineTrace,const bool InUseBounds,const bool InUsePivot,const FTypedElementHandle & InDestination=FTypedElementHandle (),TArrayView<const FTypedElementHandle> InElementsToIgnore=TArrayView<const FTypedElementHandle> ())
```

[Разбор связанной реализации](symbols-1126.md#sym-1125886)

Комментарий исходника

```
Snaps an element in a direction.  Optionally will align with the trace normal.
@param InElementHandle	Element to move to the floor.
@param InAlign			Whether or not to rotate the actor to align with the trace normal.
@param InUseLineTrace	Whether or not to only trace with a line through the world.
@param InUseBounds		Whether or not to base the line trace off of the bounds.
@param InUsePivot		Whether or not to use the pivot position.
@param InDestination		The destination element we want to move this actor to, unset assumes we just want to go towards the floor
@return					Whether or not the actor was moved.
```

<a id="sym-1113996"></a>

## UEditorEngine::SnapViewTo

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1204 · prototype

```
void UEditorEngine::SnapViewTo(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125888)

Комментарий исходника

```
Snaps the view of the camera to that of the provided element.

@param InElementHandle	The element the camera is going to be snapped to.
```

<a id="sym-1113997"></a>

## UEditorEngine::RemovePerspectiveViewRotation

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1213 · prototype

```
void UEditorEngine::RemovePerspectiveViewRotation(bool Roll,bool Pitch,bool Yaw)
```

[Разбор связанной реализации](symbols-1126.md#sym-1125889)

Комментарий исходника

```
Remove the roll, pitch and/or yaw from the perspective viewports' cameras.

@param	Roll		If true, the camera roll is reset to zero.
@param	Pitch		If true, the camera pitch is reset to zero.
@param	Yaw			If true, the camera yaw is reset to zero.
```

<a id="sym-1113998"></a>

## UEditorEngine::GetPivotLocation

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1219 · function

```
FVector UEditorEngine::GetPivotLocation()
```

AST · строки 1219–1219

```
1219 Возвращает FVector::ZeroVector
```

<a id="sym-1113999"></a>

## UEditorEngine::SetPivot

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1227 · function

```
void UEditorEngine::SetPivot(FVector NewPivot,bool bSnapPivotToGrid,bool bIgnoreAxis,bool bAssignPivot=false)
```

AST · строки 1227–1227

```
1227 Пустое тело функции.
```

<a id="sym-1114000"></a>

## UEditorEngine::ResetPivot

Source/Editor/UnrealEd/Classes/Editor/EditorEngine.h, строка 1228 · function

```
void UEditorEngine::ResetPivot()
```

AST · строки 1228–1228

```
1228 Пустое тело функции.
```

