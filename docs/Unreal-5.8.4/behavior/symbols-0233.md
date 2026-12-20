# Записи 232001–233000

[По модулям](README.md) · [Предыдущий том](symbols-0232.md) · [Следующий том](symbols-0234.md)

<a id="sym-232001"></a>

## FDefaultInstallBundleManager::Init_DefaultBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 739 · prototype

```
UE_API EInstallBundleManagerInitResult FDefaultInstallBundleManager::Init_DefaultBundleSources()
```

[Разбор связанной реализации](symbols-0232.md#sym-231665)

<a id="sym-232002"></a>

## FDefaultInstallBundleManager::Init_TryCreateBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 740 · prototype

```
UE_API EInstallBundleManagerInitResult FDefaultInstallBundleManager::Init_TryCreateBundleSources(TArray<FInstallBundleSourceType> SourcesToCreate,TArray<TSharedPtr<IInstallBundleSource>> * OutNewSources=nullptr)
```

[Разбор связанной реализации](symbols-0232.md#sym-231666)

<a id="sym-232003"></a>

## FDefaultInstallBundleManager::FindFallbackSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 742 · prototype

```
UE_API FInstallBundleSourceType FDefaultInstallBundleManager::FindFallbackSource(FInstallBundleSourceType SourceType)
```

[Разбор связанной реализации](symbols-0232.md#sym-231671)

<a id="sym-232004"></a>

## FDefaultInstallBundleManager::AsyncInit_InitBundleSources

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 743 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_InitBundleSources()
```

[Разбор связанной реализации](symbols-0232.md#sym-231673)

<a id="sym-232005"></a>

## FDefaultInstallBundleManager::AsyncInit_OnBundleSourceInitComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 744 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_OnBundleSourceInitComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceAsyncInitInfo InInitInfo)
```

[Разбор связанной реализации](symbols-0232.md#sym-231674)

<a id="sym-232006"></a>

## FDefaultInstallBundleManager::AsyncInit_InitBundleCaches

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 745 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_InitBundleCaches()
```

[Разбор связанной реализации](symbols-0232.md#sym-231676)

<a id="sym-232007"></a>

## FDefaultInstallBundleManager::AsyncInit_InitPersistentReportCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 746 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_InitPersistentReportCache()
```

[Разбор связанной реализации](symbols-0232.md#sym-231677)

<a id="sym-232008"></a>

## FDefaultInstallBundleManager::AsyncInit_QueryBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 747 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_QueryBundleInfo()
```

[Разбор связанной реализации](symbols-0232.md#sym-231679)

<a id="sym-232009"></a>

## FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 748 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete(TSharedRef<IInstallBundleSource> Source,FInstallBundleSourceBundleInfoQueryResult Result)
```

[Разбор связанной реализации](symbols-0232.md#sym-231680)

<a id="sym-232010"></a>

## FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete_HandleClientPatchCheck

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 749 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_OnQueryBundleInfoComplete_HandleClientPatchCheck(EPatchCheckResult Result)
```

[Разбор связанной реализации](symbols-0232.md#sym-231675)

<a id="sym-232011"></a>

## FDefaultInstallBundleManager::AsyncInit_SetUpdateBundleInfoCallback

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 750 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_SetUpdateBundleInfoCallback()
```

[Разбор связанной реализации](symbols-0232.md#sym-231681)

<a id="sym-232012"></a>

## FDefaultInstallBundleManager::AsyncInit_CreateAnalyticsSession

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 751 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_CreateAnalyticsSession()
```

[Разбор связанной реализации](symbols-0232.md#sym-231682)

<a id="sym-232013"></a>

## FDefaultInstallBundleManager::AsyncInit_FireInitAnlaytic

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 752 · prototype

```
UE_API void FDefaultInstallBundleManager::AsyncInit_FireInitAnlaytic(bool bCanRetry)
```

[Разбор связанной реализации](symbols-0232.md#sym-231683)

<a id="sym-232014"></a>

## FDefaultInstallBundleManager::StatsBegin

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 754 · prototype

```
UE_API void FDefaultInstallBundleManager::StatsBegin(const InstallBundleUtil::FContentRequestStatsKey & Key)
```

[Разбор связанной реализации](symbols-0232.md#sym-231684)

<a id="sym-232015"></a>

## FDefaultInstallBundleManager::StatsEnd

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 755 · prototype

```
UE_API void FDefaultInstallBundleManager::StatsEnd(const InstallBundleUtil::FContentRequestStatsKey & Key)
```

[Разбор связанной реализации](symbols-0232.md#sym-231685)

<a id="sym-232016"></a>

## FDefaultInstallBundleManager::StatsBegin

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 756 · prototype

```
UE_API void FDefaultInstallBundleManager::StatsBegin(const InstallBundleUtil::FContentRequestStatsKey & Key,EContentRequestState State)
```

[Разбор связанной реализации](symbols-0232.md#sym-231686)

<a id="sym-232017"></a>

## FDefaultInstallBundleManager::StatsEnd

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 757 · prototype

```
UE_API void FDefaultInstallBundleManager::StatsEnd(const InstallBundleUtil::FContentRequestStatsKey & Key,EContentRequestState State,uint64 DataSize=0)
```

[Разбор связанной реализации](symbols-0232.md#sym-231687)

<a id="sym-232018"></a>

## FDefaultInstallBundleManager::LogStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 758 · prototype

```
UE_API void FDefaultInstallBundleManager::LogStats(const InstallBundleUtil::FContentRequestStatsKey & Key,ELogVerbosity::Type LogVerbosityOverride)
```

[Разбор связанной реализации](symbols-0232.md#sym-231688)

<a id="sym-232019"></a>

## FDefaultInstallBundleManager::SetAnalyticsProvider

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 845 · prototype

```
UE_API void FDefaultInstallBundleManager::SetAnalyticsProvider(TSharedPtr<IAnalyticsProviderET> NewAnalyticsProvider)
```

[Разбор связанной реализации](symbols-0232.md#sym-231691)

Комментарий исходника

```
Only to be called on the game thread, updates already initialized bundles with the new analytics provider,
and sets the new provider internally.
```

<a id="sym-232020"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 849 · prototype

```
ENUM_RANGE_BY_COUNT(FDefaultInstallBundleManager::EContentRequestBatch,FDefaultInstallBundleManager::EContentRequestBatch::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-232021"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 851 · prototype

```
const TCHAR * LexToString(FDefaultInstallBundleManager::EContentRequestBatch Val)
```

[Разбор связанной реализации](symbols-0232.md#sym-231692)

<a id="sym-232022"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 854 · prototype

```
ENUM_RANGE_BY_COUNT(FDefaultInstallBundleManager::EContentReleaseRequestBatch,FDefaultInstallBundleManager::EContentReleaseRequestBatch::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-232023"></a>

## LexToString

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/DefaultInstallBundleManager.h, строка 856 · prototype

```
const TCHAR * LexToString(FDefaultInstallBundleManager::EContentReleaseRequestBatch Val)
```

[Разбор связанной реализации](symbols-0232.md#sym-231693)

<a id="sym-232024"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDefaultInstallBundleManager,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-232025"></a>

## InstallBundleManagerUtil::MakeBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 29 · prototype

```
TSharedPtr<IInstallBundleSource> InstallBundleManagerUtil::MakeBundleSource(FInstallBundleSourceType Type)
```

[Разбор связанной реализации](symbols-0232.md#sym-231697)

<a id="sym-232026"></a>

## InstallBundleManagerUtil::GetPlatformChunkInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 32 · prototype

```
IPlatformChunkInstall * InstallBundleManagerUtil::GetPlatformChunkInstall()
```

Реализация для этой записи пока не установлена.

<a id="sym-232027"></a>

## InstallBundleManagerUtil::MakePlatformBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 35 · prototype

```
TSharedPtr<IInstallBundleSource> InstallBundleManagerUtil::MakePlatformBundleSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-232028"></a>

## InstallBundleManagerUtil::GetPlatformDLC

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 39 · prototype

```
TSharedPtr<IPlatformDLC> InstallBundleManagerUtil::GetPlatformDLC()
```

Реализация для этой записи пока не установлена.

<a id="sym-232029"></a>

## InstallBundleManagerUtil::GetJournalThreadPool

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 44 · prototype

```
TSharedPtr<FQueuedThreadPool,ESPMode::ThreadSafe> InstallBundleManagerUtil::GetJournalThreadPool()
```

[Разбор связанной реализации](symbols-0232.md#sym-231698)

Комментарий исходника

```
Returns a thread pool with one thread suitible for running in-order journal tasks
```

<a id="sym-232030"></a>

## InstallBundleManagerUtil::LoadBundleSourceBundleInfoFromConfig

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 48 · prototype

```
bool InstallBundleManagerUtil::LoadBundleSourceBundleInfoFromConfig(FInstallBundleSourceType SourceType,const FConfigFile & InstallBundleConfig,const FString & Section,FInstallBundleSourcePersistentBundleInfo & OutInfo)
```

[Разбор связанной реализации](symbols-0232.md#sym-231700)

Комментарий исходника

```
Fills out a FInstallBundleSourceBundleInfo from the specified config section
Returns false if the provided config section is not a bundle definition section.
```

<a id="sym-232031"></a>

## InstallBundleManagerUtil::GetBundleDependenciesFromConfig

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 52 · prototype

```
TSet<FName> InstallBundleManagerUtil::GetBundleDependenciesFromConfig(FName InBundleName,TSet<FName> * SkippedUnknownBundles)
```

[Разбор связанной реализации](symbols-0232.md#sym-231701)

Комментарий исходника

```
Traverses bundle config sections and loads all dependencies for InBundleName, including InBundleName
Sets bSkippedUnknownBundles if a config section for InBundleName or a dependency can't be found.
```

<a id="sym-232032"></a>

## InstallBundleManagerUtil::GetAllUpToDateBundlesFromConfg

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 55 · prototype

```
void InstallBundleManagerUtil::GetAllUpToDateBundlesFromConfg(const FConfigFile & InstallBundleConfig,TArray<FName> & OutBundles)
```

[Разбор связанной реализации](symbols-0232.md#sym-231702)

Комментарий исходника

```
adds all the known up to date bundles to the output array.
```

<a id="sym-232033"></a>

## InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 64 · prototype

```
BEGIN_JSON_SERIALIZER InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE(AppName)
```

[Одноимённые определения макроса](macros.md#macro-712)

<a id="sym-232034"></a>

## InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 65 · prototype

```
InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE(BuildVersion)
```

[Одноимённые определения макроса](macros.md#macro-712)

<a id="sym-232035"></a>

## InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 66 · prototype

```
InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE(Platform)
```

[Одноимённые определения макроса](macros.md#macro-712)

<a id="sym-232036"></a>

## InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 67 · prototype

```
InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE(ManifestPath)
```

[Одноимённые определения макроса](macros.md#macro-712)

<a id="sym-232037"></a>

## InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 68 · prototype

```
InstallBundleManagerUtil::FContentBuildMetaData::JSON_MCI_VALUE(ManifestHash)
```

[Одноимённые определения макроса](macros.md#macro-712)

<a id="sym-232038"></a>

## InstallBundleManagerUtil::LogBundleRequestStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 80 · prototype

```
void InstallBundleManagerUtil::LogBundleRequestStats(const InstallBundleUtil::FContentRequestStatsKey & Key,const InstallBundleUtil::FContentRequestStats & RequestStats,ELogVerbosity::Type LogVerbosityOverride)
```

[Разбор связанной реализации](symbols-0232.md#sym-231703)

<a id="sym-232039"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatContainer

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 85 · prototype

```
UE_API InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatContainer()
```

[Разбор связанной реализации](symbols-0232.md#sym-231704)

<a id="sym-232040"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::~FPersistentStatContainer

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 86 · prototype

```
UE_API InstallBundleManagerUtil::FPersistentStatContainer::~FPersistentStatContainer()
```

[Разбор связанной реализации](symbols-0232.md#sym-231705)

<a id="sym-232041"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::AddRequiredBundlesForSession

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 89 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::AddRequiredBundlesForSession(const FString & SessionName,const TArray<FName> & BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231710)

Комментарий исходника

```
Adds the BundleNames to the given session's RequiredBundle list
```

<a id="sym-232042"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::UpdateForContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 91 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::UpdateForContentState(const FInstallBundleCombinedContentState & ContentState,const FString & SessionName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231711)

<a id="sym-232043"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::UpdateForBundleSource

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 92 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::UpdateForBundleSource(const FInstallBundleSourceUpdateContentResultInfo & BundleSourceResult,FInstallBundleSourceType SourceType,const FString & BundleName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231712)

<a id="sym-232044"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::SendEnteringBackgroundAnalytic

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 95 · prototype

```
void InstallBundleManagerUtil::FPersistentStatContainer::SendEnteringBackgroundAnalytic()
```

[Разбор связанной реализации](symbols-0232.md#sym-231715)

<a id="sym-232045"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::SendEnteringForegroundAnalytic

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 96 · prototype

```
void InstallBundleManagerUtil::FPersistentStatContainer::SendEnteringForegroundAnalytic()
```

[Разбор связанной реализации](symbols-0232.md#sym-231716)

<a id="sym-232046"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation::FPersistentStatsInformation

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 127 · function

```
InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation::FPersistentStatsInformation()
```

AST · строки 127–147

```
128 Инициализирует — : SessionName() , RequiredBundleNames() , BundleStats() , NumBackgrounded(0) , NumResumedFromBackground(0) , NumResumedFromLaunch(0) , RealTotalTime(0.) , ActiveTotalTime(0.) , EstimatedTotalBGTime(0.) , RealChunkDBDownloadTime(0.) , ActiveChunkDBDownloadTime(0.) , EstimatedBackgroundChunkDBDownloadTime(0.) , ActiveInstallTime(0.) , EstimatedBGInstallTime(0.) , ActivePSOTime(0.) , EstimatedBGPSOTime(0.) , bRequiresDownload(false) , bRequiresInstall(false) , BundleSourcesThatDidWork()
147 Пустое тело функции.
```

<a id="sym-232047"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation::FillOutAnalyticsArrayWithData

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 150 · prototype

```
void InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation::FillOutAnalyticsArrayWithData(TArray<FAnalyticsEventAttribute> & OutAnalyticsArray) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231718)

Комментарий исходника

```
Puts this FPersistentStatsInformation's data into the provided analytics array
```

<a id="sym-232048"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::CalculatePersistentStatsInformationForSession

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 155 · prototype

```
FPersistentStatsInformation InstallBundleManagerUtil::FPersistentStatContainer::CalculatePersistentStatsInformationForSession(const FString & SessionName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231717)

Комментарий исходника

```
Creates an FPersistentStatsInformation struct to pass into analytics
```

<a id="sym-232049"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::FSessionAnalyticsData::FSessionAnalyticsData

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 167 · function

```
InstallBundleManagerUtil::FPersistentStatContainer::FSessionAnalyticsData::FSessionAnalyticsData()
```

AST · строки 167–171

```
168 Инициализирует — : bRequiresDownload(false) , bRequiresInstall(false) , bShouldSendBGAnalyticsSessionMap(false)
171 Пустое тело функции.
```

<a id="sym-232050"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::FSessionAnalyticsData::ResetShouldSendBGAnalytics

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 173 · function

```
void InstallBundleManagerUtil::FPersistentStatContainer::FSessionAnalyticsData::ResetShouldSendBGAnalytics()
```

AST · строки 173–178

```
177 Записывает в bShouldSendBGAnalyticsSessionMap значение bRequiresDownload || bRequiresInstall
```

<a id="sym-232051"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::FBundleAnalyticsData::FBundleAnalyticsData

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 189 · function

```
InstallBundleManagerUtil::FPersistentStatContainer::FBundleAnalyticsData::FBundleAnalyticsData()
```

AST · строки 189–191

```
190 Инициализирует — : BundleSourcesThatDidWorkMap()
191 Пустое тело функции.
```

<a id="sym-232052"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::StartSessionPersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 200 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::StartSessionPersistentStatTracking(const FString & SessionName,const TArray<FName> & RequiredBundles=TArray<FName> (),const FString & ExpectedAnalyticsID=FString (),bool bForceResetStatData=false)
```

[Разбор связанной реализации](symbols-0232.md#sym-231706)

<a id="sym-232053"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::StopSessionPersistentStatTracking

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 201 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::StopSessionPersistentStatTracking(const FString & SessionName,bool bStopAllActiveTimers=true)
```

[Разбор связанной реализации](symbols-0232.md#sym-231707)

<a id="sym-232054"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::RemoveSessionStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 203 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::RemoveSessionStats(const FString & SessionName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231708)

<a id="sym-232055"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::RemoveBundleStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 204 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::RemoveBundleStats(FName BundleName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231709)

<a id="sym-232056"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::OnApp_EnteringBackground

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 207 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::OnApp_EnteringBackground()
```

[Разбор связанной реализации](symbols-0232.md#sym-231713)

<a id="sym-232057"></a>

## InstallBundleManagerUtil::FPersistentStatContainer::OnApp_EnteringForeground

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 208 · prototype

```
UE_API void InstallBundleManagerUtil::FPersistentStatContainer::OnApp_EnteringForeground()
```

[Разбор связанной реализации](symbols-0232.md#sym-231714)

<a id="sym-232058"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleManagerComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 237 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleManagerComplete(IAnalyticsProviderET * AnalyticsProvider,const bool bCanRetry,const FString InitResultString)
```

[Разбор связанной реализации](symbols-0232.md#sym-231719)

Комментарий исходника

```
@EventName InstallBundleManager.InitComplete
@Trigger Bundle Manager finished async initialization
@Type Client
@EventParam CanRetry Bool True if initialization can be retried if it failed
@EventParam InitResultString String Result code
@Comments
```

<a id="sym-232059"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleManagerCacheStats

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 252 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleManagerCacheStats(IAnalyticsProviderET * AnalyticsProvider,const FInstallBundleCacheStats & Stats)
```

[Разбор связанной реализации](symbols-0232.md#sym-231720)

Комментарий исходника

```
@EventName InstallBundleManager.CacheStats
@Trigger Bundle Manager finished async initialization successfully
@Type Client
@EventParam CacheName (string)
@EventParam MaxSize (uint64) Configured size of the cache
@EventParam UsedSize (uint64) Amount of the cache used by bundles associated with this cache
@EventParam ReservedSize (uint64) Amount the cache taken up bundles that cannot be evicted
@EventParam FreeSize (uint64) Amount of the cache not being used
@Comments Values may represent content that is not yet committed to or removed from the disk
```

<a id="sym-232060"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourceBulkComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 261 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourceBulkComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

[Разбор связанной реализации](symbols-0232.md#sym-231721)

Комментарий исходника

```
@EventName InstallBundleManager.InitBundleSourceBulkComplete
@Trigger Bundle Manager finished async initialization
@Type Client
@EventParam InitResultString String Result code
@Comments
```

<a id="sym-232061"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlayGoComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 271 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlayGoComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

[Разбор связанной реализации](symbols-0232.md#sym-231722)

Комментарий исходника

```
@EventName InstallBundleManager.InitBundleSourcePlayGoComplete
@Trigger Bundle Manager finished async initialization
@Type Client
@EventParam InitResultString String Result code
@Comments
```

<a id="sym-232062"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourceIntelligentDeliveryComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 281 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourceIntelligentDeliveryComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

[Разбор связанной реализации](symbols-0232.md#sym-231723)

Комментарий исходника

```
@EventName InstallBundleManager.InitBundleSourceIntelligentDeliveryComplete
@Trigger Bundle Manager finished async initialization
@Type Client
@EventParam InitResultString String Result code
@Comments
```

<a id="sym-232063"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformChunkInstallComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 291 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformChunkInstallComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

[Разбор связанной реализации](symbols-0232.md#sym-231724)

Комментарий исходника

```
@EventName InstallBundleManager.FireEvent_InitBundleSourcePlatformChunkInstallComplete
@Trigger Bundle Manager finished async initialization
@Type Client
@EventParam InitResultString String Result code
@Comments
```

<a id="sym-232064"></a>

## InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformDLCComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 300 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_InitBundleSourcePlatformDLCComplete(IAnalyticsProviderET * AnalyticsProvider,const FString InitResultString)
```

[Разбор связанной реализации](symbols-0232.md#sym-231725)

Комментарий исходника

```
@EventName InstallBundleManager.FireEvent_InitBundleSourcePlatformDLCComplete
@Trigger Bundle Manager finished async initialization
@Type Client
@EventParam InitResultString String Result code
@Comments
```

<a id="sym-232065"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleLatestClientCheckComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 318 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleLatestClientCheckComplete(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bSkippedCheck,FString SkipReason,bool bShouldPatch,bool bRequestFailed)
```

[Разбор связанной реализации](symbols-0232.md#sym-231726)

Комментарий исходника

```
@EventName InstallBundleManager.BundleLatestClientCheckComplete

@Type Client

@EventParam BundleName (string) String Name of bundle being installed.
@EventParam AppVersion (string) Version of the client app
@EventParam SkippedCheck (bool) True if the check was skipped
@EventParam SkipReason (string) If skipped, the reason
@EventParam ShouldPatch (bool) True if we are going to proceed with patching content
@EventParam RequestFailed (bool) True if the patch check request failed

@Comments
```

<a id="sym-232066"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleRequestStarted

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 335 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleRequestStarted(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231727)

Комментарий исходника

```
@EventName InstallBundleManager.BundleRequestStarted

@Trigger Fired when a bundle request is started

@Type Client

@EventParam BundleName (string) String Name of bundle being installed.
```

<a id="sym-232067"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleRequestStartedDetailed

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 351 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleRequestStartedDetailed(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,const FString & PreviousManifest,const FString & CurrentManifest,const FString & CurrentVersion)
```

[Разбор связанной реализации](symbols-0232.md#sym-231728)

Комментарий исходника

```
@EventName InstallBundleManager.BundleRequestStartedDetailed

@Trigger Fired when a bundle request is started, including more details from implementation

@Type Client

@EventParam BundleName (string) String Name of bundle being installed.
@EventParam PreviousManifest (string) Manifest version information for currently installed version
@EventParam CurrentManifest (string) Manifest version information for version we are going to patch to
@EventParam CurrentVersion (string) Content version information for version we are going to patch to
```

<a id="sym-232068"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleRequestComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 368 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleRequestComplete(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bDidInstall,const FString & Result,const InstallBundleUtil::FContentRequestStats & TimingStats)
```

[Разбор связанной реализации](symbols-0232.md#sym-231729)

Комментарий исходника

```
@EventName InstallBundleManager.BundleRequestComplete

@Trigger Fired after an install bundle request is completed

@Type Client

@EventParam BundleName (string) String Name of bundle being installed.
@EventParam DidInstall (bool) True if the bundle was installed successfully
@EventParam Result (string) Result of the request
@EventParam TimingStates (double) A variable number of stats based on what bundle manager steps were run. Fields end in "_Time"
```

<a id="sym-232069"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleRequestCompleteDetailed

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 399 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleRequestCompleteDetailed(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bDidInstall,const FString & Result,const InstallBundleUtil::FContentRequestStats & TimingStats,const FBundleRequestCompleteInfo & RequestCompleteInfo,const TArray<FInstallBundleChunkDownloadInfo> * ChunkDownloadInfos)
```

[Разбор связанной реализации](symbols-0232.md#sym-231730)

Комментарий исходника

```
@EventName InstallBundleManager.BundleRequestCompleteDetailed

@Trigger Fired after an install bundle request is completed, including more details from implementation

@Type Client

@EventParam BundleName (string) String Name of bundle being installed.
@EventParam DidInstall (bool) True if the bundle was installed successfully
@EventParam Result (string) Result of the request
@EventParam TimingStates (double) A variable number of stats based on what bundle manager steps were run. Fields end in "_Time"
@EventParam PreviousManfest (string) Manifest version information for currently installed version
@EventParam CurrentManifest (string) Manifest version information for version we are going to patch to
@EventParam PreviousVersion (string) Content version information for currently installed version
@EventParam CurrentVersion (string) Content version information for version we are going to patch to
@EventParam PreviousVersionTimeStamp (string) Timestamp of when the previous version as installed
@EventParam TotalDownloadedBytes (uint64) Total bytes downloaded
@EventParam EstimatedFullDownloadBytes (uint64) Estimated bytes that needed download
@EventParam BPTErrorCode (string) Any BPT Error
@EventParam DownloadType (string) Type of download
@EventParam AsyncStartupDelay (double) How long (in seconds) before the async install task starts
@EventParam AsyncExitDelay (double) How long (in seconds) before the async OnComplete is processed
@EventParam AsyncPlacedInBackground (bool) True if app was placed in background during install step
@EventParam ChunkDownloadCompleteInfos (string) Detail metrics of each chunk downloaded, if any
```

<a id="sym-232070"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestStarted

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 419 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestStarted(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bRemoveFilesIfPossible,bool bUnmountOnly)
```

[Разбор связанной реализации](symbols-0232.md#sym-231731)

Комментарий исходника

```
@EventName InstallBundleManager.BundleReleaseRequestStarted

@Trigger Fired when a bundle release request is started

@Type Client

@EventParam BundleName (string) String Name of bundle.
@EventParam RemoveFilesIfPossible (bool) True if this request will try to clean up files.
@EventParam UnmountOnly (bool) True if this request is only for unmount
```

<a id="sym-232071"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestComplete

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 436 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleReleaseRequestComplete(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,bool bRemoveFilesIfPossible,bool bUnmountOnly,const FString & Result)
```

[Разбор связанной реализации](symbols-0232.md#sym-231732)

Комментарий исходника

```
@EventName InstallBundleManager.BundleReleaseRequestComplete

@Trigger Fired when a bundle release request is complete

@Type Client

@EventParam BundleName (string) String Name of bundle.
@EventParam RemoveFilesIfPossible (bool) True if this request will try to clean up files.
@EventParam UnmountOnly (bool) True if this request is only for unmount
@EventParam Result (string) Result of the request
```

<a id="sym-232072"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleEvictedFromCache

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 455 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleEvictedFromCache(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,const FString & BundleSource,FDateTime LastAccessTime,const FString & Result)
```

[Разбор связанной реализации](symbols-0232.md#sym-231733)

Комментарий исходника

```
@EventName InstallBundleManager.BundleEvictedFromCache

@Trigger Fired after a cached bundle's content has been removed from disk

@Type Client

@EventParam BundleName (string) Name of bundle.
@EventParam BundleSource (string) Source the bundle's content was removed from
@EventParam LastAccessTime (string) Format yyyy.mm.dd-hh.mm.ss, last access time for the BundleSource specified.
@EventParam BundleAgeHours (double) Amount of time in hours bundle content has been installed, measured from LastAccessTime.
@EventParam Result (string) Result of the request, OK or an error code
```

<a id="sym-232073"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleCacheHit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 471 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleCacheHit(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,const FString & BundleSource)
```

[Разбор связанной реализации](symbols-0232.md#sym-231734)

Комментарий исходника

```
@EventName InstallBundleManager.BundleCacheHit

@Trigger Fired after a cached bundle's source completes it's update

@Type Client

@EventParam BundleName (string) Name of bundle.
@EventParam BundleSource (string) Source of the bundle's content
```

<a id="sym-232074"></a>

## InstallBundleManagerAnalytics::FireEvent_BundleCacheMiss

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 485 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_BundleCacheMiss(IAnalyticsProviderET * AnalyticsProvider,const FString & BundleName,const FString & BundleSource,bool bPatchRequired)
```

[Разбор связанной реализации](symbols-0232.md#sym-231735)

Комментарий исходника

```
@EventName InstallBundleManager.BundleCacheMiss

@Trigger Fired after a cached bundle's source completes it's update

@Type Client

@EventParam BundleName (string) Name of bundle.
@EventParam BundleSource (string) Source the bundle's content
@EventParam PatchRequired (bool) If true, this miss was because we had to patch the bundle.  If false, the miss was because the bundle was not in the cache
```

<a id="sym-232075"></a>

## InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_StartPatching

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 523 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_StartPatching(IAnalyticsProviderET * AnalyticsProvider,const InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation & PersistentStatInformation)
```

[Разбор связанной реализации](symbols-0232.md#sym-231736)

Комментарий исходника

```
@EventName PersistentPatchStats.StartPatching

@Trigger Fired whenever we begin patching for a particular session on every update start for each launch of the app.

@Type Client

@EventParam SessionName (string) Name of the session these stats correspond too.
@EventParam RequiredBundleNames (string) List of bundles that were required to be patched as part of this session.
@EventParam BundleStats (string) JSON array of all of the stats data for all bundles in the RequiredBundleNames array for this session.

@EventParam NumBackgrounded (int) Number of times the application was backgrounded during this patch.
@EventParam NumResumedFromBackground (int) Number of times the patch was resumed from returning to foreground from background (does not count initial app launches).
@EventParam NumResumedFromLaunch (int) Number of times the patch was resumed from launching the app fresh (instead of from coming back from background).

@EventParam RealTotalTime (double)
@EventParam ActiveTotalTime (double)
@EventParam EstimatedTotalBGTime (double)
@EventParam RealChunkDBDownloadTime (double)
@EventParam ActiveChunkDBDownloadTime (double)
@EventParam EstimatedBackgroundChunkDBDownloadTime (double)
@EventParam ActiveInstallTime (double)
@EventParam EstimatedBGInstallTime (double)
@EventParam ActivePSOTime (double)
@EventParam EstimatedBGPSOTime (double)

@EventParam bRequiresInstall (bool) If the update will require some amount of install work
@EventParam bRequiresDownload (bool) If the update will require downloading some chunk data
@EventParam bRequiresUpdate (bool) If the update we are tracking requires downloading or installing data

@EventParam BundleSourcesThatDidWork (string) List of bundle sources that did work as part of one of the bundles for this session

@Comments
```

<a id="sym-232076"></a>

## InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_EndPatching

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 560 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_EndPatching(IAnalyticsProviderET * AnalyticsProvider,const InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation & PersistentStatInformation)
```

[Разбор связанной реализации](symbols-0232.md#sym-231737)

Комментарий исходника

```
@EventName PersistentPatchStats.EndPatching

@Trigger Fired whenever we have finished patching for a particular session

@Type Client

@EventParam SessionName (string) Name of the session these stats correspond too.
@EventParam RequiredBundleNames (string) List of bundles that were required to be patched as part of this session.
@EventParam BundleStats (string) JSON array of all of the stats data for all bundles in the RequiredBundleNames array for this session.

@EventParam NumBackgrounded (int) Number of times the application was backgrounded during this patch.
@EventParam NumResumedFromBackground (int) Number of times the patch was resumed from returning to foreground from background (does not count initial app launches).
@EventParam NumResumedFromLaunch (int) Number of times the patch was resumed from launching the app fresh (instead of from coming back from background).

@EventParam RealTotalTime (double)
@EventParam ActiveTotalTime (double)
@EventParam EstimatedTotalBGTime (double)
@EventParam RealChunkDBDownloadTime (double)
@EventParam ActiveChunkDBDownloadTime (double)
@EventParam EstimatedBackgroundChunkDBDownloadTime (double)
@EventParam ActiveInstallTime (double)
@EventParam EstimatedBGInstallTime (double)
@EventParam ActivePSOTime (double)
@EventParam EstimatedBGPSOTime (double)

@EventParam bRequiresInstall (bool) If the update will require some amount of install work
@EventParam bRequiresDownload (bool) If the update will require downloading some chunk data
@EventParam bRequiresUpdate (bool) If the update we are tracking requires downloading or installing data

@EventParam BundleSourcesThatDidWork (string) List of bundle sources that did work as part of one of the bundles for this session

@Comments
```

<a id="sym-232077"></a>

## InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Background

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 597 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Background(IAnalyticsProviderET * AnalyticsProvider,const InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation & PersistentStatInformation)
```

[Разбор связанной реализации](symbols-0232.md#sym-231738)

Комментарий исходника

```
@EventName PersistentPatchStats.Background

@Trigger Fired whenever we background the app during the patching process

@Type Client

@EventParam SessionName (string) Name of the session these stats correspond too.
@EventParam RequiredBundleNames (string) List of bundles that were required to be patched as part of this session.
@EventParam BundleStats (string) JSON array of all of the stats data for all bundles in the RequiredBundleNames array for this session.

@EventParam NumBackgrounded (int) Number of times the application was backgrounded during this patch.
@EventParam NumResumedFromBackground (int) Number of times the patch was resumed from returning to foreground from background (does not count initial app launches).
@EventParam NumResumedFromLaunch (int) Number of times the patch was resumed from launching the app fresh (instead of from coming back from background).

@EventParam RealTotalTime (double)
@EventParam ActiveTotalTime (double)
@EventParam EstimatedTotalBGTime (double)
@EventParam RealChunkDBDownloadTime (double)
@EventParam ActiveChunkDBDownloadTime (double)
@EventParam EstimatedBackgroundChunkDBDownloadTime (double)
@EventParam ActiveInstallTime (double)
@EventParam EstimatedBGInstallTime (double)
@EventParam ActivePSOTime (double)
@EventParam EstimatedBGPSOTime (double)

@EventParam bRequiresInstall (bool) If the update will require some amount of install work
@EventParam bRequiresDownload (bool) If the update will require downloading some chunk data
@EventParam bRequiresUpdate (bool) If the update we are tracking requires downloading or installing data

@EventParam BundleSourcesThatDidWork (string) List of bundle sources that did work as part of one of the bundles for this session

@Comments
```

<a id="sym-232078"></a>

## InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Foreground

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleManagerUtil.h, строка 634 · prototype

```
void InstallBundleManagerAnalytics::FireEvent_PersistentPatchStats_Foreground(IAnalyticsProviderET * AnalyticsProvider,const InstallBundleManagerUtil::FPersistentStatContainer::FPersistentStatsInformation & PersistentStatInformation)
```

[Разбор связанной реализации](symbols-0232.md#sym-231739)

Комментарий исходника

```
@EventName PersistentPatchStats.Foreground

@Trigger Fired whenever we return from background into the foreground during the patching process

@Type Client

@EventParam SessionName (string) Name of the session these stats correspond too.
@EventParam RequiredBundleNames (string) List of bundles that were required to be patched as part of this session.
@EventParam BundleStats (string) JSON array of all of the stats data for all bundles in the RequiredBundleNames array for this session.

@EventParam NumBackgrounded (int) Number of times the application was backgrounded during this patch.
@EventParam NumResumedFromBackground (int) Number of times the patch was resumed from returning to foreground from background (does not count initial app launches).
@EventParam NumResumedFromLaunch (int) Number of times the patch was resumed from launching the app fresh (instead of from coming back from background).

@EventParam RealTotalTime (double)
@EventParam ActiveTotalTime (double)
@EventParam EstimatedTotalBGTime (double)
@EventParam RealChunkDBDownloadTime (double)
@EventParam ActiveChunkDBDownloadTime (double)
@EventParam EstimatedBackgroundChunkDBDownloadTime (double)
@EventParam ActiveInstallTime (double)
@EventParam EstimatedBGInstallTime (double)
@EventParam ActivePSOTime (double)
@EventParam EstimatedBGPSOTime (double)

@EventParam bRequiresInstall (bool) If the update will require some amount of install work
@EventParam bRequiresDownload (bool) If the update will require downloading some chunk data
@EventParam bRequiresUpdate (bool) If the update we are tracking requires downloading or installing data

@EventParam BundleSourcesThatDidWork (string) List of bundle sources that did work as part of one of the bundles for this session

@Comments
```

<a id="sym-232079"></a>

## FInstallBundleSourceBulk::FInstallBundleSourceBulk

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 15 · prototype

```
UE_API FInstallBundleSourceBulk::FInstallBundleSourceBulk()
```

[Разбор связанной реализации](symbols-0232.md#sym-231749)

<a id="sym-232080"></a>

## FInstallBundleSourceBulk::FInstallBundleSourceBulk

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 16 · prototype

```
FInstallBundleSourceBulk::FInstallBundleSourceBulk(const FInstallBundleSourceBulk & Other)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-232081"></a>

## FInstallBundleSourceBulk::operator =

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 17 · prototype

```
FInstallBundleSourceBulk & FInstallBundleSourceBulk::operator =(const FInstallBundleSourceBulk & Other)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-232082"></a>

## FInstallBundleSourceBulk::~FInstallBundleSourceBulk

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 18 · prototype

```
UE_API FInstallBundleSourceBulk::~FInstallBundleSourceBulk()
```

[Разбор связанной реализации](symbols-0232.md#sym-231750)

<a id="sym-232083"></a>

## FInstallBundleSourceBulk::Tick

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 21 · prototype

```
UE_API bool FInstallBundleSourceBulk::Tick(float dt)
```

[Разбор связанной реализации](symbols-0232.md#sym-231751)

<a id="sym-232084"></a>

## FInstallBundleSourceBulk::TickInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 23 · prototype

```
UE_API void FInstallBundleSourceBulk::TickInit()
```

[Разбор связанной реализации](symbols-0232.md#sym-231752)

<a id="sym-232085"></a>

## FInstallBundleSourceBulk::AsyncInit_FireInitAnlaytic

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 26 · prototype

```
UE_API void FInstallBundleSourceBulk::AsyncInit_FireInitAnlaytic()
```

[Разбор связанной реализации](symbols-0232.md#sym-231753)

Комментарий исходника

```
Init
```

<a id="sym-232086"></a>

## FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 27 · prototype

```
UE_API void FInstallBundleSourceBulk::AsyncInit_MakeBundlesForBulkBuild()
```

[Разбор связанной реализации](symbols-0232.md#sym-231754)

<a id="sym-232087"></a>

## FInstallBundleSourceBulk::GetBundleInstallState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 30 · prototype

```
UE_API EInstallBundleInstallState FInstallBundleSourceBulk::GetBundleInstallState(FName BundleName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231763)

<a id="sym-232088"></a>

## FInstallBundleSourceBulk::GetSourceType

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 34 · prototype

```
UE_API FInstallBundleSourceType FInstallBundleSourceBulk::GetSourceType() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231764)

<a id="sym-232089"></a>

## FInstallBundleSourceBulk::GetSourceWeight

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 35 · function

```
float FInstallBundleSourceBulk::GetSourceWeight() const
```

AST · строки 35–35

```
35 Возвращает 0.1f
```

<a id="sym-232090"></a>

## FInstallBundleSourceBulk::Init

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 37 · prototype

```
UE_API FInstallBundleSourceInitInfo FInstallBundleSourceBulk::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> AnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> PersistentStatsContainer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231765)

<a id="sym-232091"></a>

## FInstallBundleSourceBulk::AsyncInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 41 · prototype

```
UE_API void FInstallBundleSourceBulk::AsyncInit(FInstallBundleSourceInitDelegate Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231766)

<a id="sym-232092"></a>

## FInstallBundleSourceBulk::AsyncInit_QueryBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 43 · prototype

```
UE_API void FInstallBundleSourceBulk::AsyncInit_QueryBundleInfo(FInstallBundleSourceQueryBundleInfoDelegate Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231767)

<a id="sym-232093"></a>

## FInstallBundleSourceBulk::GetInitState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 45 · prototype

```
UE_API EInstallBundleManagerInitState FInstallBundleSourceBulk::GetInitState() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231769)

<a id="sym-232094"></a>

## FInstallBundleSourceBulk::GetContentVersion

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 47 · prototype

```
UE_API FString FInstallBundleSourceBulk::GetContentVersion() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231770)

<a id="sym-232095"></a>

## FInstallBundleSourceBulk::GetBundleDependencies

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 49 · prototype

```
UE_API TSet<FName> FInstallBundleSourceBulk::GetBundleDependencies(FName InBundleName,TSet<FName> * SkippedUnknownBundles) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231771)

<a id="sym-232096"></a>

## FInstallBundleSourceBulk::GetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 51 · prototype

```
UE_API void FInstallBundleSourceBulk::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,FInstallBundleGetContentStateDelegate Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231772)

<a id="sym-232097"></a>

## FInstallBundleSourceBulk::RequestUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 53 · prototype

```
UE_API void FInstallBundleSourceBulk::RequestUpdateContent(FRequestUpdateContentBundleContext BundleContext)
```

[Разбор связанной реализации](symbols-0232.md#sym-231773)

<a id="sym-232098"></a>

## FInstallBundleSourceBulk::SetErrorSimulationCommands

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 55 · prototype

```
UE_API void FInstallBundleSourceBulk::SetErrorSimulationCommands(const FString & CommandLine)
```

[Разбор связанной реализации](symbols-0232.md#sym-231774)

<a id="sym-232099"></a>

## FInstallBundleSourceBulk::SetAnalyticsProvider

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 57 · function

```
void FInstallBundleSourceBulk::SetAnalyticsProvider(TSharedPtr<IAnalyticsProviderET> NewAnalyticsProvider)
```

Выполняет присваивание AnalyticsProvider из NewAnalyticsProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в AnalyticsProvider значение NewAnalyticsProvider
```

<a id="sym-232100"></a>

## FInstallBundleSourceBulk::TryLoadBulkBuildBundleMetadata

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 65 · prototype

```
UE_API bool FInstallBundleSourceBulk::TryLoadBulkBuildBundleMetadata(TArray<FString> & InOutFileList,TMap<FName,TArray<FString>> & InOutBulkBuildBundles)
```

[Разбор связанной реализации](symbols-0232.md#sym-231761)

Комментарий исходника

```
Function that loads BulkBundleBuild information from a generated BulkBuildBundleIni instead of applying reg-ex at runtime
Returns true if BulkBundleBuild.ini existed and was parsed successfully, false otherwise
Removes any loaded entries from InOutFileList
```

<a id="sym-232101"></a>

## FInstallBundleSourceBulk::SerializeBulkBuildBundleMetadata

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 68 · prototype

```
UE_API void FInstallBundleSourceBulk::SerializeBulkBuildBundleMetadata(const TMap<FName,TArray<FString>> & BulkBuildBundles)
```

[Разбор связанной реализации](symbols-0232.md#sym-231762)

Комментарий исходника

```
Serialize out our BulkBundleBuild information to a BulkBundleBuild.ini file for future runs to not have to parse this information
```

<a id="sym-232102"></a>

## FInstallBundleSourceBulk::FilterContentBundlePaths

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourceBulk.h, строка 74 · function

```
void FInstallBundleSourceBulk::FilterContentBundlePaths(const FRequestUpdateContentBundleContext & BundleContext,TArray<FString> & InOutContentPaths)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-232103"></a>

## FInstallBundleSourcePlatformBase::FInstallBundleSourcePlatformBase

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 17 · prototype

```
FInstallBundleSourcePlatformBase::FInstallBundleSourcePlatformBase()
```

[Разбор связанной реализации](symbols-0232.md#sym-231776)

<a id="sym-232104"></a>

## FInstallBundleSourcePlatformBase::FInstallBundleSourcePlatformBase

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 18 · prototype

```
FInstallBundleSourcePlatformBase::FInstallBundleSourcePlatformBase(const FInstallBundleSourcePlatformBase & Other)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-232105"></a>

## FInstallBundleSourcePlatformBase::operator =

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 19 · prototype

```
FInstallBundleSourcePlatformBase & FInstallBundleSourcePlatformBase::operator =(const FInstallBundleSourcePlatformBase & Other)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-232106"></a>

## FInstallBundleSourcePlatformBase::~FInstallBundleSourcePlatformBase

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 20 · prototype

```
FInstallBundleSourcePlatformBase::~FInstallBundleSourcePlatformBase()
```

[Разбор связанной реализации](symbols-0232.md#sym-231777)

<a id="sym-232107"></a>

## FInstallBundleSourcePlatformBase::GetSourceType

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 25 · prototype

```
FInstallBundleSourceType FInstallBundleSourcePlatformBase::GetSourceType() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231778)

<a id="sym-232108"></a>

## FInstallBundleSourcePlatformBase::Init

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 27 · prototype

```
FInstallBundleSourceInitInfo FInstallBundleSourcePlatformBase::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> AnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> InPersistentStatsContainer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231779)

<a id="sym-232109"></a>

## FInstallBundleSourcePlatformBase::AsyncInit_QueryBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 33 · prototype

```
void FInstallBundleSourcePlatformBase::AsyncInit_QueryBundleInfo(FInstallBundleSourceQueryBundleInfoDelegate Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231780)

<a id="sym-232110"></a>

## FInstallBundleSourcePlatformBase::GetInitState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 35 · prototype

```
EInstallBundleManagerInitState FInstallBundleSourcePlatformBase::GetInitState() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231781)

<a id="sym-232111"></a>

## FInstallBundleSourcePlatformBase::GetContentVersion

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 37 · prototype

```
FString FInstallBundleSourcePlatformBase::GetContentVersion() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231782)

<a id="sym-232112"></a>

## FInstallBundleSourcePlatformBase::GetBundleDependencies

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 39 · prototype

```
TSet<FName> FInstallBundleSourcePlatformBase::GetBundleDependencies(FName InBundleName,TSet<FName> * SkippedUnknownBundles) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231783)

<a id="sym-232113"></a>

## FInstallBundleSourcePlatformBase::SetAnalyticsProvider

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 41 · function

```
void FInstallBundleSourcePlatformBase::SetAnalyticsProvider(TSharedPtr<IAnalyticsProviderET> NewAnalyticsProvider)
```

Выполняет присваивание AnalyticsProvider из NewAnalyticsProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в AnalyticsProvider значение NewAnalyticsProvider
```

<a id="sym-232114"></a>

## FInstallBundleSourcePlatformBase::QueryPersistentBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 47 · prototype

```
bool FInstallBundleSourcePlatformBase::QueryPersistentBundleInfo(FInstallBundleSourcePersistentBundleInfo & SourceBundleInfo) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-232115"></a>

## FInstallBundleSourcePlatformBase::StatsBegin

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 50 · function

```
void FInstallBundleSourcePlatformBase::StatsBegin(const InstallBundleUtil::FContentRequestStatsKey & Key,T State)
```

AST · строки 50–53

```
52 Вызывает RequestStats->StatsBegin(Key, LexToString(State))
```

<a id="sym-232116"></a>

## FInstallBundleSourcePlatformBase::StatsEnd

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformBase.h, строка 56 · function

```
void FInstallBundleSourcePlatformBase::StatsEnd(const InstallBundleUtil::FContentRequestStatsKey & Key,T State,uint64 DataSize=0)
```

AST · строки 56–59

```
58 Вызывает RequestStats->StatsEnd(Key, LexToString(State), DataSize)
```

<a id="sym-232117"></a>

## FInstallBundleSourcePlatformChunkInstall::FInstallBundleSourcePlatformChunkInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 58 · prototype

```
FInstallBundleSourcePlatformChunkInstall::FInstallBundleSourcePlatformChunkInstall(IPlatformChunkInstall * InPlatformChunkInstall)
```

[Разбор связанной реализации](symbols-0232.md#sym-231784)

<a id="sym-232118"></a>

## FInstallBundleSourcePlatformChunkInstall::FInstallBundleSourcePlatformChunkInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 59 · prototype

```
FInstallBundleSourcePlatformChunkInstall::FInstallBundleSourcePlatformChunkInstall(const FInstallBundleSourcePlatformChunkInstall & Other)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-232119"></a>

## FInstallBundleSourcePlatformChunkInstall::operator =

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 60 · prototype

```
FInstallBundleSourcePlatformChunkInstall & FInstallBundleSourcePlatformChunkInstall::operator =(const FInstallBundleSourcePlatformChunkInstall & Other)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-232120"></a>

## FInstallBundleSourcePlatformChunkInstall::~FInstallBundleSourcePlatformChunkInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 61 · prototype

```
FInstallBundleSourcePlatformChunkInstall::~FInstallBundleSourcePlatformChunkInstall()
```

[Разбор связанной реализации](symbols-0232.md#sym-231785)

<a id="sym-232121"></a>

## FInstallBundleSourcePlatformChunkInstall::Tick

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 65 · prototype

```
bool FInstallBundleSourcePlatformChunkInstall::Tick(float dt)
```

[Разбор связанной реализации](symbols-0232.md#sym-231786)

<a id="sym-232122"></a>

## FInstallBundleSourcePlatformChunkInstall::TickUpdateChunkOrder

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 67 · prototype

```
void FInstallBundleSourcePlatformChunkInstall::TickUpdateChunkOrder()
```

[Разбор связанной реализации](symbols-0232.md#sym-231789)

<a id="sym-232123"></a>

## FInstallBundleSourcePlatformChunkInstall::Init

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 71 · prototype

```
FInstallBundleSourceInitInfo FInstallBundleSourcePlatformChunkInstall::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> AnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> InPersistentStatsContainer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231792)

<a id="sym-232124"></a>

## FInstallBundleSourcePlatformChunkInstall::AsyncInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 76 · prototype

```
void FInstallBundleSourcePlatformChunkInstall::AsyncInit(FInstallBundleSourceInitDelegate Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231793)

<a id="sym-232125"></a>

## FInstallBundleSourcePlatformChunkInstall::GetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 78 · prototype

```
void FInstallBundleSourcePlatformChunkInstall::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,FInstallBundleGetContentStateDelegate Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231800)

<a id="sym-232126"></a>

## FInstallBundleSourcePlatformChunkInstall::GetBundleSkipReason

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 80 · prototype

```
EInstallBundleSourceBundleSkipReason FInstallBundleSourcePlatformChunkInstall::GetBundleSkipReason(FName BundleName) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231801)

<a id="sym-232127"></a>

## FInstallBundleSourcePlatformChunkInstall::RequestUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 82 · prototype

```
void FInstallBundleSourcePlatformChunkInstall::RequestUpdateContent(FRequestUpdateContentBundleContext Context)
```

[Разбор связанной реализации](symbols-0232.md#sym-231802)

<a id="sym-232128"></a>

## FInstallBundleSourcePlatformChunkInstall::RequestReleaseContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 84 · prototype

```
void FInstallBundleSourcePlatformChunkInstall::RequestReleaseContent(FRequestReleaseContentBundleContext BundleContext)
```

[Разбор связанной реализации](symbols-0232.md#sym-231804)

<a id="sym-232129"></a>

## FInstallBundleSourcePlatformChunkInstall::CancelBundles

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 86 · prototype

```
void FInstallBundleSourcePlatformChunkInstall::CancelBundles(TArrayView<const FName> BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231806)

<a id="sym-232130"></a>

## FInstallBundleSourcePlatformChunkInstall::GetBundleProgress

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 88 · prototype

```
TOptional<FInstallBundleSourceProgress> FInstallBundleSourcePlatformChunkInstall::GetBundleProgress(FName BundleName) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231808)

<a id="sym-232131"></a>

## FInstallBundleSourcePlatformChunkInstall::QueryPersistentBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 91 · prototype

```
bool FInstallBundleSourcePlatformChunkInstall::QueryPersistentBundleInfo(FInstallBundleSourcePersistentBundleInfo & SourceBundleInfo) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231798)

<a id="sym-232132"></a>

## FInstallBundleSourcePlatformChunkInstall::OnNamedChunkInstall

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 93 · prototype

```
void FInstallBundleSourcePlatformChunkInstall::OnNamedChunkInstall(const FNamedChunkCompleteCallbackParam & Param)
```

[Разбор связанной реализации](symbols-0232.md#sym-231809)

<a id="sym-232133"></a>

## FInstallBundleSourcePlatformChunkInstall::GetNamedChunkForBundle

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformChunkInstall.h, строка 95 · prototype

```
FName FInstallBundleSourcePlatformChunkInstall::GetNamedChunkForBundle(FName BundleName) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231810)

<a id="sym-232134"></a>

## FInstallBundleSourcePlatformDLC::FInstallBundleSourcePlatformDLC

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 61 · prototype

```
FInstallBundleSourcePlatformDLC::FInstallBundleSourcePlatformDLC(TSharedPtr<IPlatformDLC> InPlatformDLC)
```

[Разбор связанной реализации](symbols-0232.md#sym-231811)

<a id="sym-232135"></a>

## FInstallBundleSourcePlatformDLC::FInstallBundleSourcePlatformDLC

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 62 · prototype

```
FInstallBundleSourcePlatformDLC::FInstallBundleSourcePlatformDLC(const FInstallBundleSourcePlatformDLC & Other)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-232136"></a>

## FInstallBundleSourcePlatformDLC::operator =

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 63 · prototype

```
FInstallBundleSourcePlatformDLC & FInstallBundleSourcePlatformDLC::operator =(const FInstallBundleSourcePlatformDLC & Other)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-232137"></a>

## FInstallBundleSourcePlatformDLC::~FInstallBundleSourcePlatformDLC

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 64 · prototype

```
FInstallBundleSourcePlatformDLC::~FInstallBundleSourcePlatformDLC()
```

[Разбор связанной реализации](symbols-0232.md#sym-231812)

<a id="sym-232138"></a>

## FInstallBundleSourcePlatformDLC::GetSourceType

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 66 · prototype

```
FInstallBundleSourceType FInstallBundleSourcePlatformDLC::GetSourceType() const
```

[Разбор связанной реализации](symbols-0232.md#sym-231813)

<a id="sym-232139"></a>

## FInstallBundleSourcePlatformDLC::Tick

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 70 · prototype

```
bool FInstallBundleSourcePlatformDLC::Tick(float dt)
```

[Разбор связанной реализации](symbols-0232.md#sym-231814)

<a id="sym-232140"></a>

## FInstallBundleSourcePlatformDLC::Init

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 74 · prototype

```
FInstallBundleSourceInitInfo FInstallBundleSourcePlatformDLC::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> AnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> InPersistentStatsContainer)
```

[Разбор связанной реализации](symbols-0232.md#sym-231817)

<a id="sym-232141"></a>

## FInstallBundleSourcePlatformDLC::AsyncInit

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 79 · prototype

```
void FInstallBundleSourcePlatformDLC::AsyncInit(FInstallBundleSourceInitDelegate Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231818)

<a id="sym-232142"></a>

## FInstallBundleSourcePlatformDLC::GetContentState

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 81 · prototype

```
void FInstallBundleSourcePlatformDLC::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,FInstallBundleGetContentStateDelegate Callback)
```

[Разбор связанной реализации](symbols-0232.md#sym-231824)

<a id="sym-232143"></a>

## FInstallBundleSourcePlatformDLC::GetBundleSkipReason

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 83 · prototype

```
EInstallBundleSourceBundleSkipReason FInstallBundleSourcePlatformDLC::GetBundleSkipReason(FName BundleName) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231825)

<a id="sym-232144"></a>

## FInstallBundleSourcePlatformDLC::RequestUpdateContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 85 · prototype

```
void FInstallBundleSourcePlatformDLC::RequestUpdateContent(FRequestUpdateContentBundleContext Context)
```

[Разбор связанной реализации](symbols-0232.md#sym-231826)

<a id="sym-232145"></a>

## FInstallBundleSourcePlatformDLC::RequestReleaseContent

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 87 · prototype

```
void FInstallBundleSourcePlatformDLC::RequestReleaseContent(FRequestReleaseContentBundleContext BundleContext)
```

[Разбор связанной реализации](symbols-0232.md#sym-231828)

<a id="sym-232146"></a>

## FInstallBundleSourcePlatformDLC::CancelBundles

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 89 · prototype

```
void FInstallBundleSourcePlatformDLC::CancelBundles(TArrayView<const FName> BundleNames)
```

[Разбор связанной реализации](symbols-0232.md#sym-231830)

<a id="sym-232147"></a>

## FInstallBundleSourcePlatformDLC::GetBundleProgress

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 91 · prototype

```
TOptional<FInstallBundleSourceProgress> FInstallBundleSourcePlatformDLC::GetBundleProgress(FName BundleName) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231832)

<a id="sym-232148"></a>

## FInstallBundleSourcePlatformDLC::QueryPersistentBundleInfo

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 94 · prototype

```
bool FInstallBundleSourcePlatformDLC::QueryPersistentBundleInfo(FInstallBundleSourcePersistentBundleInfo & SourceBundleInfo) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231823)

<a id="sym-232149"></a>

## FInstallBundleSourcePlatformDLC::OnDLCNotification

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 96 · prototype

```
void FInstallBundleSourcePlatformDLC::OnDLCNotification(FName DLCName,IPlatformDLC::ENotification Notification,bool bSuccess)
```

[Разбор связанной реализации](symbols-0232.md#sym-231833)

<a id="sym-232150"></a>

## FInstallBundleSourcePlatformDLC::GetContentPathsForDLC

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 98 · prototype

```
TArray<FString> FInstallBundleSourcePlatformDLC::GetContentPathsForDLC(FName DLCName,FName BundleName)
```

[Разбор связанной реализации](symbols-0232.md#sym-231834)

<a id="sym-232151"></a>

## FInstallBundleSourcePlatformDLC::GetDLCNameForBundle

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 100 · prototype

```
FName FInstallBundleSourcePlatformDLC::GetDLCNameForBundle(FName BundleName) const
```

[Разбор связанной реализации](symbols-0232.md#sym-231836)

<a id="sym-232152"></a>

## FInstallBundleSourcePlatformDLC::GetDLCStoreUserId

Plugins/Experimental/DefaultInstallBundleManager/Source/Public/InstallBundleSourcePlatformDLC.h, строка 104 · function

```
FPlatformUserId FInstallBundleSourcePlatformDLC::GetDLCStoreUserId() const
```

AST · строки 104–104

```
104 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-232153"></a>

## FDrawDebugLibraryModule::StartupModule

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 23 · function

```
void FDrawDebugLibraryModule::StartupModule()
```

AST · строки 23–42

```
25 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FDrawDebugPointStyle::StaticStruct(), FDrawDebugLineStyle::StaticStruct(), FDrawDebugArrowSettings::StaticStruct(), FDrawDebugChairSettings::StaticStruct(), FDrawDebugBackpackSettings::StaticStruct(), FDrawDebugBriefcaseSettings::StaticStruct(), FDrawDebugDoorSettings::StaticStruct(), FDrawDebugSkeletonSettings::StaticStruct(), FDrawDebugStringSettings::StaticStruct(), FDrawDebugGraphAxesSettings::StaticStruct(), FDebugDrawer::StaticStruct(), };
40 Объявляет — FRigVMRegistry& RigVMRegistry = FRigVMRegistry::Get();
41 Вызывает RigVMRegistry.RegisterStructTypes(AllowedStructTypes)
```

<a id="sym-232154"></a>

## FDrawDebugLibraryModule::ShutdownModule

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 44 · function

```
void FDrawDebugLibraryModule::ShutdownModule()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-232155"></a>

## UE::DrawDebugLibrary::Private::FindOrientation

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 58 · function

```
FQuat UE::DrawDebugLibrary::Private::FindOrientation(const FVector Start,const FVector End)
```

AST · строки 58–61

```
60 Возвращает (End - Start).GetSafeNormal(UE_KINDA_SMALL_NUMBER, FVector::ForwardVector).Rotation().Quaternion()
```

<a id="sym-232156"></a>

## UE::DrawDebugLibrary::Private::HermiteInterpolate

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 63 · function

```
FVector UE::DrawDebugLibrary::Private::HermiteInterpolate(const FVector P0,const FVector P1,const FVector V0,const FVector V1,const float X)
```

AST · строки 63–70

```
65 Объявляет — const double W1 = 3 * X * X - 2 * X * X * X;
66 Объявляет — const double W2 = X * X * X - 2 * X * X + X;
67 Объявляет — const double W3 = X * X * X - X * X;
69 Возвращает W1 * (P1 - P0) + W2 * V0 + W3 * V1 + P0
```

<a id="sym-232157"></a>

## UE::DrawDebugLibrary::Private::ComputeMonotoneVelocity

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 72 · function

```
double UE::DrawDebugLibrary::Private::ComputeMonotoneVelocity(const double D0,const double D1)
```

AST · строки 72–79

```
74 Возвращает FMath::Sign(D0) != FMath::Sign(D1) ? 0.0 : FMath::Clamp( (D0 + D1) / 2.0, FMath::Max(-3.0 * FMath::Abs(D0), -3.0 * FMath::Abs(D1)), FMath::Min(+3.0 * FMath::Abs(D0), +3.0 * FMath::Abs(D1)))
```

<a id="sym-232158"></a>

## UE::DrawDebugLibrary::Private::ComputeMonotoneVelocity

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 81 · function

```
FVector UE::DrawDebugLibrary::Private::ComputeMonotoneVelocity(const FVector D0,const FVector D1)
```

AST · строки 81–87

```
83 Возвращает FVector( ComputeMonotoneVelocity(D0.X, D1.X), ComputeMonotoneVelocity(D0.Y, D1.Y), ComputeMonotoneVelocity(D0.Z, D1.Z))
```

<a id="sym-232159"></a>

## UE::DrawDebugLibrary::Private::InterpolateCubicMonoStart

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 89 · function

```
FVector UE::DrawDebugLibrary::Private::InterpolateCubicMonoStart(const FVector P1,const FVector P2,const FVector P3,const float Alpha)
```

AST · строки 89–94

```
91 Объявляет — const FVector V1 = P2 - P1;
92 Объявляет — const FVector V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
93 Возвращает HermiteInterpolate(P1, P2, V1, V2, Alpha)
```

<a id="sym-232160"></a>

## UE::DrawDebugLibrary::Private::InterpolateCubicMonoEnd

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 96 · function

```
FVector UE::DrawDebugLibrary::Private::InterpolateCubicMonoEnd(const FVector P0,const FVector P1,const FVector P2,const float Alpha)
```

AST · строки 96–101

```
98 Объявляет — const FVector V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
99 Объявляет — const FVector V2 = P2 - P1;
100 Возвращает HermiteInterpolate(P1, P2, V1, V2, Alpha)
```

<a id="sym-232161"></a>

## UE::DrawDebugLibrary::Private::InterpolateCubicMono

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 103 · function

```
FVector UE::DrawDebugLibrary::Private::InterpolateCubicMono(const FVector P0,const FVector P1,const FVector P2,const FVector P3,const float Alpha)
```

AST · строки 103–108

```
105 Объявляет — const FVector V1 = ComputeMonotoneVelocity(P1 - P0, P2 - P1);
106 Объявляет — const FVector V2 = ComputeMonotoneVelocity(P2 - P1, P3 - P2);
107 Возвращает HermiteInterpolate(P1, P2, V1, V2, Alpha)
```

<a id="sym-232162"></a>

## UE::DrawDebugLibrary::Private::InterpolateCubicStart

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 110 · function

```
FVector UE::DrawDebugLibrary::Private::InterpolateCubicStart(const FVector P1,const FVector P2,const FVector P3,const float Alpha)
```

AST · строки 110–115

```
112 Объявляет — const FVector V1 = (P2 - P1);
113 Объявляет — const FVector V2 = ((P2 - P1) + (P3 - P2)) / 2;
114 Возвращает HermiteInterpolate(P1, P2, V1, V2, Alpha)
```

<a id="sym-232163"></a>

## UE::DrawDebugLibrary::Private::InterpolateCubicEnd

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 117 · function

```
FVector UE::DrawDebugLibrary::Private::InterpolateCubicEnd(const FVector P0,const FVector P1,const FVector P2,const float Alpha)
```

AST · строки 117–122

```
119 Объявляет — const FVector V1 = ((P1 - P0) + (P2 - P1)) / 2;
120 Объявляет — const FVector V2 = (P2 - P1);
121 Возвращает HermiteInterpolate(P1, P2, V1, V2, Alpha)
```

<a id="sym-232164"></a>

## UE::DrawDebugLibrary::Private::InterpolateCubic

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 124 · function

```
FVector UE::DrawDebugLibrary::Private::InterpolateCubic(const FVector P0,const FVector P1,const FVector P2,const FVector P3,const float Alpha)
```

AST · строки 124–129

```
126 Объявляет — const FVector V1 = ((P1 - P0) + (P2 - P1)) / 2;
127 Объявляет — const FVector V2 = ((P2 - P1) + (P3 - P2)) / 2;
128 Возвращает HermiteInterpolate(P1, P2, V1, V2, Alpha)
```

<a id="sym-232165"></a>

## UE::DrawDebugLibrary::Private::LogVerbosityFromDrawDebugLogVerbosity

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 422 · function

```
ELogVerbosity::Type UE::DrawDebugLibrary::Private::LogVerbosityFromDrawDebugLogVerbosity(const EDrawDebugLogVerbosity Verbosity)
```

AST · строки 422–435

```
424 Выбор ветви — switch (Verbosity)
426   Ветка EDrawDebugLogVerbosity::Fatal
426     Возвращает ELogVerbosity::Fatal
427   Ветка EDrawDebugLogVerbosity::Error
427     Возвращает ELogVerbosity::Error
428   Ветка EDrawDebugLogVerbosity::Warning
428     Возвращает ELogVerbosity::Warning
429   Ветка EDrawDebugLogVerbosity::Display
429     Возвращает ELogVerbosity::Display
430   Ветка EDrawDebugLogVerbosity::Log
430     Возвращает ELogVerbosity::Log
431   Ветка EDrawDebugLogVerbosity::Verbose
431     Возвращает ELogVerbosity::Verbose
432   Ветка EDrawDebugLogVerbosity::VeryVerbose
432     Возвращает ELogVerbosity::VeryVerbose
433   Ветка default
433     Вызывает checkNoEntry()
433     Возвращает ELogVerbosity::Log
```

<a id="sym-232166"></a>

## UE::DrawDebugLibrary::Private::DrawPointsToCanvas

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 437 · function

```
void UE::DrawDebugLibrary::Private::DrawPointsToCanvas(FCanvas * Canvas,const float Scale,const TArrayView<const FVector> Points,const FLinearColor Color,const float Thickness)
```

AST · строки 437–452

```
439 Если (!Canvas)
439   Завершает вызов без значения
441 Объявляет — const int32 Num = Points.Num();
443 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
445   Объявляет — const FVector2D Point = Scale * FVector2D(Points[Idx].X, Points[Idx].Y);
447   Объявляет — FCanvasLineItem LineItem(Point, Point);
448   Записывает в LineItem.LineThickness значение Thickness == 0.0f ? 1.0f : Thickness
449   Вызывает LineItem.SetColor(Color)
450   Вызывает Canvas->DrawItem(LineItem)
```

<a id="sym-232167"></a>

## UE::DrawDebugLibrary::Private::DrawLinesToCanvas

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 454 · function

```
void UE::DrawDebugLibrary::Private::DrawLinesToCanvas(FCanvas * Canvas,const float Scale,const TArrayView<const TPair<FVector,FVector>> LineSegments,const FLinearColor Color,const float Thickness)
```

AST · строки 454–470

```
456 Если (!Canvas)
456   Завершает вызов без значения
458 Объявляет — const int32 Num = LineSegments.Num();
460 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
462   Объявляет — const FVector2D Start = Scale * FVector2D(LineSegments[Idx].Key.X, LineSegments[Idx].Key.Y);
463   Объявляет — const FVector2D End = Scale * FVector2D(LineSegments[Idx].Value.X, LineSegments[Idx].Value.Y);
465   Объявляет — FCanvasLineItem LineItem(Start, End);
466   Записывает в LineItem.LineThickness значение Thickness == 0.0f ? 1.0f : Thickness
467   Вызывает LineItem.SetColor(Color)
468   Вызывает Canvas->DrawItem(LineItem)
```

<a id="sym-232168"></a>

## UE::DrawDebugLibrary::Private::DrawTextToCanvas

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 472 · function

```
void UE::DrawDebugLibrary::Private::DrawTextToCanvas(FCanvas * Canvas,const FVector2D Location,const FText & Text,const FLinearColor Color,const FDrawDebugCanvasTextSettings & Settings)
```

AST · строки 472–503

```
474 Если (!Canvas)
474   Завершает вызов без значения
476 Объявляет — UFont* Font = nullptr;
478 Если (Settings.Font)
480   Записывает в Font значение Settings.Font
482 Иначе
482   Если (GEngine)
484     Записывает в Font значение Settings.bMonospaced ? GEngine->GetMonospaceFont() : GEngine->GetSmallFont()
487 Объявляет — FCanvasTextItem TextItem(Location, Text, Font, Color);
488 Записывает в TextItem.Scale.X значение Settings.WidthScale
489 Записывает в TextItem.Scale.Y значение Settings.HeightScale
490 Если (Settings.bShadow)
492   Вызывает TextItem.EnableShadow(Settings.ShadowColor, Settings.ShadowOffset)
494 Иначе
496   Вызывает TextItem.DisableShadow()
498 Записывает в TextItem.bOutlined значение Settings.bOutline
499 Записывает в TextItem.OutlineColor значение Settings.OutlineColor
500 Записывает в TextItem.bCentreX значение Settings.bCenterHorizontally
501 Записывает в TextItem.bCentreY значение Settings.bCenterVertically
502 Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-232169"></a>

## FDebugDrawerCanvasBuffer::~FDebugDrawerCanvasBuffer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 506 · function

```
FDebugDrawerCanvasBuffer::~FDebugDrawerCanvasBuffer()
```

AST · строки 506–513

```
508 Если (Delegate.IsValid())
510   Вызывает AsyncTask(ENamedThreads::GameThread, [LocalDelegate = Delegate]() { UDebugDrawService::Unregister(LocalDelegate); })
511   Вызывает Delegate.Reset()
```

<a id="sym-232170"></a>

## FDebugDrawerCanvasBuffer::~FDebugDrawerCanvasBuffer::__anone9f2706a0102

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 510 · function

```
FDebugDrawerCanvasBuffer::~FDebugDrawerCanvasBuffer::__anone9f2706a0102()
```

Лямбда AST · строки 510–510

```
510 Захват лямбды — [LocalDelegate = Delegate]
510 Вызывает UDebugDrawService::Unregister(LocalDelegate)
```

<a id="sym-232171"></a>

## FDebugDrawerCanvasBuffer::Flush

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 515 · function

```
void FDebugDrawerCanvasBuffer::Flush(FCanvas * Canvas)
```

AST · строки 515–562

```
517 Если (Canvas)
519   Объявляет — const int32 EntryNum = PrimitiveNums.Num();
521   Объявляет — int32 PointOffset = 0;
522   Объявляет — int32 LineOffset = 0;
523   Объявляет — int32 TextOffset = 0;
525   Цикл — for (int32 EntryIdx = 0; EntryIdx < EntryNum; EntryIdx++)
527     Если (PrimitiveTypes[EntryIdx] == 0)
529       Вызывает UE::DrawDebugLibrary::Private::DrawPointsToCanvas(Canvas, Scale, MakeArrayView(Points).Slice(PointOffset, PrimitiveNums[EntryIdx]), Colors[EntryIdx], Thicknesses[EntryIdx])
530       Обновляет PointOffset операцией += с PrimitiveNums[EntryIdx]
532     Иначе
532       Если (PrimitiveTypes[EntryIdx] == 1)
534         Вызывает UE::DrawDebugLibrary::Private::DrawLinesToCanvas(Canvas, Scale, MakeArrayView(LineSegments).Slice(LineOffset, PrimitiveNums[EntryIdx]), Colors[EntryIdx], Thicknesses[EntryIdx])
535         Обновляет LineOffset операцией += с PrimitiveNums[EntryIdx]
537       Иначе
537         Если (PrimitiveTypes[EntryIdx] == 2)
539           Вызывает UE::DrawDebugLibrary::Private::DrawTextToCanvas(Canvas, Texts[TextOffset].Key, Texts[TextOffset].Value, Colors[EntryIdx], TextSettings[TextOffset])
540           Обновляет TextOffset операцией += с PrimitiveNums[EntryIdx]
542         Иначе
544           Вызывает checkNoEntry()
548   Вызывает check(PointOffset == Points.Num())
549   Вызывает check(LineOffset == LineSegments.Num())
550   Вызывает check(TextOffset == Texts.Num())
551   Вызывает check(TextOffset == TextSettings.Num())
554 Вызывает PrimitiveTypes.Reset()
555 Вызывает PrimitiveNums.Reset()
556 Вызывает Colors.Reset()
557 Вызывает Thicknesses.Reset()
558 Вызывает Points.Reset()
559 Вызывает LineSegments.Reset()
560 Вызывает Texts.Reset()
561 Вызывает TextSettings.Reset()
```

<a id="sym-232172"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 564 · prototype

```
FDebugDrawer::FDebugDrawer()
```

Явное объявление · строки 564–564

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-232173"></a>

## FDebugDrawer::~FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 565 · prototype

```
FDebugDrawer::~FDebugDrawer()
```

Явное объявление · строки 565–565

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-232174"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 567 · function

```
FDebugDrawer::FDebugDrawer(UObject * InObject)
```

AST · строки 567–570

```
567 Инициализирует — : FDebugDrawer()
569 Записывает в World значение InObject ? InObject->GetWorld() : nullptr
```

<a id="sym-232175"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 572 · function

```
FDebugDrawer::FDebugDrawer(UWorld * InWorld)
```

AST · строки 572–575

```
572 Инициализирует — : FDebugDrawer()
574 Записывает в World значение InWorld
```

<a id="sym-232176"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 577 · function

```
FDebugDrawer::FDebugDrawer(UAnimInstance * InAnimInstance)
```

AST · строки 577–580

```
577 Инициализирует — : FDebugDrawer()
579 Записывает в AnimInstance значение InAnimInstance
```

<a id="sym-232177"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 582 · function

```
FDebugDrawer::FDebugDrawer(FAnimInstanceProxy * InAnimInstanceProxy)
```

AST · строки 582–585

```
582 Инициализирует — : FDebugDrawer()
584 Записывает в AnimInstanceProxy значение InAnimInstanceProxy
```

<a id="sym-232178"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 587 · function

```
FDebugDrawer::FDebugDrawer(FPrimitiveDrawInterface * InPrimitiveDrawInterface)
```

AST · строки 587–590

```
587 Инициализирует — : FDebugDrawer()
589 Записывает в PDI значение InPrimitiveDrawInterface
```

<a id="sym-232179"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 592 · function

```
FDebugDrawer::FDebugDrawer(FRigVMDrawInterface * InRigVMDrawInterface,const USceneComponent * InRigVMComponent)
```

AST · строки 592–596

```
592 Инициализирует — : FDebugDrawer()
594 Записывает в RigVM значение InRigVMDrawInterface
595 Записывает в RigVMComponent значение InRigVMComponent
```

<a id="sym-232180"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 598 · function

```
FDebugDrawer::FDebugDrawer(FCanvas * InCanvas)
```

AST · строки 598–601

```
598 Инициализирует — : FDebugDrawer()
600 Записывает в Canvas значение InCanvas
```

<a id="sym-232181"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 603 · function

```
FDebugDrawer::FDebugDrawer(UCanvas * InCanvas)
```

AST · строки 603–606

```
603 Инициализирует — : FDebugDrawer()
605 Записывает в Canvas значение InCanvas ? InCanvas->Canvas : nullptr
```

<a id="sym-232182"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 608 · function

```
FDebugDrawer::FDebugDrawer(const TSharedPtr<FDebugDrawerCanvasBuffer> & InCanvasBuffer)
```

Выполняет присваивание CanvasBuffer из InCanvasBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 608–611

```
610 Записывает в CanvasBuffer значение InCanvasBuffer
```

<a id="sym-232183"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 613 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer()
```

Возвращает результат FDebugDrawer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает FDebugDrawer()
```

<a id="sym-232184"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 618 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(UObject * Object)
```

AST · строки 618–621

```
620 Возвращает MakeDebugDrawer(Object ? Object->GetWorld() : nullptr)
```

<a id="sym-232185"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 623 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(UWorld * World)
```

Возвращает результат FDebugDrawer с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает FDebugDrawer(World)
```

<a id="sym-232186"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 628 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(UAnimInstance * AnimInstance)
```

Возвращает результат FDebugDrawer с аргументами AnimInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает FDebugDrawer(AnimInstance)
```

<a id="sym-232187"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 633 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(FAnimInstanceProxy * AnimInstanceProxy)
```

Возвращает результат FDebugDrawer с аргументами AnimInstanceProxy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–636

```
635 Возвращает FDebugDrawer(AnimInstanceProxy)
```

<a id="sym-232188"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 638 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(FPrimitiveDrawInterface * PrimitiveDrawInterface)
```

Возвращает результат FDebugDrawer с аргументами PrimitiveDrawInterface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–641

```
640 Возвращает FDebugDrawer(PrimitiveDrawInterface)
```

<a id="sym-232189"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 643 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(FRigVMDrawInterface * InRigVMDrawInterface,const USceneComponent * InRigVMComponent)
```

Возвращает результат FDebugDrawer с аргументами InRigVMDrawInterface, InRigVMComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает FDebugDrawer(InRigVMDrawInterface, InRigVMComponent)
```

<a id="sym-232190"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 648 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(FCanvas * InCanvas,const float InCanvasScale)
```

AST · строки 648–654

```
650 Объявляет — FDebugDrawer Drawer;
651 Записывает в Drawer.Canvas значение InCanvas
652 Записывает в Drawer.CanvasScale значение InCanvasScale
653 Возвращает Drawer
```

<a id="sym-232191"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 656 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(UCanvas * InCanvas,const float InCanvasScale)
```

Возвращает результат MakeDebugDrawer с аргументами InCanvas ? InCanvas->Canvas : nullptr, InCanvasScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает MakeDebugDrawer(InCanvas ? InCanvas->Canvas : nullptr, InCanvasScale)
```

<a id="sym-232192"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 661 · function

```
FDebugDrawer FDebugDrawer::MakeDebugDrawer(const TSharedPtr<FDebugDrawerCanvasBuffer> & CanvasBuffer)
```

AST · строки 661–666

```
663 Объявляет — FDebugDrawer Drawer;
664 Записывает в Drawer.CanvasBuffer значение CanvasBuffer
665 Возвращает Drawer
```

<a id="sym-232193"></a>

## FDebugDrawer::MakeVisualLoggerDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 668 · function

```
FDebugDrawer FDebugDrawer::MakeVisualLoggerDebugDrawer(const UObject * Object,const FName Category,const EDrawDebugLogVerbosity Verbosity,const bool bDrawToScene,const bool bDrawToSceneWhileRecording)
```

AST · строки 668–682

```
675 Объявляет — FDebugDrawer Drawer;
676 Записывает в Drawer.VisualLoggerObject значение Object
677 Записывает в Drawer.VisualLoggerCategory значение Category
678 Записывает в Drawer.VisualLoggerVerbosity значение UE::DrawDebugLibrary::Private::LogVerbosityFromDrawDebugLogVerbosity(Verbosity)
679 Записывает в Drawer.bVisualLoggerDrawToScene значение bDrawToScene
680 Записывает в Drawer.bVisualLoggerDrawToSceneWhileRecording значение bDrawToSceneWhileRecording
681 Возвращает Drawer
```

<a id="sym-232194"></a>

## FDebugDrawer::MakeVisualLoggerDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 684 · function

```
FDebugDrawer FDebugDrawer::MakeVisualLoggerDebugDrawer(const UObject * Object,const FLogCategoryBase & Category,const ELogVerbosity::Type Verbosity,const bool bDrawToScene,const bool bDrawToSceneWhileRecording)
```

AST · строки 684–698

```
691 Объявляет — FDebugDrawer Drawer;
692 Записывает в Drawer.VisualLoggerObject значение Object
693 Записывает в Drawer.VisualLoggerCategory значение Category.GetCategoryName()
694 Записывает в Drawer.VisualLoggerVerbosity значение Verbosity
695 Записывает в Drawer.bVisualLoggerDrawToScene значение bDrawToScene
696 Записывает в Drawer.bVisualLoggerDrawToSceneWhileRecording значение bDrawToSceneWhileRecording
697 Возвращает Drawer
```

<a id="sym-232195"></a>

## FDebugDrawer::MakeScreenDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 700 · function

```
FDebugDrawer FDebugDrawer::MakeScreenDebugDrawer(const float Scale)
```

AST · строки 700–731

```
702 Если (!IsInGameThread())
704   Возвращает FDebugDrawer()
707 Объявляет — TSharedPtr<FDebugDrawerCanvasBuffer> Buffer = MakeShared<FDebugDrawerCanvasBuffer>();
709 Объявляет — const FDelegateHandle Delegate = UDebugDrawService::Register(TEXT("GameplayDebug"), FDebugDrawDelegate::CreateLambda([BufferWeak = Buffer.ToWeakPtr()](UCanvas* Canvas, APlayerController* Controller) { if (Canvas) { if (TSharedPtr<FDebugDrawerCanvasBuffer> Buffer = BufferWeak.Pin()) { Buffer->Flush(Canvas->Canvas); } } }));
721 Если (Delegate.IsValid())
723   Объявляет — FDebugDrawer Drawer;
724   Записывает в Drawer.CanvasBuffer значение Buffer
725   Записывает в Drawer.CanvasBuffer->Delegate значение Delegate
726   Записывает в Drawer.CanvasBuffer->Scale значение Scale
727   Возвращает Drawer
730 Возвращает FDebugDrawer()
```

<a id="sym-232196"></a>

## FDebugDrawer::MakeScreenDebugDrawer::__anone9f2706a0202

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 711 · function

```
FDebugDrawer::MakeScreenDebugDrawer::__anone9f2706a0202(UCanvas* Canvas, APlayerController* Controller)
```

Лямбда AST · строки 711–719

```
710 Захват лямбды — [BufferWeak = Buffer.ToWeakPtr()]
712 Если (Canvas)
714   Если (TSharedPtr<FDebugDrawerCanvasBuffer> Buffer = BufferWeak.Pin())
716     Вызывает Buffer->Flush(Canvas->Canvas)
```

<a id="sym-232197"></a>

## FDebugDrawer::MakeMergedDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 733 · function

```
FDebugDrawer FDebugDrawer::MakeMergedDebugDrawer(const TArrayView<const FDebugDrawer> DebugDrawers)
```

AST · строки 733–757

```
735 Объявляет — FDebugDrawer Drawer;
737 Перебор — for (const FDebugDrawer& SubDrawer : DebugDrawers)
739   Если (SubDrawer.PDI)
739     Записывает в Drawer.PDI значение SubDrawer.PDI
740   Если (SubDrawer.RigVM)
740     Записывает в Drawer.RigVM значение SubDrawer.RigVM
740     Записывает в Drawer.RigVMComponent значение SubDrawer.RigVMComponent
741   Если (SubDrawer.World)
741     Записывает в Drawer.World значение SubDrawer.World
742   Если (SubDrawer.AnimInstance)
742     Записывает в Drawer.AnimInstance значение SubDrawer.AnimInstance
743   Если (SubDrawer.AnimInstanceProxy)
743     Записывает в Drawer.AnimInstanceProxy значение SubDrawer.AnimInstanceProxy
744   Если (SubDrawer.Canvas)
744     Записывает в Drawer.Canvas значение SubDrawer.Canvas
744     Записывает в Drawer.CanvasScale значение SubDrawer.CanvasScale
745   Если (SubDrawer.CanvasBuffer)
745     Записывает в Drawer.CanvasBuffer значение SubDrawer.CanvasBuffer
746   Если (SubDrawer.VisualLoggerObject)
748     Записывает в Drawer.VisualLoggerObject значение SubDrawer.VisualLoggerObject
749     Записывает в Drawer.VisualLoggerCategory значение SubDrawer.VisualLoggerCategory
750     Записывает в Drawer.VisualLoggerVerbosity значение SubDrawer.VisualLoggerVerbosity
751     Записывает в Drawer.bVisualLoggerDrawToScene значение SubDrawer.bVisualLoggerDrawToScene
752     Записывает в Drawer.bVisualLoggerDrawToSceneWhileRecording значение SubDrawer.bVisualLoggerDrawToSceneWhileRecording
756 Возвращает Drawer
```

<a id="sym-232198"></a>

## FDebugDrawer::DrawPoints

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 759 · function

```
void FDebugDrawer::DrawPoints(const TArrayView<const FVector> Locations,const FLinearColor & Color,const float Thickness,const bool bDepthTest) const
```

AST · строки 759–886

```
761 Объявляет — const int32 Num = Locations.Num();
763 Если (PDI && IsInGameThread())
765   Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
767     Вызывает PDI->DrawPoint(Locations[Idx], Color, Thickness, bDepthTest ? SDPG_World : SDPG_Foreground)
771 Если (RigVM)
773   Объявляет — const FTransform ComponentToWorld = (RigVMComponent && !UE::DrawDebugLibrary::Private::CVarRigVMComponentSpace->GetBool()) ? RigVMComponent->GetComponentTransform() : FTransform::Identity;
775   Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
777     Вызывает RigVM->DrawPoint(FTransform::Identity, ComponentToWorld.InverseTransformPosition(Locations[Idx]), Thickness, Color, bDepthTest ? SDPG_World : SDPG_Foreground)
781 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
782   Если (World && IsInGameThread())
784     Если (Thickness == 0.0f)
786       Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
788         Вызывает ::DrawDebugPoint(World, Locations[Idx], 1.0f, Color.ToFColor(true), false, -1.0f, bDepthTest ? 0 : 1)
791     Иначе
793       Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
795         Вызывает ::DrawDebugLine(World, Locations[Idx], Locations[Idx], Color.ToFColor(true), false, -1.0f, bDepthTest ? 0 : 1, Thickness)
800   Если (AnimInstance)
802     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
804       Вызывает AnimInstance->AnimDrawDebugLine(Locations[Idx], Locations[Idx], Color.ToFColor(true), false, -1.0f, Thickness, bDepthTest ? SDPG_World : SDPG_Foreground)
808   Если (AnimInstanceProxy)
810     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
812       Вызывает AnimInstanceProxy->AnimDrawDebugLine(Locations[Idx], Locations[Idx], Color.ToFColor(true), false, -1.0f, Thickness, bDepthTest ? SDPG_World : SDPG_Foreground)
817 Ветка препроцессора — #if ENABLE_VISUAL_LOG
818   Если (VisualLoggerObject)
820     Объявляет — FVisualLogEntry* CurrentEntry = nullptr;
821     Если (FVisualLogger::CheckVisualLogInputInternal(VisualLoggerObject, VisualLoggerCategory, VisualLoggerVerbosity, /*OutWorld=*/ nullptr, &CurrentEntry))
823       Если (Thickness == 0.0f)
825         Объявляет — FVisualLogShapeElement Element(TEXT(""), Color.ToFColor(false), 0, VisualLoggerCategory);
826         Записывает в Element.Type значение EVisualLoggerShapeElement::SinglePoint
827         Записывает в Element.Verbosity значение VisualLoggerVerbosity
828         Вызывает Element.Points.Reserve(Num)
829         Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
831           Вызывает Element.Points.Add(Locations[Idx])
833         Вызывает CurrentEntry->ElementsToDraw.Add(Element)
835       Иначе
837         Объявляет — const uint16 IntegerThickness = Thickness == 0.0f ? 0 : FMath::CeilToInt(FMath::Max(2.0f * Thickness, 0.0f));
838         Объявляет — FVisualLogShapeElement Element(TEXT(""), Color.ToFColor(false), IntegerThickness, VisualLoggerCategory);
839         Записывает в Element.Type значение EVisualLoggerShapeElement::Segment
840         Записывает в Element.Verbosity значение VisualLoggerVerbosity
841         Вызывает Element.Points.Reserve(2 * Num)
842         Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
844           Вызывает Element.Points.Add(Locations[Idx])
845           Вызывает Element.Points.Add(Locations[Idx])
847         Вызывает CurrentEntry->ElementsToDraw.Add(Element)
851     Объявляет — const UWorld* VisualLoggerWorld = VisualLoggerObject->GetWorld();
853     Если (VisualLoggerWorld && IsInGameThread() && bVisualLoggerDrawToScene && (bVisualLoggerDrawToSceneWhileRecording || !FVisualLogger::IsRecording()))
855       Если (Thickness == 0.0f)
857         Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
859           Вызывает ::DrawDebugPoint(VisualLoggerWorld, Locations[Idx], 1.0f, Color.ToFColor(true), false, -1.0f, bDepthTest ? 0 : 1)
862       Иначе
864         Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
866           Вызывает ::DrawDebugLine(VisualLoggerWorld, Locations[Idx], Locations[Idx], Color.ToFColor(true), false, -1.0f, bDepthTest ? 0 : 1, Thickness)
873 Если (Canvas && IsInGameThread())
875   Вызывает UE::DrawDebugLibrary::Private::DrawPointsToCanvas(Canvas, CanvasScale, Locations, Color, Thickness)
878 Если (CanvasBuffer && IsInGameThread())
880   Вызывает CanvasBuffer->PrimitiveTypes.Add(0)
881   Вызывает CanvasBuffer->PrimitiveNums.Add(Num)
882   Вызывает CanvasBuffer->Colors.Add(Color)
883   Вызывает CanvasBuffer->Thicknesses.Add(Thickness)
884   Вызывает CanvasBuffer->Points.Append(Locations)
```

<a id="sym-232199"></a>

## FDebugDrawer::DrawLines

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 888 · function

```
void FDebugDrawer::DrawLines(const TArrayView<const TPair<FVector,FVector>> Segments,const FLinearColor & Color,const float Thickness,const bool bDepthTest) const
```

AST · строки 888–992

```
890 Объявляет — const int32 Num = Segments.Num();
892 Если (PDI && IsInGameThread())
894   Если (bDepthTest)
896     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
898       Вызывает PDI->DrawTranslucentLine(Segments[Idx].Key, Segments[Idx].Value, Color, SDPG_World, FMath::Max(Thickness, 0.0f), 0.0f, Thickness <= 0.0f)
901   Иначе
903     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
905       Вызывает PDI->DrawTranslucentLine(Segments[Idx].Key, Segments[Idx].Value, Color, Thickness == 0.0f ? SDPG_Foreground : SDPG_World, Thickness, Thickness == 0.0f ? 1.0f : UE_MAX_FLT)
910 Если (RigVM)
912   Объявляет — const FTransform ComponentToWorld = (RigVMComponent && !UE::DrawDebugLibrary::Private::CVarRigVMComponentSpace->GetBool()) ? RigVMComponent->GetComponentToWorld() : FTransform::Identity;
914   Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
916     Вызывает RigVM->DrawLine(FTransform::Identity, ComponentToWorld.InverseTransformPosition(Segments[Idx].Key), ComponentToWorld.InverseTransformPosition(Segments[Idx].Value), Color, FMath::Max(Thickness, 0.0f), bDepthTest ? SDPG_World : SDPG_Foreground)
922 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
923   Если (World && IsInGameThread())
925     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
927       Вызывает ::DrawDebugLine(World, Segments[Idx].Key, Segments[Idx].Value, Color.ToFColor(true), false, -1.0f, bDepthTest ? 0 : 1, Thickness)
931   Если (AnimInstance)
933     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
935       Вызывает AnimInstance->AnimDrawDebugLine(Segments[Idx].Key, Segments[Idx].Value, Color.ToFColor(true), false, -1.0f, Thickness, bDepthTest ? SDPG_World : SDPG_Foreground)
939   Если (AnimInstanceProxy)
941     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
943       Вызывает AnimInstanceProxy->AnimDrawDebugLine(Segments[Idx].Key, Segments[Idx].Value, Color.ToFColor(true), false, -1.0f, Thickness, bDepthTest ? SDPG_World : SDPG_Foreground)
948 Ветка препроцессора — #if ENABLE_VISUAL_LOG
949   Если (VisualLoggerObject)
951     Объявляет — FVisualLogEntry* CurrentEntry = nullptr;
952     Если (FVisualLogger::CheckVisualLogInputInternal(VisualLoggerObject, VisualLoggerCategory, VisualLoggerVerbosity, /*OutWorld=*/ nullptr, &CurrentEntry))
954       Объявляет — const uint16 IntegerThickness = Thickness == 0.0f ? 0 : FMath::CeilToInt(FMath::Max(2.0f * Thickness, 0.0f));
955       Объявляет — FVisualLogShapeElement Element(TEXT(""), Color.ToFColor(false), IntegerThickness, VisualLoggerCategory);
956       Записывает в Element.Type значение EVisualLoggerShapeElement::Segment
957       Записывает в Element.Verbosity значение VisualLoggerVerbosity
958       Вызывает Element.Points.Reserve(2 * Num)
959       Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
961         Вызывает Element.Points.Add(Segments[Idx].Key)
962         Вызывает Element.Points.Add(Segments[Idx].Value)
964       Вызывает CurrentEntry->ElementsToDraw.Add(Element)
967     Объявляет — const UWorld* VisualLoggerWorld = VisualLoggerObject->GetWorld();
969     Если (VisualLoggerWorld && IsInGameThread() && bVisualLoggerDrawToScene && (bVisualLoggerDrawToSceneWhileRecording || !FVisualLogger::IsRecording()))
971       Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
973         Вызывает ::DrawDebugLine(VisualLoggerWorld, Segments[Idx].Key, Segments[Idx].Value, Color.ToFColor(true), false, -1.0f, bDepthTest ? 0 : 1, Thickness)
979 Если (Canvas && IsInGameThread())
981   Вызывает UE::DrawDebugLibrary::Private::DrawLinesToCanvas(Canvas, CanvasScale, Segments, Color, Thickness)
984 Если (CanvasBuffer && IsInGameThread())
986   Вызывает CanvasBuffer->PrimitiveTypes.Add(1)
987   Вызывает CanvasBuffer->PrimitiveNums.Add(Num)
988   Вызывает CanvasBuffer->Colors.Add(Color)
989   Вызывает CanvasBuffer->Thicknesses.Add(Thickness)
990   Вызывает CanvasBuffer->LineSegments.Append(Segments)
```

<a id="sym-232200"></a>

## FDebugDrawer::VisualLoggerLogString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 994 · function

```
void FDebugDrawer::VisualLoggerLogString(const FStringView String,const FLinearColor & Color) const
```

AST · строки 994–1006

```
996 Ветка препроцессора — #if ENABLE_VISUAL_LOG
997   Если (VisualLoggerObject)
999     Объявляет — FVisualLogEntry* CurrentEntry = nullptr;
1000     Если (FVisualLogger::CheckVisualLogInputInternal(VisualLoggerObject, VisualLoggerCategory, VisualLoggerVerbosity, /*OutWorld=*/ nullptr, &CurrentEntry))
1002       Вызывает CurrentEntry->LogLines.Add(FVisualLogLine(VisualLoggerCategory, VisualLoggerVerbosity, FString(String)))
```

<a id="sym-232201"></a>

## FDebugDrawer::VisualLoggerDrawString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1008 · function

```
void FDebugDrawer::VisualLoggerDrawString(const FStringView String,const FVector & Location,const FLinearColor & Color) const
```

AST · строки 1008–1024

```
1010 Ветка препроцессора — #if ENABLE_VISUAL_LOG
1011   Если (VisualLoggerObject)
1013     Объявляет — FVisualLogEntry* CurrentEntry = nullptr;
1014     Если (FVisualLogger::CheckVisualLogInputInternal(VisualLoggerObject, VisualLoggerCategory, VisualLoggerVerbosity, /*OutWorld=*/ nullptr, &CurrentEntry))
1016       Объявляет — FVisualLogShapeElement Element(FString(String), Color.ToFColor(false), 0, VisualLoggerCategory);
1017       Записывает в Element.Type значение EVisualLoggerShapeElement::SinglePoint
1018       Записывает в Element.Verbosity значение VisualLoggerVerbosity
1019       Вызывает Element.Points.Add(Location)
1020       Вызывает CurrentEntry->ElementsToDraw.Add(Element)
```

<a id="sym-232202"></a>

## FDebugDrawer::CanvasDrawText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1026 · function

```
void FDebugDrawer::CanvasDrawText(const FVector2D & Location,const FText & Text,const FLinearColor & Color,const FDrawDebugCanvasTextSettings & Settings) const
```

AST · строки 1026–1042

```
1028 Если (Canvas && IsInGameThread())
1030   Вызывает UE::DrawDebugLibrary::Private::DrawTextToCanvas(Canvas, Location, Text, Color, Settings)
1033 Если (CanvasBuffer && IsInGameThread())
1035   Вызывает CanvasBuffer->PrimitiveTypes.Add(2)
1036   Вызывает CanvasBuffer->PrimitiveNums.Add(1)
1037   Вызывает CanvasBuffer->Colors.Add(Color)
1038   Вызывает CanvasBuffer->Thicknesses.Add(0.0f)
1039   Вызывает CanvasBuffer->Texts.Add({ Location, Text })
1040   Вызывает CanvasBuffer->TextSettings.Add(Settings)
```

<a id="sym-232203"></a>

## UDrawDebugLibrary::MakeNullDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1044 · function

```
FDebugDrawer UDrawDebugLibrary::MakeNullDebugDrawer()
```

Возвращает результат FDebugDrawer::MakeDebugDrawer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1044–1047

```
1046 Возвращает FDebugDrawer::MakeDebugDrawer()
```

<a id="sym-232204"></a>

## UDrawDebugLibrary::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1049 · function

```
FDebugDrawer UDrawDebugLibrary::MakeDebugDrawer(UObject * Object)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1049–1052

```
1051 Возвращает FDebugDrawer::MakeDebugDrawer(Object)
```

<a id="sym-232205"></a>

## UDrawDebugLibrary::MakeObjectDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1054 · function

```
FDebugDrawer UDrawDebugLibrary::MakeObjectDebugDrawer(UObject * Object)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает FDebugDrawer::MakeDebugDrawer(Object)
```

<a id="sym-232206"></a>

## UDrawDebugLibrary::MakeWorldDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1059 · function

```
FDebugDrawer UDrawDebugLibrary::MakeWorldDebugDrawer(UWorld * World)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами World. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1059–1062

```
1061 Возвращает FDebugDrawer::MakeDebugDrawer(World)
```

<a id="sym-232207"></a>

## UDrawDebugLibrary::MakeAnimInstanceDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1064 · function

```
FDebugDrawer UDrawDebugLibrary::MakeAnimInstanceDebugDrawer(UAnimInstance * AnimInstance)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами AnimInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1064–1067

```
1066 Возвращает FDebugDrawer::MakeDebugDrawer(AnimInstance)
```

<a id="sym-232208"></a>

## UDrawDebugLibrary::MakeAnimInstanceProxyDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1069 · function

```
FDebugDrawer UDrawDebugLibrary::MakeAnimInstanceProxyDebugDrawer(FAnimInstanceProxy * AnimInstanceProxy)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами AnimInstanceProxy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1069–1072

```
1071 Возвращает FDebugDrawer::MakeDebugDrawer(AnimInstanceProxy)
```

<a id="sym-232209"></a>

## UDrawDebugLibrary::MakePDIDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1074 · function

```
FDebugDrawer UDrawDebugLibrary::MakePDIDebugDrawer(FPrimitiveDrawInterface * PrimitiveDrawInterface)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами PrimitiveDrawInterface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1077

```
1076 Возвращает FDebugDrawer::MakeDebugDrawer(PrimitiveDrawInterface)
```

<a id="sym-232210"></a>

## UDrawDebugLibrary::MakeRigVMDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1079 · function

```
FDebugDrawer UDrawDebugLibrary::MakeRigVMDebugDrawer(FRigVMDrawInterface * InRigVMDrawInterface,const USceneComponent * InRigVMComponent)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами InRigVMDrawInterface, InRigVMComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1082

```
1081 Возвращает FDebugDrawer::MakeDebugDrawer(InRigVMDrawInterface, InRigVMComponent)
```

<a id="sym-232211"></a>

## UDrawDebugLibrary::MakeCanvasStructDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1084 · function

```
FDebugDrawer UDrawDebugLibrary::MakeCanvasStructDebugDrawer(FCanvas * InCanvas,const float InCanvasScale)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами InCanvas, InCanvasScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1087

```
1086 Возвращает FDebugDrawer::MakeDebugDrawer(InCanvas, InCanvasScale)
```

<a id="sym-232212"></a>

## UDrawDebugLibrary::MakeCanvasDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1089 · function

```
FDebugDrawer UDrawDebugLibrary::MakeCanvasDebugDrawer(UCanvas * InCanvas,const float InCanvasScale)
```

AST · строки 1089–1092

```
1091 Возвращает InCanvas ? FDebugDrawer::MakeDebugDrawer(InCanvas->Canvas, InCanvasScale) : FDebugDrawer::MakeDebugDrawer()
```

<a id="sym-232213"></a>

## UDrawDebugLibrary::MakeCanvasDebugDrawerFromBuffer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1094 · function

```
FDebugDrawer UDrawDebugLibrary::MakeCanvasDebugDrawerFromBuffer(const TSharedPtr<FDebugDrawerCanvasBuffer> & CanavsBuffer)
```

Возвращает результат FDebugDrawer::MakeDebugDrawer с аргументами CanavsBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1094–1097

```
1096 Возвращает FDebugDrawer::MakeDebugDrawer(CanavsBuffer)
```

<a id="sym-232214"></a>

## UDrawDebugLibrary::MakeVisualLoggerDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1099 · function

```
FDebugDrawer UDrawDebugLibrary::MakeVisualLoggerDebugDrawer(const UObject * Object,const FName Category,const EDrawDebugLogVerbosity Verbosity,const bool bDrawToScene,const bool bDrawToSceneWhileRecording)
```

Возвращает результат FDebugDrawer::MakeVisualLoggerDebugDrawer с аргументами Object, Category, Verbosity, bDrawToScene, bDrawToSceneWhileRecording. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1102

```
1101 Возвращает FDebugDrawer::MakeVisualLoggerDebugDrawer(Object, Category, Verbosity, bDrawToScene, bDrawToSceneWhileRecording)
```

<a id="sym-232215"></a>

## UDrawDebugLibrary::MakeVisualLoggerDebugDrawerFromObject

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1104 · function

```
FDebugDrawer UDrawDebugLibrary::MakeVisualLoggerDebugDrawerFromObject(const UObject * Object,const FName Category,const EDrawDebugLogVerbosity Verbosity,const bool bDrawToScene,const bool bDrawToSceneWhileRecording)
```

Возвращает результат FDebugDrawer::MakeVisualLoggerDebugDrawer с аргументами Object, Category, Verbosity, bDrawToScene, bDrawToSceneWhileRecording. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1104–1107

```
1106 Возвращает FDebugDrawer::MakeVisualLoggerDebugDrawer(Object, Category, Verbosity, bDrawToScene, bDrawToSceneWhileRecording)
```

<a id="sym-232216"></a>

## UDrawDebugLibrary::MakeVisualLoggerDebugDrawerFromObjectWithCategory

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1109 · function

```
FDebugDrawer UDrawDebugLibrary::MakeVisualLoggerDebugDrawerFromObjectWithCategory(const UObject * Object,const FLogCategoryBase & Category,const ELogVerbosity::Type Verbosity,const bool bDrawToScene,const bool bDrawToSceneWhileRecording)
```

Возвращает результат FDebugDrawer::MakeVisualLoggerDebugDrawer с аргументами Object, Category, Verbosity, bDrawToScene, bDrawToSceneWhileRecording. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1112

```
1111 Возвращает FDebugDrawer::MakeVisualLoggerDebugDrawer(Object, Category, Verbosity, bDrawToScene, bDrawToSceneWhileRecording)
```

<a id="sym-232217"></a>

## UDrawDebugLibrary::MakeScreenDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1114 · function

```
FDebugDrawer UDrawDebugLibrary::MakeScreenDebugDrawer(const float Scale)
```

Возвращает результат FDebugDrawer::MakeScreenDebugDrawer с аргументами Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1114–1117

```
1116 Возвращает FDebugDrawer::MakeScreenDebugDrawer(Scale)
```

<a id="sym-232218"></a>

## UDrawDebugLibrary::MakeMergedDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1119 · function

```
FDebugDrawer UDrawDebugLibrary::MakeMergedDebugDrawer(const TArray<FDebugDrawer> & DebugDrawers)
```

Возвращает результат FDebugDrawer::MakeMergedDebugDrawer с аргументами DebugDrawers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1122

```
1121 Возвращает FDebugDrawer::MakeMergedDebugDrawer(DebugDrawers)
```

<a id="sym-232219"></a>

## UDrawDebugLibrary::MakeMergedDebugDrawerArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1124 · function

```
FDebugDrawer UDrawDebugLibrary::MakeMergedDebugDrawerArrayView(const TArrayView<const FDebugDrawer> DebugDrawers)
```

Возвращает результат FDebugDrawer::MakeMergedDebugDrawer с аргументами DebugDrawers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1124–1127

```
1126 Возвращает FDebugDrawer::MakeMergedDebugDrawer(DebugDrawers)
```

<a id="sym-232220"></a>

## UDrawDebugLibrary::VisualLoggerLogString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1129 · function

```
void UDrawDebugLibrary::VisualLoggerLogString(const FDebugDrawer & Drawer,const FString & String,const FLinearColor Color)
```

Передаёт управление Drawer.VisualLoggerLogString с аргументами String, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1129–1132

```
1131 Вызывает Drawer.VisualLoggerLogString(String, Color)
```

<a id="sym-232221"></a>

## UDrawDebugLibrary::VisualLoggerLogStringView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1134 · function

```
void UDrawDebugLibrary::VisualLoggerLogStringView(const FDebugDrawer & Drawer,const FStringView String,const FLinearColor Color)
```

Передаёт управление Drawer.VisualLoggerLogString с аргументами String, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1134–1137

```
1136 Вызывает Drawer.VisualLoggerLogString(String, Color)
```

<a id="sym-232222"></a>

## UDrawDebugLibrary::VisualLoggerLogText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1139 · function

```
void UDrawDebugLibrary::VisualLoggerLogText(const FDebugDrawer & Drawer,const FText & Text,const FLinearColor Color)
```

AST · строки 1139–1142

```
1141 Вызывает Drawer.VisualLoggerLogString(Text.ToString(), Color)
```

<a id="sym-232223"></a>

## UDrawDebugLibrary::DrawDebugCanvasText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1144 · function

```
void UDrawDebugLibrary::DrawDebugCanvasText(const FDebugDrawer & Drawer,const FVector2D & Location,const FText & Text,const FLinearColor Color,const FDrawDebugCanvasTextSettings & Settings)
```

Передаёт управление Drawer.CanvasDrawText с аргументами Location, Text, Color, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 1144–1147

```
1146 Вызывает Drawer.CanvasDrawText(Location, Text, Color, Settings)
```

<a id="sym-232224"></a>

## UDrawDebugLibrary::DrawDebugCanvasString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1149 · function

```
void UDrawDebugLibrary::DrawDebugCanvasString(const FDebugDrawer & Drawer,const FVector2D & Location,const FString & String,const FLinearColor Color,const FDrawDebugCanvasTextSettings & Settings)
```

AST · строки 1149–1152

```
1151 Вызывает Drawer.CanvasDrawText(Location, FText::FromString(String), Color, Settings)
```

<a id="sym-232225"></a>

## UDrawDebugLibrary::DrawDebugCanvasStringView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1154 · function

```
void UDrawDebugLibrary::DrawDebugCanvasStringView(const FDebugDrawer & Drawer,const FVector2D & Location,const FStringView String,const FLinearColor Color,const FDrawDebugCanvasTextSettings & Settings)
```

AST · строки 1154–1157

```
1156 Вызывает Drawer.CanvasDrawText(Location, FText::FromStringView(String), Color, Settings)
```

<a id="sym-232226"></a>

## UDrawDebugLibrary::DrawDebugCanvasName

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1159 · function

```
void UDrawDebugLibrary::DrawDebugCanvasName(const FDebugDrawer & Drawer,const FVector2D & Location,const FName & Name,const FLinearColor Color,const FDrawDebugCanvasTextSettings & Settings)
```

AST · строки 1159–1162

```
1161 Вызывает Drawer.CanvasDrawText(Location, FText::FromName(Name), Color, Settings)
```

<a id="sym-232227"></a>

## UDrawDebugLibrary::MakeLinearlySpacedFloatArray

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1164 · function

```
void UDrawDebugLibrary::MakeLinearlySpacedFloatArray(TArray<float> & OutValues,const float Start,const float Stop,const int32 Num)
```

AST · строки 1164–1168

```
1166 Вызывает OutValues.SetNumUninitialized(Num)
1167 Вызывает MakeLinearlySpacedFloatArrayView(OutValues, Start, Stop)
```

<a id="sym-232228"></a>

## UDrawDebugLibrary::MakeLinearlySpacedFloatArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1170 · function

```
void UDrawDebugLibrary::MakeLinearlySpacedFloatArrayView(TArrayView<float> OutValues,const float Start,const float Stop)
```

AST · строки 1170–1186

```
1172 Объявляет — const int32 Num = OutValues.Num();
1174 Если (Num == 0)
1174   Завершает вызов без значения
1176 Если (Num == 1)
1178   Записывает в OutValues[0] значение Start
1179   Завершает вызов без значения
1182 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1184   Записывает в OutValues[Idx] значение Start + (Stop - Start) * ((float)(Idx) / (Num - 1))
```

<a id="sym-232229"></a>

## UDrawDebugLibrary::AddToFloatHistoryArray

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1188 · function

```
void UDrawDebugLibrary::AddToFloatHistoryArray(TArray<float> & InOutValues,const float NewValue,const int32 MaxHistoryNum)
```

AST · строки 1188–1212

```
1190 Если (MaxHistoryNum <= 0)
1192   Вызывает InOutValues.Empty()
1193   Завершает вызов без значения
1196 Объявляет — const int32 Shift = InOutValues.Num() - MaxHistoryNum + 1;
1198 Если (Shift > 0)
1200   Цикл — for (int32 Idx = 0; Idx < InOutValues.Num() - Shift; Idx++)
1202     Записывает в InOutValues[Idx] значение InOutValues[Idx + Shift]
1205   Вызывает InOutValues.SetNum(MaxHistoryNum)
1206   Записывает в InOutValues.Last() значение NewValue
1208 Иначе
1210   Вызывает InOutValues.Add(NewValue)
```

<a id="sym-232230"></a>

## UDrawDebugLibrary::AddToVectorHistoryArray

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1214 · function

```
void UDrawDebugLibrary::AddToVectorHistoryArray(TArray<FVector> & InOutValues,const FVector NewValue,const int32 MaxHistoryNum)
```

AST · строки 1214–1238

```
1216 Если (MaxHistoryNum <= 0)
1218   Вызывает InOutValues.Empty()
1219   Завершает вызов без значения
1222 Объявляет — const int32 Shift = InOutValues.Num() - MaxHistoryNum + 1;
1224 Если (Shift > 0)
1226   Цикл — for (int32 Idx = 0; Idx < InOutValues.Num() - Shift; Idx++)
1228     Записывает в InOutValues[Idx] значение InOutValues[Idx + Shift]
1231   Вызывает InOutValues.SetNum(MaxHistoryNum)
1232   Записывает в InOutValues.Last() значение NewValue
1234 Иначе
1236   Вызывает InOutValues.Add(NewValue)
```

<a id="sym-232231"></a>

## UDrawDebugLibrary::AddToNameHistoryArray

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1240 · function

```
void UDrawDebugLibrary::AddToNameHistoryArray(TArray<FName> & InOutValues,const FName NewValue,const int32 MaxHistoryNum)
```

AST · строки 1240–1264

```
1242 Если (MaxHistoryNum <= 0)
1244   Вызывает InOutValues.Empty()
1245   Завершает вызов без значения
1248 Объявляет — const int32 Shift = InOutValues.Num() - MaxHistoryNum + 1;
1250 Если (Shift > 0)
1252   Цикл — for (int32 Idx = 0; Idx < InOutValues.Num() - Shift; Idx++)
1254     Записывает в InOutValues[Idx] значение InOutValues[Idx + Shift]
1257   Вызывает InOutValues.SetNum(MaxHistoryNum)
1258   Записывает в InOutValues.Last() значение NewValue
1260 Иначе
1262   Вызывает InOutValues.Add(NewValue)
```

<a id="sym-232232"></a>

## UDrawDebugLibrary::DrawDebugLocalOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1266 · function

```
void UDrawDebugLibrary::DrawDebugLocalOffset(FVector & OutLocation,FRotator & OutRotation,const FVector DrawLocation,const FRotator DrawRotation,const FVector DrawOffset)
```

AST · строки 1266–1275

```
1273 Записывает в OutLocation значение DrawLocation + DrawRotation.RotateVector(DrawOffset)
1274 Записывает в OutRotation значение DrawRotation
```

<a id="sym-232233"></a>

## UDrawDebugLibrary::DrawDebugOrientUprightToFloor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1277 · function

```
void UDrawDebugLibrary::DrawDebugOrientUprightToFloor(FVector & OutLocation,FRotator & OutRotation,const FVector DrawWorldLocation,const FVector DrawUprightOffset)
```

AST · строки 1277–1286

```
1283 Объявляет — const FQuat Reorientation = FQuat::MakeFromRotationVector(FVector(0.0f, +UE_PI / 2, 0.0f));
1284 Записывает в OutLocation значение DrawWorldLocation + Reorientation.RotateVector(DrawUprightOffset)
1285 Записывает в OutRotation значение Reorientation.Rotator()
```

<a id="sym-232234"></a>

## UDrawDebugLibrary::DrawDebugOrientFloorToUpright

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1288 · function

```
void UDrawDebugLibrary::DrawDebugOrientFloorToUpright(FVector & OutLocation,FRotator & OutRotation,const FVector DrawWorldLocation,const FVector DrawFloorOffset)
```

AST · строки 1288–1297

```
1294 Объявляет — const FQuat Reorientation = FQuat::MakeFromRotationVector(FVector(0.0f, -UE_PI / 2, 0.0f));
1295 Записывает в OutLocation значение DrawWorldLocation + Reorientation.RotateVector(DrawFloorOffset)
1296 Записывает в OutRotation значение Reorientation.Rotator()
```

<a id="sym-232235"></a>

## UDrawDebugLibrary::DrawDebugOrientUprightToCamera

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1299 · function

```
void UDrawDebugLibrary::DrawDebugOrientUprightToCamera(FVector & OutLocation,FRotator & OutRotation,const FVector DrawWorldLocation,const FVector DrawUprightOffset,const FRotator CameraRotation,const bool bUseOnlyYaw)
```

AST · строки 1299–1311

```
1307 Объявляет — const FRotator ActualCameraRotation = bUseOnlyYaw ? FRotator(0.0f, CameraRotation.Yaw, 0.0f) : CameraRotation;
1309 Записывает в OutLocation значение DrawWorldLocation + ActualCameraRotation.RotateVector(DrawUprightOffset)
1310 Записывает в OutRotation значение ActualCameraRotation
```

<a id="sym-232236"></a>

## UDrawDebugLibrary::DrawDebugOrientFloorToCamera

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1313 · function

```
void UDrawDebugLibrary::DrawDebugOrientFloorToCamera(FVector & OutLocation,FRotator & OutRotation,const FVector DrawWorldLocation,const FVector DrawFloorOffset,const FRotator CameraRotation,const bool bUseOnlyYaw)
```

AST · строки 1313–1327

```
1321 Объявляет — const FQuat Reorientation = FQuat::MakeFromRotationVector(FVector(0.0f, -UE_PI / 2, 0.0f));
1322 Объявляет — const FRotator ActualCameraRotation = bUseOnlyYaw ? FRotator(0.0f, CameraRotation.Yaw, 0.0f) : CameraRotation;
1323 Объявляет — const FQuat FinalRotation = ActualCameraRotation.Quaternion() * Reorientation;
1325 Записывает в OutLocation значение DrawWorldLocation + FinalRotation.RotateVector(DrawFloorOffset)
1326 Записывает в OutRotation значение FinalRotation.Rotator()
```

<a id="sym-232237"></a>

## UDrawDebugLibrary::DrawDebugOrientUprightToCanvas

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1329 · function

```
void UDrawDebugLibrary::DrawDebugOrientUprightToCanvas(FVector & OutLocation,FRotator & OutRotation,const FVector2D DrawCanvasLocation)
```

AST · строки 1329–1337

```
1334 Объявляет — const FQuat Reorientation = FQuat::MakeFromRotationVector(FVector(+UE_PI / 2, 0.0f, 0.0f)) * FQuat::MakeFromRotationVector(FVector(0.0f, 0.0f, -UE_PI / 2));
1335 Записывает в OutLocation значение FVector(DrawCanvasLocation.X, DrawCanvasLocation.Y, 0.0f)
1336 Записывает в OutRotation значение Reorientation.Rotator()
```

<a id="sym-232238"></a>

## FDrawDebugPointStyle::FDrawDebugPointStyle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1339 · function

```
FDrawDebugPointStyle::FDrawDebugPointStyle(const FLinearColor InColor,const float InThickness)
```

AST · строки 1339–1344

```
1342 Инициализирует — : Color(InColor) , Thickness(InThickness)
1344 Пустое тело функции.
```

<a id="sym-232239"></a>

## FDrawDebugLineStyle::FDrawDebugLineStyle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1346 · function

```
FDrawDebugLineStyle::FDrawDebugLineStyle(const FLinearColor InColor,const float InThickness,const EDrawDebugLineType InLineType,const float InDashWidth,const float InDashSpacing,const float InDotSpacing)
```

AST · строки 1346–1359

```
1353 Инициализирует — : Color(InColor) , Thickness(InThickness) , LineType(InLineType) , DashWidth(InDashWidth) , DashSpacing(InDashSpacing) , DotSpacing(InDotSpacing)
1359 Пустое тело функции.
```

<a id="sym-232240"></a>

## UDrawDebugLibrary::MakeDrawDebugPointStyleFromColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1361 · function

```
FDrawDebugPointStyle UDrawDebugLibrary::MakeDrawDebugPointStyleFromColor(const FLinearColor & Color)
```

AST · строки 1361–1366

```
1363 Объявляет — FDrawDebugPointStyle Out;
1364 Записывает в Out.Color значение Color
1365 Возвращает Out
```

<a id="sym-232241"></a>

## UDrawDebugLibrary::MakeDrawDebugPointStyleFromColorAndThickness

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1368 · function

```
FDrawDebugPointStyle UDrawDebugLibrary::MakeDrawDebugPointStyleFromColorAndThickness(const FLinearColor Color,const float Thickness)
```

AST · строки 1368–1374

```
1370 Объявляет — FDrawDebugPointStyle Out;
1371 Записывает в Out.Color значение Color
1372 Записывает в Out.Thickness значение Thickness
1373 Возвращает Out
```

<a id="sym-232242"></a>

## UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1376 · function

```
FDrawDebugLineStyle UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(const FLinearColor & Color)
```

AST · строки 1376–1381

```
1378 Объявляет — FDrawDebugLineStyle Out;
1379 Записывает в Out.Color значение Color
1380 Возвращает Out
```

<a id="sym-232243"></a>

## UDrawDebugLibrary::MakeDrawDebugLineStyleFromColorAndThickness

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1383 · function

```
FDrawDebugLineStyle UDrawDebugLibrary::MakeDrawDebugLineStyleFromColorAndThickness(const FLinearColor Color,const float Thickness)
```

AST · строки 1383–1389

```
1385 Объявляет — FDrawDebugLineStyle Out;
1386 Записывает в Out.Color значение Color
1387 Записывает в Out.Thickness значение Thickness
1388 Возвращает Out
```

<a id="sym-232244"></a>

## UDrawDebugLibrary::DrawDebugPointStyleFromLineStyle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1391 · function

```
FDrawDebugPointStyle UDrawDebugLibrary::DrawDebugPointStyleFromLineStyle(const FDrawDebugLineStyle & LineStyle)
```

AST · строки 1391–1397

```
1393 Объявляет — FDrawDebugPointStyle Out;
1394 Записывает в Out.Color значение LineStyle.Color
1395 Записывает в Out.Thickness значение LineStyle.Thickness
1396 Возвращает Out
```

<a id="sym-232245"></a>

## UDrawDebugLibrary::DrawDebugLineStyleFromPointStyle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1399 · function

```
FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleFromPointStyle(const FDrawDebugPointStyle & PointStyle)
```

AST · строки 1399–1405

```
1401 Объявляет — FDrawDebugLineStyle Out;
1402 Записывает в Out.Color значение PointStyle.Color
1403 Записывает в Out.Thickness значение PointStyle.Thickness
1404 Возвращает Out
```

<a id="sym-232246"></a>

## UDrawDebugLibrary::DrawDebugPointStyleColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1407 · function

```
FLinearColor UDrawDebugLibrary::DrawDebugPointStyleColor(const FDrawDebugPointStyle & PointStyle)
```

AST · строки 1407–1410

```
1409 Возвращает PointStyle.Color
```

<a id="sym-232247"></a>

## UDrawDebugLibrary::DrawDebugLineStyleColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1412 · function

```
FLinearColor UDrawDebugLibrary::DrawDebugLineStyleColor(const FDrawDebugLineStyle & LineStyle)
```

AST · строки 1412–1415

```
1414 Возвращает LineStyle.Color
```

<a id="sym-232248"></a>

## UDrawDebugLibrary::DrawDebugLineStyleWithColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1417 · function

```
FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleWithColor(const FDrawDebugLineStyle & LineStyle,const FLinearColor Color)
```

AST · строки 1417–1422

```
1419 Объявляет — FDrawDebugLineStyle Out = LineStyle;
1420 Записывает в Out.Color значение Color
1421 Возвращает Out
```

<a id="sym-232249"></a>

## UDrawDebugLibrary::DrawDebugLineStyleWithColorNoOpacity

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1424 · function

```
FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleWithColorNoOpacity(const FDrawDebugLineStyle & LineStyle,const FLinearColor Color)
```

AST · строки 1424–1431

```
1426 Объявляет — FDrawDebugLineStyle Out = LineStyle;
1427 Записывает в Out.Color.R значение Color.R
1428 Записывает в Out.Color.G значение Color.G
1429 Записывает в Out.Color.B значение Color.B
1430 Возвращает Out
```

<a id="sym-232250"></a>

## UDrawDebugLibrary::DrawDebugLineStyleWithThickness

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1433 · function

```
FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleWithThickness(const FDrawDebugLineStyle & LineStyle,const float Thickness)
```

AST · строки 1433–1438

```
1435 Объявляет — FDrawDebugLineStyle Out = LineStyle;
1436 Записывает в Out.Thickness значение Thickness
1437 Возвращает Out
```

<a id="sym-232251"></a>

## UDrawDebugLibrary::DrawDebugLineStyleWithType

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1440 · function

```
FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleWithType(const FDrawDebugLineStyle & LineStyle,const EDrawDebugLineType LineType)
```

AST · строки 1440–1445

```
1442 Объявляет — FDrawDebugLineStyle Out = LineStyle;
1443 Записывает в Out.LineType значение LineType
1444 Возвращает Out
```

<a id="sym-232252"></a>

## UDrawDebugLibrary::DrawDebugPoint

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1447 · function

```
void UDrawDebugLibrary::DrawDebugPoint(const FDebugDrawer & Drawer,const FVector & Location,const FDrawDebugPointStyle & PointStyle,const bool bDepthTest)
```

Передаёт управление DrawDebugPointsArrayView с аргументами Drawer, { Location }, PointStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 1447–1450

```
1449 Вызывает DrawDebugPointsArrayView(Drawer, { Location }, PointStyle, bDepthTest)
```

<a id="sym-232253"></a>

## UDrawDebugLibrary::DrawDebugPoints

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1452 · function

```
void UDrawDebugLibrary::DrawDebugPoints(const FDebugDrawer & Drawer,const TArray<FVector> & Locations,const FDrawDebugPointStyle & PointStyle,const bool bDepthTest)
```

Передаёт управление DrawDebugPointsArrayView с аргументами Drawer, Locations, PointStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 1452–1455

```
1454 Вызывает DrawDebugPointsArrayView(Drawer, Locations, PointStyle, bDepthTest)
```

<a id="sym-232254"></a>

## UDrawDebugLibrary::DrawDebugPointsArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1457 · function

```
void UDrawDebugLibrary::DrawDebugPointsArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const FDrawDebugPointStyle & PointStyle,const bool bDepthTest)
```

Передаёт управление Drawer.DrawPoints с аргументами Locations, PointStyle.Color, PointStyle.Thickness, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 1457–1460

```
1459 Вызывает Drawer.DrawPoints(Locations, PointStyle.Color, PointStyle.Thickness, bDepthTest)
```

<a id="sym-232255"></a>

## UDrawDebugLibrary::DrawDebugLine

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1462 · function

```
void UDrawDebugLibrary::DrawDebugLine(const FDebugDrawer & Drawer,const FVector & StartLocation,const FVector & EndLocation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest)
```

Передаёт управление DrawDebugLinesArrayView с аргументами Drawer, { StartLocation }, { EndLocation }, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 1462–1465

```
1464 Вызывает DrawDebugLinesArrayView(Drawer, { StartLocation }, { EndLocation }, LineStyle, bDepthTest)
```

<a id="sym-232256"></a>

## UDrawDebugLibrary::DrawDebugLines

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1467 · function

```
void UDrawDebugLibrary::DrawDebugLines(const FDebugDrawer & Drawer,const TArray<FVector> & StartLocations,const TArray<FVector> & EndLocations,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest)
```

Передаёт управление DrawDebugLinesArrayView с аргументами Drawer, StartLocations, EndLocations, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 1467–1470

```
1469 Вызывает DrawDebugLinesArrayView(Drawer, StartLocations, EndLocations, LineStyle, bDepthTest)
```

<a id="sym-232257"></a>

## UDrawDebugLibrary::DrawDebugLinesArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1472 · function

```
void UDrawDebugLibrary::DrawDebugLinesArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> StartLocations,const TArrayView<const FVector> EndLocations,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest)
```

AST · строки 1472–1483

```
1474 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<64>> Segments;
1475 Объявляет — const int32 Num = FMath::Min(StartLocations.Num(), EndLocations.Num());
1476 Вызывает Segments.SetNumUninitialized(Num)
1477 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1479   Записывает в Segments[Idx] значение { StartLocations[Idx], EndLocations[Idx] }
1482 Вызывает DrawDebugLinesPairsArrayView(Drawer, Segments, LineStyle, bDepthTest)
```

<a id="sym-232258"></a>

## UDrawDebugLibrary::DrawDebugLinesPairsArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1485 · function

```
void UDrawDebugLibrary::DrawDebugLinesPairsArrayView(const FDebugDrawer & Drawer,const TArrayView<const TPair<FVector,FVector>> Segments,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest)
```

AST · строки 1485–1550

```
1487 Объявляет — const float SafeThickness = FMath::Max(LineStyle.Thickness + 1.0f, 0.0f);
1489 Выбор ветви — switch (LineStyle.LineType)
1492   Ветка EDrawDebugLineType::Solid
1494     Вызывает Drawer.DrawLines(Segments, LineStyle.Color, LineStyle.Thickness, bDepthTest)
1495     Завершает вызов без значения
1498   Ветка EDrawDebugLineType::Dotted
1500     Объявляет — const float SafeDotSpacing = FMath::Max(LineStyle.DotSpacing, 1.0f);
1501     Объявляет — TArray<FVector> Dots;
1503     Объявляет — float Dist = 0.0f;
1504     Объявляет — const int32 Num = Segments.Num();
1505     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1507       Объявляет — const FVector Start = Segments[Idx].Key;
1508       Объявляет — const FVector End = Segments[Idx].Value;
1509       Объявляет — const FVector Direction = (End - Start).GetSafeNormal();
1510       Объявляет — const float Length = FMath::Max((End - Start).Length(), UE_SMALL_NUMBER);
1511       Цикл — for (; Dist < Length; Dist += SafeDotSpacing * SafeThickness)
1513         Вызывает Dots.Add(Start + Direction * Dist)
1515       Записывает в Dist значение FMath::Fmod(Dist, Length)
1518     Вызывает Drawer.DrawPoints(Dots, LineStyle.Color, LineStyle.Thickness, bDepthTest)
1519     Завершает вызов без значения
1522   Ветка EDrawDebugLineType::Dashed
1524     Объявляет — const float SafeDashSpacing = FMath::Max(LineStyle.DashSpacing, 1.0f);
1525     Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<64>> Dashes;
1527     Объявляет — float Dist = 0.0f;
1528     Объявляет — const int32 Num = Segments.Num();
1529     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1531       Объявляет — const FVector Start = Segments[Idx].Key;
1532       Объявляет — const FVector End = Segments[Idx].Value;
1533       Объявляет — const FVector Direction = (End - Start).GetSafeNormal();
1534       Объявляет — const float Length = FMath::Max((End - Start).Length(), UE_SMALL_NUMBER);
1535       Цикл — for (; Dist < Length; Dist += LineStyle.DashWidth + SafeDashSpacing * SafeThickness)
1537         Вызывает Dashes.Add({ Start + Direction * FMath::Clamp(Dist, 0.0f, Length), Start + Direction * FMath::Clamp(Dist + LineStyle.DashWidth, 0.0f, Length) })
1541       Записывает в Dist значение FMath::Fmod(Dist, Length)
1544     Вызывает Drawer.DrawLines(Dashes, LineStyle.Color, LineStyle.Thickness, bDepthTest)
1545     Завершает вызов без значения
1548   Ветка default
1548     Вызывает checkNoEntry()
```

<a id="sym-232259"></a>

## UDrawDebugLibrary::DrawDebugTriangularBasePyramid

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1553 · function

```
void UDrawDebugLibrary::DrawDebugTriangularBasePyramid(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Length,const float Width)
```

AST · строки 1553–1568

```
1555 Объявляет — const FVector V0 = Location + Rotation.RotateVector(FVector(0, 0, Length/2));
1556 Объявляет — const FVector V1 = Location + Rotation.RotateVector(FVector(-Width / 4 * FMath::Sqrt(3.0f), -Width / 2, -Length / 2));
1557 Объявляет — const FVector V2 = Location + Rotation.RotateVector(FVector(-Width / 4 * FMath::Sqrt(3.0f), +Width / 2, -Length / 2));
1558 Объявляет — const FVector V3 = Location + Rotation.RotateVector(FVector(+Width / 4 * FMath::Sqrt(3.0f), 0.0f, -Length / 2));
1560 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { V0, V1 }, { V0, V2 }, { V0, V3 }, { V1, V2 }, { V2, V3 }, { V3, V1 }, }, LineStyle, bDepthTest)
```

<a id="sym-232260"></a>

## UDrawDebugLibrary::DrawDebugSquareBasePyramid

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1570 · function

```
void UDrawDebugLibrary::DrawDebugSquareBasePyramid(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Length,const float Width)
```

AST · строки 1570–1588

```
1572 Объявляет — const FVector V0 = Location + Rotation.RotateVector(FVector(0, 0, Length / 2));
1573 Объявляет — const FVector V1 = Location + Rotation.RotateVector(FVector(-Width / 2, -Width / 2, -Length / 2));
1574 Объявляет — const FVector V2 = Location + Rotation.RotateVector(FVector(-Width / 2, +Width / 2, -Length / 2));
1575 Объявляет — const FVector V3 = Location + Rotation.RotateVector(FVector(+Width / 2, +Width / 2, -Length / 2));
1576 Объявляет — const FVector V4 = Location + Rotation.RotateVector(FVector(+Width / 2, -Width / 2, -Length / 2));
1578 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { V0, V1 }, { V0, V2 }, { V0, V3 }, { V0, V4 }, { V1, V2 }, { V2, V3 }, { V3, V4 }, { V4, V1 }, }, LineStyle, bDepthTest)
```

<a id="sym-232261"></a>

## UDrawDebugLibrary::DrawDebugCone

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1590 · function

```
void UDrawDebugLibrary::DrawDebugCone(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Length,const float Radius,const int32 Segments)
```

AST · строки 1590–1608

```
1592 Объявляет — const int32 Num = FMath::Max(Segments, 2);
1594 Объявляет — const FVector Peak = Location + Rotation.RotateVector(FVector(0, 0, Length / 2));
1596 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<9 * 2>> LineSegments;
1597 Вызывает LineSegments.Reserve(Num * 2)
1599 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
1601   Объявляет — const FVector V0 = FVector(Radius * FMath::Sin(UE_TWO_PI * (float)(Idx + 0) / Num), Radius * FMath::Cos(UE_TWO_PI * (float)(Idx + 0) / Num), -Length / 2);
1602   Объявляет — const FVector V1 = FVector(Radius * FMath::Sin(UE_TWO_PI * (float)(Idx + 1) / Num), Radius * FMath::Cos(UE_TWO_PI * (float)(Idx + 1) / Num), -Length / 2);
1603   Вызывает LineSegments.Add({ Peak, Location + Rotation.RotateVector(V0) })
1604   Вызывает LineSegments.Add({ Location + Rotation.RotateVector(V0), Location + Rotation.RotateVector(V1) })
1607 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232262"></a>

## UDrawDebugLibrary::DrawDebugConeLookAt

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1610 · function

```
void UDrawDebugLibrary::DrawDebugConeLookAt(const FDebugDrawer & Drawer,const FVector & Location,const FVector & Direction,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Length,const float Angle,const int32 Segments)
```

AST · строки 1610–1616

```
1612 Объявляет — const FRotator ConeRotation = (Direction.Rotation().Quaternion() * FQuat::MakeFromRotationVector(FVector(0.0f, -UE_PI / 2.0f, 0.0f))).Rotator();
1613 Объявляет — const FVector ConeLocation = Location + Direction.GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector) * Length / 2.0f;
1614 Объявляет — const float ConeRadius = Length * FMath::Tan(FMath::DegreesToRadians(Angle));
1615 Вызывает DrawDebugCone(Drawer, ConeLocation, ConeRotation, LineStyle, bDepthTest, Length, ConeRadius, Segments)
```

<a id="sym-232263"></a>

## UDrawDebugLibrary::DrawDebugArc

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1618 · function

```
void UDrawDebugLibrary::DrawDebugArc(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const int32 Segments)
```

AST · строки 1618–1633

```
1620 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<17>> LineSegments;
1621 Вызывает LineSegments.Reserve(Segments)
1623 Цикл — for (int32 SegmentIdx = 0; SegmentIdx < Segments; SegmentIdx++)
1625   Объявляет — const float Angle0 = (((float)SegmentIdx + 0) / Segments) * FMath::DegreesToRadians(Angle);
1626   Объявляет — const float Angle1 = (((float)SegmentIdx + 1) / Segments) * FMath::DegreesToRadians(Angle);
1627   Объявляет — const FVector Location0 = Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(Angle0), FMath::Sin(Angle0), 0.0f));
1628   Объявляет — const FVector Location1 = Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(Angle1), FMath::Sin(Angle1), 0.0f));
1629   Вызывает LineSegments.Add({ Location0, Location1 })
1632 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232264"></a>

## UDrawDebugLibrary::DrawDebugCircle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1635 · function

```
void UDrawDebugLibrary::DrawDebugCircle(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const int32 Segments)
```

AST · строки 1635–1638

```
1637 Вызывает DrawDebugArc(Drawer, Location, Rotation, 360.0f, LineStyle, bDepthTest, Radius, FMath::Max(Segments, 3))
```

<a id="sym-232265"></a>

## UDrawDebugLibrary::DrawDebugCircleTick

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1640 · function

```
void UDrawDebugLibrary::DrawDebugCircleTick(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const float Length,bool bInside)
```

Передаёт управление DrawDebugCircleTicksArrayView с аргументами Drawer, Location, Rotation, { Angle }, LineStyle, bDepthTest, Radius, Length, bInside. Сам вызов записан как отдельная инструкция.

AST · строки 1640–1643

```
1642 Вызывает DrawDebugCircleTicksArrayView(Drawer, Location, Rotation, { Angle }, LineStyle, bDepthTest, Radius, Length, bInside)
```

<a id="sym-232266"></a>

## UDrawDebugLibrary::DrawDebugCircleTicks

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1645 · function

```
void UDrawDebugLibrary::DrawDebugCircleTicks(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArray<float> & Angles,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const float Length,bool bInside)
```

Передаёт управление DrawDebugCircleTicksArrayView с аргументами Drawer, Location, Rotation, Angles, LineStyle, bDepthTest, Radius, Length, bInside. Сам вызов записан как отдельная инструкция.

AST · строки 1645–1648

```
1647 Вызывает DrawDebugCircleTicksArrayView(Drawer, Location, Rotation, Angles, LineStyle, bDepthTest, Radius, Length, bInside)
```

<a id="sym-232267"></a>

## UDrawDebugLibrary::DrawDebugCircleTicksArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1650 · function

```
void UDrawDebugLibrary::DrawDebugCircleTicksArrayView(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArrayView<const float> Angles,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const float Length,bool bInside)
```

AST · строки 1650–1667

```
1652 Объявляет — const int32 TickNum = Angles.Num();
1654 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<17>> LineSegments;
1655 Вызывает LineSegments.Reserve(TickNum)
1657 Цикл — for (int32 TickIdx = 0; TickIdx < TickNum; TickIdx++)
1659   Объявляет — const float Angle = Angles[TickIdx];
1660   Объявляет — const float Offset = bInside ? -Length : +Length;
1661   Объявляет — const FVector Start = Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(FMath::DegreesToRadians(Angle)), FMath::Sin(FMath::DegreesToRadians(Angle)), 0.0f));
1662   Объявляет — const FVector End = Location + Rotation.RotateVector((Radius + Offset) * FVector(FMath::Cos(FMath::DegreesToRadians(Angle)), FMath::Sin(FMath::DegreesToRadians(Angle)), 0.0f));
1663   Вызывает LineSegments.Add({ Start, End })
1666 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232268"></a>

## UDrawDebugLibrary::DrawDebugTriangle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1669 · function

```
void UDrawDebugLibrary::DrawDebugTriangle(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 3. Сам вызов записан как отдельная инструкция.

AST · строки 1669–1672

```
1671 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 3)
```

<a id="sym-232269"></a>

## UDrawDebugLibrary::DrawDebugSquare

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1674 · function

```
void UDrawDebugLibrary::DrawDebugSquare(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float HalfLength)
```

AST · строки 1674–1687

```
1676 Объявляет — const FVector V0 = Location + Rotation.RotateVector(HalfLength * FVector(+1, +1, 0));
1677 Объявляет — const FVector V1 = Location + Rotation.RotateVector(HalfLength * FVector(-1, +1, 0));
1678 Объявляет — const FVector V2 = Location + Rotation.RotateVector(HalfLength * FVector(-1, -1, 0));
1679 Объявляет — const FVector V3 = Location + Rotation.RotateVector(HalfLength * FVector(+1, -1, 0));
1681 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { V0, V1 }, { V1, V2 }, { V2, V3 }, { V3, V0 }, }, LineStyle, bDepthTest)
```

<a id="sym-232270"></a>

## UDrawDebugLibrary::DrawDebugCross

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1689 · function

```
void UDrawDebugLibrary::DrawDebugCross(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float HalfLength)
```

AST · строки 1689–1700

```
1691 Объявляет — const FVector V0 = Location + Rotation.RotateVector(HalfLength * FVector(+1, +1, 0));
1692 Объявляет — const FVector V1 = Location + Rotation.RotateVector(HalfLength * FVector(-1, +1, 0));
1693 Объявляет — const FVector V2 = Location + Rotation.RotateVector(HalfLength * FVector(-1, -1, 0));
1694 Объявляет — const FVector V3 = Location + Rotation.RotateVector(HalfLength * FVector(+1, -1, 0));
1696 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { V0, V2 }, { V1, V3 }, }, LineStyle, bDepthTest)
```

<a id="sym-232271"></a>

## UDrawDebugLibrary::DrawDebugDiamond

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1702 · function

```
void UDrawDebugLibrary::DrawDebugDiamond(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 4. Сам вызов записан как отдельная инструкция.

AST · строки 1702–1705

```
1704 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 4)
```

<a id="sym-232272"></a>

## UDrawDebugLibrary::DrawDebugPentagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1707 · function

```
void UDrawDebugLibrary::DrawDebugPentagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 5. Сам вызов записан как отдельная инструкция.

AST · строки 1707–1710

```
1709 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 5)
```

<a id="sym-232273"></a>

## UDrawDebugLibrary::DrawDebugHexagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1712 · function

```
void UDrawDebugLibrary::DrawDebugHexagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 6. Сам вызов записан как отдельная инструкция.

AST · строки 1712–1715

```
1714 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 6)
```

<a id="sym-232274"></a>

## UDrawDebugLibrary::DrawDebugHeptagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1717 · function

```
void UDrawDebugLibrary::DrawDebugHeptagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 7. Сам вызов записан как отдельная инструкция.

AST · строки 1717–1720

```
1719 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 7)
```

<a id="sym-232275"></a>

## UDrawDebugLibrary::DrawDebugOctagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1722 · function

```
void UDrawDebugLibrary::DrawDebugOctagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 8. Сам вызов записан как отдельная инструкция.

AST · строки 1722–1725

```
1724 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 8)
```

<a id="sym-232276"></a>

## UDrawDebugLibrary::DrawDebugNonagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1727 · function

```
void UDrawDebugLibrary::DrawDebugNonagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 9. Сам вызов записан как отдельная инструкция.

AST · строки 1727–1730

```
1729 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 9)
```

<a id="sym-232277"></a>

## UDrawDebugLibrary::DrawDebugDecagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1732 · function

```
void UDrawDebugLibrary::DrawDebugDecagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 10. Сам вызов записан как отдельная инструкция.

AST · строки 1732–1735

```
1734 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, 10)
```

<a id="sym-232278"></a>

## UDrawDebugLibrary::DrawDebugRegularPolygon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1737 · function

```
void UDrawDebugLibrary::DrawDebugRegularPolygon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const int32 Sides)
```

Передаёт управление DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Sides. Сам вызов записан как отдельная инструкция.

AST · строки 1737–1740

```
1739 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Sides)
```

<a id="sym-232279"></a>

## UDrawDebugLibrary::DrawDebugCheckMark

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1742 · function

```
void UDrawDebugLibrary::DrawDebugCheckMark(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius)
```

AST · строки 1742–1753

```
1744 Объявляет — const FVector P0 = Location + Rotation.RotateVector(Radius * FVector(0.0f, -0.2f, 0.0f));
1745 Объявляет — const FVector P1 = Location + Rotation.RotateVector(Radius * FVector(-0.2f, 0.0f,0.0f));
1746 Объявляет — const FVector P2 = Location + Rotation.RotateVector(Radius * FVector(0.8f, 0.6f, 0.0f));
1748 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { P0, P1 }, { P1, P2 }, }, LineStyle, bDepthTest)
```

<a id="sym-232280"></a>

## UDrawDebugLibrary::DrawDebugCheckBox

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1755 · function

```
void UDrawDebugLibrary::DrawDebugCheckBox(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float HalfLength,const bool bChecked,const float TickRatio)
```

AST · строки 1755–1762

```
1757 Вызывает DrawDebugSquare(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength)
1758 Если (bChecked)
1760   Вызывает DrawDebugCheckMark(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength * TickRatio)
```

<a id="sym-232281"></a>

## UDrawDebugLibrary::DrawDebugCrossBox

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1764 · function

```
void UDrawDebugLibrary::DrawDebugCrossBox(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float HalfLength,const bool bCrossed,const float CrossRatio)
```

AST · строки 1764–1771

```
1766 Вызывает DrawDebugSquare(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength)
1767 Если (bCrossed)
1769   Вызывает DrawDebugCross(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength * CrossRatio)
```

<a id="sym-232282"></a>

## UDrawDebugLibrary::DrawDebugRadioButton

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1773 · function

```
void UDrawDebugLibrary::DrawDebugRadioButton(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const bool bSelected,const float InnerButtonRatio,const int32 Segments)
```

AST · строки 1773–1780

```
1775 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Segments)
1776 Если (bSelected)
1778   Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, InnerButtonRatio * Radius, Segments)
```

<a id="sym-232283"></a>

## UDrawDebugLibrary::DrawDebugCircleOutline

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1782 · function

```
void UDrawDebugLibrary::DrawDebugCircleOutline(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float InnerRadius,const float OuterRadius,const int32 Segments)
```

AST · строки 1782–1786

```
1784 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, InnerRadius, Segments)
1785 Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, OuterRadius, Segments)
```

<a id="sym-232284"></a>

## UDrawDebugLibrary::DrawDebugLocator

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1788 · function

```
void UDrawDebugLibrary::DrawDebugLocator(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius)
```

AST · строки 1788–1796

```
1791 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { Location - Rotation.RotateVector(FVector(DrawRadius, 0, 0)), Location + Rotation.RotateVector(FVector(DrawRadius, 0, 0)) }, { Location - Rotation.RotateVector(FVector(0, DrawRadius, 0)), Location + Rotation.RotateVector(FVector(0, DrawRadius, 0)) }, { Location - Rotation.RotateVector(FVector(0, 0, DrawRadius)), Location + Rotation.RotateVector(FVector(0, 0, DrawRadius)) }, }, LineStyle, bDepthTest)
```

<a id="sym-232285"></a>

## UDrawDebugLibrary::DrawDebugCrossLocator

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1798 · function

```
void UDrawDebugLibrary::DrawDebugCrossLocator(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius)
```

AST · строки 1798–1806

```
1800 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { Location + Rotation.RotateVector(FVector(+DrawRadius, +DrawRadius, -DrawRadius)), Location + Rotation.RotateVector(FVector(-DrawRadius, -DrawRadius, +DrawRadius)) }, { Location + Rotation.RotateVector(FVector(-DrawRadius, +DrawRadius, -DrawRadius)), Location + Rotation.RotateVector(FVector(+DrawRadius, -DrawRadius, +DrawRadius)) }, { Location + Rotation.RotateVector(FVector(+DrawRadius, -DrawRadius, -DrawRadius)), Location + Rotation.RotateVector(FVector(-DrawRadius, +DrawRadius, +DrawRadius)) }, { Location + Rotation.RotateVector(FVector(-DrawRadius, -DrawRadius, -DrawRadius)), Location + Rotation.RotateVector(FVector(+DrawRadius, +DrawRadius, +DrawRadius)) }, }, LineStyle, bDepthTest)
```

<a id="sym-232286"></a>

## UDrawDebugLibrary::DrawDebugBox

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1808 · function

```
void UDrawDebugLibrary::DrawDebugBox(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FVector HalfExtents)
```

AST · строки 1808–1835

```
1810 Объявляет — const FVector C0 = Location + Rotation.RotateVector(FVector(+1, +1, -1) * HalfExtents);
1811 Объявляет — const FVector C1 = Location + Rotation.RotateVector(FVector(+1, -1, -1) * HalfExtents);
1812 Объявляет — const FVector C2 = Location + Rotation.RotateVector(FVector(-1, -1, -1) * HalfExtents);
1813 Объявляет — const FVector C3 = Location + Rotation.RotateVector(FVector(-1, +1, -1) * HalfExtents);
1814 Объявляет — const FVector C4 = Location + Rotation.RotateVector(FVector(+1, +1, +1) * HalfExtents);
1815 Объявляет — const FVector C5 = Location + Rotation.RotateVector(FVector(+1, -1, +1) * HalfExtents);
1816 Объявляет — const FVector C6 = Location + Rotation.RotateVector(FVector(-1, -1, +1) * HalfExtents);
1817 Объявляет — const FVector C7 = Location + Rotation.RotateVector(FVector(-1, +1, +1) * HalfExtents);
1819 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { C0, C1 }, { C1, C2 }, { C2, C3 }, { C3, C0 }, { C4, C5 }, { C5, C6 }, { C6, C7 }, { C7, C4 }, { C0, C4 }, { C1, C5 }, { C2, C6 }, { C3, C7 }, }, LineStyle, bDepthTest)
```

<a id="sym-232287"></a>

## UDrawDebugLibrary::DrawDebugBoxStruct

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1837 · function

```
void UDrawDebugLibrary::DrawDebugBoxStruct(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FBox & Box)
```

AST · строки 1837–1863

```
1839 Объявляет — FVector V[8];
1840 Вызывает Box.GetVertices(V)
1842 Цикл — for (int32 Idx = 0; Idx < 8; Idx++)
1844   Записывает в V[Idx] значение Location + Rotation.RotateVector(V[Idx])
1847 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { V[4], V[3] }, { V[3], V[0] }, { V[0], V[2] }, { V[2], V[4] }, { V[7], V[5] }, { V[5], V[1] }, { V[1], V[6] }, { V[6], V[7] }, { V[4], V[7] }, { V[3], V[5] }, { V[0], V[1] }, { V[2], V[6] }, }, LineStyle, bDepthTest)
```

<a id="sym-232288"></a>

## UDrawDebugLibrary::DrawDebugBoxSphereBounds

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1865 · function

```
void UDrawDebugLibrary::DrawDebugBoxSphereBounds(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FBoxSphereBounds & Bounds)
```

AST · строки 1865–1868

```
1867 Вызывает DrawDebugBoxStruct(Drawer, Location, Rotation, LineStyle, bDepthTest, FBox::BuildAABB(Bounds.Origin, Bounds.BoxExtent))
```

<a id="sym-232289"></a>

## UDrawDebugLibrary::DrawDebugSphere

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1870 · function

```
void UDrawDebugLibrary::DrawDebugSphere(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const int32 Segments)
```

AST · строки 1870–1904

```
1879 Объявляет — const int32 SegmentNum = (FMath::Max(Segments, 4) / 2) * 2;
1881 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<8 * 8>> LineSegments;
1882 Вызывает LineSegments.Reserve(SegmentNum * SegmentNum)
1884 Цикл — for (int32 X = 0; X < SegmentNum; X++)
1886   Объявляет — const float XA0 = ((float)(X + 0) / SegmentNum) * UE_TWO_PI;
1887   Объявляет — const float XA1 = ((float)(X + 1) / SegmentNum) * UE_TWO_PI;
1889   Цикл — for (int32 Y = 0; Y < SegmentNum / 2; Y++)
1891     Объявляет — const float YA0 = ((float)(Y + 0) / SegmentNum) * UE_TWO_PI;
1892     Объявляет — const float YA1 = ((float)(Y + 1) / SegmentNum) * UE_TWO_PI;
1894     Объявляет — const FVector V0 = Location + Rotation.RotateVector(FVector(FMath::Cos(XA0) * FMath::Sin(YA0), FMath::Sin(XA0) * FMath::Sin(YA0), FMath::Cos(YA0)) * Radius);
1895     Объявляет — const FVector V1 = Location + Rotation.RotateVector(FVector(FMath::Cos(XA1) * FMath::Sin(YA0), FMath::Sin(XA1) * FMath::Sin(YA0), FMath::Cos(YA0)) * Radius);
1896     Объявляет — const FVector V2 = Location + Rotation.RotateVector(FVector(FMath::Cos(XA0) * FMath::Sin(YA1), FMath::Sin(XA0) * FMath::Sin(YA1), FMath::Cos(YA1)) * Radius);
1898     Вызывает LineSegments.Add({ V0, V1 })
1899     Вызывает LineSegments.Add({ V0, V2 })
1903 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232290"></a>

## UDrawDebugLibrary::DrawDebugSimpleSphere

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1906 · function

```
void UDrawDebugLibrary::DrawDebugSimpleSphere(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const int32 Segments)
```

AST · строки 1906–1927

```
1908 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<39>> LineSegments;
1909 Вызывает LineSegments.Reserve(Segments*3)
1911 Цикл — for (int32 SegmentIdx = 0; SegmentIdx < Segments; SegmentIdx++)
1913   Объявляет — const float Angle0 = (((float)SegmentIdx + 0) / Segments) * UE_TWO_PI;
1914   Объявляет — const float Angle1 = (((float)SegmentIdx + 1) / Segments) * UE_TWO_PI;
1915   Объявляет — const FVector X0 = Location + Rotation.RotateVector(Radius * FVector(0.0f, FMath::Cos(Angle0), FMath::Sin(Angle0)));
1916   Объявляет — const FVector X1 = Location + Rotation.RotateVector(Radius * FVector(0.0f, FMath::Cos(Angle1), FMath::Sin(Angle1)));
1917   Объявляет — const FVector Y0 = Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(Angle0), 0.0f, FMath::Sin(Angle0)));
1918   Объявляет — const FVector Y1 = Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(Angle1), 0.0f, FMath::Sin(Angle1)));
1919   Объявляет — const FVector Z0 = Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(Angle0), FMath::Sin(Angle0), 0.0f));
1920   Объявляет — const FVector Z1 = Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(Angle1), FMath::Sin(Angle1), 0.0f));
1921   Вызывает LineSegments.Add({ X0, X1 })
1922   Вызывает LineSegments.Add({ Y0, Y1 })
1923   Вызывает LineSegments.Add({ Z0, Z1 })
1926 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232291"></a>

## UDrawDebugLibrary::DrawDebugCapsule

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1929 · function

```
void UDrawDebugLibrary::DrawDebugCapsule(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const float HalfLength,const int32 Segments)
```

AST · строки 1929–1977

```
1931 Объявляет — const int32 SegmentNum = (FMath::Max(Segments, 4) / 4) * 4;
1933 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<8 * (8 + 3)>> LineSegments;
1934 Вызывает LineSegments.Reserve(SegmentNum * (SegmentNum + 3))
1936 Цикл — for (int32 X = 0; X < SegmentNum; X++)
1938   Объявляет — const float XA0 = ((float)(X + 0) / SegmentNum) * UE_TWO_PI;
1939   Объявляет — const float XA1 = ((float)(X + 1) / SegmentNum) * UE_TWO_PI;
1941   Цикл — for (int32 Y = 0; Y < SegmentNum / 4; Y++)
1943     Объявляет — const float YA0 = ((float)(Y + 0) / SegmentNum) * UE_TWO_PI;
1944     Объявляет — const float YA1 = ((float)(Y + 1) / SegmentNum) * UE_TWO_PI;
1946     Объявляет — const FVector V0T = Rotation.RotateVector(FVector(0.0f, 0.0f, +HalfLength) + FVector(FMath::Cos(XA0) * FMath::Sin(YA0), FMath::Sin(XA0) * FMath::Sin(YA0), +FMath::Cos(YA0)) * Radius) + Location;
1947     Объявляет — const FVector V1T = Rotation.RotateVector(FVector(0.0f, 0.0f, +HalfLength) + FVector(FMath::Cos(XA1) * FMath::Sin(YA0), FMath::Sin(XA1) * FMath::Sin(YA0), +FMath::Cos(YA0)) * Radius) + Location;
1948     Объявляет — const FVector V2T = Rotation.RotateVector(FVector(0.0f, 0.0f, +HalfLength) + FVector(FMath::Cos(XA0) * FMath::Sin(YA1), FMath::Sin(XA0) * FMath::Sin(YA1), +FMath::Cos(YA1)) * Radius) + Location;
1950     Объявляет — const FVector V0B = Rotation.RotateVector(FVector(0.0f, 0.0f, -HalfLength) + FVector(FMath::Cos(XA0) * FMath::Sin(YA0), FMath::Sin(XA0) * FMath::Sin(YA0), -FMath::Cos(YA0)) * Radius) + Location;
1951     Объявляет — const FVector V1B = Rotation.RotateVector(FVector(0.0f, 0.0f, -HalfLength) + FVector(FMath::Cos(XA1) * FMath::Sin(YA0), FMath::Sin(XA1) * FMath::Sin(YA0), -FMath::Cos(YA0)) * Radius) + Location;
1952     Объявляет — const FVector V2B = Rotation.RotateVector(FVector(0.0f, 0.0f, -HalfLength) + FVector(FMath::Cos(XA0) * FMath::Sin(YA1), FMath::Sin(XA0) * FMath::Sin(YA1), -FMath::Cos(YA1)) * Radius) + Location;
1954     Вызывает LineSegments.Add({ V0T, V1T })
1955     Вызывает LineSegments.Add({ V0T, V2T })
1956     Вызывает LineSegments.Add({ V0B, V1B })
1957     Вызывает LineSegments.Add({ V0B, V2B })
1960   Объявляет — const float YA0 = ((float)(SegmentNum / 4) / SegmentNum) * UE_TWO_PI;
1962   Объявляет — const FVector V0T = Rotation.RotateVector(FVector(0.0f, 0.0f, +HalfLength) + FVector(FMath::Cos(XA0) * FMath::Sin(YA0), FMath::Sin(XA0) * FMath::Sin(YA0), +FMath::Cos(YA0)) * Radius) + Location;
1963   Объявляет — const FVector V1T = Rotation.RotateVector(FVector(0.0f, 0.0f, +HalfLength) + FVector(FMath::Cos(XA1) * FMath::Sin(YA0), FMath::Sin(XA1) * FMath::Sin(YA0), +FMath::Cos(YA0)) * Radius) + Location;
1965   Объявляет — const FVector V0B = Rotation.RotateVector(FVector(0.0f, 0.0f, -HalfLength) + FVector(FMath::Cos(XA0) * FMath::Sin(YA0), FMath::Sin(XA0) * FMath::Sin(YA0), -FMath::Cos(YA0)) * Radius) + Location;
1966   Объявляет — const FVector V1B = Rotation.RotateVector(FVector(0.0f, 0.0f, -HalfLength) + FVector(FMath::Cos(XA1) * FMath::Sin(YA0), FMath::Sin(XA1) * FMath::Sin(YA0), -FMath::Cos(YA0)) * Radius) + Location;
1968   Вызывает LineSegments.Add({ V0T, V1T })
1969   Вызывает LineSegments.Add({ V0B, V1B })
1971   Объявляет — const FVector E0 = Rotation.RotateVector(FVector(0.0f, 0.0f, +HalfLength) + FVector(FMath::Cos(XA0), FMath::Sin(XA0), 0.0f) * Radius) + Location;
1972   Объявляет — const FVector E1 = Rotation.RotateVector(FVector(0.0f, 0.0f, -HalfLength) + FVector(FMath::Cos(XA0), FMath::Sin(XA0), 0.0f) * Radius) + Location;
1973   Вызывает LineSegments.Add({ E0, E1 })
1976 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232292"></a>

## UDrawDebugLibrary::DrawDebugCapsuleLine

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1979 · function

```
void UDrawDebugLibrary::DrawDebugCapsuleLine(const FDebugDrawer & Drawer,const FVector & StartLocation,const FVector & EndLocation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const int32 Segments)
```

AST · строки 1979–1985

```
1981 Объявляет — const FQuat Rotation = UE::DrawDebugLibrary::Private::FindOrientation(StartLocation, EndLocation);
1982 Объявляет — const float Length = (EndLocation - StartLocation).Length();
1984 Вызывает DrawDebugCapsule(Drawer, StartLocation + Rotation.RotateVector(FVector(Length / 2.0f, 0.0f, 0.0f)), (Rotation * FQuat::MakeFromRotationVector(FVector(0.0f, UE_HALF_PI, 0.0f))).Rotator(), LineStyle, bDepthTest, Radius, Length / 2.0f, Segments)
```

<a id="sym-232293"></a>

## UDrawDebugLibrary::DrawDebugFrustum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 1987 · function

```
void UDrawDebugLibrary::DrawDebugFrustum(const FDebugDrawer & Drawer,const FMatrix & FrustumToWorld,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest)
```

AST · строки 1987–2023

```
1989 Объявляет — FVector Vertices[2][2][2];
1990 Цикл — for (int32 Z = 0; Z < 2; Z++)
1992   Цикл — for (int32 Y = 0; Y < 2; Y++)
1994     Цикл — for (int32 X = 0; X < 2; X++)
1996       Объявляет — const FVector4 UnprojectedVertex = FrustumToWorld.TransformFVector4( FVector4( (X ? -1.0f : 1.0f), (Y ? -1.0f : 1.0f), (Z ? 0.0f : 1.0f), 1.0f));
2002       Записывает в Vertices[X][Y][Z] значение FVector(UnprojectedVertex) / UnprojectedVertex.W
2007 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { Vertices[0][0][0], Vertices[0][0][1] }, { Vertices[1][0][0], Vertices[1][0][1] }, { Vertices[0][1][0], Vertices[0][1][1] }, { Vertices[1][1][0], Vertices[1][1][1] }, { Vertices[0][0][0], Vertices[0][1][0] }, { Vertices[1][0][0], Vertices[1][1][0] }, { Vertices[0][0][1], Vertices[0][1][1] }, { Vertices[1][0][1], Vertices[1][1][1] }, { Vertices[0][0][0], Vertices[1][0][0] }, { Vertices[0][1][0], Vertices[1][1][0] }, { Vertices[0][0][1], Vertices[1][0][1] }, { Vertices[0][1][1], Vertices[1][1][1] }, }, LineStyle, bDepthTest)
```

<a id="sym-232294"></a>

## UDrawDebugLibrary::DrawDebugArrowHead

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2025 · function

```
void UDrawDebugLibrary::DrawDebugArrowHead(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const EDrawDebugArrowHead Type,const float Size)
```

AST · строки 2025–2122

```
2027 Выбор ветви — switch (Type)
2029   Ветка EDrawDebugArrowHead::None
2029     Выходит из ближайшего цикла или switch — break;
2031   Ветка EDrawDebugArrowHead::Simple
2033     Вызывает DrawDebugLinesPairsArrayView(Drawer, { { Location, Location + Rotation.RotateVector(FVector(+Size, +Size, 0.0f)) }, { Location, Location + Rotation.RotateVector(FVector(+Size, -Size, 0.0f)) }, }, LineStyle, bDepthTest)
2037     Выходит из ближайшего цикла или switch — break;
2040   Ветка EDrawDebugArrowHead::FourWay
2042     Вызывает DrawDebugLinesPairsArrayView(Drawer, { { Location, Location + Rotation.RotateVector(FVector(+Size, +Size, 0)) }, { Location, Location + Rotation.RotateVector(FVector(+Size, -Size, 0)) }, { Location, Location + Rotation.RotateVector(FVector(+Size, 0, +Size)) }, { Location, Location + Rotation.RotateVector(FVector(+Size, 0, -Size)) }, }, LineStyle, bDepthTest)
2048     Выходит из ближайшего цикла или switch — break;
2051   Ветка EDrawDebugArrowHead::TriangularPyramid
2053     Вызывает DrawDebugTriangularBasePyramid(Drawer, Location + Rotation.RotateVector(FVector(+Size / 2, 0, 0)), (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0, -UE_PI / 2, 0))).Rotator(), LineStyle, bDepthTest, Size, Size)
2057     Выходит из ближайшего цикла или switch — break;
2060   Ветка EDrawDebugArrowHead::SquarePyramid
2062     Вызывает DrawDebugSquareBasePyramid(Drawer, Location + Rotation.RotateVector(FVector(+Size / 2, 0, 0)), (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0, -UE_PI / 2, 0))).Rotator(), LineStyle, bDepthTest, Size, Size)
2066     Выходит из ближайшего цикла или switch — break;
2069   Ветка EDrawDebugArrowHead::Cone
2071     Вызывает DrawDebugCone(Drawer, Location + Rotation.RotateVector(FVector(+Size / 2, 0, 0)), (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0, -UE_PI / 2, 0))).Rotator(), LineStyle, bDepthTest, Size, Size / 2, 7)
2075     Выходит из ближайшего цикла или switch — break;
2078   Ветка EDrawDebugArrowHead::Triangle
2080     Вызывает DrawDebugLinesPairsArrayView(Drawer, { { Location, Location + Rotation.RotateVector(FVector(+Size, +Size / 2.0f, 0.0f)) }, { Location, Location + Rotation.RotateVector(FVector(+Size, -Size / 2.0f, 0.0f)) }, { Location + Rotation.RotateVector(FVector(+Size, -Size / 2.0f, 0.0f)), Location + Rotation.RotateVector(FVector(+Size, +Size / 2.0f, 0.0f)) }, }, LineStyle, bDepthTest)
2087     Выходит из ближайшего цикла или switch — break;
2090   Ветка EDrawDebugArrowHead::Square
2092     Вызывает DrawDebugSquare(Drawer, Location, Rotation, LineStyle, bDepthTest, Size)
2093     Выходит из ближайшего цикла или switch — break;
2096   Ветка EDrawDebugArrowHead::Diamond
2098     Вызывает DrawDebugDiamond(Drawer, Location, Rotation, LineStyle, bDepthTest, Size)
2099     Выходит из ближайшего цикла или switch — break;
2102   Ветка EDrawDebugArrowHead::Circle
2104     Вызывает DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Size)
2105     Выходит из ближайшего цикла или switch — break;
2108   Ветка EDrawDebugArrowHead::Sphere
2110     Вызывает DrawDebugSimpleSphere(Drawer, Location, Rotation, LineStyle, bDepthTest, Size)
2111     Выходит из ближайшего цикла или switch — break;
2114   Ветка EDrawDebugArrowHead::Box
2116     Вызывает DrawDebugBox(Drawer, Location, Rotation, LineStyle, bDepthTest, FVector(Size, Size, Size))
2117     Выходит из ближайшего цикла или switch — break;
2120   Ветка default
2120     Вызывает checkNoEntry()
```

<a id="sym-232295"></a>

## UDrawDebugLibrary::DrawDebugArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2124 · function

```
void UDrawDebugLibrary::DrawDebugArrow(const FDebugDrawer & Drawer,const FVector & StartLocation,const FVector & EndLocation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugArrowSettings & Settings)
```

AST · строки 2124–2135

```
2132 Объявляет — const FQuat Rotation = UE::DrawDebugLibrary::Private::FindOrientation(StartLocation, EndLocation);
2134 Возвращает DrawDebugOrientedArrow(Drawer, StartLocation, Rotation.Rotator(), (EndLocation - StartLocation).Length(), LineStyle, bDepthTest, Settings)
```

<a id="sym-232296"></a>

## UDrawDebugLibrary::DrawDebugOrientedArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2137 · function

```
void UDrawDebugLibrary::DrawDebugOrientedArrow(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Length,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugArrowSettings & Settings)
```

AST · строки 2137–2169

```
2146 Объявляет — const FVector HeadStartLocation = Location;
2147 Объявляет — const FVector HeadEndLocation = Location + Rotation.RotateVector(FVector(Length, 0.0f, 0.0f));
2149 Объявляет — const FVector LineStartLocation = Settings.bArrowLineEndsAtStartHead ? Location + Rotation.RotateVector(FVector(Settings.ArrowHeadStartSize, 0.0f, 0.0f)) : HeadStartLocation;
2152 Объявляет — const FVector LineEndLocation = Settings.bArrowLineEndsAtEndHead ? Location + Rotation.RotateVector(FVector(Length - Settings.ArrowHeadEndSize, 0.0f, 0.0f)) : HeadEndLocation;
2155 Вызывает DrawDebugLine(Drawer, LineStartLocation, LineEndLocation, LineStyle, bDepthTest)
2157 Объявляет — const FRotator HeadStartRotation = Rotation;
2158 Объявляет — const FRotator HeadEndRotation = (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0.0f, 0.0f, UE_PI))).Rotator();
2160 Если (Settings.bArrowheadOnStart)
2162   Вызывает DrawDebugArrowHead(Drawer, HeadStartLocation, HeadStartRotation, LineStyle, bDepthTest, Settings.ArrowHeadStartType, Settings.ArrowHeadStartSize)
2165 Если (Settings.bArrowheadOnEnd)
2167   Вызывает DrawDebugArrowHead(Drawer, HeadEndLocation, HeadEndRotation, LineStyle, bDepthTest, Settings.ArrowHeadEndType, Settings.ArrowHeadEndSize)
```

<a id="sym-232297"></a>

## UDrawDebugLibrary::DrawDebugGroundTargetArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2171 · function

```
void UDrawDebugLibrary::DrawDebugGroundTargetArrow(const FDebugDrawer & Drawer,const FVector & Location,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Length,const float ArrowHeadSize,const float Radius,const int32 Segements)
```

AST · строки 2171–2185

```
2173 Объявляет — FDrawDebugArrowSettings Settings;
2174 Записывает в Settings.ArrowHeadEndType значение EDrawDebugArrowHead::FourWay
2176 Вызывает DrawDebugArrow( Drawer, Location + FVector(0.0f, 0.0f, Length), Location, LineStyle, bDepthTest, Settings)
2184 Вызывает DrawDebugCircle(Drawer, Location, FRotator::ZeroRotator, LineStyle, bDepthTest, Radius, Segements)
```

<a id="sym-232298"></a>

## UDrawDebugLibrary::DrawDebugFlatArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2187 · function

```
void UDrawDebugLibrary::DrawDebugFlatArrow(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Length,const float Width)
```

AST · строки 2187–2213

```
2196 Объявляет — const FVector V0 = Location - Rotation.RotateVector(FVector(0, Width / 4.0f, 0));
2197 Объявляет — const FVector V1 = Location + Rotation.RotateVector(FVector(0, Width / 4.0f, 0));
2198 Объявляет — const FVector V2 = V0 + Rotation.RotateVector(FVector(Length / 3.0f, 0, 0));
2199 Объявляет — const FVector V3 = V1 + Rotation.RotateVector(FVector(Length / 3.0f, 0, 0));
2200 Объявляет — const FVector V4 = V2 - Rotation.RotateVector(FVector(0, Width / 4.0f, 0));
2201 Объявляет — const FVector V5 = V3 + Rotation.RotateVector(FVector(0, Width / 4.0f, 0));
2202 Объявляет — const FVector V6 = Location + Rotation.RotateVector(FVector(Length, 0, 0));
2204 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { V0, V1 }, { V0, V2 }, { V1, V3 }, { V2, V4 }, { V3, V5 }, { V4, V6 }, { V5, V6 }, }, LineStyle, bDepthTest)
```

<a id="sym-232299"></a>

## UDrawDebugLibrary::DrawDebugCircleArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2215 · function

```
void UDrawDebugLibrary::DrawDebugCircleArrow(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const float Length,const FDrawDebugArrowSettings & Settings)
```

AST · строки 2215–2220

```
2217 Объявляет — const FVector Start = Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(FMath::DegreesToRadians(Angle)), FMath::Sin(FMath::DegreesToRadians(Angle)), 0.0f));
2218 Объявляет — const FVector End = Location + Rotation.RotateVector((Radius + Length) * FVector(FMath::Cos(FMath::DegreesToRadians(Angle)), FMath::Sin(FMath::DegreesToRadians(Angle)), 0.0f));
2219 Вызывает DrawDebugArrow(Drawer, Start, End, LineStyle, bDepthTest, Settings)
```

<a id="sym-232300"></a>

## UDrawDebugLibrary::DrawDebugArcArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2222 · function

```
void UDrawDebugLibrary::DrawDebugArcArrow(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const int32 Segments,const FDrawDebugArrowSettings & Settings)
```

AST · строки 2222–2253

```
2224 Объявляет — const float AngleStartOffset = Settings.bArrowLineEndsAtStartHead ? FMath::Min(Settings.ArrowHeadStartSize / FMath::Max(Radius, UE_SMALL_NUMBER), FMath::DegreesToRadians(Angle) / 2.0f) : 0.0f;
2225 Объявляет — const float AngleEndOffset = Settings.bArrowLineEndsAtEndHead ? FMath::Min(Settings.ArrowHeadEndSize / FMath::Max(Radius, UE_SMALL_NUMBER), FMath::DegreesToRadians(Angle) / 2.0f) : 0.0f;
2226 Объявляет — const FRotator ArcRotation = (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0.0f, 0.0f, AngleStartOffset))).Rotator();
2228 Вызывает DrawDebugArc(Drawer, Location, ArcRotation, Angle - FMath::RadiansToDegrees(AngleStartOffset) - FMath::RadiansToDegrees(AngleEndOffset), LineStyle, bDepthTest, Radius, Segments)
2230 Если (Settings.bArrowheadOnStart)
2232   Вызывает DrawDebugArrowHead( Drawer, Location + Rotation.RotateVector(Radius * FVector::ForwardVector), (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0.0f, 0.0f, UE_PI / 2.0f))).Rotator(), LineStyle, bDepthTest, Settings.ArrowHeadStartType, Settings.ArrowHeadStartSize)
2242 Если (Settings.bArrowheadOnEnd)
2244   Вызывает DrawDebugArrowHead( Drawer, Location + Rotation.RotateVector(Radius * FVector(FMath::Cos(FMath::DegreesToRadians(Angle)), FMath::Sin(FMath::DegreesToRadians(Angle)), 0.0f)), (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0.0f, 0.0f, FMath::DegreesToRadians(Angle) - UE_PI / 2.0f))).Rotator(), LineStyle, bDepthTest, Settings.ArrowHeadEndType, Settings.ArrowHeadEndSize)
```

<a id="sym-232301"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSplineStart

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2255 · function

```
void UDrawDebugLibrary::DrawDebugCatmullRomSplineStart(const FDebugDrawer & Drawer,const FVector & V0,const FVector & V1,const FVector & V2,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const bool bMonotonic,const int32 Segments)
```

AST · строки 2255–2286

```
2257 Объявляет — const int32 SegmentNum = FMath::Max(Segments, 2);
2259 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<14>> LineSegments;
2260 Вызывает LineSegments.Reserve(SegmentNum - 1)
2262 Если (bMonotonic)
2264   Цикл — for (int32 Idx = 0; Idx < Segments - 1; Idx++)
2266     Объявляет — const float Alpha0 = ((float)(Idx + 0)) / (Segments - 1);
2267     Объявляет — const float Alpha1 = ((float)(Idx + 1)) / (Segments - 1);
2268     Объявляет — const FVector Location0 = UE::DrawDebugLibrary::Private::InterpolateCubicMonoStart(V0, V1, V2, Alpha0);
2269     Объявляет — const FVector Location1 = UE::DrawDebugLibrary::Private::InterpolateCubicMonoStart(V0, V1, V2, Alpha1);
2270     Вызывает LineSegments.Add({ Location0, Location1 })
2273 Иначе
2275   Цикл — for (int32 Idx = 0; Idx < Segments - 1; Idx++)
2277     Объявляет — const float Alpha0 = ((float)(Idx + 0)) / (Segments - 1);
2278     Объявляет — const float Alpha1 = ((float)(Idx + 1)) / (Segments - 1);
2279     Объявляет — const FVector Location0 = UE::DrawDebugLibrary::Private::InterpolateCubicStart(V0, V1, V2, Alpha0);
2280     Объявляет — const FVector Location1 = UE::DrawDebugLibrary::Private::InterpolateCubicStart(V0, V1, V2, Alpha1);
2281     Вызывает LineSegments.Add({ Location0, Location1 })
2285 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232302"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSplineEnd

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2288 · function

```
void UDrawDebugLibrary::DrawDebugCatmullRomSplineEnd(const FDebugDrawer & Drawer,const FVector & V0,const FVector & V1,const FVector & V2,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const bool bMonotonic,const int32 Segments)
```

AST · строки 2288–2319

```
2290 Объявляет — const int32 SegmentNum = FMath::Max(Segments, 2);
2292 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<14>> LineSegments;
2293 Вызывает LineSegments.Reserve(SegmentNum - 1)
2295 Если (bMonotonic)
2297   Цикл — for (int32 Idx = 0; Idx < Segments - 1; Idx++)
2299     Объявляет — const float Alpha0 = ((float)(Idx + 0)) / (Segments - 1);
2300     Объявляет — const float Alpha1 = ((float)(Idx + 1)) / (Segments - 1);
2301     Объявляет — const FVector Location0 = UE::DrawDebugLibrary::Private::InterpolateCubicMonoEnd(V0, V1, V2, Alpha0);
2302     Объявляет — const FVector Location1 = UE::DrawDebugLibrary::Private::InterpolateCubicMonoEnd(V0, V1, V2, Alpha1);
2303     Вызывает LineSegments.Add({ Location0, Location1 })
2306 Иначе
2308   Цикл — for (int32 Idx = 0; Idx < Segments - 1; Idx++)
2310     Объявляет — const float Alpha0 = ((float)(Idx + 0)) / (Segments - 1);
2311     Объявляет — const float Alpha1 = ((float)(Idx + 1)) / (Segments - 1);
2312     Объявляет — const FVector Location0 = UE::DrawDebugLibrary::Private::InterpolateCubicEnd(V0, V1, V2, Alpha0);
2313     Объявляет — const FVector Location1 = UE::DrawDebugLibrary::Private::InterpolateCubicEnd(V0, V1, V2, Alpha1);
2314     Вызывает LineSegments.Add({ Location0, Location1 })
2318 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232303"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSplineSection

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2321 · function

```
void UDrawDebugLibrary::DrawDebugCatmullRomSplineSection(const FDebugDrawer & Drawer,const FVector & V0,const FVector & V1,const FVector & V2,const FVector & V3,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const bool bMonotonic,const int32 Segments)
```

AST · строки 2321–2352

```
2323 Объявляет — const int32 SegmentNum = FMath::Max(Segments, 2);
2325 Объявляет — TArray<TPair<FVector, FVector>, TInlineAllocator<14>> LineSegments;
2326 Вызывает LineSegments.Reserve(SegmentNum - 1)
2328 Если (bMonotonic)
2330   Цикл — for (int32 Idx = 0; Idx < Segments - 1; Idx++)
2332     Объявляет — const float Alpha0 = ((float)(Idx + 0)) / (Segments - 1);
2333     Объявляет — const float Alpha1 = ((float)(Idx + 1)) / (Segments - 1);
2334     Объявляет — const FVector Location0 = UE::DrawDebugLibrary::Private::InterpolateCubicMono(V0, V1, V2, V3, Alpha0);
2335     Объявляет — const FVector Location1 = UE::DrawDebugLibrary::Private::InterpolateCubicMono(V0, V1, V2, V3, Alpha1);
2336     Вызывает LineSegments.Add({ Location0, Location1 })
2339 Иначе
2341   Цикл — for (int32 Idx = 0; Idx < Segments - 1; Idx++)
2343     Объявляет — const float Alpha0 = ((float)(Idx + 0)) / (Segments - 1);
2344     Объявляет — const float Alpha1 = ((float)(Idx + 1)) / (Segments - 1);
2345     Объявляет — const FVector Location0 = UE::DrawDebugLibrary::Private::InterpolateCubic(V0, V1, V2, V3, Alpha0);
2346     Объявляет — const FVector Location1 = UE::DrawDebugLibrary::Private::InterpolateCubic(V0, V1, V2, V3, Alpha1);
2347     Вызывает LineSegments.Add({ Location0, Location1 })
2351 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232304"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSpline

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2355 · function

```
void UDrawDebugLibrary::DrawDebugCatmullRomSpline(const FDebugDrawer & Drawer,const TArray<FVector> & Points,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const bool bMonotonic,const int32 Segments)
```

Передаёт управление DrawDebugCatmullRomSplineArrayView с аргументами Drawer, Points, LineStyle, bDepthTest, bMonotonic, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 2355–2358

```
2357 Вызывает DrawDebugCatmullRomSplineArrayView(Drawer, Points, LineStyle, bDepthTest, bMonotonic, Segments)
```

<a id="sym-232305"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSplineArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2360 · function

```
void UDrawDebugLibrary::DrawDebugCatmullRomSplineArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Points,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const bool bMonotonic,const int32 Segments)
```

AST · строки 2360–2385

```
2362 Объявляет — const int32 Num = Points.Num();
2364 Если (Num == 0)
2364   Завершает вызов без значения
2365 Если (Num == 1)
2367   Вызывает DrawDebugPoint(Drawer, Points[0], DrawDebugPointStyleFromLineStyle(LineStyle), bDepthTest)
2368   Завершает вызов без значения
2371 Если (Num == 2)
2373   Вызывает DrawDebugLine(Drawer, Points[0], Points[1], LineStyle, bDepthTest)
2374   Завершает вызов без значения
2377 Вызывает DrawDebugCatmullRomSplineStart(Drawer, Points[0], Points[1], Points[2], LineStyle, bDepthTest, bMonotonic, Segments)
2379 Цикл — for (int32 Idx = 0; Idx < Num - 3; Idx++)
2381   Вызывает DrawDebugCatmullRomSplineSection(Drawer, Points[Idx + 0], Points[Idx + 1], Points[Idx + 2], Points[Idx + 3], LineStyle, bDepthTest, bMonotonic, Segments)
2384 Вызывает DrawDebugCatmullRomSplineEnd(Drawer, Points[Num - 3], Points[Num - 2], Points[Num - 1], LineStyle, bDepthTest, bMonotonic, Segments)
```

<a id="sym-232306"></a>

## UDrawDebugLibrary::DrawDebugAngle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2389 · function

```
void UDrawDebugLibrary::DrawDebugAngle(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float LineLength,const float AngleRadius,const int32 Segments)
```

AST · строки 2389–2396

```
2391 Вызывает DrawDebugArc(Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, AngleRadius, Segments)
2392 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { Location, Location + Rotation.RotateVector(FVector(LineLength, 0, 0)) }, { Location, Location + Rotation.RotateVector(LineLength * FVector(FMath::Cos(FMath::DegreesToRadians(Angle)), FMath::Sin(FMath::DegreesToRadians(Angle)), 0)) } }, LineStyle, bDepthTest)
```

<a id="sym-232307"></a>

## UDrawDebugLibrary::DrawDebugAngleBetween

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2398 · function

```
void UDrawDebugLibrary::DrawDebugAngleBetween(const FDebugDrawer & Drawer,const FVector & P0,const FVector & P1,const FVector & P2,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float AngleRadius,const int32 Segments)
```

AST · строки 2398–2414

```
2400 Объявляет — const float Angle = FMath::Acos((P0 - P1).GetSafeNormal().Dot((P2 - P1).GetSafeNormal()));
2402 Объявляет — FVector AxisX = (P0 - P1).GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector);
2403 Объявляет — FVector AxisY = (P2 - P1).GetSafeNormal(UE_SMALL_NUMBER, FVector::RightVector);
2404 Объявляет — FVector AxisZ = AxisX.Cross(AxisY).GetSafeNormal(UE_SMALL_NUMBER, FVector::UpVector);
2405 Записывает в AxisY значение AxisZ.Cross(AxisX).GetSafeNormal(UE_SMALL_NUMBER, FVector::RightVector)
2407 Объявляет — FMatrix RotationMatrix = FMatrix::Identity;
2408 Вызывает RotationMatrix.SetAxis(0, AxisX)
2409 Вызывает RotationMatrix.SetAxis(1, AxisY)
2410 Вызывает RotationMatrix.SetAxis(2, AxisZ)
2412 Вызывает DrawDebugArc(Drawer, P1, RotationMatrix.ToQuat().Rotator(), FMath::RadiansToDegrees(Angle), LineStyle, bDepthTest, AngleRadius, Segments)
2413 Вызывает DrawDebugLinesPairsArrayView(Drawer, {{ P0, P1 }, { P1, P2 }}, LineStyle, bDepthTest)
```

<a id="sym-232308"></a>

## UDrawDebugLibrary::DrawDebugLocation

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2416 · function

```
void UDrawDebugLibrary::DrawDebugLocation(const FDebugDrawer & Drawer,const FVector & Location,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius,const int32 Segments)
```

Передаёт управление DrawDebugSphere с аргументами Drawer, Location, FRotator::ZeroRotator, LineStyle, bDepthTest, DrawRadius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 2416–2419

```
2418 Вызывает DrawDebugSphere(Drawer, Location, FRotator::ZeroRotator, LineStyle, bDepthTest, DrawRadius, Segments)
```

<a id="sym-232309"></a>

## UDrawDebugLibrary::DrawDebugLocations

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2421 · function

```
void UDrawDebugLibrary::DrawDebugLocations(const FDebugDrawer & Drawer,const TArray<FVector> & Locations,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius,const int32 Segments)
```

Передаёт управление DrawDebugLocationsArrayView с аргументами Drawer, Locations, LineStyle, bDepthTest, DrawRadius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 2421–2424

```
2423 Вызывает DrawDebugLocationsArrayView(Drawer, Locations, LineStyle, bDepthTest, DrawRadius, Segments)
```

<a id="sym-232310"></a>

## UDrawDebugLibrary::DrawDebugLocationsArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2426 · function

```
void UDrawDebugLibrary::DrawDebugLocationsArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius,const int32 Segments)
```

AST · строки 2426–2432

```
2428 Перебор — for (const FVector& Location : Locations)
2430   Вызывает DrawDebugLocation(Drawer, Location, LineStyle, bDepthTest, DrawRadius, Segments)
```

<a id="sym-232311"></a>

## UDrawDebugLibrary::DrawDebugRotation

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2434 · function

```
void UDrawDebugLibrary::DrawDebugRotation(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius)
```

AST · строки 2434–2445

```
2442 Вызывает DrawDebugLine(Drawer, Location, Location + Rotation.RotateVector(FVector(DrawRadius, 0.0f, 0.0f)), DrawDebugLineStyleWithColorNoOpacity(LineStyle, FLinearColor::Red), bDepthTest)
2443 Вызывает DrawDebugLine(Drawer, Location, Location + Rotation.RotateVector(FVector(0.0f, DrawRadius, 0.0f)), DrawDebugLineStyleWithColorNoOpacity(LineStyle, FLinearColor::Green), bDepthTest)
2444 Вызывает DrawDebugLine(Drawer, Location, Location + Rotation.RotateVector(FVector(0.0f, 0.0f, DrawRadius)), DrawDebugLineStyleWithColorNoOpacity(LineStyle, FLinearColor::Blue), bDepthTest)
```

<a id="sym-232312"></a>

## UDrawDebugLibrary::DrawDebugDirection

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2447 · function

```
void UDrawDebugLibrary::DrawDebugDirection(const FDebugDrawer & Drawer,const FVector & Location,const FVector & Direction,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawArrowLength,const float ArrowHeadScale)
```

Передаёт управление DrawDebugArrow с аргументами Drawer, Location, Location + DrawArrowLength * Direction, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 2447–2450

```
2449 Вызывает DrawDebugArrow(Drawer, Location, Location + DrawArrowLength * Direction, LineStyle, bDepthTest)
```

<a id="sym-232313"></a>

## UDrawDebugLibrary::DrawDebugVelocity

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2452 · function

```
void UDrawDebugLibrary::DrawDebugVelocity(const FDebugDrawer & Drawer,const FVector & Location,const FVector & Velocity,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawVelocityLineScale)
```

Передаёт управление DrawDebugLine с аргументами Drawer, Location, Location + DrawVelocityLineScale * Velocity, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 2452–2455

```
2454 Вызывает DrawDebugLine(Drawer, Location, Location + DrawVelocityLineScale * Velocity, LineStyle, bDepthTest)
```

<a id="sym-232314"></a>

## UDrawDebugLibrary::DrawDebugTransform

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2457 · function

```
void UDrawDebugLibrary::DrawDebugTransform(const FDebugDrawer & Drawer,const FTransform & Transform,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius)
```

AST · строки 2457–2466

```
2459 Объявляет — const FVector Location = Transform.GetLocation();
2460 Объявляет — const FQuat Rotation = Transform.GetRotation();
2461 Объявляет — const FVector Scale = Transform.GetScale3D();
2463 Вызывает DrawDebugLine(Drawer, Location, Location + Rotation.RotateVector(Scale * FVector(DrawRadius, 0, 0)), DrawDebugLineStyleWithColorNoOpacity(LineStyle, FLinearColor::Red), bDepthTest)
2464 Вызывает DrawDebugLine(Drawer, Location, Location + Rotation.RotateVector(Scale * FVector(0, DrawRadius, 0)), DrawDebugLineStyleWithColorNoOpacity(LineStyle, FLinearColor::Green), bDepthTest)
2465 Вызывает DrawDebugLine(Drawer, Location, Location + Rotation.RotateVector(Scale * FVector(0, 0, DrawRadius)), DrawDebugLineStyleWithColorNoOpacity(LineStyle, FLinearColor::Blue), bDepthTest)
```

<a id="sym-232315"></a>

## UDrawDebugLibrary::DrawDebugEvent

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2468 · function

```
void UDrawDebugLibrary::DrawDebugEvent(const FDebugDrawer & Drawer,bool bTimeUntilEventKnown,const float TimeUntilEvent,const FVector & Location,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Size)
```

AST · строки 2468–2482

```
2470 Вызывает DrawDebugLine( Drawer, Location + FVector(0, 0, +Size), Location + FVector(0, 0, -Size), LineStyle, bDepthTest)
2476 Вызывает DrawDebugSphere(Drawer, Location, FRotator::ZeroRotator, LineStyle, bDepthTest, Size * 0.1f, 8)
2478 Если (bTimeUntilEventKnown && TimeUntilEvent < 1.0f && TimeUntilEvent > -1.0f)
2480   Вызывает DrawDebugSphere(Drawer, Location + FVector(0, 0, TimeUntilEvent * Size), FRotator::ZeroRotator, LineStyle, bDepthTest, Size * 0.25f, 8)
```

<a id="sym-232316"></a>

## UDrawDebugLibrary::DrawDebugChair

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2485 · function

```
void UDrawDebugLibrary::DrawDebugChair(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugChairSettings & Settings)
```

AST · строки 2485–2516

```
2487 Объявляет — const float HalfWidth = Settings.Width / 2.0f;
2488 Объявляет — const FVector F0 = Location + Rotation.RotateVector(FVector(+HalfWidth, +HalfWidth, 0));
2489 Объявляет — const FVector F1 = Location + Rotation.RotateVector(FVector(+HalfWidth, -HalfWidth, 0));
2490 Объявляет — const FVector F2 = Location + Rotation.RotateVector(FVector(-HalfWidth, -HalfWidth, 0));
2491 Объявляет — const FVector F3 = Location + Rotation.RotateVector(FVector(-HalfWidth, +HalfWidth, 0));
2493 Объявляет — const FVector S0 = Location + Rotation.RotateVector(FVector(+HalfWidth, +HalfWidth, Settings.SeatHeight));
2494 Объявляет — const FVector S1 = Location + Rotation.RotateVector(FVector(+HalfWidth, -HalfWidth, Settings.SeatHeight));
2495 Объявляет — const FVector S2 = Location + Rotation.RotateVector(FVector(-HalfWidth, -HalfWidth, Settings.SeatHeight));
2496 Объявляет — const FVector S3 = Location + Rotation.RotateVector(FVector(-HalfWidth, +HalfWidth, Settings.SeatHeight));
2498 Объявляет — const FVector B2 = Location + Rotation.RotateVector(FVector(-HalfWidth - Settings.BackTilt, -HalfWidth, Settings.SeatHeight + Settings.BackHeight));
2499 Объявляет — const FVector B3 = Location + Rotation.RotateVector(FVector(-HalfWidth - Settings.BackTilt, +HalfWidth, Settings.SeatHeight + Settings.BackHeight));
2501 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { F0, S0 }, { F1, S1 }, { F2, S2 }, { F3, S3 }, { S0, S1 }, { S1, S2 }, { S2, S3 }, { S3, S0 }, { S2, B2 }, { S3, B3 }, { B2, B3 }, }, LineStyle, bDepthTest)
```

<a id="sym-232317"></a>

## UDrawDebugLibrary::DrawDebugDoor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2518 · function

```
void UDrawDebugLibrary::DrawDebugDoor(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugDoorSettings & Settings)
```

AST · строки 2518–2584

```
2520 Объявляет — const float HalfWidth = Settings.Width / 2.0f;
2522 Объявляет — const FVector F0 = Location + Rotation.RotateVector(FVector(0.0f, -HalfWidth, 0.0f));
2523 Объявляет — const FVector F1 = Location + Rotation.RotateVector(FVector(0.0f, +HalfWidth, 0.0f));
2524 Объявляет — const FVector F2 = Location + Rotation.RotateVector(FVector(0.0f, +HalfWidth, Settings.Height));
2525 Объявляет — const FVector F3 = Location + Rotation.RotateVector(FVector(0.0f, -HalfWidth, Settings.Height));
2527 Объявляет — const FVector LI0 = FVector(0.0f, -HalfWidth + Settings.Inset, Settings.Inset);
2528 Объявляет — const FVector LI1 = FVector(0.0f, +HalfWidth - Settings.Inset, Settings.Inset);
2529 Объявляет — const FVector LI2 = FVector(0.0f, +HalfWidth - Settings.Inset, Settings.Height - Settings.Inset);
2530 Объявляет — const FVector LI3 = FVector(0.0f, -HalfWidth + Settings.Inset, Settings.Height - Settings.Inset);
2532 Объявляет — const FVector OpenOffset = Settings.bHandleOnLeft ? FVector(0.0f, +HalfWidth - Settings.Inset, 0.0f) : FVector(0.0f, -HalfWidth + Settings.Inset, 0.0f);
2536 Объявляет — const FQuat OpenRotation = FQuat::MakeFromRotationVector(FVector(0.0f, 0.0f, FMath::DegreesToRadians(-Settings.OpenAngle)));
2538 Объявляет — const FVector I0 = Location + Rotation.RotateVector(OpenRotation.RotateVector(LI0 - OpenOffset) + OpenOffset);
2539 Объявляет — const FVector I1 = Location + Rotation.RotateVector(OpenRotation.RotateVector(LI1 - OpenOffset) + OpenOffset);
2540 Объявляет — const FVector I2 = Location + Rotation.RotateVector(OpenRotation.RotateVector(LI2 - OpenOffset) + OpenOffset);
2541 Объявляет — const FVector I3 = Location + Rotation.RotateVector(OpenRotation.RotateVector(LI3 - OpenOffset) + OpenOffset);
2543 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { F0, F1 }, { F1, F2 }, { F2, F3 }, { F3, F0 }, { I0, I1 }, { I1, I2 }, { I2, I3 }, { I3, I0 }, }, LineStyle, bDepthTest)
2555 Если (Settings.bOuterHandle)
2557   Объявляет — const FVector LOuterHandle = Settings.bHandleOnLeft ? FVector(+Settings.HandleRadius + Settings.HandleExtension, Settings.HandleOffset - Settings.Width, Settings.HandleHeight) : FVector(+Settings.HandleRadius + Settings.HandleExtension, Settings.Width - Settings.HandleOffset, Settings.HandleHeight);
2560   Объявляет — const FVector OuterHandle = Location + Rotation.RotateVector(OpenRotation.RotateVector(LOuterHandle) + OpenOffset);
2562   Вызывает DrawDebugSimpleSphere(Drawer, OuterHandle, FRotator::ZeroRotator, DrawDebugLineStyleWithType(LineStyle, EDrawDebugLineType::Solid), bDepthTest, Settings.HandleRadius)
2565 Если (Settings.bInnerHandle)
2567   Объявляет — const FVector LInnerHandle = Settings.bHandleOnLeft ? FVector(-Settings.HandleRadius - Settings.HandleExtension, Settings.HandleOffset - Settings.Width, Settings.HandleHeight) : FVector(-Settings.HandleRadius - Settings.HandleExtension, Settings.Width - Settings.HandleOffset, Settings.HandleHeight);
2570   Объявляет — const FVector InnerHandle = Location + Rotation.RotateVector(OpenRotation.RotateVector(LInnerHandle) + OpenOffset);
2572   Вызывает DrawDebugSimpleSphere(Drawer, InnerHandle, FRotator::ZeroRotator, DrawDebugLineStyleWithType(LineStyle, EDrawDebugLineType::Solid), bDepthTest, Settings.HandleRadius)
2575 Если (Settings.bDrawEntryArrow)
2577   Вызывает DrawDebugArrow( Drawer, Location + Rotation.RotateVector(FVector(-50.0f, 0.0f, 2.0f)), Location + Rotation.RotateVector(FVector(-10.0f, 0.0f, 2.0f)), LineStyle, bDepthTest)
```

<a id="sym-232318"></a>

## UDrawDebugLibrary::DrawDebugCamera

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2586 · function

```
void UDrawDebugLibrary::DrawDebugCamera(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,float Scale,float FOVDegrees)
```

AST · строки 2586–2616

```
2588 Вызывает DrawDebugRotation(Drawer, Location, Rotation, LineStyle, bDepthTest, Scale)
2589 Вызывает DrawDebugBox(Drawer, Location, Rotation, LineStyle, bDepthTest, FVector(Scale, Scale, Scale))
2592 Объявляет — const FRotationTranslationMatrix Axes(Rotation, Location);
2593 Объявляет — const FVector XAxis = Axes.GetScaledAxis(EAxis::X);
2594 Объявляет — const FVector YAxis = Axes.GetScaledAxis(EAxis::Y);
2595 Объявляет — const FVector ZAxis = Axes.GetScaledAxis(EAxis::Z);
2597 Объявляет — const FVector LensPoint = Location + XAxis * Scale;
2598 Объявляет — const float HalfLensSize = Scale * FMath::Tan(FMath::DegreesToRadians(FOVDegrees * 0.5f));
2600 Объявляет — const FVector C0 = LensPoint + XAxis * Scale+ (YAxis * HalfLensSize) + (ZAxis * HalfLensSize);
2601 Объявляет — const FVector C1 = LensPoint + XAxis * Scale+ (YAxis * HalfLensSize) - (ZAxis * HalfLensSize);
2602 Объявляет — const FVector C2 = LensPoint + XAxis * Scale- (YAxis * HalfLensSize) - (ZAxis * HalfLensSize);
2603 Объявляет — const FVector C3 = LensPoint + XAxis * Scale- (YAxis * HalfLensSize) + (ZAxis * HalfLensSize);
2605 Вызывает DrawDebugLinesPairsArrayView(Drawer, { { LensPoint, C0 }, { LensPoint, C1 }, { LensPoint, C2 }, { LensPoint, C3 }, { C0, C1 }, { C1, C2 }, { C2, C3 }, { C3, C0 }, }, LineStyle, bDepthTest)
```

<a id="sym-232319"></a>

## UDrawDebugLibrary::DrawDebugBackpack

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2618 · function

```
void UDrawDebugLibrary::DrawDebugBackpack(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugBackpackSettings & Settings)
```

AST · строки 2618–2659

```
2620 Вызывает DrawDebugBox( Drawer, Location + Rotation.RotateVector(FVector(Settings.Depth / 2, 0, 0)), Rotation, LineStyle, bDepthTest, FVector(Settings.Depth / 2, Settings.Width / 2, Settings.Height / 2))
2628 Объявляет — const float W = Settings.Width;
2629 Объявляет — const float H = Settings.Height;
2630 Объявляет — const float SD = Settings.StrapDistance;
2631 Объявляет — const float SW = Settings.StrapWidth;
2632 Объявляет — const float SHI = Settings.StrapHorizontalInset;
2633 Объявляет — const float SVI = Settings.StrapVerticalInset;
2634 Объявляет — const float SCH = Settings.StrapContactHeight;
2636 Вызывает DrawDebugCatmullRomSplineArrayView(Drawer, { Location + Rotation.RotateVector(FVector(0.0f, -W / 2 + SHI, +H / 2 - SVI)), Location + Rotation.RotateVector(FVector( -SD, -W / 2 + SHI, -H / 2 + SCH)), Location + Rotation.RotateVector(FVector(0.0f, -W / 2 + SHI, -H / 2 + SVI)), }, LineStyle, bDepthTest)
2642 Вызывает DrawDebugCatmullRomSplineArrayView(Drawer, { Location + Rotation.RotateVector(FVector(0.0f, -W / 2 + SHI + SW, +H / 2 - SVI)), Location + Rotation.RotateVector(FVector( -SD, -W / 2 + SHI + SW, -H / 2 + SCH)), Location + Rotation.RotateVector(FVector(0.0f, -W / 2 + SHI + SW, -H / 2 + SVI)), }, LineStyle, bDepthTest)
2648 Вызывает DrawDebugCatmullRomSplineArrayView(Drawer, { Location + Rotation.RotateVector(FVector(0.0f, +W / 2 - SHI, +H / 2 - SVI)), Location + Rotation.RotateVector(FVector( -SD, +W / 2 - SHI, -H / 2 + SCH)), Location + Rotation.RotateVector(FVector(0.0f, +W / 2 - SHI, -H / 2 + SVI)), }, LineStyle, bDepthTest)
2654 Вызывает DrawDebugCatmullRomSplineArrayView(Drawer, { Location + Rotation.RotateVector(FVector(0.0f, +W / 2 - SHI - SW, +H / 2 - SVI)), Location + Rotation.RotateVector(FVector( -SD, +W / 2 - SHI - SW, -H / 2 + SCH)), Location + Rotation.RotateVector(FVector(0.0f, +W / 2 - SHI - SW, -H / 2 + SVI)), }, LineStyle, bDepthTest)
```

<a id="sym-232320"></a>

## UDrawDebugLibrary::DrawDebugBriefcase

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2661 · function

```
void UDrawDebugLibrary::DrawDebugBriefcase(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugBriefcaseSettings & Settings)
```

AST · строки 2661–2684

```
2663 Вызывает DrawDebugBox( Drawer, Location + Rotation.RotateVector(FVector(0, 0, -Settings.HalfExtents.Z - Settings.HandleHeight)), Rotation, LineStyle, bDepthTest, Settings.HalfExtents)
2671 Вызывает DrawDebugCatmullRomSplineArrayView(Drawer, { Location + Rotation.RotateVector(FVector(+Settings.HandleLength / 2, -Settings.HandleWidth / 2, -Settings.HandleHeight)), Location + Rotation.RotateVector(FVector(+Settings.HandleLength / 2 - Settings.HandleLength / 8, -Settings.HandleWidth / 2, 0.0f)), Location + Rotation.RotateVector(FVector(-Settings.HandleLength / 2 + Settings.HandleLength / 8, -Settings.HandleWidth / 2, 0.0f)), Location + Rotation.RotateVector(FVector(-Settings.HandleLength / 2, -Settings.HandleWidth / 2, -Settings.HandleHeight)), }, LineStyle, bDepthTest, true)
2678 Вызывает DrawDebugCatmullRomSplineArrayView(Drawer, { Location + Rotation.RotateVector(FVector(+Settings.HandleLength / 2, +Settings.HandleWidth / 2, -Settings.HandleHeight)), Location + Rotation.RotateVector(FVector(+Settings.HandleLength / 2 - Settings.HandleLength / 8, +Settings.HandleWidth / 2, 0.0f)), Location + Rotation.RotateVector(FVector(-Settings.HandleLength / 2 + Settings.HandleLength / 8, +Settings.HandleWidth / 2, 0.0f)), Location + Rotation.RotateVector(FVector(-Settings.HandleLength / 2, +Settings.HandleWidth / 2, -Settings.HandleHeight)), }, LineStyle, bDepthTest, true)
```

<a id="sym-232321"></a>

## UDrawDebugLibrary::DrawDebugTrajectory

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2686 · function

```
void UDrawDebugLibrary::DrawDebugTrajectory(const FDebugDrawer & Drawer,const TArray<FVector> & Locations,const TArray<FVector> & Directions,const FTransform & RelativeTransform,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawArrowLength,const float PointRadius,const float ArrowHeadScale,const int32 Segments,const float VerticalOffset)
```

Передаёт управление DrawDebugTrajectoryFromArrayViews с аргументами Drawer, Locations, Directions, RelativeTransform, LineStyle, bDepthTest, DrawArrowLength, PointRadius, ArrowHeadScale, Segments, VerticalOffset. Сам вызов записан как отдельная инструкция.

AST · строки 2686–2689

```
2688 Вызывает DrawDebugTrajectoryFromArrayViews(Drawer, Locations, Directions, RelativeTransform, LineStyle, bDepthTest, DrawArrowLength, PointRadius, ArrowHeadScale, Segments, VerticalOffset)
```

<a id="sym-232322"></a>

## UDrawDebugLibrary::DrawDebugTrajectoryFromArrayViews

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2691 · function

```
void UDrawDebugLibrary::DrawDebugTrajectoryFromArrayViews(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const TArrayView<const FVector> Directions,const FTransform & RelativeTransform,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawArrowLength,const float PointRadius,const float ArrowHeadScale,const int32 Segments,const float VerticalOffset)
```

AST · строки 2691–2709

```
2693 Объявляет — const int32 SampleNum = FMath::Min(Locations.Num(), Directions.Num());
2695 Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
2697   Объявляет — const FVector Location = RelativeTransform.TransformPosition(Locations[SampleIdx]) + FVector(0.0f, 0.0f, VerticalOffset);
2698   Объявляет — const FVector Direction = RelativeTransform.TransformVectorNoScale(Directions[SampleIdx]);
2700   Вызывает DrawDebugSimpleSphere(Drawer, Location, FRotator::ZeroRotator, LineStyle, bDepthTest, PointRadius, Segments)
2701   Вызывает DrawDebugArrow(Drawer, Location, Location + DrawArrowLength * Direction, LineStyle, bDepthTest)
2703   Если (SampleIdx > 0)
2705     Объявляет — const FVector PrevLocation = RelativeTransform.TransformPosition(Locations[SampleIdx - 1]) + FVector(0.0f, 0.0f, VerticalOffset);
2706     Вызывает DrawDebugLine(Drawer, Location, PrevLocation, LineStyle, bDepthTest)
```

<a id="sym-232323"></a>

## UDrawDebugLibrary::DrawDebugTransformTrajectory

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2711 · function

```
void UDrawDebugLibrary::DrawDebugTransformTrajectory(const FDebugDrawer & Drawer,const FTransformTrajectory & TransformTrajectory,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float Radius,const float VerticalOffset)
```

AST · строки 2711–2732

```
2714 Объявляет — FTransformTrajectorySample TimeZeroSample = TransformTrajectory.GetSampleAtTime(0.0f);
2715 Вызывает DrawDebugSphere(Drawer, TimeZeroSample.Position + FVector(0.0f, 0.0f, VerticalOffset), FRotator::ZeroRotator, LineStyle, bDepthTest, Radius)
2717 Объявляет — const int32 SampleNum = TransformTrajectory.Samples.Num();
2718 Цикл — for (int32 SampleIdx = 0; SampleIdx < SampleNum; SampleIdx++)
2720   Объявляет — const FVector Location = TransformTrajectory.Samples[SampleIdx].Position + FVector(0.0f, 0.0f, VerticalOffset);
2721   Объявляет — const FQuat Rotation = TransformTrajectory.Samples[SampleIdx].Facing;
2723   Вызывает DrawDebugRotation(Drawer, Location, Rotation.Rotator(), LineStyle, bDepthTest, Radius)
2724   Вызывает DrawDebugString(Drawer, FString::Printf(TEXT("%5.2f"), TransformTrajectory.Samples[SampleIdx].TimeInSeconds), Location + FVector(0.0f, 0.0, 10.0f), FRotator::ZeroRotator, LineStyle)
2726   Если (SampleIdx > 0)
2728     Объявляет — const FVector PrevLocation = TransformTrajectory.Samples[SampleIdx - 1].Position + FVector(0.0f, 0.0f, VerticalOffset);
2729     Вызывает DrawDebugLine(Drawer, Location, PrevLocation, LineStyle, bDepthTest)
```

<a id="sym-232324"></a>

## UDrawDebugLibrary::DrawDebugPose

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2734 · function

```
void UDrawDebugLibrary::DrawDebugPose(const FDebugDrawer & Drawer,const TArray<FVector> & BoneLocations,const TArray<FVector> & BoneLinearVelocities,const FTransform & RelativeTransform,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawVelocityLineScale)
```

Передаёт управление DrawDebugPoseFromArrayViews с аргументами Drawer, BoneLocations, BoneLinearVelocities, RelativeTransform, LineStyle, bDepthTest, DrawVelocityLineScale. Сам вызов записан как отдельная инструкция.

AST · строки 2734–2737

```
2736 Вызывает DrawDebugPoseFromArrayViews(Drawer, BoneLocations, BoneLinearVelocities, RelativeTransform, LineStyle, bDepthTest, DrawVelocityLineScale)
```

<a id="sym-232325"></a>

## UDrawDebugLibrary::DrawDebugPoseFromArrayViews

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2739 · function

```
void UDrawDebugLibrary::DrawDebugPoseFromArrayViews(const FDebugDrawer & Drawer,const TArrayView<const FVector> BoneLocations,const TArrayView<const FVector> BoneLinearVelocities,const FTransform & RelativeTransform,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawVelocityLineScale)
```

AST · строки 2739–2751

```
2741 Объявляет — const int32 BoneNum = FMath::Min(BoneLocations.Num(), BoneLinearVelocities.Num());
2743 Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2745   Объявляет — const FVector Location = RelativeTransform.TransformPosition(BoneLocations[BoneIdx]);
2746   Объявляет — const FVector Velocity = RelativeTransform.TransformVector(BoneLinearVelocities[BoneIdx]);
2748   Вызывает DrawDebugSphere(Drawer, Location, FRotator::ZeroRotator, LineStyle, bDepthTest)
2749   Вызывает DrawDebugLine(Drawer, Location, Location + DrawVelocityLineScale * Velocity, LineStyle, bDepthTest)
```

<a id="sym-232326"></a>

## UDrawDebugLibrary::DrawDebugCurvesFromSkeletalMeshComponent

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2753 · function

```
void UDrawDebugLibrary::DrawDebugCurvesFromSkeletalMeshComponent(const FDebugDrawer & Drawer,const USkeletalMeshComponent * SkeletalMeshComponent,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugStringSettings & Settings)
```

AST · строки 2753–2781

```
2762 Если (!SkeletalMeshComponent)
2762   Завершает вызов без значения
2764 Объявляет — const FBlendedHeapCurve& Curves = SkeletalMeshComponent->GetAnimCurves();
2766 Объявляет — FString CurveString;
2768 Вызывает Curves.ForEachElement([&CurveString](const UE::Anim::FCurveElement& InCurveElement) { CurveString = CurveString + FString::Printf(TEXT("%s: % 6.3f\n"), *InCurveElement.Name.ToString(), InCurveElement.Value); })
2773 Вызывает DrawDebugStringView( Drawer, CurveString, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232327"></a>

## UDrawDebugLibrary::DrawDebugCurvesFromSkeletalMeshComponent::__anone9f2706a0302

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2769 · function

```
UDrawDebugLibrary::DrawDebugCurvesFromSkeletalMeshComponent::__anone9f2706a0302(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 2769–2771

```
2768 Захват лямбды — [&CurveString]
2770 Записывает в CurveString значение CurveString + FString::Printf(TEXT("%s: % 6.3f\n"), *InCurveElement.Name.ToString(), InCurveElement.Value)
```

<a id="sym-232328"></a>

## UDrawDebugLibrary::DrawDebugCurvesToCanvasFromSkeletalMeshComponent

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2783 · function

```
void UDrawDebugLibrary::DrawDebugCurvesToCanvasFromSkeletalMeshComponent(const FDebugDrawer & Drawer,const USkeletalMeshComponent * SkeletalMeshComponent,const FVector2D & Location,const FLinearColor Color,const FDrawDebugCanvasTextSettings & Settings)
```

AST · строки 2783–2807

```
2790 Если (!SkeletalMeshComponent)
2790   Завершает вызов без значения
2792 Объявляет — const FBlendedHeapCurve& Curves = SkeletalMeshComponent->GetAnimCurves();
2794 Объявляет — FString CurveString;
2796 Вызывает Curves.ForEachElement([&CurveString](const UE::Anim::FCurveElement& InCurveElement) { CurveString = CurveString + FString::Printf(TEXT("%s: % 6.3f\n"), *InCurveElement.Name.ToString(), InCurveElement.Value); })
2801 Вызывает DrawDebugCanvasStringView( Drawer, Location, CurveString, Color, Settings)
```

<a id="sym-232329"></a>

## UDrawDebugLibrary::DrawDebugCurvesToCanvasFromSkeletalMeshComponent::__anone9f2706a0402

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2797 · function

```
UDrawDebugLibrary::DrawDebugCurvesToCanvasFromSkeletalMeshComponent::__anone9f2706a0402(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 2797–2799

```
2796 Захват лямбды — [&CurveString]
2798 Записывает в CurveString значение CurveString + FString::Printf(TEXT("%s: % 6.3f\n"), *InCurveElement.Name.ToString(), InCurveElement.Value)
```

<a id="sym-232330"></a>

## UDrawDebugLibrary::DrawDebugStaticMeshBoundingBox

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2809 · function

```
void UDrawDebugLibrary::DrawDebugStaticMeshBoundingBox(const FDebugDrawer & Drawer,const UStaticMesh * StaticMesh,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest)
```

AST · строки 2809–2815

```
2811 Если (StaticMesh)
2813   Вызывает DrawDebugBoxSphereBounds(Drawer, Location, Rotation, LineStyle, bDepthTest, StaticMesh->GetBounds())
```

<a id="sym-232331"></a>

## UDrawDebugLibrary::DrawDebugVelocities

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2817 · function

```
void UDrawDebugLibrary::DrawDebugVelocities(const FDebugDrawer & Drawer,const TArray<FVector> & Locations,const TArray<FVector> & Velocities,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawVelocityLineScale)
```

Передаёт управление DrawDebugVelocitiesArrayView с аргументами Drawer, Locations, Velocities, LineStyle, bDepthTest, DrawVelocityLineScale. Сам вызов записан как отдельная инструкция.

AST · строки 2817–2820

```
2819 Вызывает DrawDebugVelocitiesArrayView(Drawer, Locations, Velocities, LineStyle, bDepthTest, DrawVelocityLineScale)
```

<a id="sym-232332"></a>

## UDrawDebugLibrary::DrawDebugVelocitiesArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2822 · function

```
void UDrawDebugLibrary::DrawDebugVelocitiesArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const TArrayView<const FVector> Velocities,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawVelocityLineScale)
```

AST · строки 2822–2830

```
2824 Объявляет — const int32 VelocityNum = FMath::Min(Locations.Num(), Velocities.Num());
2826 Цикл — for (int32 VelocityIdx = 0; VelocityIdx < VelocityNum; VelocityIdx++)
2828   Вызывает DrawDebugVelocity(Drawer, Locations[VelocityIdx], Velocities[VelocityIdx], LineStyle, bDepthTest, DrawVelocityLineScale)
```

<a id="sym-232333"></a>

## UDrawDebugLibrary::DrawDebugTransformsArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2833 · function

```
void UDrawDebugLibrary::DrawDebugTransformsArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const TArrayView<const FQuat4f> Rotations,const TArrayView<const FVector3f> Scales,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius)
```

AST · строки 2833–2860

```
2842 Вызывает check(Locations.Num() == Rotations.Num())
2843 Вызывает check(Locations.Num() == Scales.Num())
2845 Объявляет — const int32 TransformNum = Locations.Num();
2846 Цикл — for (int32 TransformIdx = 0; TransformIdx < TransformNum; TransformIdx++)
2848   Объявляет — const FTransform Transform = FTransform( ((FQuat)Rotations[TransformIdx]).GetNormalized(), Locations[TransformIdx], (FVector)Scales[TransformIdx]);
2853   Вызывает DrawDebugTransform( Drawer, Transform, LineStyle, bDepthTest, DrawRadius)
```

<a id="sym-232334"></a>

## UDrawDebugLibrary::DrawDebugRotationsQuatArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2862 · function

```
void UDrawDebugLibrary::DrawDebugRotationsQuatArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const TArrayView<const FQuat4f> Rotations,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const float DrawRadius)
```

AST · строки 2862–2882

```
2870 Объявляет — const int32 Num = FMath::Min(Locations.Num(), Rotations.Num());
2872 Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
2874   Вызывает DrawDebugRotation( Drawer, Locations[Idx], (FRotator)Rotations[Idx].Rotator(), LineStyle, bDepthTest, DrawRadius)
```

<a id="sym-232335"></a>

## UDrawDebugLibrary::GetDefaultBoneColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2884 · function

```
FLinearColor UDrawDebugLibrary::GetDefaultBoneColor()
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.025f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2884–2887

```
2886 Возвращает FLinearColor(0.0f, 0.0f, 0.025f, 1.0f)
```

<a id="sym-232336"></a>

## UDrawDebugLibrary::GetDefaultBoneRadius

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2889 · function

```
float UDrawDebugLibrary::GetDefaultBoneRadius()
```

AST · строки 2889–2892

```
2891 Возвращает 1.0f
```

<a id="sym-232337"></a>

## UDrawDebugLibrary::DrawDebugBone

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2894 · function

```
void UDrawDebugLibrary::DrawDebugBone(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FLinearColor Color,const bool bDepthTest,const float Radius,const int32 Segments,const bool bDrawTransform)
```

AST · строки 2894–2904

```
2896 Объявляет — FDrawDebugLineStyle LineStyle;
2897 Записывает в LineStyle.Color значение Color
2899 Вызывает DrawDebugSimpleSphere(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Segments)
2900 Если (bDrawTransform)
2902   Вызывает DrawDebugRotation(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232338"></a>

## UDrawDebugLibrary::DrawDebugBoneLink

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2906 · function

```
void UDrawDebugLibrary::DrawDebugBoneLink(const FDebugDrawer & Drawer,const FVector & ChildLocation,const FVector & ParentLocation,const FRotator & ParentRotation,const FLinearColor Color,const bool bDepthTest,const float Radius)
```

AST · строки 2906–2922

```
2908 Объявляет — FDrawDebugLineStyle LineStyle;
2909 Записывает в LineStyle.Color значение Color
2911 Объявляет — const FVector HalfWayLocation = (ChildLocation - ParentLocation) / 2.0f + ParentLocation;
2912 Объявляет — const float Length = (ChildLocation - ParentLocation).Length() - 2.0f * Radius;
2914 Если (Length > 0.0f)
2917   Объявляет — const FVector LocalPosition = ParentRotation.UnrotateVector(ChildLocation - ParentLocation);
2918   Объявляет — const FQuat LocalRotation = ParentRotation.Quaternion() * FQuat::FindBetween(FVector::UpVector, LocalPosition);
2920   Вызывает DrawDebugSquareBasePyramid(Drawer, HalfWayLocation, LocalRotation.Rotator(), LineStyle, bDepthTest, Length, Radius)
```

<a id="sym-232339"></a>

## UDrawDebugLibrary::DrawDebugSkeletonFromSkinnedMeshComponent

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2924 · function

```
void UDrawDebugLibrary::DrawDebugSkeletonFromSkinnedMeshComponent(const FDebugDrawer & Drawer,const USkinnedMeshComponent * SkinnedMeshComponent,const FLinearColor Color,const bool bDepthTest,const FDrawDebugSkeletonSettings & Settings)
```

AST · строки 2924–2989

```
2931 Если (!SkinnedMeshComponent)
2931   Завершает вызов без значения
2933 Объявляет — const int32 BoneNum = SkinnedMeshComponent->GetNumBones();
2935 Объявляет — const FTransform RootTransform = SkinnedMeshComponent->GetComponentTransform();
2937 Если (Settings.bDrawSimpleSkeleton)
2939   Объявляет — FDrawDebugLineStyle LineStyle;
2940   Записывает в LineStyle.Color значение Color
2941   Записывает в LineStyle.Thickness значение Settings.BoneRadius
2943   Объявляет — TArray<TPair<FVector, FVector>> LineSegments;
2944   Вызывает LineSegments.Reserve(BoneNum)
2946   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2948     Объявляет — const FName BoneName = SkinnedMeshComponent->GetBoneName(BoneIdx);
2949     Объявляет — const FVector BoneLocation = SkinnedMeshComponent->GetBoneLocation(BoneName, EBoneSpaces::WorldSpace);
2951     Объявляет — const FName ParentName = SkinnedMeshComponent->GetParentBone(BoneName);
2952     Если (ParentName != NAME_None)
2954       Объявляет — const FVector ParentLocation = SkinnedMeshComponent->GetBoneLocation(ParentName, EBoneSpaces::WorldSpace);
2956       Вызывает LineSegments.Add({ BoneLocation, ParentLocation })
2958     Иначе
2958       Если (Settings.bDrawRoot && !(RootTransform.GetLocation() - BoneLocation).IsNearlyZero())
2960         Вызывает DrawDebugLine(Drawer, BoneLocation, RootTransform.GetLocation(), LineStyle, bDepthTest)
2964   Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
2966 Иначе
2968   Цикл — for (int32 BoneIdx = 0; BoneIdx < BoneNum; BoneIdx++)
2970     Объявляет — const FName BoneName = SkinnedMeshComponent->GetBoneName(BoneIdx);
2971     Объявляет — const FTransform BoneTransform = SkinnedMeshComponent->GetBoneTransform(BoneName, ERelativeTransformSpace::RTS_World);
2973     Вызывает DrawDebugBone(Drawer, BoneTransform.GetLocation(), BoneTransform.GetRotation().Rotator(), Color, bDepthTest, Settings.BoneRadius, Settings.BoneSegmentNum, Settings.bDrawTransforms)
2975     Объявляет — const FName ParentName = SkinnedMeshComponent->GetParentBone(BoneName);
2976     Если (ParentName != NAME_None)
2978       Объявляет — const FTransform ParentTransform = SkinnedMeshComponent->GetBoneTransform(ParentName, ERelativeTransformSpace::RTS_World);
2980       Вызывает DrawDebugBoneLink(Drawer, BoneTransform.GetLocation(), ParentTransform.GetLocation(), ParentTransform.GetRotation().Rotator(), Color, bDepthTest, Settings.BoneRadius)
2982     Иначе
2982       Если (Settings.bDrawRoot && !(RootTransform.GetLocation() - BoneTransform.GetLocation()).IsNearlyZero())
2984         Вызывает DrawDebugBone(Drawer, RootTransform.GetLocation(), RootTransform.GetRotation().Rotator(), Settings.RootBoneColor, bDepthTest, Settings.BoneRadius, Settings.BoneSegmentNum, Settings.bDrawTransforms)
2985         Вызывает DrawDebugBoneLink(Drawer, BoneTransform.GetLocation(), RootTransform.GetLocation(), RootTransform.GetRotation().Rotator(), Settings.RootBoneColor, bDepthTest, Settings.BoneRadius)
```

<a id="sym-232340"></a>

## UDrawDebugLibrary::DrawDebugSkeletonArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 2991 · function

```
void UDrawDebugLibrary::DrawDebugSkeletonArrayView(const FDebugDrawer & Drawer,const FVector RootLocation,const FQuat4f RootRotation,const TArrayView<const FVector> BoneLocations,const TArrayView<const FQuat4f> BoneRotations,const TArrayView<const int32> BoneIndices,const TArrayView<const int32> BoneParents,const FLinearColor Color,const bool bDepthTest,const FDrawDebugSkeletonSettings & Settings)
```

AST · строки 2991–3048

```
3003 Если (Settings.bDrawSimpleSkeleton)
3005   Объявляет — FDrawDebugLineStyle LineStyle;
3006   Записывает в LineStyle.Color значение Color
3007   Записывает в LineStyle.Thickness значение Settings.BoneRadius
3009   Объявляет — TArray<TPair<FVector, FVector>> LineSegments;
3010   Вызывает LineSegments.Reserve(BoneIndices.Num())
3012   Перебор — for (int32 BoneIdx : BoneIndices)
3014     Объявляет — const int32 ParentIdx = BoneParents[BoneIdx];
3016     Если (ParentIdx != INDEX_NONE)
3018       Вызывает LineSegments.Add({ BoneLocations[BoneIdx], BoneLocations[ParentIdx] })
3020     Иначе
3020       Если (Settings.bDrawRoot && !(RootLocation - BoneLocations[BoneIdx]).IsNearlyZero())
3022         Вызывает DrawDebugLine(Drawer, BoneLocations[BoneIdx], RootLocation, LineStyle, bDepthTest)
3026   Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
3028 Иначе
3031   Перебор — for (int32 BoneIdx : BoneIndices)
3033     Вызывает DrawDebugBone(Drawer, BoneLocations[BoneIdx], (FRotator)BoneRotations[BoneIdx].Rotator(), Color, bDepthTest, Settings.BoneRadius, Settings.BoneSegmentNum, Settings.bDrawTransforms)
3035     Объявляет — const int32 ParentIdx = BoneParents[BoneIdx];
3037     Если (ParentIdx != INDEX_NONE)
3039       Вызывает DrawDebugBoneLink(Drawer, BoneLocations[BoneIdx], BoneLocations[ParentIdx], (FRotator)BoneRotations[ParentIdx].Rotator(), Color, bDepthTest, Settings.BoneRadius)
3041     Иначе
3041       Если (Settings.bDrawRoot && !(RootLocation - BoneLocations[BoneIdx]).IsNearlyZero())
3043         Вызывает DrawDebugBone(Drawer, RootLocation, (FRotator)RootRotation.Rotator(), Settings.RootBoneColor, bDepthTest, Settings.BoneRadius, Settings.BoneSegmentNum, Settings.bDrawTransforms)
3044         Вызывает DrawDebugBoneLink(Drawer, BoneLocations[BoneIdx], RootLocation, (FRotator)RootRotation.Rotator(), Settings.RootBoneColor, bDepthTest, Settings.BoneRadius)
```

<a id="sym-232341"></a>

## UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3050 · function

```
void UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> BoneLocations,const TArrayView<const FVector3f> BoneVelocities,const TArrayView<const int32> BoneIndices,const FLinearColor Color,const float Thickness,const bool bDepthTest,const float Scale)
```

AST · строки 3050–3073

```
3060 Объявляет — FDrawDebugLineStyle LineStyle;
3061 Записывает в LineStyle.Color значение Color
3062 Записывает в LineStyle.Thickness значение Thickness
3064 Объявляет — TArray<TPair<FVector, FVector>> LineSegments;
3065 Вызывает LineSegments.Reserve(BoneIndices.Num())
3067 Перебор — for (const int32 BoneIdx : BoneIndices)
3069   Вызывает LineSegments.Add({ BoneLocations[BoneIdx], BoneLocations[BoneIdx] + Scale * (FVector)BoneVelocities[BoneIdx] })
3072 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232342"></a>

## UDrawDebugLibrary::DrawDebugRangeTrajectoryArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3075 · function

```
void UDrawDebugLibrary::DrawDebugRangeTrajectoryArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> TrajectoryLocations,const TArrayView<const FQuat4f> TrajectoryRotations,const bool bDepthTest,const FVector & ForwardVector,const bool bDrawOrientations,const bool bDrawStartingAtOrigin,const FVector & OriginOffset)
```

AST · строки 3075–3159

```
3085 Объявляет — const int32 FrameNum = TrajectoryLocations.Num();
3086 Если (FrameNum == 0)
3086   Завершает вызов без значения
3088 Объявляет — FDrawDebugPointStyle PointStyle;
3089 Записывает в PointStyle.Color значение FColor::Black.WithAlpha(64)
3090 Записывает в PointStyle.Thickness значение 1.25f
3092 Объявляет — FDrawDebugPointStyle ThickPointStyle;
3093 Записывает в ThickPointStyle.Color значение FColor::Black.WithAlpha(64)
3094 Записывает в ThickPointStyle.Thickness значение 2.5f
3096 Объявляет — FDrawDebugLineStyle LineStyle;
3097 Записывает в LineStyle.Color значение FColor::Black.WithAlpha(64)
3098 Записывает в LineStyle.Thickness значение 1.0f
3100 Объявляет — TArray<TPair<FVector, FVector>> LineSegments;
3101 Вызывает LineSegments.Reserve(FrameNum)
3103 Объявляет — TArray<FVector> Points;
3104 Вызывает Points.Reserve(FrameNum)
3106 Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
3108   Объявляет — FVector CurrLocation = TrajectoryLocations[FrameIdx];
3109   Если (bDrawStartingAtOrigin)
3111     Записывает в CurrLocation значение OriginOffset + ((FQuat)TrajectoryRotations[0]).GetNormalized().UnrotateVector(CurrLocation - TrajectoryLocations[0])
3114   Объявляет — const bool bFirstOrLastPoint = FrameIdx == 0 || FrameIdx == FrameNum - 1;
3116   Если (bFirstOrLastPoint)
3118     Вызывает DrawDebugPoint(Drawer, CurrLocation, ThickPointStyle, bDepthTest)
3120   Иначе
3122     Вызывает Points.Add(CurrLocation)
3125   Если (bDrawOrientations)
3127     Если (bFirstOrLastPoint || (FrameIdx % 3 == 0))
3129       Объявляет — FVector CurrDirection = ((FQuat)TrajectoryRotations[FrameIdx]).GetNormalized().RotateVector(ForwardVector);
3130       Если (bDrawStartingAtOrigin)
3132         Записывает в CurrDirection значение ((FQuat)TrajectoryRotations[0]).GetNormalized().UnrotateVector(CurrDirection)
3135       Вызывает DrawDebugFlatArrow( Drawer, CurrLocation, CurrDirection.Rotation(), LineStyle, bDepthTest, 15.0f, 15.0f)
3145   Если (FrameIdx < FrameNum - 1)
3147     Объявляет — FVector NextLocation = TrajectoryLocations[FrameIdx + 1];
3148     Если (bDrawStartingAtOrigin)
3150       Записывает в NextLocation значение OriginOffset + ((FQuat)TrajectoryRotations[0]).GetNormalized().UnrotateVector(NextLocation - TrajectoryLocations[0])
3153     Вызывает LineSegments.Add({ CurrLocation, NextLocation })
3157 Вызывает DrawDebugPointsArrayView(Drawer, Points, PointStyle, bDepthTest)
3158 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232343"></a>

## UDrawDebugLibrary::DrawDebugStringSegmentNum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3161 · function

```
int32 UDrawDebugLibrary::DrawDebugStringSegmentNum(const FString & String,const FDrawDebugStringSettings & Settings)
```

Возвращает результат DrawDebugStringViewSegmentNum с аргументами String, Settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3161–3164

```
3163 Возвращает DrawDebugStringViewSegmentNum(String, Settings)
```

<a id="sym-232344"></a>

## UDrawDebugLibrary::DrawDebugStringViewSegmentNum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3166 · function

```
int32 UDrawDebugLibrary::DrawDebugStringViewSegmentNum(const FStringView String,const FDrawDebugStringSettings & Settings)
```

AST · строки 3166–3182

```
3168 Объявляет — const int32 CharNum = String.Len();
3170 Объявляет — int32 SegmentNum = 0;
3172 Цикл — for (int32 CharIdx = 0; CharIdx < CharNum; CharIdx++)
3174   Если (String.GetData()[CharIdx] >= '!' && String.GetData()[CharIdx] <= '~')
3176     Объявляет — const int32 TableIdx = String.GetData()[CharIdx] - '!';
3177     Обновляет SegmentNum операцией += с Settings.bMonospaced ? UE::DrawDebugLibrary::Private::MonoStringLineNums[TableIdx] : UE::DrawDebugLibrary::Private::StringLineNums[TableIdx]
3181 Возвращает SegmentNum
```

<a id="sym-232345"></a>

## UDrawDebugLibrary::DrawDebugTextSegmentNum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3184 · function

```
int32 UDrawDebugLibrary::DrawDebugTextSegmentNum(const FText & Text,const FDrawDebugStringSettings & Settings)
```

AST · строки 3184–3187

```
3186 Возвращает DrawDebugStringViewSegmentNum(Text.ToString(), Settings)
```

<a id="sym-232346"></a>

## UDrawDebugLibrary::DrawDebugNameSegmentNum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3189 · function

```
int32 UDrawDebugLibrary::DrawDebugNameSegmentNum(const FName & Name,const FDrawDebugStringSettings & Settings)
```

AST · строки 3189–3192

```
3191 Возвращает DrawDebugStringViewSegmentNum(Name.ToString(), Settings)
```

<a id="sym-232347"></a>

## UDrawDebugLibrary::DrawDebugStringDimensions

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3194 · function

```
FVector UDrawDebugLibrary::DrawDebugStringDimensions(const FString & String,const FDrawDebugStringSettings & Settings)
```

Возвращает результат DrawDebugStringViewDimensions с аргументами String, Settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3194–3197

```
3196 Возвращает DrawDebugStringViewDimensions(String, Settings)
```

<a id="sym-232348"></a>

## UDrawDebugLibrary::DrawDebugStringViewDimensions

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3199 · function

```
FVector UDrawDebugLibrary::DrawDebugStringViewDimensions(const FStringView String,const FDrawDebugStringSettings & Settings)
```

AST · строки 3199–3239

```
3201 Объявляет — const int32 CharNum = String.Len();
3203 Объявляет — float XOffsetMax = 0.0f;
3204 Объявляет — float XOffset = 0.0;
3205 Объявляет — float YOffset = 0.0;
3207 Цикл — for (int32 CharIdx = 0; CharIdx < CharNum; CharIdx++)
3209   Если (String.GetData()[CharIdx] == '\n')
3211     Записывает в XOffsetMax значение FMath::Max(XOffsetMax, XOffset)
3212     Записывает в XOffset значение 0.0
3213     Обновляет YOffset операцией -= с Settings.HeightScale * Settings.LineSpacing * Settings.Height
3215   Иначе
3215     Если (String.GetData()[CharIdx] == '\r')
3217       Записывает в XOffsetMax значение FMath::Max(XOffsetMax, XOffset)
3218       Записывает в XOffset значение 0.0
3220     Иначе
3220       Если (String.GetData()[CharIdx] == '\t')
3222         Обновляет XOffset операцией += с 4.0f * Settings.WidthScale * 0.5f * Settings.Height + Settings.CharacterSpacing
3224       Иначе
3224         Если (String.GetData()[CharIdx] < '!' || String.GetData()[CharIdx] > '~')
3226           Обновляет XOffset операцией += с Settings.WidthScale * 0.5f * Settings.Height + Settings.CharacterSpacing
3228         Иначе
3230           Объявляет — const int32 TableIdx = String.GetData()[CharIdx] - '!';
3231           Обновляет XOffset операцией += с Settings.WidthScale * (Settings.bMonospaced ? 0.5f : (float)UE::DrawDebugLibrary::Private::StringLineAdvs[TableIdx] / 128) * Settings.Height + Settings.CharacterSpacing
3235 Записывает в XOffsetMax значение FMath::Max(XOffsetMax, XOffset)
3236 Обновляет YOffset операцией -= с Settings.HeightScale * Settings.LineSpacing * Settings.Height
3238 Возвращает FVector(0, XOffsetMax, -YOffset)
```

<a id="sym-232349"></a>

## UDrawDebugLibrary::DrawDebugTextDimensions

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3241 · function

```
FVector UDrawDebugLibrary::DrawDebugTextDimensions(const FText & Text,const FDrawDebugStringSettings & Settings)
```

AST · строки 3241–3244

```
3243 Возвращает DrawDebugStringViewDimensions(Text.ToString(), Settings)
```

<a id="sym-232350"></a>

## UDrawDebugLibrary::DrawDebugNameDimensions

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3246 · function

```
FVector UDrawDebugLibrary::DrawDebugNameDimensions(const FName & Name,const FDrawDebugStringSettings & Settings)
```

AST · строки 3246–3249

```
3248 Возвращает DrawDebugStringViewDimensions(Name.ToString(), Settings)
```

<a id="sym-232351"></a>

## UDrawDebugLibrary::DrawDebugTextCenteringOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3251 · function

```
FVector UDrawDebugLibrary::DrawDebugTextCenteringOffset(const FText & Text,const FDrawDebugStringSettings & Settings)
```

AST · строки 3251–3254

```
3253 Возвращает DrawDebugStringViewCenteringOffset(Text.ToString(), Settings)
```

<a id="sym-232352"></a>

## UDrawDebugLibrary::DrawDebugStringCenteringOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3256 · function

```
FVector UDrawDebugLibrary::DrawDebugStringCenteringOffset(const FString & String,const FDrawDebugStringSettings & Settings)
```

Возвращает результат DrawDebugStringViewCenteringOffset с аргументами String, Settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3256–3259

```
3258 Возвращает DrawDebugStringViewCenteringOffset(String, Settings)
```

<a id="sym-232353"></a>

## UDrawDebugLibrary::DrawDebugStringViewCenteringOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3261 · function

```
FVector UDrawDebugLibrary::DrawDebugStringViewCenteringOffset(const FStringView String,const FDrawDebugStringSettings & Settings)
```

AST · строки 3261–3265

```
3263 Объявляет — const FVector Dimensions = DrawDebugStringViewDimensions(String, Settings);
3264 Возвращает FVector(0.0f, -Dimensions.Y / 2, Dimensions.Z / 2)
```

<a id="sym-232354"></a>

## UDrawDebugLibrary::DrawDebugNameCenteringOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3267 · function

```
FVector UDrawDebugLibrary::DrawDebugNameCenteringOffset(const FName & Name,const FDrawDebugStringSettings & Settings)
```

AST · строки 3267–3270

```
3269 Возвращает DrawDebugStringViewCenteringOffset(Name.ToString(), Settings)
```

<a id="sym-232355"></a>

## UDrawDebugLibrary::DrawDebugString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3272 · function

```
void UDrawDebugLibrary::DrawDebugString(const FDebugDrawer & Drawer,const FString & String,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugStringSettings & Settings)
```

Передаёт управление DrawDebugStringView с аргументами Drawer, String, Location, Rotation, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 3272–3275

```
3274 Вызывает DrawDebugStringView(Drawer, String, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232356"></a>

## UDrawDebugLibrary::DrawDebugStringView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3277 · function

```
void UDrawDebugLibrary::DrawDebugStringView(const FDebugDrawer & Drawer,const FStringView String,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugStringSettings & Settings)
```

AST · строки 3277–3348

```
3279 Объявляет — const int32 CharNum = String.Len();
3281 Объявляет — TArray<TPair<FVector, FVector>> LineSegments;
3282 Вызывает LineSegments.Reserve(DrawDebugStringViewSegmentNum(String, Settings))
3284 Объявляет — float InitialXOffset = 0.0f;
3285 Объявляет — float InitialYOffset = 0.0f;
3287 Если (Settings.bCenterHorizontally || Settings.bCenterVertically)
3289   Объявляет — const FVector Dimensions = DrawDebugStringViewDimensions(String, Settings);
3290   Если (Settings.bCenterHorizontally)
3290     Обновляет InitialXOffset операцией -= с Dimensions.Y / 2
3291   Если (Settings.bCenterVertically)
3291     Обновляет InitialYOffset операцией += с Dimensions.Z / 2
3294 Объявляет — float XOffset = InitialXOffset;
3295 Объявляет — float YOffset = InitialYOffset;
3297 Цикл — for (int32 CharIdx = 0; CharIdx < CharNum; CharIdx++)
3299   Если (String.GetData()[CharIdx] == '\n')
3301     Записывает в XOffset значение InitialXOffset
3302     Обновляет YOffset операцией -= с Settings.LineSpacing * Settings.HeightScale * Settings.Height
3304   Иначе
3304     Если (String.GetData()[CharIdx] == '\r')
3306       Записывает в XOffset значение InitialXOffset
3308     Иначе
3308       Если (String.GetData()[CharIdx] == '\t')
3310         Обновляет XOffset операцией += с 4.0f * Settings.WidthScale * 0.5f * Settings.Height + Settings.CharacterSpacing
3312       Иначе
3312         Если (String.GetData()[CharIdx] < '!' || String.GetData()[CharIdx] > '~')
3314           Обновляет XOffset операцией += с Settings.WidthScale * 0.5f * Settings.Height + Settings.CharacterSpacing
3316         Иначе
3318           Объявляет — const int32 TableIdx = String.GetData()[CharIdx] - '!';
3319           Объявляет — const int32 SegmentNum = Settings.bMonospaced ? UE::DrawDebugLibrary::Private::MonoStringLineNums[TableIdx] : UE::DrawDebugLibrary::Private::StringLineNums[TableIdx];
3320           Объявляет — const int32 SegmentOff = Settings.bMonospaced ? UE::DrawDebugLibrary::Private::MonoStringLineOffsets[TableIdx] : UE::DrawDebugLibrary::Private::StringLineOffsets[TableIdx];
3321           Объявляет — const int* Segments = Settings.bMonospaced ? UE::DrawDebugLibrary::Private::MonoStringLineSegments : UE::DrawDebugLibrary::Private::StringLineSegments;
3323           Цикл — for (int32 SegmentIdx = 0; SegmentIdx < SegmentNum; SegmentIdx++)
3325             Объявляет — const int32 XStartInt = (0x000000FF & (Segments[SegmentOff + SegmentIdx] >> 0));
3326             Объявляет — const int32 YStartInt = (0x000000FF & (Segments[SegmentOff + SegmentIdx] >> 8));
3327             Объявляет — const int32 XEndInt = (0x000000FF & (Segments[SegmentOff + SegmentIdx] >> 16));
3328             Объявляет — const int32 YEndInt = (0x000000FF & (Segments[SegmentOff + SegmentIdx] >> 24));
3330             Объявляет — const FVector Start = FVector( 0.0f, XOffset + Settings.WidthScale * Settings.Height * (((float)XStartInt) / 128), YOffset - Settings.HeightScale * Settings.Height * (1.0f - ((float)YStartInt) / 128));
3335             Объявляет — const FVector End = FVector( 0.0f, XOffset + Settings.WidthScale * Settings.Height * (((float)XEndInt) / 128), YOffset - Settings.HeightScale * Settings.Height * (1.0f - ((float)YEndInt) / 128));
3340             Вызывает LineSegments.Add({ Rotation.RotateVector(Start) + Location, Rotation.RotateVector(End) + Location })
3343           Обновляет XOffset операцией += с Settings.WidthScale * (Settings.bMonospaced ? 0.5f : (float)UE::DrawDebugLibrary::Private::StringLineAdvs[TableIdx] / 128) * Settings.Height + Settings.CharacterSpacing
3347 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232357"></a>

## UDrawDebugLibrary::DrawDebugName

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3350 · function

```
void UDrawDebugLibrary::DrawDebugName(const FDebugDrawer & Drawer,const FName & Name,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugStringSettings & Settings)
```

AST · строки 3350–3353

```
3352 Вызывает DrawDebugStringView(Drawer, Name.ToString(), Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232358"></a>

## UDrawDebugLibrary::DrawDebugNames

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3355 · function

```
void UDrawDebugLibrary::DrawDebugNames(const FDebugDrawer & Drawer,const TArray<FName> & Names,const FVector & Location,const FRotator & Rotation,const FString & Separator,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugStringSettings & Settings)
```

Передаёт управление DrawDebugNamesArrayView с аргументами Drawer, Names, Location, Rotation, Separator, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 3355–3358

```
3357 Вызывает DrawDebugNamesArrayView(Drawer, Names, Location, Rotation, Separator, LineStyle, bDepthTest, Settings)
```

<a id="sym-232359"></a>

## UDrawDebugLibrary::DrawDebugNamesArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3360 · function

```
void UDrawDebugLibrary::DrawDebugNamesArrayView(const FDebugDrawer & Drawer,const TArrayView<const FName> Names,const FVector & Location,const FRotator & Rotation,const FStringView Separator,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugStringSettings & Settings)
```

AST · строки 3360–3375

```
3362 Объявляет — FString String;
3363 Объявляет — const int32 NameNum = Names.Num();
3365 Цикл — for (int32 NameIdx = 0; NameIdx < NameNum; NameIdx++)
3367   Обновляет String операцией += с Names[NameIdx].ToString()
3368   Если (NameIdx != NameNum - 1)
3370     Обновляет String операцией += с Separator
3374 Вызывает DrawDebugStringView(Drawer, String, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232360"></a>

## UDrawDebugLibrary::DrawDebugText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3377 · function

```
void UDrawDebugLibrary::DrawDebugText(const FDebugDrawer & Drawer,const FText & Text,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FDrawDebugStringSettings & Settings)
```

AST · строки 3377–3380

```
3379 Вызывает DrawDebugStringView(Drawer, Text.ToString(), Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232361"></a>

## UDrawDebugLibrary::VisualLoggerDrawString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3383 · function

```
void UDrawDebugLibrary::VisualLoggerDrawString(const FDebugDrawer & Drawer,const FString & String,const FVector & Location,const FLinearColor Color)
```

Передаёт управление Drawer.VisualLoggerDrawString с аргументами String, Location, Color. Сам вызов записан как отдельная инструкция.

AST · строки 3383–3386

```
3385 Вызывает Drawer.VisualLoggerDrawString(String, Location, Color)
```

<a id="sym-232362"></a>

## UDrawDebugLibrary::VisualLoggerDrawStringView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3388 · function

```
void UDrawDebugLibrary::VisualLoggerDrawStringView(const FDebugDrawer & Drawer,const FStringView String,const FVector & Location,const FLinearColor Color)
```

Передаёт управление Drawer.VisualLoggerDrawString с аргументами String, Location, Color. Сам вызов записан как отдельная инструкция.

AST · строки 3388–3391

```
3390 Вызывает Drawer.VisualLoggerDrawString(String, Location, Color)
```

<a id="sym-232363"></a>

## UDrawDebugLibrary::VisualLoggerDrawName

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3393 · function

```
void UDrawDebugLibrary::VisualLoggerDrawName(const FDebugDrawer & Drawer,const FName & Name,const FVector & Location,const FLinearColor Color)
```

AST · строки 3393–3396

```
3395 Вызывает Drawer.VisualLoggerDrawString(Name.ToString(), Location, Color)
```

<a id="sym-232364"></a>

## UDrawDebugLibrary::VisualLoggerDrawText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3398 · function

```
void UDrawDebugLibrary::VisualLoggerDrawText(const FDebugDrawer & Drawer,const FText & Text,const FVector & Location,const FLinearColor Color)
```

AST · строки 3398–3401

```
3400 Вызывает Drawer.VisualLoggerDrawString(Text.ToString(), Location, Color)
```

<a id="sym-232365"></a>

## UDrawDebugLibrary::DrawDebugMoverOrientation

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3404 · function

```
void UDrawDebugLibrary::DrawDebugMoverOrientation(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest,const FVector ForwardVector,const float Scale)
```

AST · строки 3404–3435

```
3406 Вызывает DrawDebugRotation( Drawer, Location, Rotation, LineStyle, true, Scale / 3.0f)
3414 Объявляет — const float ArrowSize = (2.0f / 3.0f) * Scale;
3415 Объявляет — const FVector ArrowDirection = Rotation.RotateVector(ForwardVector);
3416 Объявляет — const FVector ArrowPosition = Location - (2.0f * ArrowSize / 3.0f) * ArrowDirection;
3418 Вызывает DrawDebugFlatArrow( Drawer, ArrowPosition, ArrowDirection.Rotation(), LineStyle, true, 2.0f * ArrowSize, 2.0f * ArrowSize)
3427 Вызывает DrawDebugCircle( Drawer, Location, FRotator::ZeroRotator, LineStyle, true, Scale, 31)
```

<a id="sym-232366"></a>

## UDrawDebugLibrary::DrawDebugGraph

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3437 · function

```
void UDrawDebugLibrary::DrawDebugGraph(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArray<float> & Xvalues,const TArray<float> & Yvalues,const float Xmin,const float Xmax,const float Ymin,const float Ymax,const float XaxisLength,const float YaxisLength,const FDrawDebugLineStyle & TextLineStyle,const FDrawDebugLineStyle & AxesLineStyle,const FDrawDebugLineStyle & PlotLineStyle,const bool bDepthTest,const FDrawDebugGraphAxesSettings & AxesSettings)
```

Передаёт управление DrawDebugGraphArrayView с аргументами  Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, TextLineStyle, AxesLineStyle, PlotLineStyle, bDepthTest, AxesSettings. Сам вызов записан как отдельная инструкция.

AST · строки 3437–3472

```
3455 Вызывает DrawDebugGraphArrayView( Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, TextLineStyle, AxesLineStyle, PlotLineStyle, bDepthTest, AxesSettings)
```

<a id="sym-232367"></a>

## UDrawDebugLibrary::DrawDebugGraphArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3474 · function

```
void UDrawDebugLibrary::DrawDebugGraphArrayView(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArrayView<const float> Xvalues,const TArrayView<const float> Yvalues,const float Xmin,const float Xmax,const float Ymin,const float Ymax,const float XaxisLength,const float YaxisLength,const FDrawDebugLineStyle & TextLineStyle,const FDrawDebugLineStyle & AxesLineStyle,const FDrawDebugLineStyle & PlotLineStyle,const bool bDepthTest,const FDrawDebugGraphAxesSettings & AxesSettings)
```

AST · строки 3474–3517

```
3492 Вызывает DrawDebugGraphAxes( Drawer, Location, Rotation, XaxisLength, YaxisLength, TextLineStyle, AxesLineStyle, bDepthTest, AxesSettings)
3503 Вызывает DrawDebugGraphLineArrayView( Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, PlotLineStyle, bDepthTest)
```

<a id="sym-232368"></a>

## UDrawDebugLibrary::DrawDebugGraphAxesLabels

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3519 · function

```
void UDrawDebugLibrary::DrawDebugGraphAxesLabels(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float XaxisLength,const float YaxisLength,const FDrawDebugLineStyle & TextLineStyle,const bool bDepthTest,const FDrawDebugGraphAxesSettings & AxesSettings)
```

AST · строки 3519–3561

```
3529 Объявляет — const FVector TitleDimension = DrawDebugStringViewDimensions(AxesSettings.Title, AxesSettings.TitleSettings);
3531 Вызывает DrawDebugStringView( Drawer, AxesSettings.Title, Location + Rotation.RotateVector(FVector(0.0, XaxisLength / 2.0f - TitleDimension.Y / 2.0f, YaxisLength + 1.1f * TitleDimension.Z)), Rotation, TextLineStyle, bDepthTest, AxesSettings.TitleSettings)
3540 Объявляет — const FVector XlabelDimension = DrawDebugStringViewDimensions(AxesSettings.XaxisLabel, AxesSettings.AxisLabelSettings);
3542 Вызывает DrawDebugStringView( Drawer, AxesSettings.XaxisLabel, Location + Rotation.RotateVector(FVector(0.0, XaxisLength / 2.0f - XlabelDimension.Y / 2.0f, -0.1f * XlabelDimension.Z)), Rotation, TextLineStyle, bDepthTest, AxesSettings.AxisLabelSettings)
3551 Объявляет — const FVector YlabelDimension = DrawDebugStringViewDimensions(AxesSettings.YaxisLabel, AxesSettings.AxisLabelSettings);
3553 Вызывает DrawDebugStringView( Drawer, AxesSettings.YaxisLabel, Location + Rotation.RotateVector(FVector(0.0, -YlabelDimension.Z - 0.1f * YlabelDimension.Z, YaxisLength / 2 - YlabelDimension.Y / 2)), (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(UE_PI / 2, 0, 0))).Rotator(), TextLineStyle, bDepthTest, AxesSettings.AxisLabelSettings)
```

<a id="sym-232369"></a>

## UDrawDebugLibrary::DrawDebugGraphAxes

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3563 · function

```
void UDrawDebugLibrary::DrawDebugGraphAxes(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float XaxisLength,const float YaxisLength,const FDrawDebugLineStyle & TextLineStyle,const FDrawDebugLineStyle & AxesLineStyle,const bool bDepthTest,const FDrawDebugGraphAxesSettings & AxesSettings)
```

AST · строки 3563–3624

```
3574 Если (AxesSettings.bDrawAxesBox)
3576   Объявляет — const FVector A0 = Location;
3577   Объявляет — const FVector A1 = Location + Rotation.RotateVector(FVector(0, XaxisLength, 0));
3578   Объявляет — const FVector A2 = Location + Rotation.RotateVector(FVector(0, XaxisLength, YaxisLength));
3579   Объявляет — const FVector A3 = Location + Rotation.RotateVector(FVector(0, 0, YaxisLength));
3581   Вызывает DrawDebugLinesPairsArrayView( Drawer, { { A0, A1 }, { A1, A2 }, { A2, A3 }, { A3, A0 }, }, AxesLineStyle, bDepthTest)
3592 Иначе
3594   Вызывает DrawDebugOrientedArrow( Drawer, Location, (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0, 0, UE_PI / 2)) * FQuat::MakeFromRotationVector(FVector(-UE_PI / 2, 0, 0))).Rotator(), XaxisLength, AxesLineStyle, bDepthTest, AxesSettings.AxisArrowSettings)
3605   Вызывает DrawDebugOrientedArrow( Drawer, Location, (Rotation.Quaternion() * FQuat::MakeFromRotationVector(FVector(0, -UE_PI / 2, 0))).Rotator(), YaxisLength, AxesLineStyle, bDepthTest, AxesSettings.AxisArrowSettings)
3615 Вызывает DrawDebugGraphAxesLabels( Drawer, Location, Rotation, XaxisLength, YaxisLength, TextLineStyle, bDepthTest, AxesSettings)
```

<a id="sym-232370"></a>

## UDrawDebugLibrary::DrawDebugGraphLine

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3626 · function

```
void UDrawDebugLibrary::DrawDebugGraphLine(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArray<float> & Xvalues,const TArray<float> & Yvalues,const float Xmin,const float Xmax,const float Ymin,const float Ymax,const float XaxisLength,const float YaxisLength,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest)
```

Передаёт управление DrawDebugGraphLineArrayView с аргументами Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 3626–3642

```
3641 Вызывает DrawDebugGraphLineArrayView(Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, LineStyle, bDepthTest)
```

<a id="sym-232371"></a>

## UDrawDebugLibrary::DrawDebugGraphLineArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3644 · function

```
void UDrawDebugLibrary::DrawDebugGraphLineArrayView(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArrayView<const float> Xvalues,const TArrayView<const float> Yvalues,const float Xmin,const float Xmax,const float Ymin,const float Ymax,const float XaxisLength,const float YaxisLength,const FDrawDebugLineStyle & LineStyle,const bool bDepthTest)
```

AST · строки 3644–3680

```
3659 Объявляет — const int32 PointNum = FMath::Min(Xvalues.Num(), Yvalues.Num());
3661 Объявляет — TArray<TPair<FVector, FVector>> LineSegments;
3662 Вызывает LineSegments.Reserve(PointNum - 1)
3664 Объявляет — const float XScale = FMath::Max(Xmax - Xmin, UE_SMALL_NUMBER);
3665 Объявляет — const float YScale = FMath::Max(Ymax - Ymin, UE_SMALL_NUMBER);
3667 Цикл — for (int32 PointIdx = 0; PointIdx < PointNum - 1; PointIdx++)
3669   Объявляет — const float Xloc0 = XaxisLength * ((Xvalues[PointIdx + 0] - Xmin) / XScale);
3670   Объявляет — const float Yloc0 = YaxisLength * ((Yvalues[PointIdx + 0] - Ymin) / YScale);
3671   Объявляет — const float Xloc1 = XaxisLength * ((Xvalues[PointIdx + 1] - Xmin) / XScale);
3672   Объявляет — const float Yloc1 = YaxisLength * ((Yvalues[PointIdx + 1] - Ymin) / YScale);
3674   Вызывает LineSegments.Add({ Location + Rotation.RotateVector(FVector(0.0, Xloc0, Yloc0)), Location + Rotation.RotateVector(FVector(0.0, Xloc1, Yloc1)) })
3679 Вызывает DrawDebugLinesPairsArrayView(Drawer, LineSegments, LineStyle, bDepthTest)
```

<a id="sym-232372"></a>

## UDrawDebugLibrary::DrawDebugGraphLegend

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3682 · function

```
void UDrawDebugLibrary::DrawDebugGraphLegend(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArray<FLinearColor> & LegendColors,const TArray<FString> & LegendLabels,const float XaxisLength,const float YaxisLength,const FDrawDebugLineStyle & TextLineStyle,const FDrawDebugLineStyle & IconLineStyle,const float IconSize,const bool bDepthTest,const FDrawDebugStringSettings & LegendSettings)
```

Передаёт управление DrawDebugGraphLegendArrayView с аргументами Drawer, Location, Rotation, LegendColors, LegendLabels, XaxisLength, YaxisLength, TextLineStyle, IconLineStyle, IconSize, bDepthTest, LegendSettings. Сам вызов записан как отдельная инструкция.

AST · строки 3682–3697

```
3696 Вызывает DrawDebugGraphLegendArrayView(Drawer, Location, Rotation, LegendColors, LegendLabels, XaxisLength, YaxisLength, TextLineStyle, IconLineStyle, IconSize, bDepthTest, LegendSettings)
```

<a id="sym-232373"></a>

## UDrawDebugLibrary::DrawDebugGraphLegendArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/DrawDebugLibrary.cpp, строка 3699 · function

```
void UDrawDebugLibrary::DrawDebugGraphLegendArrayView(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArrayView<const FLinearColor> LegendColors,const TArrayView<const FString> LegendLabels,const float XaxisLength,const float YaxisLength,const FDrawDebugLineStyle & TextLineStyle,const FDrawDebugLineStyle & IconLineStyle,const float IconSize,const bool bDepthTest,const FDrawDebugStringSettings & LegendSettings)
```

AST · строки 3699–3745

```
3713 Объявляет — const int32 LegendNum = FMath::Min(LegendColors.Num(), LegendLabels.Num());
3715 Объявляет — float TotalHeight = 0.0f;
3716 Цикл — for (int32 LegendIdx = 0; LegendIdx < LegendNum; LegendIdx++)
3718   Записывает в TotalHeight значение DrawDebugStringViewDimensions(LegendLabels[LegendIdx], LegendSettings).Z
3721 Объявляет — float VerticalOffset = TotalHeight / 2.0f + YaxisLength / 2.0f;
3722 Цикл — for (int32 LegendIdx = 0; LegendIdx < LegendNum; LegendIdx++)
3724   Объявляет — const float LegendHeight = DrawDebugStringViewDimensions(LegendLabels[LegendIdx], LegendSettings).Z;
3726   Объявляет — const FQuat IconRotation = FQuat::MakeFromRotationVector(FVector(0.0f, UE_PI / 2.0, 0.0f));
3728   Вызывает DrawDebugDiamond( Drawer, Location + Rotation.RotateVector(FVector(0.0, XaxisLength + 2.0f * IconSize, VerticalOffset - LegendHeight / 2.0f)), (Rotation.Quaternion() * IconRotation).Rotator(), DrawDebugLineStyleWithColor(IconLineStyle, LegendColors[LegendIdx]), bDepthTest, IconSize / 2.0f)
3734   Вызывает DrawDebugStringView( Drawer, LegendLabels[LegendIdx], Location + Rotation.RotateVector(FVector(0.0, XaxisLength + 4.0f * IconSize, VerticalOffset)), Rotation, DrawDebugLineStyleWithColor(TextLineStyle, LegendColors[LegendIdx]), bDepthTest, LegendSettings)
3743   Обновляет VerticalOffset операцией += с LegendHeight
```

<a id="sym-232374"></a>

## FRigVMFunction_MakeNullDebugDrawer_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 7 · function

```
FRigVMFunction_MakeNullDebugDrawer_Execute()
```

AST · строки 7–10

```
9 Записывает в Drawer значение UDrawDebugLibrary::MakeNullDebugDrawer()
```

<a id="sym-232375"></a>

## FRigVMFunction_MakeDebugDrawer_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 12 · function

```
FRigVMFunction_MakeDebugDrawer_Execute()
```

AST · строки 12–15

```
14 Записывает в Drawer значение UDrawDebugLibrary::MakeRigVMDebugDrawer(ExecuteContext.GetDrawInterface(), ExecuteContext.GetOwningComponent())
```

<a id="sym-232376"></a>

## FRigVMFunction_MakeVisualLoggerDebugDrawer_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 17 · function

```
FRigVMFunction_MakeVisualLoggerDebugDrawer_Execute()
```

AST · строки 17–20

```
19 Записывает в Drawer значение UDrawDebugLibrary::MakeVisualLoggerDebugDrawer(ExecuteContext.GetOwningObject(), Category, Verbosity, false, false)
```

<a id="sym-232377"></a>

## FRigVMFunction_MakeMergedDebugDrawer_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 22 · function

```
FRigVMFunction_MakeMergedDebugDrawer_Execute()
```

AST · строки 22–25

```
24 Записывает в Drawer значение UDrawDebugLibrary::MakeMergedDebugDrawerArrayView(Drawers)
```

<a id="sym-232378"></a>

## FRigUnit_VisualLoggerLogString_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 27 · function

```
FRigUnit_VisualLoggerLogString_Execute()
```

Передаёт управление UDrawDebugLibrary::VisualLoggerLogString с аргументами Drawer, String, Color. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает UDrawDebugLibrary::VisualLoggerLogString(Drawer, String, Color)
```

<a id="sym-232379"></a>

## FRigVMFunction_MakeLinearlySpacedFloatArray_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 32 · function

```
FRigVMFunction_MakeLinearlySpacedFloatArray_Execute()
```

Передаёт управление UDrawDebugLibrary::MakeLinearlySpacedFloatArray с аргументами Values, Start, Stop, Num. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает UDrawDebugLibrary::MakeLinearlySpacedFloatArray(Values, Start, Stop, Num)
```

<a id="sym-232380"></a>

## FRigUnit_AddToFloatHistoryArray_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 37 · function

```
FRigUnit_AddToFloatHistoryArray_Execute()
```

Передаёт управление UDrawDebugLibrary::AddToFloatHistoryArray с аргументами Values, NewValue, MaxHistoryNum. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает UDrawDebugLibrary::AddToFloatHistoryArray(Values, NewValue, MaxHistoryNum)
```

<a id="sym-232381"></a>

## FRigUnit_AddToVectorHistoryArray_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 42 · function

```
FRigUnit_AddToVectorHistoryArray_Execute()
```

Передаёт управление UDrawDebugLibrary::AddToVectorHistoryArray с аргументами Values, NewValue, MaxHistoryNum. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает UDrawDebugLibrary::AddToVectorHistoryArray(Values, NewValue, MaxHistoryNum)
```

<a id="sym-232382"></a>

## FRigUnit_AddToNameHistoryArray_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 47 · function

```
FRigUnit_AddToNameHistoryArray_Execute()
```

Передаёт управление UDrawDebugLibrary::AddToNameHistoryArray с аргументами Values, NewValue, MaxHistoryNum. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает UDrawDebugLibrary::AddToNameHistoryArray(Values, NewValue, MaxHistoryNum)
```

<a id="sym-232383"></a>

## FRigVMFunction_DrawDebugLocalOffset_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 52 · function

```
FRigVMFunction_DrawDebugLocalOffset_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugLocalOffset с аргументами Location, Rotation, DrawLocation, DrawRotation, DrawOffset. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает UDrawDebugLibrary::DrawDebugLocalOffset(Location, Rotation, DrawLocation, DrawRotation, DrawOffset)
```

<a id="sym-232384"></a>

## FRigVMFunction_DrawDebugOrientUprightToFloor_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 57 · function

```
FRigVMFunction_DrawDebugOrientUprightToFloor_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugOrientUprightToFloor с аргументами Location, Rotation, DrawWorldLocation, DrawUprightOffset. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает UDrawDebugLibrary::DrawDebugOrientUprightToFloor(Location, Rotation, DrawWorldLocation, DrawUprightOffset)
```

<a id="sym-232385"></a>

## FRigVMFunction_DrawDebugOrientFloorToUpright_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 62 · function

```
FRigVMFunction_DrawDebugOrientFloorToUpright_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugOrientFloorToUpright с аргументами Location, Rotation, DrawWorldLocation, DrawFloorOffset. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает UDrawDebugLibrary::DrawDebugOrientFloorToUpright(Location, Rotation, DrawWorldLocation, DrawFloorOffset)
```

<a id="sym-232386"></a>

## FRigVMFunction_DrawDebugOrientUprightToCamera_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 67 · function

```
FRigVMFunction_DrawDebugOrientUprightToCamera_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugOrientUprightToCamera с аргументами Location, Rotation, DrawWorldLocation, DrawUprightOffset, CameraRotation, bUseOnlyYaw. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает UDrawDebugLibrary::DrawDebugOrientUprightToCamera(Location, Rotation, DrawWorldLocation, DrawUprightOffset, CameraRotation, bUseOnlyYaw)
```

<a id="sym-232387"></a>

## FRigVMFunction_DrawDebugOrientFloorToCamera_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 72 · function

```
FRigVMFunction_DrawDebugOrientFloorToCamera_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugOrientFloorToCamera с аргументами Location, Rotation, DrawWorldLocation, DrawFloorOffset, CameraRotation, bUseOnlyYaw. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает UDrawDebugLibrary::DrawDebugOrientFloorToCamera(Location, Rotation, DrawWorldLocation, DrawFloorOffset, CameraRotation, bUseOnlyYaw)
```

<a id="sym-232388"></a>

## FRigUnit_DrawDebugPoint_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 77 · function

```
FRigUnit_DrawDebugPoint_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugPoint с аргументами Drawer, Location, PointStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает UDrawDebugLibrary::DrawDebugPoint(Drawer, Location, PointStyle, bDepthTest)
```

<a id="sym-232389"></a>

## FRigUnit_DrawDebugPoints_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 82 · function

```
FRigUnit_DrawDebugPoints_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugPointsArrayView с аргументами Drawer, Locations, PointStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает UDrawDebugLibrary::DrawDebugPointsArrayView(Drawer, Locations, PointStyle, bDepthTest)
```

<a id="sym-232390"></a>

## FRigUnit_DrawDebugLine_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 87 · function

```
FRigUnit_DrawDebugLine_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugLine с аргументами Drawer, StartLocation, EndLocation, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает UDrawDebugLibrary::DrawDebugLine(Drawer, StartLocation, EndLocation, LineStyle, bDepthTest)
```

<a id="sym-232391"></a>

## FRigUnit_DrawDebugLines_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 92 · function

```
FRigUnit_DrawDebugLines_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugLinesArrayView с аргументами Drawer, StartLocations, EndLocations, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает UDrawDebugLibrary::DrawDebugLinesArrayView(Drawer, StartLocations, EndLocations, LineStyle, bDepthTest)
```

<a id="sym-232392"></a>

## FRigUnit_DrawDebugTriangularBasePyramid_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 97 · function

```
FRigUnit_DrawDebugTriangularBasePyramid_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugTriangularBasePyramid с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Length, Width. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает UDrawDebugLibrary::DrawDebugTriangularBasePyramid(Drawer, Location, Rotation, LineStyle, bDepthTest, Length, Width)
```

<a id="sym-232393"></a>

## FRigUnit_DrawDebugSquareBasePyramid_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 102 · function

```
FRigUnit_DrawDebugSquareBasePyramid_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugSquareBasePyramid с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Length, Width. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает UDrawDebugLibrary::DrawDebugSquareBasePyramid(Drawer, Location, Rotation, LineStyle, bDepthTest, Length, Width)
```

<a id="sym-232394"></a>

## FRigUnit_DrawDebugCone_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 107 · function

```
FRigUnit_DrawDebugCone_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCone с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Length, Radius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает UDrawDebugLibrary::DrawDebugCone(Drawer, Location, Rotation, LineStyle, bDepthTest, Length, Radius, Segments)
```

<a id="sym-232395"></a>

## FRigUnit_DrawDebugConeLookAt_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 112 · function

```
FRigUnit_DrawDebugConeLookAt_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugConeLookAt с аргументами Drawer, Location, Direction, LineStyle, bDepthTest, Length, Angle, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает UDrawDebugLibrary::DrawDebugConeLookAt(Drawer, Location, Direction, LineStyle, bDepthTest, Length, Angle, Segments)
```

<a id="sym-232396"></a>

## FRigUnit_DrawDebugArc_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 117 · function

```
FRigUnit_DrawDebugArc_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugArc с аргументами Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, Radius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает UDrawDebugLibrary::DrawDebugArc(Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, Radius, Segments)
```

<a id="sym-232397"></a>

## FRigUnit_DrawDebugCircle_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 122 · function

```
FRigUnit_DrawDebugCircle_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCircle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает UDrawDebugLibrary::DrawDebugCircle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Segments)
```

<a id="sym-232398"></a>

## FRigUnit_DrawDebugCircleTick_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 127 · function

```
FRigUnit_DrawDebugCircleTick_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCircleTick с аргументами Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, Radius, Length, bInside. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает UDrawDebugLibrary::DrawDebugCircleTick(Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, Radius, Length, bInside)
```

<a id="sym-232399"></a>

## FRigUnit_DrawDebugCircleTicks_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 132 · function

```
FRigUnit_DrawDebugCircleTicks_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCircleTicksArrayView с аргументами Drawer, Location, Rotation, Angles, LineStyle, bDepthTest, Radius, Length, bInside. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает UDrawDebugLibrary::DrawDebugCircleTicksArrayView(Drawer, Location, Rotation, Angles, LineStyle, bDepthTest, Radius, Length, bInside)
```

<a id="sym-232400"></a>

## FRigUnit_DrawDebugCircleOutline_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 137 · function

```
FRigUnit_DrawDebugCircleOutline_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCircleOutline с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, InnerRadius, OuterRadius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает UDrawDebugLibrary::DrawDebugCircleOutline(Drawer, Location, Rotation, LineStyle, bDepthTest, InnerRadius, OuterRadius, Segments)
```

<a id="sym-232401"></a>

## FRigUnit_DrawDebugTriangle_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 142 · function

```
FRigUnit_DrawDebugTriangle_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugTriangle с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает UDrawDebugLibrary::DrawDebugTriangle(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232402"></a>

## FRigUnit_DrawDebugSquare_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 147 · function

```
FRigUnit_DrawDebugSquare_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugSquare с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает UDrawDebugLibrary::DrawDebugSquare(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength)
```

<a id="sym-232403"></a>

## FRigUnit_DrawDebugCross_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 152 · function

```
FRigUnit_DrawDebugCross_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCross с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает UDrawDebugLibrary::DrawDebugCross(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength)
```

<a id="sym-232404"></a>

## FRigUnit_DrawDebugDiamond_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 157 · function

```
FRigUnit_DrawDebugDiamond_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugDiamond с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает UDrawDebugLibrary::DrawDebugDiamond(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232405"></a>

## FRigUnit_DrawDebugPentagon_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 162 · function

```
FRigUnit_DrawDebugPentagon_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugPentagon с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает UDrawDebugLibrary::DrawDebugPentagon(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232406"></a>

## FRigUnit_DrawDebugHexagon_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 167 · function

```
FRigUnit_DrawDebugHexagon_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugHexagon с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает UDrawDebugLibrary::DrawDebugHexagon(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232407"></a>

## FRigUnit_DrawDebugHeptagon_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 172 · function

```
FRigUnit_DrawDebugHeptagon_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugHeptagon с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает UDrawDebugLibrary::DrawDebugHeptagon(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232408"></a>

## FRigUnit_DrawDebugOctagon_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 177 · function

```
FRigUnit_DrawDebugOctagon_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugOctagon с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает UDrawDebugLibrary::DrawDebugOctagon(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232409"></a>

## FRigUnit_DrawDebugNonagon_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 182 · function

```
FRigUnit_DrawDebugNonagon_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugNonagon с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает UDrawDebugLibrary::DrawDebugNonagon(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232410"></a>

## FRigUnit_DrawDebugDecagon_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 187 · function

```
FRigUnit_DrawDebugDecagon_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugDecagon с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает UDrawDebugLibrary::DrawDebugDecagon(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232411"></a>

## FRigUnit_DrawDebugRegularPolygon_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 192 · function

```
FRigUnit_DrawDebugRegularPolygon_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugRegularPolygon с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Sides. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает UDrawDebugLibrary::DrawDebugRegularPolygon(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Sides)
```

<a id="sym-232412"></a>

## FRigUnit_DrawDebugCheckMark_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 197 · function

```
FRigUnit_DrawDebugCheckMark_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCheckMark с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает UDrawDebugLibrary::DrawDebugCheckMark(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232413"></a>

## FRigUnit_DrawDebugCheckBox_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 202 · function

```
FRigUnit_DrawDebugCheckBox_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCheckBox с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength, bChecked, TickRatio. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает UDrawDebugLibrary::DrawDebugCheckBox(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength, bChecked, TickRatio)
```

<a id="sym-232414"></a>

## FRigUnit_DrawDebugCrossBox_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 207 · function

```
FRigUnit_DrawDebugCrossBox_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCrossBox с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength, bCrossed, CrossRatio. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает UDrawDebugLibrary::DrawDebugCrossBox(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfLength, bCrossed, CrossRatio)
```

<a id="sym-232415"></a>

## FRigUnit_DrawDebugRadioButton_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 212 · function

```
FRigUnit_DrawDebugRadioButton_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugRadioButton с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, bSelected, InnerButtonRatio, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает UDrawDebugLibrary::DrawDebugRadioButton(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, bSelected, InnerButtonRatio, Segments)
```

<a id="sym-232416"></a>

## FRigUnit_DrawDebugLocator_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 217 · function

```
FRigUnit_DrawDebugLocator_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugLocator с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает UDrawDebugLibrary::DrawDebugLocator(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232417"></a>

## FRigUnit_DrawDebugCrossLocator_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 222 · function

```
FRigUnit_DrawDebugCrossLocator_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCrossLocator с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает UDrawDebugLibrary::DrawDebugCrossLocator(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius)
```

<a id="sym-232418"></a>

## FRigUnit_DrawDebugBox_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 227 · function

```
FRigUnit_DrawDebugBox_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugBox с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, HalfExtents. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает UDrawDebugLibrary::DrawDebugBox(Drawer, Location, Rotation, LineStyle, bDepthTest, HalfExtents)
```

<a id="sym-232419"></a>

## FRigUnit_DrawDebugSphere_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 232 · function

```
FRigUnit_DrawDebugSphere_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugSphere с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает UDrawDebugLibrary::DrawDebugSphere(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Segments)
```

<a id="sym-232420"></a>

## FRigUnit_DrawDebugSimpleSphere_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 237 · function

```
FRigUnit_DrawDebugSimpleSphere_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugSimpleSphere с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает UDrawDebugLibrary::DrawDebugSimpleSphere(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, Segments)
```

<a id="sym-232421"></a>

## FRigUnit_DrawDebugCapsule_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 242 · function

```
FRigUnit_DrawDebugCapsule_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCapsule с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, HalfLength, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает UDrawDebugLibrary::DrawDebugCapsule(Drawer, Location, Rotation, LineStyle, bDepthTest, Radius, HalfLength, Segments)
```

<a id="sym-232422"></a>

## FRigUnit_DrawDebugCapsuleLine_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 247 · function

```
FRigUnit_DrawDebugCapsuleLine_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCapsuleLine с аргументами Drawer, StartLocation, EndLocation, LineStyle, bDepthTest, Radius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает UDrawDebugLibrary::DrawDebugCapsuleLine(Drawer, StartLocation, EndLocation, LineStyle, bDepthTest, Radius, Segments)
```

<a id="sym-232423"></a>

## FRigUnit_DrawDebugFrustum_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 252 · function

```
FRigUnit_DrawDebugFrustum_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugFrustum с аргументами Drawer, FrustumToWorld, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает UDrawDebugLibrary::DrawDebugFrustum(Drawer, FrustumToWorld, LineStyle, bDepthTest)
```

<a id="sym-232424"></a>

## FRigUnit_DrawDebugArrowHead_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 257 · function

```
FRigUnit_DrawDebugArrowHead_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugArrowHead с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Type, Size. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает UDrawDebugLibrary::DrawDebugArrowHead(Drawer, Location, Rotation, LineStyle, bDepthTest, Type, Size)
```

<a id="sym-232425"></a>

## FRigUnit_DrawDebugArrow_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 262 · function

```
FRigUnit_DrawDebugArrow_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugArrow с аргументами Drawer, StartLocation, EndLocation, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает UDrawDebugLibrary::DrawDebugArrow(Drawer, StartLocation, EndLocation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232426"></a>

## FRigUnit_DrawDebugOrientedArrow_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 267 · function

```
FRigUnit_DrawDebugOrientedArrow_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugOrientedArrow с аргументами Drawer, Location, Rotation, Length, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает UDrawDebugLibrary::DrawDebugOrientedArrow(Drawer, Location, Rotation, Length, LineStyle, bDepthTest, Settings)
```

<a id="sym-232427"></a>

## FRigUnit_DrawDebugGroundTargetArrow_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 272 · function

```
FRigUnit_DrawDebugGroundTargetArrow_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugGroundTargetArrow с аргументами Drawer, Location, LineStyle, bDepthTest, Length, ArrowHeadSize, Radius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает UDrawDebugLibrary::DrawDebugGroundTargetArrow(Drawer, Location, LineStyle, bDepthTest, Length, ArrowHeadSize, Radius, Segments)
```

<a id="sym-232428"></a>

## FRigUnit_DrawDebugFlatArrow_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 277 · function

```
FRigUnit_DrawDebugFlatArrow_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugFlatArrow с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Length, Width. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает UDrawDebugLibrary::DrawDebugFlatArrow(Drawer, Location, Rotation, LineStyle, bDepthTest, Length, Width)
```

<a id="sym-232429"></a>

## FRigUnit_DrawDebugCircleArrow_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 282 · function

```
FRigUnit_DrawDebugCircleArrow_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCircleArrow с аргументами Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, Radius, Length, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает UDrawDebugLibrary::DrawDebugCircleArrow(Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, Radius, Length, Settings)
```

<a id="sym-232430"></a>

## FRigUnit_DrawDebugArcArrow_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 287 · function

```
FRigUnit_DrawDebugArcArrow_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugArcArrow с аргументами Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, Radius, Segments, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает UDrawDebugLibrary::DrawDebugArcArrow(Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, Radius, Segments, Settings)
```

<a id="sym-232431"></a>

## FRigUnit_DrawDebugCatmullRomSplineStart_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 292 · function

```
FRigUnit_DrawDebugCatmullRomSplineStart_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCatmullRomSplineStart с аргументами Drawer, V0, V1, V2, LineStyle, bDepthTest, bMonotonic, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает UDrawDebugLibrary::DrawDebugCatmullRomSplineStart(Drawer, V0, V1, V2, LineStyle, bDepthTest, bMonotonic, Segments)
```

<a id="sym-232432"></a>

## FRigUnit_DrawDebugCatmullRomSplineEnd_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 297 · function

```
FRigUnit_DrawDebugCatmullRomSplineEnd_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCatmullRomSplineEnd с аргументами Drawer, V0, V1, V2, LineStyle, bDepthTest, bMonotonic, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает UDrawDebugLibrary::DrawDebugCatmullRomSplineEnd(Drawer, V0, V1, V2, LineStyle, bDepthTest, bMonotonic, Segments)
```

<a id="sym-232433"></a>

## FRigUnit_DrawDebugCatmullRomSplineSection_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 302 · function

```
FRigUnit_DrawDebugCatmullRomSplineSection_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCatmullRomSplineSection с аргументами Drawer, V0, V1, V2, V3, LineStyle, bDepthTest, bMonotonic, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает UDrawDebugLibrary::DrawDebugCatmullRomSplineSection(Drawer, V0, V1, V2, V3, LineStyle, bDepthTest, bMonotonic, Segments)
```

<a id="sym-232434"></a>

## FRigUnit_DrawDebugCatmullRomSpline_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 307 · function

```
FRigUnit_DrawDebugCatmullRomSpline_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCatmullRomSplineArrayView с аргументами Drawer, Points, LineStyle, bDepthTest, bMonotonic, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает UDrawDebugLibrary::DrawDebugCatmullRomSplineArrayView(Drawer, Points, LineStyle, bDepthTest, bMonotonic, Segments)
```

<a id="sym-232435"></a>

## FRigUnit_DrawDebugAngle_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 312 · function

```
FRigUnit_DrawDebugAngle_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugAngle с аргументами Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, LineLength, AngleRadius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает UDrawDebugLibrary::DrawDebugAngle(Drawer, Location, Rotation, Angle, LineStyle, bDepthTest, LineLength, AngleRadius, Segments)
```

<a id="sym-232436"></a>

## FRigUnit_DrawDebugAngleBetween_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 317 · function

```
FRigUnit_DrawDebugAngleBetween_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugAngleBetween с аргументами Drawer, P0, P1, P2, LineStyle, bDepthTest, AngleRadius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает UDrawDebugLibrary::DrawDebugAngleBetween(Drawer, P0, P1, P2, LineStyle, bDepthTest, AngleRadius, Segments)
```

<a id="sym-232437"></a>

## FRigUnit_DrawDebugLocation_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 322 · function

```
FRigUnit_DrawDebugLocation_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugLocation с аргументами Drawer, Location, LineStyle, bDepthTest, DrawRadius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает UDrawDebugLibrary::DrawDebugLocation(Drawer, Location, LineStyle, bDepthTest, DrawRadius, Segments)
```

<a id="sym-232438"></a>

## FRigUnit_DrawDebugLocations_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 327 · function

```
FRigUnit_DrawDebugLocations_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugLocationsArrayView с аргументами Drawer, Locations, LineStyle, bDepthTest, DrawRadius, Segments. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает UDrawDebugLibrary::DrawDebugLocationsArrayView(Drawer, Locations, LineStyle, bDepthTest, DrawRadius, Segments)
```

<a id="sym-232439"></a>

## FRigUnit_DrawDebugRotation_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 332 · function

```
FRigUnit_DrawDebugRotation_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugRotation с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, DrawRadius. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает UDrawDebugLibrary::DrawDebugRotation(Drawer, Location, Rotation, LineStyle, bDepthTest, DrawRadius)
```

<a id="sym-232440"></a>

## FRigUnit_DrawDebugDirection_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 337 · function

```
FRigUnit_DrawDebugDirection_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugDirection с аргументами Drawer, Location, Direction, LineStyle, bDepthTest, DrawArrowLength, ArrowHeadScale. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает UDrawDebugLibrary::DrawDebugDirection(Drawer, Location, Direction, LineStyle, bDepthTest, DrawArrowLength, ArrowHeadScale)
```

<a id="sym-232441"></a>

## FRigUnit_DrawDebugVelocity_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 342 · function

```
FRigUnit_DrawDebugVelocity_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugVelocity с аргументами Drawer, Location, Velocity, LineStyle, bDepthTest, DrawVelocityLineScale. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает UDrawDebugLibrary::DrawDebugVelocity(Drawer, Location, Velocity, LineStyle, bDepthTest, DrawVelocityLineScale)
```

<a id="sym-232442"></a>

## FRigUnit_DrawDebugVelocities_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 347 · function

```
FRigUnit_DrawDebugVelocities_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugVelocitiesArrayView с аргументами Drawer, Locations, Velocities, LineStyle, bDepthTest, DrawVelocityLineScale. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает UDrawDebugLibrary::DrawDebugVelocitiesArrayView(Drawer, Locations, Velocities, LineStyle, bDepthTest, DrawVelocityLineScale)
```

<a id="sym-232443"></a>

## FRigUnit_DrawDebugTransform_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 352 · function

```
FRigUnit_DrawDebugTransform_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugTransform с аргументами Drawer, Transform, LineStyle, bDepthTest, DrawRadius. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает UDrawDebugLibrary::DrawDebugTransform(Drawer, Transform, LineStyle, bDepthTest, DrawRadius)
```

<a id="sym-232444"></a>

## FRigUnit_DrawDebugEvent_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 357 · function

```
FRigUnit_DrawDebugEvent_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugEvent с аргументами Drawer, bTimeUntilEventKnown, TimeUntilEvent, Location, LineStyle, bDepthTest, Size. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает UDrawDebugLibrary::DrawDebugEvent(Drawer, bTimeUntilEventKnown, TimeUntilEvent, Location, LineStyle, bDepthTest, Size)
```

<a id="sym-232445"></a>

## FRigUnit_DrawDebugChair_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 362 · function

```
FRigUnit_DrawDebugChair_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugChair с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает UDrawDebugLibrary::DrawDebugChair(Drawer, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232446"></a>

## FRigUnit_DrawDebugDoor_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 367 · function

```
FRigUnit_DrawDebugDoor_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugDoor с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает UDrawDebugLibrary::DrawDebugDoor(Drawer, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232447"></a>

## FRigUnit_DrawDebugCamera_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 372 · function

```
FRigUnit_DrawDebugCamera_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugCamera с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Scale, FOVDegrees. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает UDrawDebugLibrary::DrawDebugCamera(Drawer, Location, Rotation, LineStyle, bDepthTest, Scale, FOVDegrees)
```

<a id="sym-232448"></a>

## FRigUnit_DrawDebugBackpack_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 377 · function

```
FRigUnit_DrawDebugBackpack_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugBackpack с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает UDrawDebugLibrary::DrawDebugBackpack(Drawer, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232449"></a>

## FRigUnit_DrawDebugBriefcase_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 382 · function

```
FRigUnit_DrawDebugBriefcase_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugBriefcase с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает UDrawDebugLibrary::DrawDebugBriefcase(Drawer, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232450"></a>

## FRigUnit_DrawDebugTrajectory_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 387 · function

```
FRigUnit_DrawDebugTrajectory_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugTrajectoryFromArrayViews с аргументами Drawer, Locations, Directions, RelativeTransform, LineStyle, bDepthTest, DrawArrowLength, PointRadius, ArrowHeadScale, Segments, VerticalOffset. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает UDrawDebugLibrary::DrawDebugTrajectoryFromArrayViews(Drawer, Locations, Directions, RelativeTransform, LineStyle, bDepthTest, DrawArrowLength, PointRadius, ArrowHeadScale, Segments, VerticalOffset)
```

<a id="sym-232451"></a>

## FRigUnit_DrawDebugTransformTrajectory_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 392 · function

```
FRigUnit_DrawDebugTransformTrajectory_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugTransformTrajectory с аргументами Drawer, TransformTrajectory, LineStyle, bDepthTest, Radius, VerticalOffset. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает UDrawDebugLibrary::DrawDebugTransformTrajectory(Drawer, TransformTrajectory, LineStyle, bDepthTest, Radius, VerticalOffset)
```

<a id="sym-232452"></a>

## FRigUnit_DrawDebugMoverOrientation_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 397 · function

```
FRigUnit_DrawDebugMoverOrientation_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugMoverOrientation с аргументами Drawer, Location, Rotation, LineStyle, bDepthTest, ForwardVector, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает UDrawDebugLibrary::DrawDebugMoverOrientation(Drawer, Location, Rotation, LineStyle, bDepthTest, ForwardVector, Scale)
```

<a id="sym-232453"></a>

## FRigVMFunction_DrawDebugGetDefaultBoneColor_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 402 · function

```
FRigVMFunction_DrawDebugGetDefaultBoneColor_Execute()
```

AST · строки 402–405

```
404 Записывает в Color значение FLinearColor(0.0f, 0.0f, 0.025f, 1.0f)
```

<a id="sym-232454"></a>

## FRigVMFunction_DrawDebugGetDefaultBoneRadius_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 407 · function

```
FRigVMFunction_DrawDebugGetDefaultBoneRadius_Execute()
```

Выполняет присваивание Radius из 1.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 407–410

```
409 Записывает в Radius значение 1.0f
```

<a id="sym-232455"></a>

## FRigUnit_DrawDebugBone_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 412 · function

```
FRigUnit_DrawDebugBone_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugBone с аргументами Drawer, Location, Rotation, Color, bDepthTest, Radius, Segments, bDrawTransform. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает UDrawDebugLibrary::DrawDebugBone(Drawer, Location, Rotation, Color, bDepthTest, Radius, Segments, bDrawTransform)
```

<a id="sym-232456"></a>

## FRigUnit_DrawDebugBoneLink_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 417 · function

```
FRigUnit_DrawDebugBoneLink_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugBoneLink с аргументами Drawer, ChildLocation, ParentLocation, ParentRotation, Color, bDepthTest, Radius. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает UDrawDebugLibrary::DrawDebugBoneLink(Drawer, ChildLocation, ParentLocation, ParentRotation, Color, bDepthTest, Radius)
```

<a id="sym-232457"></a>

## FRigUnit_DrawDebugSkeletonFromSkinnedMeshComponent_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 422 · function

```
FRigUnit_DrawDebugSkeletonFromSkinnedMeshComponent_Execute()
```

AST · строки 422–425

```
424 Вызывает UDrawDebugLibrary::DrawDebugSkeletonFromSkinnedMeshComponent(Drawer, SkinnedMeshComponent.Get(), Color, bDepthTest, Settings)
```

<a id="sym-232458"></a>

## FRigUnit_DrawDebugPose_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 427 · function

```
FRigUnit_DrawDebugPose_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugPoseFromArrayViews с аргументами Drawer, BoneLocations, BoneLinearVelocities, RelativeTransform, LineStyle, bDepthTest, DrawVelocityLineScale. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает UDrawDebugLibrary::DrawDebugPoseFromArrayViews(Drawer, BoneLocations, BoneLinearVelocities, RelativeTransform, LineStyle, bDepthTest, DrawVelocityLineScale)
```

<a id="sym-232459"></a>

## FRigVMFunction_DrawDebugStringSegmentNum_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 432 · function

```
FRigVMFunction_DrawDebugStringSegmentNum_Execute()
```

AST · строки 432–435

```
434 Записывает в SegmentNum значение UDrawDebugLibrary::DrawDebugStringViewSegmentNum(String, Settings)
```

<a id="sym-232460"></a>

## FRigVMFunction_DrawDebugNameSegmentNum_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 437 · function

```
FRigVMFunction_DrawDebugNameSegmentNum_Execute()
```

AST · строки 437–440

```
439 Записывает в SegmentNum значение UDrawDebugLibrary::DrawDebugNameSegmentNum(Name, Settings)
```

<a id="sym-232461"></a>

## FRigVMFunction_DrawDebugStringDimensions_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 442 · function

```
FRigVMFunction_DrawDebugStringDimensions_Execute()
```

AST · строки 442–445

```
444 Записывает в Dimensions значение UDrawDebugLibrary::DrawDebugStringViewDimensions(String, Settings)
```

<a id="sym-232462"></a>

## FRigVMFunction_DrawDebugNameDimensions_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 447 · function

```
FRigVMFunction_DrawDebugNameDimensions_Execute()
```

AST · строки 447–450

```
449 Записывает в Dimensions значение UDrawDebugLibrary::DrawDebugNameDimensions(Name, Settings)
```

<a id="sym-232463"></a>

## FRigVMFunction_DrawDebugStringCenteringOffset_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 452 · function

```
FRigVMFunction_DrawDebugStringCenteringOffset_Execute()
```

AST · строки 452–455

```
454 Записывает в Offset значение UDrawDebugLibrary::DrawDebugStringViewCenteringOffset(String, Settings)
```

<a id="sym-232464"></a>

## FRigVMFunction_DrawDebugNameCenteringOffset_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 457 · function

```
FRigVMFunction_DrawDebugNameCenteringOffset_Execute()
```

AST · строки 457–460

```
459 Записывает в Offset значение UDrawDebugLibrary::DrawDebugNameCenteringOffset(Name, Settings)
```

<a id="sym-232465"></a>

## FRigUnit_DrawDebugString_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 462 · function

```
FRigUnit_DrawDebugString_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugString с аргументами Drawer, String, Location, Rotation, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 462–465

```
464 Вызывает UDrawDebugLibrary::DrawDebugString(Drawer, String, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232466"></a>

## FRigUnit_DrawDebugName_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 467 · function

```
FRigUnit_DrawDebugName_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugName с аргументами Drawer, Name, Location, Rotation, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает UDrawDebugLibrary::DrawDebugName(Drawer, Name, Location, Rotation, LineStyle, bDepthTest, Settings)
```

<a id="sym-232467"></a>

## FRigUnit_DrawDebugNames_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 472 · function

```
FRigUnit_DrawDebugNames_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugNamesArrayView с аргументами Drawer, Names, Location, Rotation, Separator, LineStyle, bDepthTest, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 472–475

```
474 Вызывает UDrawDebugLibrary::DrawDebugNamesArrayView(Drawer, Names, Location, Rotation, Separator, LineStyle, bDepthTest, Settings)
```

<a id="sym-232468"></a>

## FRigUnit_DrawDebugVisualLoggerDrawString_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 477 · function

```
FRigUnit_DrawDebugVisualLoggerDrawString_Execute()
```

Передаёт управление UDrawDebugLibrary::VisualLoggerDrawStringView с аргументами Drawer, String, Location, Color. Сам вызов записан как отдельная инструкция.

AST · строки 477–480

```
479 Вызывает UDrawDebugLibrary::VisualLoggerDrawStringView(Drawer, String, Location, Color)
```

<a id="sym-232469"></a>

## FRigUnit_DrawDebugVisualLoggerDrawName_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 482 · function

```
FRigUnit_DrawDebugVisualLoggerDrawName_Execute()
```

Передаёт управление UDrawDebugLibrary::VisualLoggerDrawName с аргументами Drawer, Name, Location, Color. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает UDrawDebugLibrary::VisualLoggerDrawName(Drawer, Name, Location, Color)
```

<a id="sym-232470"></a>

## FRigUnit_DrawDebugGraph_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 487 · function

```
FRigUnit_DrawDebugGraph_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugGraphArrayView с аргументами Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, TextLineStyle, AxesLineStyle, PlotLineStyle, bDepthTest, AxesSettings. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает UDrawDebugLibrary::DrawDebugGraphArrayView(Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, TextLineStyle, AxesLineStyle, PlotLineStyle, bDepthTest, AxesSettings)
```

<a id="sym-232471"></a>

## FRigUnit_DrawDebugGraphAxesLabels_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 492 · function

```
FRigUnit_DrawDebugGraphAxesLabels_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugGraphAxesLabels с аргументами Drawer, Location, Rotation, XaxisLength, YaxisLength, TextLineStyle, bDepthTest, AxesSettings. Сам вызов записан как отдельная инструкция.

AST · строки 492–495

```
494 Вызывает UDrawDebugLibrary::DrawDebugGraphAxesLabels(Drawer, Location, Rotation, XaxisLength, YaxisLength, TextLineStyle, bDepthTest, AxesSettings)
```

<a id="sym-232472"></a>

## FRigUnit_DrawDebugGraphAxes_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 497 · function

```
FRigUnit_DrawDebugGraphAxes_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugGraphAxes с аргументами Drawer, Location, Rotation, XaxisLength, YaxisLength, TextLineStyle, AxesLineStyle, bDepthTest, AxesSettings. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает UDrawDebugLibrary::DrawDebugGraphAxes(Drawer, Location, Rotation, XaxisLength, YaxisLength, TextLineStyle, AxesLineStyle, bDepthTest, AxesSettings)
```

<a id="sym-232473"></a>

## FRigUnit_DrawDebugGraphLine_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 502 · function

```
FRigUnit_DrawDebugGraphLine_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugGraphLineArrayView с аргументами Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, LineStyle, bDepthTest. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает UDrawDebugLibrary::DrawDebugGraphLineArrayView(Drawer, Location, Rotation, Xvalues, Yvalues, Xmin, Xmax, Ymin, Ymax, XaxisLength, YaxisLength, LineStyle, bDepthTest)
```

<a id="sym-232474"></a>

## FRigUnit_DrawDebugGraphLegend_Execute

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Private/RigUnit_DrawDebugLibrary.cpp, строка 507 · function

```
FRigUnit_DrawDebugGraphLegend_Execute()
```

Передаёт управление UDrawDebugLibrary::DrawDebugGraphLegendArrayView с аргументами Drawer, Location, Rotation, LegendColors, LegendLabels, XaxisLength, YaxisLength, TextLineStyle, IconLineStyle, IconSize, bDepthTest, LegendSettings. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает UDrawDebugLibrary::DrawDebugGraphLegendArrayView(Drawer, Location, Rotation, LegendColors, LegendLabels, XaxisLength, YaxisLength, TextLineStyle, IconLineStyle, IconSize, bDepthTest, LegendSettings)
```

<a id="sym-232475"></a>

## FDrawDebugLibraryModule::StartupModule

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 28 · prototype

```
void FDrawDebugLibraryModule::StartupModule()
```

[Разбор связанной реализации](symbols-0233.md#sym-232153)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-232476"></a>

## FDrawDebugLibraryModule::ShutdownModule

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 29 · prototype

```
void FDrawDebugLibraryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0233.md#sym-232154)

<a id="sym-232477"></a>

## FDrawDebugPointStyle::FDrawDebugPointStyle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 78 · prototype

```
UE_API FDrawDebugPointStyle::FDrawDebugPointStyle(const FLinearColor InColor=FLinearColor (1.0f,0.0f,1.0f,1.0f),const float InThickness=0.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232238)

Комментарий исходника

```
Construct a Point Style
```

<a id="sym-232478"></a>

## FDrawDebugLineStyle::FDrawDebugLineStyle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 114 · prototype

```
UE_API FDrawDebugLineStyle::FDrawDebugLineStyle(const FLinearColor InColor=FLinearColor (1.0f,0.0f,1.0f,1.0f),const float InThickness=0.0f,const EDrawDebugLineType InLineType=EDrawDebugLineType::Solid,const float InDashWidth=2.5f,const float InDashSpacing=1.0f,const float InDotSpacing=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232239)

Комментарий исходника

```
Construct a Line Style
```

<a id="sym-232479"></a>

## FDebugDrawerCanvasBuffer::~FDebugDrawerCanvasBuffer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 529 · prototype

```
UE_API FDebugDrawerCanvasBuffer::~FDebugDrawerCanvasBuffer()
```

[Разбор связанной реализации](symbols-0233.md#sym-232169)

Комментарий исходника

```
Destructor will un-bind the delegate if it is still bound
```

<a id="sym-232480"></a>

## FDebugDrawerCanvasBuffer::Flush

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 532 · prototype

```
UE_API void FDebugDrawerCanvasBuffer::Flush(FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0233.md#sym-232171)

Комментарий исходника

```
Flushes the buffer and draws to the canvas
```

<a id="sym-232481"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 578 · prototype

```
UE_API FDebugDrawer::FDebugDrawer()
```

[Разбор связанной реализации](symbols-0233.md#sym-232172)

Комментарий исходника

```
Make a null debug drawer which ignores draw commands
```

<a id="sym-232482"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 581 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(UObject * InObject)
```

[Разбор связанной реализации](symbols-0233.md#sym-232174)

Комментарий исходника

```
Make a debug drawer for a UObject
```

<a id="sym-232483"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 584 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0233.md#sym-232175)

Комментарий исходника

```
Make a debug drawer for a UWorld
```

<a id="sym-232484"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 587 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0233.md#sym-232176)

Комментарий исходника

```
Make a debug drawer for an AnimInstance
```

<a id="sym-232485"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 590 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(FAnimInstanceProxy * InAnimInstanceProxy)
```

[Разбор связанной реализации](symbols-0233.md#sym-232177)

Комментарий исходника

```
Make a debug drawer for an AnimInstanceProxy
```

<a id="sym-232486"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 593 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(FPrimitiveDrawInterface * InPrimitiveDrawInterface)
```

[Разбор связанной реализации](symbols-0233.md#sym-232178)

Комментарий исходника

```
Make a debug drawer for a FPrimitiveDrawInterface
```

<a id="sym-232487"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 596 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(FRigVMDrawInterface * InRigVMDrawInterface,const USceneComponent * InRigVMComponent=nullptr)
```

[Разбор связанной реализации](symbols-0233.md#sym-232179)

Комментарий исходника

```
Make a debug drawer for a FRigVMDrawInterface
```

<a id="sym-232488"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 599 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(FCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0233.md#sym-232180)

Комментарий исходника

```
Make a debug drawer for a FCanvas
```

<a id="sym-232489"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 602 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(UCanvas * InCanvas)
```

[Разбор связанной реализации](symbols-0233.md#sym-232181)

Комментарий исходника

```
Make a debug drawer for a UCanvas
```

<a id="sym-232490"></a>

## FDebugDrawer::FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 605 · prototype

```
UE_API FDebugDrawer::FDebugDrawer(const TSharedPtr<FDebugDrawerCanvasBuffer> & InCanvasBuffer)
```

[Разбор связанной реализации](symbols-0233.md#sym-232182)

Комментарий исходника

```
Make a debug drawer for the given canvas buffer.
```

<a id="sym-232491"></a>

## FDebugDrawer::~FDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 608 · prototype

```
UE_API FDebugDrawer::~FDebugDrawer()
```

[Разбор связанной реализации](symbols-0233.md#sym-232173)

Комментарий исходника

```
Forward declaration of destructor
```

<a id="sym-232492"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 611 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer()
```

[Разбор связанной реализации](symbols-0233.md#sym-232183)

Комментарий исходника

```
Make a null debug drawer which ignores draw commands
```

<a id="sym-232493"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 614 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(UObject * Object)
```

[Разбор связанной реализации](symbols-0233.md#sym-232184)

Комментарий исходника

```
Make a debug drawer for a UObject
```

<a id="sym-232494"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 617 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(UWorld * World)
```

[Разбор связанной реализации](symbols-0233.md#sym-232185)

Комментарий исходника

```
Make a debug drawer for a UWorld
```

<a id="sym-232495"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 620 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-0233.md#sym-232186)

Комментарий исходника

```
Make a debug drawer for an AnimInstance
```

<a id="sym-232496"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 623 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(FAnimInstanceProxy * AnimInstanceProxy)
```

[Разбор связанной реализации](symbols-0233.md#sym-232187)

Комментарий исходника

```
Make a debug drawer for an AnimInstanceProxy
```

<a id="sym-232497"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 626 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(FPrimitiveDrawInterface * PrimitiveDrawInterface)
```

[Разбор связанной реализации](symbols-0233.md#sym-232188)

Комментарий исходника

```
Make a debug drawer for a FPrimitiveDrawInterface
```

<a id="sym-232498"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 629 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(FRigVMDrawInterface * InRigVMDrawInterface,const USceneComponent * InRigVMComponent=nullptr)
```

[Разбор связанной реализации](symbols-0233.md#sym-232189)

Комментарий исходника

```
Make a debug drawer for a FRigVMDrawInterface
```

<a id="sym-232499"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 632 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(FCanvas * InCanvas,const float InCanvasScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232190)

Комментарий исходника

```
Make a debug drawer for a FCanvas
```

<a id="sym-232500"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 635 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(UCanvas * InCanvas,const float InCanvasScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232191)

Комментарий исходника

```
Make a debug drawer for a UCanvas
```

<a id="sym-232501"></a>

## FDebugDrawer::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 638 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeDebugDrawer(const TSharedPtr<FDebugDrawerCanvasBuffer> & CanvasBuffer)
```

[Разбор связанной реализации](symbols-0233.md#sym-232192)

Комментарий исходника

```
Make a debug drawer for the given canvas buffer.
```

<a id="sym-232502"></a>

## FDebugDrawer::MakeVisualLoggerDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 641 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeVisualLoggerDebugDrawer(const UObject * Object,const FName Category=TEXT ("LogDrawDebugLibrary"),const EDrawDebugLogVerbosity Verbosity=EDrawDebugLogVerbosity::Display,const bool bDrawToScene=true,const bool bDrawToSceneWhileRecording=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232193)

Комментарий исходника

```
Make a debug drawer for the Visual Logger
```

<a id="sym-232503"></a>

## FDebugDrawer::MakeVisualLoggerDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 649 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeVisualLoggerDebugDrawer(const UObject * Object,const FLogCategoryBase & Category,const ELogVerbosity::Type Verbosity=ELogVerbosity::Display,const bool bDrawToScene=true,const bool bDrawToSceneWhileRecording=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232194)

Комментарий исходника

```
Make a debug drawer for the Visual Logger
```

<a id="sym-232504"></a>

## FDebugDrawer::MakeScreenDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 657 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeScreenDebugDrawer(const float Scale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232195)

Комментарий исходника

```
Make a debug drawer for the default viewport canvas. This can be expensive so should be called once and stored.
```

<a id="sym-232505"></a>

## FDebugDrawer::MakeMergedDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 660 · prototype

```
UE_API FDebugDrawer FDebugDrawer::MakeMergedDebugDrawer(const TArrayView<const FDebugDrawer> DebugDrawers)
```

[Разбор связанной реализации](symbols-0233.md#sym-232197)

Комментарий исходника

```
Make a debug drawer by merging multiple other debug drawers of different types
```

<a id="sym-232506"></a>

## FDebugDrawer::DrawPoints

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 664 · prototype

```
UE_API void FDebugDrawer::DrawPoints(const TArrayView<const FVector> Locations,const FLinearColor & Color,const float Thickness,const bool bDepthTest) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232198)

<a id="sym-232507"></a>

## FDebugDrawer::DrawLines

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 665 · prototype

```
UE_API void FDebugDrawer::DrawLines(const TArrayView<const TPair<FVector,FVector>> Segments,const FLinearColor & Color,const float Thickness,const bool bDepthTest) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232199)

<a id="sym-232508"></a>

## FDebugDrawer::VisualLoggerLogString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 667 · prototype

```
UE_API void FDebugDrawer::VisualLoggerLogString(const FStringView String,const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232200)

<a id="sym-232509"></a>

## FDebugDrawer::VisualLoggerDrawString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 668 · prototype

```
UE_API void FDebugDrawer::VisualLoggerDrawString(const FStringView String,const FVector & Location,const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232201)

<a id="sym-232510"></a>

## FDebugDrawer::CanvasDrawText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 670 · prototype

```
UE_API void FDebugDrawer::CanvasDrawText(const FVector2D & Location,const FText & Text,const FLinearColor & Color,const FDrawDebugCanvasTextSettings & Settings) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232202)

<a id="sym-232511"></a>

## UDrawDebugLibrary::MakeNullDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 748 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeNullDebugDrawer()
```

[Разбор связанной реализации](symbols-0233.md#sym-232203)

Комментарий исходника

```
Make a null debug drawer which ignores draw commands
```

<a id="sym-232512"></a>

## UDrawDebugLibrary::MakeDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 752 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeDebugDrawer(UObject * Object)
```

[Разбор связанной реализации](symbols-0233.md#sym-232204)

Комментарий исходника

```
Make a debug debugger from the current "Self" object
```

<a id="sym-232513"></a>

## UDrawDebugLibrary::MakeObjectDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 756 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeObjectDebugDrawer(UObject * Object)
```

[Разбор связанной реализации](symbols-0233.md#sym-232205)

Комментарий исходника

```
Make a debug drawer for a UObject
```

<a id="sym-232514"></a>

## UDrawDebugLibrary::MakeWorldDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 759 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeWorldDebugDrawer(UWorld * World)
```

[Разбор связанной реализации](symbols-0233.md#sym-232206)

Комментарий исходника

```
Make a debug drawer for a UWorld
```

<a id="sym-232515"></a>

## UDrawDebugLibrary::MakeAnimInstanceDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 763 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeAnimInstanceDebugDrawer(UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-0233.md#sym-232207)

Комментарий исходника

```
Make a debug drawer for an AnimInstance
```

<a id="sym-232516"></a>

## UDrawDebugLibrary::MakeAnimInstanceProxyDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 766 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeAnimInstanceProxyDebugDrawer(FAnimInstanceProxy * AnimInstanceProxy)
```

[Разбор связанной реализации](symbols-0233.md#sym-232208)

Комментарий исходника

```
Make a debug drawer for an AnimInstanceProxy
```

<a id="sym-232517"></a>

## UDrawDebugLibrary::MakePDIDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 769 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakePDIDebugDrawer(FPrimitiveDrawInterface * PrimitiveDrawInterface)
```

[Разбор связанной реализации](symbols-0233.md#sym-232209)

Комментарий исходника

```
Make a debug drawer for a FPrimitiveDrawInterface
```

<a id="sym-232518"></a>

## UDrawDebugLibrary::MakeRigVMDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 772 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeRigVMDebugDrawer(FRigVMDrawInterface * InRigVMDrawInterface,const USceneComponent * InRigVMComponent=nullptr)
```

[Разбор связанной реализации](symbols-0233.md#sym-232210)

Комментарий исходника

```
Make a debug drawer for a FRigVMDrawInterface
```

<a id="sym-232519"></a>

## UDrawDebugLibrary::MakeCanvasStructDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 775 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeCanvasStructDebugDrawer(FCanvas * InCanvas,const float InScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232211)

Комментарий исходника

```
Make a debug drawer for a FCanvas
```

<a id="sym-232520"></a>

## UDrawDebugLibrary::MakeCanvasDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 779 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeCanvasDebugDrawer(UCanvas * InCanvas,const float InScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232212)

Комментарий исходника

```
Make a debug drawer for a UCanvas
```

<a id="sym-232521"></a>

## UDrawDebugLibrary::MakeCanvasDebugDrawerFromBuffer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 782 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeCanvasDebugDrawerFromBuffer(const TSharedPtr<FDebugDrawerCanvasBuffer> & CanvasBuffer)
```

[Разбор связанной реализации](symbols-0233.md#sym-232213)

Комментарий исходника

```
Make a debug drawer for the given buffer.
```

<a id="sym-232522"></a>

## UDrawDebugLibrary::MakeVisualLoggerDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 786 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeVisualLoggerDebugDrawer(const UObject * Object,const FName Category=TEXT ("LogDrawDebugLibrary"),const EDrawDebugLogVerbosity Verbosity=EDrawDebugLogVerbosity::Display,const bool bDrawToScene=true,const bool bDrawToSceneWhileRecording=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232214)

Комментарий исходника

```
Make a debug drawer for the Visual Logger from the current "Self" object
```

<a id="sym-232523"></a>

## UDrawDebugLibrary::MakeVisualLoggerDebugDrawerFromObject

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 795 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeVisualLoggerDebugDrawerFromObject(const UObject * Object,const FName Category=TEXT ("LogDrawDebugLibrary"),const EDrawDebugLogVerbosity Verbosity=EDrawDebugLogVerbosity::Display,const bool bDrawToScene=true,const bool bDrawToSceneWhileRecording=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232215)

Комментарий исходника

```
Make a debug drawer for the Visual Logger
```

<a id="sym-232524"></a>

## UDrawDebugLibrary::MakeVisualLoggerDebugDrawerFromObjectWithCategory

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 802 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeVisualLoggerDebugDrawerFromObjectWithCategory(const UObject * Object,const FLogCategoryBase & Category,const ELogVerbosity::Type Verbosity=ELogVerbosity::Display,const bool bDrawToScene=true,const bool bDrawToSceneWhileRecording=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232216)

<a id="sym-232525"></a>

## UDrawDebugLibrary::MakeScreenDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 811 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeScreenDebugDrawer(const float Scale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232217)

Комментарий исходника

```
Make a debug drawer for the default viewport canvas. This is expensive so should be called once and stored.
```

<a id="sym-232526"></a>

## UDrawDebugLibrary::MakeMergedDebugDrawer

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 815 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeMergedDebugDrawer(const TArray<FDebugDrawer> & DebugDrawers)
```

[Разбор связанной реализации](symbols-0233.md#sym-232218)

Комментарий исходника

```
Make a debug drawer by merging multiple other debug drawers of different types
```

<a id="sym-232527"></a>

## UDrawDebugLibrary::MakeMergedDebugDrawerArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 816 · prototype

```
UE_API FDebugDrawer UDrawDebugLibrary::MakeMergedDebugDrawerArrayView(const TArrayView<const FDebugDrawer> DebugDrawers)
```

[Разбор связанной реализации](symbols-0233.md#sym-232219)

<a id="sym-232528"></a>

## UDrawDebugLibrary::VisualLoggerLogString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 822 · prototype

```
UE_API void UDrawDebugLibrary::VisualLoggerLogString(const FDebugDrawer & Drawer,const FString & String,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232220)

Комментарий исходника

```
Log a string to the visual logger. Only does anything with a VisualLoggerDebugDrawer.
```

<a id="sym-232529"></a>

## UDrawDebugLibrary::VisualLoggerLogStringView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 823 · prototype

```
UE_API void UDrawDebugLibrary::VisualLoggerLogStringView(const FDebugDrawer & Drawer,const FStringView String,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232221)

<a id="sym-232530"></a>

## UDrawDebugLibrary::VisualLoggerLogText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 827 · prototype

```
UE_API void UDrawDebugLibrary::VisualLoggerLogText(const FDebugDrawer & Drawer,const FText & Text,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232222)

Комментарий исходника

```
Log some text to the visual logger. Only does anything with a VisualLoggerDebugDrawer.
```

<a id="sym-232531"></a>

## UDrawDebugLibrary::DrawDebugCanvasText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 833 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCanvasText(const FDebugDrawer & Drawer,const FVector2D & Location,const FText & Text,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f),const FDrawDebugCanvasTextSettings & Settings=FDrawDebugCanvasTextSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232223)

Комментарий исходника

```
Draw some text on the canvas. Only does anything with a ScreenDebugDrawer or CanvasDebugDrawer.
```

<a id="sym-232532"></a>

## UDrawDebugLibrary::DrawDebugCanvasString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 837 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCanvasString(const FDebugDrawer & Drawer,const FVector2D & Location,const FString & String,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f),const FDrawDebugCanvasTextSettings & Settings=FDrawDebugCanvasTextSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232224)

Комментарий исходника

```
Draw a string on the canvas. Only does anything with a ScreenDebugDrawer or CanvasDebugDrawer.
```

<a id="sym-232533"></a>

## UDrawDebugLibrary::DrawDebugCanvasStringView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 838 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCanvasStringView(const FDebugDrawer & Drawer,const FVector2D & Location,const FStringView String,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f),const FDrawDebugCanvasTextSettings & Settings=FDrawDebugCanvasTextSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232225)

<a id="sym-232534"></a>

## UDrawDebugLibrary::DrawDebugCanvasName

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 842 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCanvasName(const FDebugDrawer & Drawer,const FVector2D & Location,const FName & Name,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f),const FDrawDebugCanvasTextSettings & Settings=FDrawDebugCanvasTextSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232226)

Комментарий исходника

```
Draw a name on the canvas. Only does anything with a ScreenDebugDrawer or CanvasDebugDrawer.
```

<a id="sym-232535"></a>

## UDrawDebugLibrary::MakeLinearlySpacedFloatArray

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 849 · prototype

```
UE_API void UDrawDebugLibrary::MakeLinearlySpacedFloatArray(TArray<float> & OutValues,const float Start=0.0f,const float Stop=1.0f,const int32 Num=10)
```

[Разбор связанной реализации](symbols-0233.md#sym-232227)

Комментарий исходника

```
Convenience function for making an array of linearly spaced float values
```

<a id="sym-232536"></a>

## UDrawDebugLibrary::MakeLinearlySpacedFloatArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 850 · prototype

```
UE_API void UDrawDebugLibrary::MakeLinearlySpacedFloatArrayView(TArrayView<float> OutValues,const float Start=0.0f,const float Stop=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232228)

<a id="sym-232537"></a>

## UDrawDebugLibrary::AddToFloatHistoryArray

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 854 · prototype

```
UE_API void UDrawDebugLibrary::AddToFloatHistoryArray(TArray<float> & InOutValues,const float NewValue=0.0f,const int32 MaxHistoryNum=60)
```

[Разбор связанной реализации](symbols-0233.md#sym-232229)

Комментарий исходника

```
Convenience function that adds a float to the end of an array, popping values from the front once the max is reached
```

<a id="sym-232538"></a>

## UDrawDebugLibrary::AddToVectorHistoryArray

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 858 · prototype

```
UE_API void UDrawDebugLibrary::AddToVectorHistoryArray(TArray<FVector> & InOutValues,const FVector NewValue=FVector::ZeroVector,const int32 MaxHistoryNum=60)
```

[Разбор связанной реализации](symbols-0233.md#sym-232230)

Комментарий исходника

```
Convenience function that adds a vector to the end of an array, popping values from the front once the max is reached
```

<a id="sym-232539"></a>

## UDrawDebugLibrary::AddToNameHistoryArray

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 862 · prototype

```
UE_API void UDrawDebugLibrary::AddToNameHistoryArray(TArray<FName> & InOutValues,const FName NewValue=NAME_None,const int32 MaxHistoryNum=60)
```

[Разбор связанной реализации](symbols-0233.md#sym-232231)

Комментарий исходника

```
Convenience function that adds a name to the end of an array, popping values from the front once the max is reached
```

<a id="sym-232540"></a>

## UDrawDebugLibrary::DrawDebugLocalOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 866 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLocalOffset(FVector & OutLocation,FRotator & OutRotation,const FVector DrawLocation,const FRotator DrawRotation,const FVector DrawOffset)
```

[Разбор связанной реализации](symbols-0233.md#sym-232232)

Комментарий исходника

```
Returns a new location and rotation after applying a local offset to the input draw location and rotation
```

<a id="sym-232541"></a>

## UDrawDebugLibrary::DrawDebugOrientUprightToFloor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 875 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugOrientUprightToFloor(FVector & OutLocation,FRotator & OutRotation,const FVector DrawWorldLocation,const FVector DrawUprightOffset)
```

[Разбор связанной реализации](symbols-0233.md#sym-232233)

Комментарий исходника

```
Create a new location and rotation that orients debug drawing of upright objects such as text onto the floor
```

<a id="sym-232542"></a>

## UDrawDebugLibrary::DrawDebugOrientFloorToUpright

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 883 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugOrientFloorToUpright(FVector & OutLocation,FRotator & OutRotation,const FVector DrawWorldLocation,const FVector DrawFloorOffset)
```

[Разбор связанной реализации](symbols-0233.md#sym-232234)

Комментарий исходника

```
Create a new location and rotation that orients debug drawing of floor objects such as shapes upright
```

<a id="sym-232543"></a>

## UDrawDebugLibrary::DrawDebugOrientUprightToCamera

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 891 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugOrientUprightToCamera(FVector & OutLocation,FRotator & OutRotation,const FVector DrawWorldLocation,const FVector DrawUprightOffset,const FRotator CameraRotation,const bool bUseOnlyYaw=false)
```

[Разбор связанной реализации](symbols-0233.md#sym-232235)

Комментарий исходника

```
Create a new location and rotation that orients debug drawing of upright objects such as text to face the camera
```

<a id="sym-232544"></a>

## UDrawDebugLibrary::DrawDebugOrientFloorToCamera

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 901 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugOrientFloorToCamera(FVector & OutLocation,FRotator & OutRotation,const FVector DrawWorldLocation,const FVector DrawFloorOffset,const FRotator CameraRotation,const bool bUseOnlyYaw=false)
```

[Разбор связанной реализации](symbols-0233.md#sym-232236)

Комментарий исходника

```
Create a new location and rotation that orients debug drawing of floor objects such as shapes to face the camera
```

<a id="sym-232545"></a>

## UDrawDebugLibrary::DrawDebugOrientUprightToCanvas

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 911 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugOrientUprightToCanvas(FVector & OutLocation,FRotator & OutRotation,const FVector2D DrawCanvasLocation)
```

[Разбор связанной реализации](symbols-0233.md#sym-232237)

Комментарий исходника

```
Create a new location and rotation that orients debug drawing of upright objects such as text and graphs to a canvas
```

<a id="sym-232546"></a>

## UDrawDebugLibrary::MakeDrawDebugPointStyleFromColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 920 · prototype

```
UE_API FDrawDebugPointStyle UDrawDebugLibrary::MakeDrawDebugPointStyleFromColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0233.md#sym-232240)

Комментарий исходника

```
Make a point style from a color
```

<a id="sym-232547"></a>

## UDrawDebugLibrary::MakeDrawDebugPointStyleFromColorAndThickness

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 924 · prototype

```
UE_API FDrawDebugPointStyle UDrawDebugLibrary::MakeDrawDebugPointStyleFromColorAndThickness(const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f),const float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232241)

Комментарий исходника

```
Make a point style from a color and thickness
```

<a id="sym-232548"></a>

## UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 928 · prototype

```
UE_API FDrawDebugLineStyle UDrawDebugLibrary::MakeDrawDebugLineStyleFromColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0233.md#sym-232242)

Комментарий исходника

```
Make a line style from a color
```

<a id="sym-232549"></a>

## UDrawDebugLibrary::MakeDrawDebugLineStyleFromColorAndThickness

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 932 · prototype

```
UE_API FDrawDebugLineStyle UDrawDebugLibrary::MakeDrawDebugLineStyleFromColorAndThickness(const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f),const float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232243)

Комментарий исходника

```
Make a line style from a color and thickness
```

<a id="sym-232550"></a>

## UDrawDebugLibrary::DrawDebugPointStyleFromLineStyle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 936 · prototype

```
UE_API FDrawDebugPointStyle UDrawDebugLibrary::DrawDebugPointStyleFromLineStyle(const FDrawDebugLineStyle & LineStyle)
```

[Разбор связанной реализации](symbols-0233.md#sym-232244)

Комментарий исходника

```
Get a point style from a line style
```

<a id="sym-232551"></a>

## UDrawDebugLibrary::DrawDebugLineStyleFromPointStyle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 940 · prototype

```
UE_API FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleFromPointStyle(const FDrawDebugPointStyle & PointStyle)
```

[Разбор связанной реализации](symbols-0233.md#sym-232245)

Комментарий исходника

```
Get a line style from a point style
```

<a id="sym-232552"></a>

## UDrawDebugLibrary::DrawDebugPointStyleColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 944 · prototype

```
UE_API FLinearColor UDrawDebugLibrary::DrawDebugPointStyleColor(const FDrawDebugPointStyle & PointStyle)
```

[Разбор связанной реализации](symbols-0233.md#sym-232246)

Комментарий исходника

```
Get the color from a point style
```

<a id="sym-232553"></a>

## UDrawDebugLibrary::DrawDebugLineStyleColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 948 · prototype

```
UE_API FLinearColor UDrawDebugLibrary::DrawDebugLineStyleColor(const FDrawDebugLineStyle & LineStyle)
```

[Разбор связанной реализации](symbols-0233.md#sym-232247)

Комментарий исходника

```
Get the color from a line style
```

<a id="sym-232554"></a>

## UDrawDebugLibrary::DrawDebugLineStyleWithColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 952 · prototype

```
UE_API FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleWithColor(const FDrawDebugLineStyle & LineStyle,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232248)

Комментарий исходника

```
Get a line style with the color changed
```

<a id="sym-232555"></a>

## UDrawDebugLibrary::DrawDebugLineStyleWithColorNoOpacity

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 956 · prototype

```
UE_API FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleWithColorNoOpacity(const FDrawDebugLineStyle & LineStyle,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232249)

Комментарий исходника

```
Get a line style with the color (excluding the opacity) changed
```

<a id="sym-232556"></a>

## UDrawDebugLibrary::DrawDebugLineStyleWithThickness

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 960 · prototype

```
UE_API FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleWithThickness(const FDrawDebugLineStyle & LineStyle,const float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232250)

Комментарий исходника

```
Get a line style with the thickness changed
```

<a id="sym-232557"></a>

## UDrawDebugLibrary::DrawDebugLineStyleWithType

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 964 · prototype

```
UE_API FDrawDebugLineStyle UDrawDebugLibrary::DrawDebugLineStyleWithType(const FDrawDebugLineStyle & LineStyle,const EDrawDebugLineType LineType=EDrawDebugLineType::Solid)
```

[Разбор связанной реализации](symbols-0233.md#sym-232251)

Комментарий исходника

```
Get a line style with the type changed
```

<a id="sym-232558"></a>

## UDrawDebugLibrary::DrawDebugPoint

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 970 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugPoint(const FDebugDrawer & Drawer,const FVector & Location,const FDrawDebugPointStyle & PointStyle=FDrawDebugPointStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232252)

Комментарий исходника

```
Debug Draw a point
```

<a id="sym-232559"></a>

## UDrawDebugLibrary::DrawDebugPoints

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 974 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugPoints(const FDebugDrawer & Drawer,const TArray<FVector> & Locations,const FDrawDebugPointStyle & PointStyle=FDrawDebugPointStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232253)

Комментарий исходника

```
Debug Draw points. These should be preferred over DrawDebugPoint where possible as it will batch drawing when required such as when using the visual logger.
```

<a id="sym-232560"></a>

## UDrawDebugLibrary::DrawDebugPointsArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 975 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugPointsArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const FDrawDebugPointStyle & PointStyle=FDrawDebugPointStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232254)

<a id="sym-232561"></a>

## UDrawDebugLibrary::DrawDebugLine

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 981 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLine(const FDebugDrawer & Drawer,const FVector & StartLocation,const FVector & EndLocation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232255)

Комментарий исходника

```
Debug Draw a line
```

<a id="sym-232562"></a>

## UDrawDebugLibrary::DrawDebugLines

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 985 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLines(const FDebugDrawer & Drawer,const TArray<FVector> & StartLocations,const TArray<FVector> & EndLocations,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232256)

Комментарий исходника

```
Debug Draw lines. These should be preferred over DrawDebugLine where possible as it will batch drawing when required such as when using the visual logger.
```

<a id="sym-232563"></a>

## UDrawDebugLibrary::DrawDebugLinesArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 986 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLinesArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> StartLocations,const TArrayView<const FVector> EndLocations,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232257)

<a id="sym-232564"></a>

## UDrawDebugLibrary::DrawDebugLinesPairsArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 987 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLinesPairsArrayView(const FDebugDrawer & Drawer,const TArrayView<const TPair<FVector,FVector>> Segments,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232258)

<a id="sym-232565"></a>

## UDrawDebugLibrary::DrawDebugTriangularBasePyramid

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 993 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugTriangularBasePyramid(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Length=20.0f,const float Width=20.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232259)

Комментарий исходника

```
Debug Draw a triangular base pyramid
```

<a id="sym-232566"></a>

## UDrawDebugLibrary::DrawDebugSquareBasePyramid

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 997 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugSquareBasePyramid(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Length=20.0f,const float Width=20.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232260)

Комментарий исходника

```
Debug Draw a square base pyramid
```

<a id="sym-232567"></a>

## UDrawDebugLibrary::DrawDebugCone

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1001 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCone(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Length=20.0f,const float Radius=10.0f,const int32 Segments=9)
```

[Разбор связанной реализации](symbols-0233.md#sym-232261)

Комментарий исходника

```
Debug Draw a cone
```

<a id="sym-232568"></a>

## UDrawDebugLibrary::DrawDebugConeLookAt

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1005 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugConeLookAt(const FDebugDrawer & Drawer,const FVector & Location,const FVector & Direction=FVector::ForwardVector,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Length=20.0f,const float Angle=10.0f,const int32 Segments=9)
```

[Разбор связанной реализации](symbols-0233.md#sym-232262)

Комментарий исходника

```
Debug Draw a cone starting from the point oriented on the forward axis, with the given angle
```

<a id="sym-232569"></a>

## UDrawDebugLibrary::DrawDebugArc

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1009 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugArc(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle=360.0f,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const int32 Segments=17)
```

[Разбор связанной реализации](symbols-0233.md#sym-232263)

Комментарий исходника

```
Debug Draw an arc around the XY axis
```

<a id="sym-232570"></a>

## UDrawDebugLibrary::DrawDebugCircle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1013 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCircle(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const int32 Segments=17)
```

[Разбор связанной реализации](symbols-0233.md#sym-232264)

Комментарий исходника

```
Debug Draw an circle around the XY axis
```

<a id="sym-232571"></a>

## UDrawDebugLibrary::DrawDebugCircleTick

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1017 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCircleTick(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const float Length=2.5f,bool bInside=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232265)

Комментарий исходника

```
Debug Draw an tick on a circle at a given angle
```

<a id="sym-232572"></a>

## UDrawDebugLibrary::DrawDebugCircleTicks

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1021 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCircleTicks(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArray<float> & Angles,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const float Length=5.0f,bool bInside=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232266)

Комментарий исходника

```
Debug Draw ticks on a circle at the given angles
```

<a id="sym-232573"></a>

## UDrawDebugLibrary::DrawDebugCircleTicksArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1022 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCircleTicksArrayView(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArrayView<const float> Angles,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const float Length=5.0f,bool bInside=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232267)

<a id="sym-232574"></a>

## UDrawDebugLibrary::DrawDebugCircleOutline

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1026 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCircleOutline(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float InnerRadius=10.0f,const float OuterRadius=15.0f,const int32 Segments=17)
```

[Разбор связанной реализации](symbols-0233.md#sym-232283)

Комментарий исходника

```
Debug Draw the outline of a circle (two circles) around the XY axis
```

<a id="sym-232575"></a>

## UDrawDebugLibrary::DrawDebugTriangle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1030 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugTriangle(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232268)

Комментарий исходника

```
Debug Draw a triangle on the XY axis
```

<a id="sym-232576"></a>

## UDrawDebugLibrary::DrawDebugSquare

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1034 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugSquare(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float HalfLength=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232269)

Комментарий исходника

```
Debug Draw a square on the XY axis
```

<a id="sym-232577"></a>

## UDrawDebugLibrary::DrawDebugCross

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1038 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCross(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float HalfLength=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232270)

Комментарий исходника

```
Debug Draw a cross on the XY axis
```

<a id="sym-232578"></a>

## UDrawDebugLibrary::DrawDebugDiamond

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1042 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugDiamond(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232271)

Комментарий исходника

```
Debug Draw a diamond on the XY axis
```

<a id="sym-232579"></a>

## UDrawDebugLibrary::DrawDebugPentagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1046 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugPentagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232272)

Комментарий исходника

```
Debug Draw a pentagon on the XY axis
```

<a id="sym-232580"></a>

## UDrawDebugLibrary::DrawDebugHexagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1050 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugHexagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232273)

Комментарий исходника

```
Debug Draw a hexagon on the XY axis
```

<a id="sym-232581"></a>

## UDrawDebugLibrary::DrawDebugHeptagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1054 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugHeptagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232274)

Комментарий исходника

```
Debug Draw a heptagon on the XY axis
```

<a id="sym-232582"></a>

## UDrawDebugLibrary::DrawDebugOctagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1058 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugOctagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232275)

Комментарий исходника

```
Debug Draw a octagon on the XY axis
```

<a id="sym-232583"></a>

## UDrawDebugLibrary::DrawDebugNonagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1062 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugNonagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232276)

Комментарий исходника

```
Debug Draw a nonagon on the XY axis
```

<a id="sym-232584"></a>

## UDrawDebugLibrary::DrawDebugDecagon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1066 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugDecagon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232277)

Комментарий исходника

```
Debug Draw a decagon on the XY axis
```

<a id="sym-232585"></a>

## UDrawDebugLibrary::DrawDebugRegularPolygon

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1070 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugRegularPolygon(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const int32 Sides=11)
```

[Разбор связанной реализации](symbols-0233.md#sym-232278)

Комментарий исходника

```
Debug Draw a flat regular polygon on the XY axis
```

<a id="sym-232586"></a>

## UDrawDebugLibrary::DrawDebugCheckMark

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1074 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCheckMark(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232279)

Комментарий исходника

```
Debug Draw a check mark on the XY axis
```

<a id="sym-232587"></a>

## UDrawDebugLibrary::DrawDebugCheckBox

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1078 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCheckBox(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float HalfLength=10.0f,const bool bChecked=false,const float TickRatio=1.75f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232280)

Комментарий исходника

```
Debug Draw a checkbox on the XY axis
```

<a id="sym-232588"></a>

## UDrawDebugLibrary::DrawDebugCrossBox

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1082 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCrossBox(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float HalfLength=10.0f,const bool bCrossed=false,const float CrossRatio=1.0)
```

[Разбор связанной реализации](symbols-0233.md#sym-232281)

Комментарий исходника

```
Debug Draw a cross box on the XY axis
```

<a id="sym-232589"></a>

## UDrawDebugLibrary::DrawDebugRadioButton

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1086 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugRadioButton(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const bool bSelected=false,const float InnerButtonRatio=0.5f,const int32 Segments=17)
```

[Разбор связанной реализации](symbols-0233.md#sym-232282)

Комментарий исходника

```
Debug Draw a radio button on the XY axis
```

<a id="sym-232590"></a>

## UDrawDebugLibrary::DrawDebugLocator

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1090 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLocator(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232284)

Комментарий исходника

```
Debug Draw an axis-aligned cross
```

<a id="sym-232591"></a>

## UDrawDebugLibrary::DrawDebugCrossLocator

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1094 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCrossLocator(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232285)

Комментарий исходника

```
Debug Draw an axis-aligned cross rotated by 45 degrees
```

<a id="sym-232592"></a>

## UDrawDebugLibrary::DrawDebugBox

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1098 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugBox(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FVector HalfExtents=FVector (10.0f,10.0f,10.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232286)

Комментарий исходника

```
Debug Draw an oriented box
```

<a id="sym-232593"></a>

## UDrawDebugLibrary::DrawDebugBoxStruct

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1102 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugBoxStruct(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FBox & Box=FBox ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232287)

Комментарий исходника

```
Debug Draw an FBox
```

<a id="sym-232594"></a>

## UDrawDebugLibrary::DrawDebugBoxSphereBounds

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1106 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugBoxSphereBounds(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FBoxSphereBounds & Bounds=FBoxSphereBounds ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232288)

Комментарий исходника

```
Debug Draw a FBoxSphereBounds
```

<a id="sym-232595"></a>

## UDrawDebugLibrary::DrawDebugSphere

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1110 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugSphere(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const int32 Segments=8)
```

[Разбор связанной реализации](symbols-0233.md#sym-232289)

Комментарий исходника

```
Debug Draw a sphere
```

<a id="sym-232596"></a>

## UDrawDebugLibrary::DrawDebugSimpleSphere

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1114 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugSimpleSphere(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const int32 Segments=13)
```

[Разбор связанной реализации](symbols-0233.md#sym-232290)

Комментарий исходника

```
Debug Draw a simple sphere made up of three circles one of each axis
```

<a id="sym-232597"></a>

## UDrawDebugLibrary::DrawDebugCapsule

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1118 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCapsule(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const float HalfLength=10.0f,const int32 Segments=8)
```

[Разбор связанной реализации](symbols-0233.md#sym-232291)

Комментарий исходника

```
Debug Draw a capsule
```

<a id="sym-232598"></a>

## UDrawDebugLibrary::DrawDebugCapsuleLine

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1122 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCapsuleLine(const FDebugDrawer & Drawer,const FVector & StartLocation,const FVector & EndLocation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const int32 Segments=8)
```

[Разбор связанной реализации](symbols-0233.md#sym-232292)

Комментарий исходника

```
Debug Draw a capsule using the start and end location
```

<a id="sym-232599"></a>

## UDrawDebugLibrary::DrawDebugFrustum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1126 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugFrustum(const FDebugDrawer & Drawer,const FMatrix & FrustumToWorld,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232293)

Комментарий исходника

```
Debug Draw a Frustum
```

<a id="sym-232600"></a>

## UDrawDebugLibrary::DrawDebugArrowHead

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1132 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugArrowHead(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const EDrawDebugArrowHead Type=EDrawDebugArrowHead::Simple,const float Size=5.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232294)

Комментарий исходника

```
Debug Draw an arrow head
```

<a id="sym-232601"></a>

## UDrawDebugLibrary::DrawDebugArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1136 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugArrow(const FDebugDrawer & Drawer,const FVector & StartLocation,const FVector & EndLocation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugArrowSettings & Settings=FDrawDebugArrowSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232295)

Комментарий исходника

```
Debug Draw an arrow
```

<a id="sym-232602"></a>

## UDrawDebugLibrary::DrawDebugOrientedArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1140 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugOrientedArrow(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Length=100.0f,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugArrowSettings & Settings=FDrawDebugArrowSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232296)

Комментарий исходника

```
Debug Draw an arrow with an orientation
```

<a id="sym-232603"></a>

## UDrawDebugLibrary::DrawDebugGroundTargetArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1144 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGroundTargetArrow(const FDebugDrawer & Drawer,const FVector & Location,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Length=100.0f,const float ArrowHeadSize=20.0f,const float Radius=10.0f,const int32 Segments=17)
```

[Разбор связанной реализации](symbols-0233.md#sym-232297)

Комментарий исходника

```
Draws an arrow pointing down at the location surrounded by a circle
```

<a id="sym-232604"></a>

## UDrawDebugLibrary::DrawDebugFlatArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1148 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugFlatArrow(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Length=20.0f,const float Width=20.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232298)

Комментарий исходника

```
Draws a flat 2d arrow motif
```

<a id="sym-232605"></a>

## UDrawDebugLibrary::DrawDebugCircleArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1152 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCircleArrow(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const float Length=20.0f,const FDrawDebugArrowSettings & Settings=FDrawDebugArrowSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232299)

Комментарий исходника

```
Debug Draw an arrow coming off a circle at a given angle
```

<a id="sym-232606"></a>

## UDrawDebugLibrary::DrawDebugArcArrow

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1156 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugArcArrow(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle=90.0f,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=10.0f,const int32 Segments=17,const FDrawDebugArrowSettings & Settings=FDrawDebugArrowSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232300)

Комментарий исходника

```
Debug Draw an arc around the XY axis with arrow heads
```

<a id="sym-232607"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSplineStart

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1162 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCatmullRomSplineStart(const FDebugDrawer & Drawer,const FVector & V0,const FVector & V1,const FVector & V2,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const bool bMonotonic=false,const int32 Segments=15)
```

[Разбор связанной реализации](symbols-0233.md#sym-232301)

Комментарий исходника

```
Debug Draw the start section of a catmull rom spline
```

<a id="sym-232608"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSplineEnd

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1166 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCatmullRomSplineEnd(const FDebugDrawer & Drawer,const FVector & V0,const FVector & V1,const FVector & V2,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const bool bMonotonic=false,const int32 Segments=15)
```

[Разбор связанной реализации](symbols-0233.md#sym-232302)

Комментарий исходника

```
Debug Draw the end section of a catmull rom spline
```

<a id="sym-232609"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSplineSection

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1170 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCatmullRomSplineSection(const FDebugDrawer & Drawer,const FVector & V0,const FVector & V1,const FVector & V2,const FVector & V3,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const bool bMonotonic=false,const int32 Segments=15)
```

[Разбор связанной реализации](symbols-0233.md#sym-232303)

Комментарий исходника

```
Debug Draw a full segment of a catmull rom spline
```

<a id="sym-232610"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSpline

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1174 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCatmullRomSpline(const FDebugDrawer & Drawer,const TArray<FVector> & Points,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const bool bMonotonic=false,const int32 Segments=15)
```

[Разбор связанной реализации](symbols-0233.md#sym-232304)

Комментарий исходника

```
Debug Draw a catmull rom spline
```

<a id="sym-232611"></a>

## UDrawDebugLibrary::DrawDebugCatmullRomSplineArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1175 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCatmullRomSplineArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Points,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const bool bMonotonic=false,const int32 Segments=15)
```

[Разбор связанной реализации](symbols-0233.md#sym-232305)

<a id="sym-232612"></a>

## UDrawDebugLibrary::DrawDebugAngle

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1181 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugAngle(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float Angle=0.0f,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float LineLength=10.0f,const float AngleRadius=5.0f,const int32 Segments=17)
```

[Разбор связанной реализации](symbols-0233.md#sym-232306)

Комментарий исходника

```
Debug Draw an angle
```

<a id="sym-232613"></a>

## UDrawDebugLibrary::DrawDebugAngleBetween

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1185 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugAngleBetween(const FDebugDrawer & Drawer,const FVector & P0,const FVector & P1,const FVector & P2,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float AngleRadius=5.0f,const int32 Segments=17)
```

[Разбор связанной реализации](symbols-0233.md#sym-232307)

Комментарий исходника

```
Debug Draw the angle between the vectors P0 - P1 and P2 - P1
```

<a id="sym-232614"></a>

## UDrawDebugLibrary::DrawDebugLocation

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1189 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLocation(const FDebugDrawer & Drawer,const FVector & Location,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawRadius=10.0f,const int32 Segments=8)
```

[Разбор связанной реализации](symbols-0233.md#sym-232308)

Комментарий исходника

```
Debug Draw a sphere at the given location
```

<a id="sym-232615"></a>

## UDrawDebugLibrary::DrawDebugLocations

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1193 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLocations(const FDebugDrawer & Drawer,const TArray<FVector> & Locations,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawRadius=10.0f,const int32 Segments=8)
```

[Разбор связанной реализации](symbols-0233.md#sym-232309)

Комментарий исходника

```
Debug Draw spheres at the given locations
```

<a id="sym-232616"></a>

## UDrawDebugLibrary::DrawDebugLocationsArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1194 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugLocationsArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawRadius=10.0f,const int32 Segments=8)
```

[Разбор связанной реализации](symbols-0233.md#sym-232310)

<a id="sym-232617"></a>

## UDrawDebugLibrary::DrawDebugRotation

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1198 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugRotation(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawRadius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232311)

Комментарий исходника

```
Draws a rotation
```

<a id="sym-232618"></a>

## UDrawDebugLibrary::DrawDebugRotationsQuatArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1201 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugRotationsQuatArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const TArrayView<const FQuat4f> Rotations,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawRadius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232334)

Комментарий исходника

```
Draws an array of transforms
```

<a id="sym-232619"></a>

## UDrawDebugLibrary::DrawDebugDirection

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1211 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugDirection(const FDebugDrawer & Drawer,const FVector & Location,const FVector & Direction=FVector::ForwardVector,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawArrowLength=100.0f,const float ArrowHeadScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232312)

Комментарий исходника

```
Debug Draw an arrow at the given location facing in the given direction
```

<a id="sym-232620"></a>

## UDrawDebugLibrary::DrawDebugVelocity

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1215 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugVelocity(const FDebugDrawer & Drawer,const FVector & Location,const FVector & Velocity,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawVelocityLineScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232313)

Комментарий исходника

```
Debug Draw a line at the given location scaled by the given velocity
```

<a id="sym-232621"></a>

## UDrawDebugLibrary::DrawDebugVelocities

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1219 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugVelocities(const FDebugDrawer & Drawer,const TArray<FVector> & Locations,const TArray<FVector> & Velocities,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawVelocityLineScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232331)

Комментарий исходника

```
Debug draw velocities
```

<a id="sym-232622"></a>

## UDrawDebugLibrary::DrawDebugVelocitiesArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1220 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugVelocitiesArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const TArrayView<const FVector> Velocities,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawVelocityLineScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232332)

<a id="sym-232623"></a>

## UDrawDebugLibrary::DrawDebugTransform

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1224 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugTransform(const FDebugDrawer & Drawer,const FTransform & Transform,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawRadius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232314)

Комментарий исходника

```
Debug Draw a set of axes at the given transform
```

<a id="sym-232624"></a>

## UDrawDebugLibrary::DrawDebugTransformsArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1227 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugTransformsArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const TArrayView<const FQuat4f> Rotations,const TArrayView<const FVector3f> Scales,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawRadius=10.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232333)

Комментарий исходника

```
Draws an array of transforms
```

<a id="sym-232625"></a>

## UDrawDebugLibrary::DrawDebugEvent

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1238 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugEvent(const FDebugDrawer & Drawer,bool bTimeUntilEventKnown,const float TimeUntilEvent,const FVector & Location,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Size=20.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232315)

Комментарий исходника

```
Debug draw a phase-representation of an event at a location
```

<a id="sym-232626"></a>

## UDrawDebugLibrary::DrawDebugChair

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1244 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugChair(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugChairSettings & Settings=FDrawDebugChairSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232316)

Комментарий исходника

```
Debug draw a basic chair shape
```

<a id="sym-232627"></a>

## UDrawDebugLibrary::DrawDebugDoor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1248 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugDoor(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugDoorSettings & Settings=FDrawDebugDoorSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232317)

Комментарий исходника

```
Debug draw a basic door shape
```

<a id="sym-232628"></a>

## UDrawDebugLibrary::DrawDebugCamera

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1252 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCamera(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Scale=10.0f,const float FOVDegrees=30.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232318)

Комментарий исходника

```
Debug draw a camera shape
```

<a id="sym-232629"></a>

## UDrawDebugLibrary::DrawDebugBackpack

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1256 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugBackpack(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugBackpackSettings & Settings=FDrawDebugBackpackSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232319)

Комментарий исходника

```
Debug draw a backpack
```

<a id="sym-232630"></a>

## UDrawDebugLibrary::DrawDebugBriefcase

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1260 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugBriefcase(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugBriefcaseSettings & Settings=FDrawDebugBriefcaseSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232320)

Комментарий исходника

```
Debug draw a briefcase
```

<a id="sym-232631"></a>

## UDrawDebugLibrary::DrawDebugTrajectory

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1264 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugTrajectory(const FDebugDrawer & Drawer,const TArray<FVector> & Locations,const TArray<FVector> & Directions,const FTransform & RelativeTransform=FTransform (),const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawArrowLength=100.0f,const float PointRadius=5.0f,const float ArrowHeadScale=1.0f,const int32 Segments=9,const float VerticalOffset=2.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232321)

Комментарий исходника

```
Debug Draw a trajectory of locations and directions
```

<a id="sym-232632"></a>

## UDrawDebugLibrary::DrawDebugTrajectoryFromArrayViews

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1265 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugTrajectoryFromArrayViews(const FDebugDrawer & Drawer,const TArrayView<const FVector> Locations,const TArrayView<const FVector> Directions,const FTransform & RelativeTransform=FTransform (),const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawArrowLength=100.0f,const float PointRadius=5.0f,const float ArrowHeadScale=1.0f,const int32 Segments=9,const float VerticalOffset=2.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232322)

<a id="sym-232633"></a>

## UDrawDebugLibrary::DrawDebugTransformTrajectory

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1269 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugTransformTrajectory(const FDebugDrawer & Drawer,const FTransformTrajectory & TransformTrajectory,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float Radius=5.0f,const float VerticalOffset=2.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232323)

Комментарий исходника

```
Debug Draw a transform trajectory
```

<a id="sym-232634"></a>

## UDrawDebugLibrary::DrawDebugRangeTrajectoryArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1272 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugRangeTrajectoryArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> TrajectoryLocations,const TArrayView<const FQuat4f> TrajectoryRotations,const bool bDepthTest=true,const FVector & ForwardVector=FVector::ForwardVector,const bool bDrawOrientations=false,const bool bDrawStartingAtOrigin=false,const FVector & OriginOffset=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0233.md#sym-232342)

Комментарий исходника

```
Draws a trajectory in the style of trajectory drawing in persona
```

<a id="sym-232635"></a>

## UDrawDebugLibrary::DrawDebugMoverOrientation

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1284 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugMoverOrientation(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FVector ForwardVector=FVector::ForwardVector,const float Scale=30.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232365)

Комментарий исходника

```
Draws a flat 2d motif representing mover position and rotation
```

<a id="sym-232636"></a>

## UDrawDebugLibrary::GetDefaultBoneColor

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1290 · prototype

```
UE_API FLinearColor UDrawDebugLibrary::GetDefaultBoneColor()
```

[Разбор связанной реализации](symbols-0233.md#sym-232335)

Комментарий исходника

```
Gets the default debug draw bone color
```

<a id="sym-232637"></a>

## UDrawDebugLibrary::GetDefaultBoneRadius

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1294 · prototype

```
UE_API float UDrawDebugLibrary::GetDefaultBoneRadius()
```

[Разбор связанной реализации](symbols-0233.md#sym-232336)

Комментарий исходника

```
Gets the default debug draw bone radius
```

<a id="sym-232638"></a>

## UDrawDebugLibrary::DrawDebugBone

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1298 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugBone(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const FLinearColor Color=FLinearColor (0.0f,0.0f,0.025f,1.0f),const bool bDepthTest=true,const float Radius=5.0f,const int32 Segments=10,const bool bDrawTransform=false)
```

[Разбор связанной реализации](symbols-0233.md#sym-232337)

Комментарий исходника

```
Debug Draw a bone
```

<a id="sym-232639"></a>

## UDrawDebugLibrary::DrawDebugBoneLink

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1302 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugBoneLink(const FDebugDrawer & Drawer,const FVector & ChildLocation,const FVector & ParentLocation,const FRotator & ParentRotation,const FLinearColor Color=FLinearColor (0.0f,0.0f,0.025f,1.0f),const bool bDepthTest=true,const float Radius=5.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232338)

Комментарий исходника

```
Debug Draw a link between a child and parent bone
```

<a id="sym-232640"></a>

## UDrawDebugLibrary::DrawDebugSkeletonFromSkinnedMeshComponent

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1306 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugSkeletonFromSkinnedMeshComponent(const FDebugDrawer & Drawer,const USkinnedMeshComponent * SkinnedMeshComponent,const FLinearColor Color=FLinearColor (0.0f,0.0f,0.025f,1.0f),const bool bDepthTest=false,const FDrawDebugSkeletonSettings & Settings=FDrawDebugSkeletonSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232339)

Комментарий исходника

```
Draws a skeleton from a skinned mesh component
```

<a id="sym-232641"></a>

## UDrawDebugLibrary::DrawDebugSkeletonArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1314 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugSkeletonArrayView(const FDebugDrawer & Drawer,const FVector RootLocation,const FQuat4f RootRotation,const TArrayView<const FVector> BoneLocations,const TArrayView<const FQuat4f> BoneRotations,const TArrayView<const int32> BoneIndices,const TArrayView<const int32> BoneParents,const FLinearColor Color=FLinearColor (0.0f,0.0f,0.025f,1.0f),const bool bDepthTest=false,const FDrawDebugSkeletonSettings & Settings=FDrawDebugSkeletonSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232340)

Комментарий исходника

```
Draws a skeleton made up of the given bone transforms
```

<a id="sym-232642"></a>

## UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1327 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugBoneVelocitiesArrayView(const FDebugDrawer & Drawer,const TArrayView<const FVector> BoneLocations,const TArrayView<const FVector3f> BoneVelocities,const TArrayView<const int32> BoneIndices,const FLinearColor Color=FLinearColor (0.0f,0.0f,0.025f,1.0f),const float Thickness=1.0f,const bool bDepthTest=false,const float Scale=100.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232341)

Комментарий исходника

```
Draws lines representing bone velocities
```

<a id="sym-232643"></a>

## UDrawDebugLibrary::DrawDebugPose

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1339 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugPose(const FDebugDrawer & Drawer,const TArray<FVector> & BoneLocations,const TArray<FVector> & BoneLinearVelocities,const FTransform & RelativeTransform=FTransform (),const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawVelocityLineScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232324)

Комментарий исходника

```
Debug Draw a pose made up of bone locations and velocities
```

<a id="sym-232644"></a>

## UDrawDebugLibrary::DrawDebugPoseFromArrayViews

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1340 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugPoseFromArrayViews(const FDebugDrawer & Drawer,const TArrayView<const FVector> BoneLocations,const TArrayView<const FVector> BoneLinearVelocities,const FTransform & RelativeTransform=FTransform (),const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const float DrawVelocityLineScale=1.0f)
```

[Разбор связанной реализации](symbols-0233.md#sym-232325)

<a id="sym-232645"></a>

## UDrawDebugLibrary::DrawDebugCurvesFromSkeletalMeshComponent

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1344 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCurvesFromSkeletalMeshComponent(const FDebugDrawer & Drawer,const USkeletalMeshComponent * SkeletalMeshComponent,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232326)

Комментарий исходника

```
Draws all of the active curve values from a skeletal mesh component
```

<a id="sym-232646"></a>

## UDrawDebugLibrary::DrawDebugCurvesToCanvasFromSkeletalMeshComponent

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1355 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugCurvesToCanvasFromSkeletalMeshComponent(const FDebugDrawer & Drawer,const USkeletalMeshComponent * SkeletalMeshComponent,const FVector2D & Location,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f),const FDrawDebugCanvasTextSettings & Settings=FDrawDebugCanvasTextSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232328)

Комментарий исходника

```
Draws all of the active curve values from a skeletal mesh component as CanvasText. Only does anything with Screen or Canvas drawers.
```

<a id="sym-232647"></a>

## UDrawDebugLibrary::DrawDebugStaticMeshBoundingBox

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1366 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugStaticMeshBoundingBox(const FDebugDrawer & Drawer,const UStaticMesh * StaticMesh,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232330)

Комментарий исходника

```
Debug Draw the bounding box of a static mesh
```

<a id="sym-232648"></a>

## UDrawDebugLibrary::DrawDebugStringSegmentNum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1373 · prototype

```
UE_API int32 UDrawDebugLibrary::DrawDebugStringSegmentNum(const FString & String,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232343)

Комментарий исходника

```
Get the number of line segments required to draw debug a string.
```

<a id="sym-232649"></a>

## UDrawDebugLibrary::DrawDebugStringViewSegmentNum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1374 · prototype

```
UE_API int32 UDrawDebugLibrary::DrawDebugStringViewSegmentNum(const FStringView String,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232344)

<a id="sym-232650"></a>

## UDrawDebugLibrary::DrawDebugTextSegmentNum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1378 · prototype

```
UE_API int32 UDrawDebugLibrary::DrawDebugTextSegmentNum(const FText & Text,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232345)

Комментарий исходника

```
Get the number of line segments required to draw debug text.
```

<a id="sym-232651"></a>

## UDrawDebugLibrary::DrawDebugNameSegmentNum

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1382 · prototype

```
UE_API int32 UDrawDebugLibrary::DrawDebugNameSegmentNum(const FName & Name,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232346)

Комментарий исходника

```
Get the number of line segments required to draw debug a name.
```

<a id="sym-232652"></a>

## UDrawDebugLibrary::DrawDebugStringDimensions

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1386 · prototype

```
UE_API FVector UDrawDebugLibrary::DrawDebugStringDimensions(const FString & String,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232347)

Комментарий исходника

```
Get the dimensions of a draw debug string. Useful for aligning or centering text.
```

<a id="sym-232653"></a>

## UDrawDebugLibrary::DrawDebugStringViewDimensions

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1387 · prototype

```
UE_API FVector UDrawDebugLibrary::DrawDebugStringViewDimensions(const FStringView String,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232348)

<a id="sym-232654"></a>

## UDrawDebugLibrary::DrawDebugTextDimensions

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1391 · prototype

```
UE_API FVector UDrawDebugLibrary::DrawDebugTextDimensions(const FText & Text,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232349)

Комментарий исходника

```
Get the dimensions of a draw debug text. Useful for aligning or centering text.
```

<a id="sym-232655"></a>

## UDrawDebugLibrary::DrawDebugNameDimensions

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1395 · prototype

```
UE_API FVector UDrawDebugLibrary::DrawDebugNameDimensions(const FName & Name,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232350)

Комментарий исходника

```
Get the dimensions of a draw debug name. Useful for aligning or centering text.
```

<a id="sym-232656"></a>

## UDrawDebugLibrary::DrawDebugStringCenteringOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1399 · prototype

```
UE_API FVector UDrawDebugLibrary::DrawDebugStringCenteringOffset(const FString & String,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232352)

Комментарий исходника

```
Get the local offset required to center a draw debug string.
```

<a id="sym-232657"></a>

## UDrawDebugLibrary::DrawDebugStringViewCenteringOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1400 · prototype

```
UE_API FVector UDrawDebugLibrary::DrawDebugStringViewCenteringOffset(const FStringView String,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232353)

<a id="sym-232658"></a>

## UDrawDebugLibrary::DrawDebugTextCenteringOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1404 · prototype

```
UE_API FVector UDrawDebugLibrary::DrawDebugTextCenteringOffset(const FText & Text,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232351)

Комментарий исходника

```
Get the local offset required to center a draw debug text.
```

<a id="sym-232659"></a>

## UDrawDebugLibrary::DrawDebugNameCenteringOffset

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1408 · prototype

```
UE_API FVector UDrawDebugLibrary::DrawDebugNameCenteringOffset(const FName & Name,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232354)

Комментарий исходника

```
Get the local offset required to center a draw debug name.
```

<a id="sym-232660"></a>

## UDrawDebugLibrary::DrawDebugString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1412 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugString(const FDebugDrawer & Drawer,const FString & String,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232355)

Комментарий исходника

```
Debug Draw a string. Will only render ASCII characters.
```

<a id="sym-232661"></a>

## UDrawDebugLibrary::DrawDebugStringView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1413 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugStringView(const FDebugDrawer & Drawer,const FStringView String,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232356)

<a id="sym-232662"></a>

## UDrawDebugLibrary::DrawDebugName

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1417 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugName(const FDebugDrawer & Drawer,const FName & Name,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232357)

Комментарий исходника

```
Debug Draw a name
```

<a id="sym-232663"></a>

## UDrawDebugLibrary::DrawDebugNames

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1421 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugNames(const FDebugDrawer & Drawer,const TArray<FName> & Names,const FVector & Location,const FRotator & Rotation,const FString & Separator=TEXT (", "),const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232358)

Комментарий исходника

```
Debug Draw several names
```

<a id="sym-232664"></a>

## UDrawDebugLibrary::DrawDebugNamesArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1422 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugNamesArrayView(const FDebugDrawer & Drawer,const TArrayView<const FName> Names,const FVector & Location,const FRotator & Rotation,const FStringView Separator=TEXT (", "),const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232359)

<a id="sym-232665"></a>

## UDrawDebugLibrary::DrawDebugText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1426 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugText(const FDebugDrawer & Drawer,const FText & Text,const FVector & Location,const FRotator & Rotation,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugStringSettings & Settings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232360)

Комментарий исходника

```
Debug Draw some text. Will only render ASCII characters.
```

<a id="sym-232666"></a>

## UDrawDebugLibrary::VisualLoggerDrawString

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1432 · prototype

```
UE_API void UDrawDebugLibrary::VisualLoggerDrawString(const FDebugDrawer & Drawer,const FString & String,const FVector & Location,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232361)

Комментарий исходника

```
Debug Draw a string to the visual logger. Will do nothing if not using a VisualLoggerDrawer. Will not display on-screen during recording.
```

<a id="sym-232667"></a>

## UDrawDebugLibrary::VisualLoggerDrawStringView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1433 · prototype

```
UE_API void UDrawDebugLibrary::VisualLoggerDrawStringView(const FDebugDrawer & Drawer,const FStringView String,const FVector & Location,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232362)

<a id="sym-232668"></a>

## UDrawDebugLibrary::VisualLoggerDrawName

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1437 · prototype

```
UE_API void UDrawDebugLibrary::VisualLoggerDrawName(const FDebugDrawer & Drawer,const FName & Name,const FVector & Location,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232363)

Комментарий исходника

```
Debug Draw a name to the visual logger. Will do nothing if not using a VisualLoggerDrawer. Will not display on-screen during recording.
```

<a id="sym-232669"></a>

## UDrawDebugLibrary::VisualLoggerDrawText

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1441 · prototype

```
UE_API void UDrawDebugLibrary::VisualLoggerDrawText(const FDebugDrawer & Drawer,const FText & Text,const FVector & Location,const FLinearColor Color=FLinearColor (1.0f,0.0f,1.0f,1.0f))
```

[Разбор связанной реализации](symbols-0233.md#sym-232364)

Комментарий исходника

```
Debug Draw some text to the visual logger. Will do nothing if not using a VisualLoggerDrawer. Will not display on-screen during recording.
```

<a id="sym-232670"></a>

## UDrawDebugLibrary::DrawDebugGraph

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1447 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGraph(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArray<float> & Xvalues,const TArray<float> & Yvalues,const float Xmin=0.0f,const float Xmax=1.0f,const float Ymin=0.0f,const float Ymax=1.0f,const float XaxisLength=100.0f,const float YaxisLength=100.0f,const FDrawDebugLineStyle & TextLineStyle=FDrawDebugLineStyle (),const FDrawDebugLineStyle & AxesLineStyle=FDrawDebugLineStyle (),const FDrawDebugLineStyle & PlotLineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugGraphAxesSettings & AxesSettings=FDrawDebugGraphAxesSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232366)

Комментарий исходника

```
Debug Draw a simple graph.
```

<a id="sym-232671"></a>

## UDrawDebugLibrary::DrawDebugGraphArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1465 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGraphArrayView(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArrayView<const float> Xvalues,const TArrayView<const float> Yvalues,const float Xmin=0.0f,const float Xmax=1.0f,const float Ymin=0.0f,const float Ymax=1.0f,const float XaxisLength=100.0f,const float YaxisLength=100.0f,const FDrawDebugLineStyle & TextLineStyle=FDrawDebugLineStyle (),const FDrawDebugLineStyle & AxesLineStyle=FDrawDebugLineStyle (),const FDrawDebugLineStyle & PlotLineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugGraphAxesSettings & AxesSettings=FDrawDebugGraphAxesSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232367)

<a id="sym-232672"></a>

## UDrawDebugLibrary::DrawDebugGraphAxesLabels

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1485 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGraphAxesLabels(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float XaxisLength=100.0f,const float YaxisLength=100.0f,const FDrawDebugLineStyle & TextLineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugGraphAxesSettings & AxesSettings=FDrawDebugGraphAxesSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232368)

Комментарий исходника

```
Debug Draw a simple graph axes labels.
```

<a id="sym-232673"></a>

## UDrawDebugLibrary::DrawDebugGraphAxes

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1497 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGraphAxes(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const float XaxisLength=100.0f,const float YaxisLength=100.0f,const FDrawDebugLineStyle & TextLineStyle=FDrawDebugLineStyle (),const FDrawDebugLineStyle & AxesLineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true,const FDrawDebugGraphAxesSettings & AxesSettings=FDrawDebugGraphAxesSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232369)

Комментарий исходника

```
Debug Draw a simple graph axes.
```

<a id="sym-232674"></a>

## UDrawDebugLibrary::DrawDebugGraphLine

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1510 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGraphLine(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArray<float> & Xvalues,const TArray<float> & Yvalues,const float Xmin=0.0f,const float Xmax=1.0f,const float Ymin=0.0f,const float Ymax=1.0f,const float XaxisLength=100.0f,const float YaxisLength=100.0f,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232370)

Комментарий исходника

```
Debug Draw a line on a simple graph.
```

<a id="sym-232675"></a>

## UDrawDebugLibrary::DrawDebugGraphLineArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1525 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGraphLineArrayView(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArrayView<const float> Xvalues,const TArrayView<const float> Yvalues,const float Xmin=0.0f,const float Xmax=1.0f,const float Ymin=0.0f,const float Ymax=1.0f,const float XaxisLength=100.0f,const float YaxisLength=100.0f,const FDrawDebugLineStyle & LineStyle=FDrawDebugLineStyle (),const bool bDepthTest=true)
```

[Разбор связанной реализации](symbols-0233.md#sym-232371)

<a id="sym-232676"></a>

## UDrawDebugLibrary::DrawDebugGraphLegend

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1542 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGraphLegend(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArray<FLinearColor> & LegendColors,const TArray<FString> & LegendLabels,const float XaxisLength=100.0f,const float YaxisLength=100.0f,const FDrawDebugLineStyle & TextLineStyle=FDrawDebugLineStyle (),const FDrawDebugLineStyle & IconLineStyle=FDrawDebugLineStyle (),const float IconSize=2.5f,const bool bDepthTest=true,const FDrawDebugStringSettings & LegendSettings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232372)

Комментарий исходника

```
Debug Draw a simple graph legend.
```

<a id="sym-232677"></a>

## UDrawDebugLibrary::DrawDebugGraphLegendArrayView

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/DrawDebugLibrary.h, строка 1556 · prototype

```
UE_API void UDrawDebugLibrary::DrawDebugGraphLegendArrayView(const FDebugDrawer & Drawer,const FVector & Location,const FRotator & Rotation,const TArrayView<const FLinearColor> LegendColors,const TArrayView<const FString> LegendLabels,const float XaxisLength=100.0f,const float YaxisLength=100.0f,const FDrawDebugLineStyle & TextLineStyle=FDrawDebugLineStyle (),const FDrawDebugLineStyle & IconLineStyle=FDrawDebugLineStyle (),const float IconSize=2.5f,const bool bDepthTest=true,const FDrawDebugStringSettings & LegendSettings=FDrawDebugStringSettings ())
```

[Разбор связанной реализации](symbols-0233.md#sym-232373)

<a id="sym-232678"></a>

## FRigVMFunction_MakeNullDebugDrawer::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 41 · prototype

```
FRigVMFunction_MakeNullDebugDrawer::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232679"></a>

## FRigVMFunction_MakeDebugDrawer::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 55 · prototype

```
FRigVMFunction_MakeDebugDrawer::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232680"></a>

## FRigVMFunction_MakeVisualLoggerDebugDrawer::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 69 · prototype

```
FRigVMFunction_MakeVisualLoggerDebugDrawer::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232681"></a>

## FRigVMFunction_MakeMergedDebugDrawer::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 91 · prototype

```
FRigVMFunction_MakeMergedDebugDrawer::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232682"></a>

## FRigUnit_VisualLoggerLogString::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 109 · prototype

```
FRigUnit_VisualLoggerLogString::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232683"></a>

## FRigVMFunction_MakeLinearlySpacedFloatArray::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 131 · prototype

```
FRigVMFunction_MakeLinearlySpacedFloatArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232684"></a>

## FRigUnit_AddToFloatHistoryArray::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 157 · prototype

```
FRigUnit_AddToFloatHistoryArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232685"></a>

## FRigUnit_AddToVectorHistoryArray::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 179 · prototype

```
FRigUnit_AddToVectorHistoryArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232686"></a>

## FRigUnit_AddToNameHistoryArray::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 201 · prototype

```
FRigUnit_AddToNameHistoryArray::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232687"></a>

## FRigVMFunction_DrawDebugLocalOffset::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 223 · prototype

```
FRigVMFunction_DrawDebugLocalOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232688"></a>

## FRigVMFunction_DrawDebugOrientUprightToFloor::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 253 · prototype

```
FRigVMFunction_DrawDebugOrientUprightToFloor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232689"></a>

## FRigVMFunction_DrawDebugOrientFloorToUpright::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 279 · prototype

```
FRigVMFunction_DrawDebugOrientFloorToUpright::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232690"></a>

## FRigVMFunction_DrawDebugOrientUprightToCamera::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 305 · prototype

```
FRigVMFunction_DrawDebugOrientUprightToCamera::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232691"></a>

## FRigVMFunction_DrawDebugOrientFloorToCamera::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 339 · prototype

```
FRigVMFunction_DrawDebugOrientFloorToCamera::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232692"></a>

## FRigUnit_DrawDebugPoint::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 373 · prototype

```
FRigUnit_DrawDebugPoint::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232693"></a>

## FRigUnit_DrawDebugPoints::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 399 · prototype

```
FRigUnit_DrawDebugPoints::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232694"></a>

## FRigUnit_DrawDebugLine::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 425 · prototype

```
FRigUnit_DrawDebugLine::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232695"></a>

## FRigUnit_DrawDebugLines::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 455 · prototype

```
FRigUnit_DrawDebugLines::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232696"></a>

## FRigUnit_DrawDebugTriangularBasePyramid::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 485 · prototype

```
FRigUnit_DrawDebugTriangularBasePyramid::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232697"></a>

## FRigUnit_DrawDebugSquareBasePyramid::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 523 · prototype

```
FRigUnit_DrawDebugSquareBasePyramid::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232698"></a>

## FRigUnit_DrawDebugCone::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 561 · prototype

```
FRigUnit_DrawDebugCone::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232699"></a>

## FRigUnit_DrawDebugConeLookAt::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 603 · prototype

```
FRigUnit_DrawDebugConeLookAt::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232700"></a>

## FRigUnit_DrawDebugArc::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 645 · prototype

```
FRigUnit_DrawDebugArc::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232701"></a>

## FRigUnit_DrawDebugCircle::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 687 · prototype

```
FRigUnit_DrawDebugCircle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232702"></a>

## FRigUnit_DrawDebugCircleTick::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 725 · prototype

```
FRigUnit_DrawDebugCircleTick::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232703"></a>

## FRigUnit_DrawDebugCircleTicks::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 771 · prototype

```
FRigUnit_DrawDebugCircleTicks::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232704"></a>

## FRigUnit_DrawDebugCircleOutline::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 818 · prototype

```
FRigUnit_DrawDebugCircleOutline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232705"></a>

## FRigUnit_DrawDebugTriangle::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 860 · prototype

```
FRigUnit_DrawDebugTriangle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232706"></a>

## FRigUnit_DrawDebugSquare::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 894 · prototype

```
FRigUnit_DrawDebugSquare::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232707"></a>

## FRigUnit_DrawDebugCross::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 928 · prototype

```
FRigUnit_DrawDebugCross::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232708"></a>

## FRigUnit_DrawDebugDiamond::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 962 · prototype

```
FRigUnit_DrawDebugDiamond::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232709"></a>

## FRigUnit_DrawDebugPentagon::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 996 · prototype

```
FRigUnit_DrawDebugPentagon::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232710"></a>

## FRigUnit_DrawDebugHexagon::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1030 · prototype

```
FRigUnit_DrawDebugHexagon::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232711"></a>

## FRigUnit_DrawDebugHeptagon::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1064 · prototype

```
FRigUnit_DrawDebugHeptagon::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232712"></a>

## FRigUnit_DrawDebugOctagon::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1098 · prototype

```
FRigUnit_DrawDebugOctagon::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232713"></a>

## FRigUnit_DrawDebugNonagon::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1132 · prototype

```
FRigUnit_DrawDebugNonagon::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232714"></a>

## FRigUnit_DrawDebugDecagon::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1166 · prototype

```
FRigUnit_DrawDebugDecagon::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232715"></a>

## FRigUnit_DrawDebugRegularPolygon::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1200 · prototype

```
FRigUnit_DrawDebugRegularPolygon::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232716"></a>

## FRigUnit_DrawDebugCheckMark::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1238 · prototype

```
FRigUnit_DrawDebugCheckMark::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232717"></a>

## FRigUnit_DrawDebugCheckBox::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1272 · prototype

```
FRigUnit_DrawDebugCheckBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232718"></a>

## FRigUnit_DrawDebugCrossBox::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1314 · prototype

```
FRigUnit_DrawDebugCrossBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232719"></a>

## FRigUnit_DrawDebugRadioButton::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1356 · prototype

```
FRigUnit_DrawDebugRadioButton::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232720"></a>

## FRigUnit_DrawDebugLocator::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1402 · prototype

```
FRigUnit_DrawDebugLocator::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232721"></a>

## FRigUnit_DrawDebugCrossLocator::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1436 · prototype

```
FRigUnit_DrawDebugCrossLocator::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232722"></a>

## FRigUnit_DrawDebugBox::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1470 · prototype

```
FRigUnit_DrawDebugBox::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232723"></a>

## FRigUnit_DrawDebugSphere::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1504 · prototype

```
FRigUnit_DrawDebugSphere::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232724"></a>

## FRigUnit_DrawDebugSimpleSphere::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1542 · prototype

```
FRigUnit_DrawDebugSimpleSphere::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232725"></a>

## FRigUnit_DrawDebugCapsule::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1580 · prototype

```
FRigUnit_DrawDebugCapsule::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232726"></a>

## FRigUnit_DrawDebugCapsuleLine::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1622 · prototype

```
FRigUnit_DrawDebugCapsuleLine::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232727"></a>

## FRigUnit_DrawDebugFrustum::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1660 · prototype

```
FRigUnit_DrawDebugFrustum::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232728"></a>

## FRigUnit_DrawDebugArrowHead::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1686 · prototype

```
FRigUnit_DrawDebugArrowHead::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232729"></a>

## FRigUnit_DrawDebugArrow::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1724 · prototype

```
FRigUnit_DrawDebugArrow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232730"></a>

## FRigUnit_DrawDebugOrientedArrow::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1758 · prototype

```
FRigUnit_DrawDebugOrientedArrow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232731"></a>

## FRigUnit_DrawDebugGroundTargetArrow::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1796 · prototype

```
FRigUnit_DrawDebugGroundTargetArrow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232732"></a>

## FRigUnit_DrawDebugFlatArrow::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1838 · prototype

```
FRigUnit_DrawDebugFlatArrow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232733"></a>

## FRigUnit_DrawDebugCircleArrow::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1876 · prototype

```
FRigUnit_DrawDebugCircleArrow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232734"></a>

## FRigUnit_DrawDebugArcArrow::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1922 · prototype

```
FRigUnit_DrawDebugArcArrow::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232735"></a>

## FRigUnit_DrawDebugCatmullRomSplineStart::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 1968 · prototype

```
FRigUnit_DrawDebugCatmullRomSplineStart::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232736"></a>

## FRigUnit_DrawDebugCatmullRomSplineEnd::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2010 · prototype

```
FRigUnit_DrawDebugCatmullRomSplineEnd::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232737"></a>

## FRigUnit_DrawDebugCatmullRomSplineSection::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2052 · prototype

```
FRigUnit_DrawDebugCatmullRomSplineSection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232738"></a>

## FRigUnit_DrawDebugCatmullRomSpline::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2098 · prototype

```
FRigUnit_DrawDebugCatmullRomSpline::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232739"></a>

## FRigUnit_DrawDebugAngle::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2133 · prototype

```
FRigUnit_DrawDebugAngle::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232740"></a>

## FRigUnit_DrawDebugAngleBetween::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2179 · prototype

```
FRigUnit_DrawDebugAngleBetween::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232741"></a>

## FRigUnit_DrawDebugLocation::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2221 · prototype

```
FRigUnit_DrawDebugLocation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232742"></a>

## FRigUnit_DrawDebugLocations::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2255 · prototype

```
FRigUnit_DrawDebugLocations::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232743"></a>

## FRigUnit_DrawDebugRotation::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2290 · prototype

```
FRigUnit_DrawDebugRotation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232744"></a>

## FRigUnit_DrawDebugDirection::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2324 · prototype

```
FRigUnit_DrawDebugDirection::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232745"></a>

## FRigUnit_DrawDebugVelocity::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2362 · prototype

```
FRigUnit_DrawDebugVelocity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232746"></a>

## FRigUnit_DrawDebugVelocities::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2396 · prototype

```
FRigUnit_DrawDebugVelocities::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232747"></a>

## FRigUnit_DrawDebugTransform::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2431 · prototype

```
FRigUnit_DrawDebugTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232748"></a>

## FRigUnit_DrawDebugEvent::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2461 · prototype

```
FRigUnit_DrawDebugEvent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232749"></a>

## FRigUnit_DrawDebugChair::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2499 · prototype

```
FRigUnit_DrawDebugChair::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232750"></a>

## FRigUnit_DrawDebugDoor::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2533 · prototype

```
FRigUnit_DrawDebugDoor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232751"></a>

## FRigUnit_DrawDebugCamera::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2567 · prototype

```
FRigUnit_DrawDebugCamera::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232752"></a>

## FRigUnit_DrawDebugBackpack::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2605 · prototype

```
FRigUnit_DrawDebugBackpack::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232753"></a>

## FRigUnit_DrawDebugBriefcase::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2640 · prototype

```
FRigUnit_DrawDebugBriefcase::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232754"></a>

## FRigUnit_DrawDebugTrajectory::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2674 · prototype

```
FRigUnit_DrawDebugTrajectory::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232755"></a>

## FRigUnit_DrawDebugTransformTrajectory::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2728 · prototype

```
FRigUnit_DrawDebugTransformTrajectory::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232756"></a>

## FRigUnit_DrawDebugMoverOrientation::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2762 · prototype

```
FRigUnit_DrawDebugMoverOrientation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232757"></a>

## FRigVMFunction_DrawDebugGetDefaultBoneColor::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2800 · prototype

```
FRigVMFunction_DrawDebugGetDefaultBoneColor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232758"></a>

## FRigVMFunction_DrawDebugGetDefaultBoneRadius::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2814 · prototype

```
FRigVMFunction_DrawDebugGetDefaultBoneRadius::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232759"></a>

## FRigUnit_DrawDebugBone::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2828 · prototype

```
FRigUnit_DrawDebugBone::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232760"></a>

## FRigUnit_DrawDebugBoneLink::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2870 · prototype

```
FRigUnit_DrawDebugBoneLink::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232761"></a>

## FRigUnit_DrawDebugSkeletonFromSkinnedMeshComponent::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2908 · prototype

```
FRigUnit_DrawDebugSkeletonFromSkinnedMeshComponent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232762"></a>

## FRigUnit_DrawDebugPose::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2938 · prototype

```
FRigUnit_DrawDebugPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232763"></a>

## FRigVMFunction_DrawDebugStringSegmentNum::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2977 · prototype

```
FRigVMFunction_DrawDebugStringSegmentNum::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232764"></a>

## FRigVMFunction_DrawDebugNameSegmentNum::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 2999 · prototype

```
FRigVMFunction_DrawDebugNameSegmentNum::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232765"></a>

## FRigVMFunction_DrawDebugStringDimensions::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3021 · prototype

```
FRigVMFunction_DrawDebugStringDimensions::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232766"></a>

## FRigVMFunction_DrawDebugNameDimensions::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3043 · prototype

```
FRigVMFunction_DrawDebugNameDimensions::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232767"></a>

## FRigVMFunction_DrawDebugStringCenteringOffset::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3065 · prototype

```
FRigVMFunction_DrawDebugStringCenteringOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232768"></a>

## FRigVMFunction_DrawDebugNameCenteringOffset::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3087 · prototype

```
FRigVMFunction_DrawDebugNameCenteringOffset::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232769"></a>

## FRigUnit_DrawDebugString::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3109 · prototype

```
FRigUnit_DrawDebugString::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232770"></a>

## FRigUnit_DrawDebugName::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3147 · prototype

```
FRigUnit_DrawDebugName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232771"></a>

## FRigUnit_DrawDebugNames::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3185 · prototype

```
FRigUnit_DrawDebugNames::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232772"></a>

## FRigUnit_DrawDebugVisualLoggerDrawString::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3227 · prototype

```
FRigUnit_DrawDebugVisualLoggerDrawString::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232773"></a>

## FRigUnit_DrawDebugVisualLoggerDrawName::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3253 · prototype

```
FRigUnit_DrawDebugVisualLoggerDrawName::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232774"></a>

## FRigUnit_DrawDebugGraph::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3279 · prototype

```
FRigUnit_DrawDebugGraph::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232775"></a>

## FRigUnit_DrawDebugGraphAxesLabels::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3353 · prototype

```
FRigUnit_DrawDebugGraphAxesLabels::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232776"></a>

## FRigUnit_DrawDebugGraphAxes::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3395 · prototype

```
FRigUnit_DrawDebugGraphAxes::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232777"></a>

## FRigUnit_DrawDebugGraphLine::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3441 · prototype

```
FRigUnit_DrawDebugGraphLine::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232778"></a>

## FRigUnit_DrawDebugGraphLegend::RIGVM_METHOD

Plugins/Experimental/DrawDebugLibrary/Source/DrawDebugLibrary/Public/RigUnit_DrawDebugLibrary.h, строка 3504 · prototype

```
FRigUnit_DrawDebugGraphLegend::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-232779"></a>

## UE::DynamicMaterialMediaStreamBridge::Private::GetDefaultTexture

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 22 · function

```
UTexture2D * UE::DynamicMaterialMediaStreamBridge::Private::GetDefaultTexture()
```

AST · строки 22–25

```
24 Возвращает LoadObject<UTexture2D>(GetTransientPackage(), DefaultTexturePath)
```

<a id="sym-232780"></a>

## UDMMaterialValueMediaStream::UDMMaterialValueMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 28 · function

```
UDMMaterialValueMediaStream::UDMMaterialValueMediaStream()
```

AST · строки 28–35

```
30 Записывает в MediaStream значение CreateDefaultSubobject<UMediaStream>("MediaStream")
32 Ветка препроцессора — #if WITH_EDITOR
33   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialValueMediaStream, MediaStream))
```

<a id="sym-232781"></a>

## UDMMaterialValueMediaStream::~UDMMaterialValueMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 37 · function

```
UDMMaterialValueMediaStream::~UDMMaterialValueMediaStream()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-232782"></a>

## UDMMaterialValueMediaStream::GetMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 41 · function

```
UMediaStream * UDMMaterialValueMediaStream::GetMediaStream() const
```

AST · строки 41–44

```
43 Возвращает MediaStream
```

<a id="sym-232783"></a>

## UDMMaterialValueMediaStream::JsonSerialize

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 47 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueMediaStream::JsonSerialize() const
```

AST · строки 47–71

```
49 Если (!MediaStream)
51   Возвращает nullptr
54 Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> Data;
56 Объявляет — const FMediaStreamSource& Source = MediaStream->GetSource();
58 Вызывает Data.Add(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(FMediaStreamSource, Scheme)), FDMJsonUtils::Serialize(Source.Scheme))
59 Вызывает Data.Add(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(FMediaStreamSource, Path)), FDMJsonUtils::Serialize(Source.Path))
61 Если (TScriptInterface<IMediaStreamPlayer> Player = MediaStream->GetPlayer())
63   Объявляет — const FMediaStreamPlayerConfig& PlayerConfig = Player->GetPlayerConfig();
64   Вызывает Data.Add(FJsonObject::FStringType(TEXT("PlayerConfig")), FDMJsonUtils::Serialize<FMediaStreamPlayerConfig>(PlayerConfig))
66   Объявляет — const FMediaStreamTextureConfig& TextureConfig = Player->GetTextureConfig();
67   Вызывает Data.Add(FJsonObject::FStringType(TEXT("TextureConfig")), FDMJsonUtils::Serialize<FMediaStreamTextureConfig>(TextureConfig))
70 Возвращает FDMJsonUtils::Serialize(Data)
```

<a id="sym-232784"></a>

## UDMMaterialValueMediaStream::JsonDeserialize

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 73 · function

```
bool UDMMaterialValueMediaStream::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 73–132

```
75 Если (!MediaStream)
77   Возвращает false
80 Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> Data;
82 Если (!FDMJsonUtils::Deserialize(InJsonValue, Data))
84   Возвращает false
87 Объявляет — bool bSuccess = true;
89 Объявляет — FMediaStreamSource Source;
91 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(FMediaStreamSource, Scheme))))
93   Вызывает FDMJsonUtils::Deserialize(*JsonValue, Source.Scheme)
95 Иначе
97   Записывает в bSuccess значение false
100 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(FMediaStreamSource, Path))))
102   Вызывает FDMJsonUtils::Deserialize(*JsonValue, Source.Path)
104 Иначе
106   Записывает в bSuccess значение false
109 Если (bSuccess)
111   Вызывает MediaStream->SetSource(Source)
114 Если (TScriptInterface<IMediaStreamPlayer> Player = MediaStream->GetPlayer())
116   Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(TEXT("PlayerConfig"))))
118     Объявляет — FMediaStreamPlayerConfig PlayerConfig;
119     Вызывает FDMJsonUtils::Deserialize<FMediaStreamPlayerConfig>(*JsonValue, PlayerConfig)
120     Вызывает Player->SetPlayerConfig(PlayerConfig)
123   Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(TEXT("TextureConfig"))))
125     Объявляет — FMediaStreamTextureConfig TextureConfig;
126     Вызывает FDMJsonUtils::Deserialize<FMediaStreamTextureConfig>(*JsonValue, TextureConfig)
127     Вызывает Player->SetTextureConfig(TextureConfig)
131 Возвращает bSuccess
```

<a id="sym-232785"></a>

## UDMMaterialValueMediaStream::ResetDefaultValue

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 134 · function

```
void UDMMaterialValueMediaStream::ResetDefaultValue()
```

AST · строки 134–137

```
136 Записывает в DefaultValue значение UE::DynamicMaterialMediaStreamBridge::Private::GetDefaultTexture()
```

<a id="sym-232786"></a>

## UDMMaterialValueMediaStream::ToDynamic

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 139 · function

```
UDMMaterialValueDynamic * UDMMaterialValueMediaStream::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 139–166

```
141 Объявляет — UDMMaterialValueMediaStreamDynamic* ValueDynamic = UDMMaterialValueDynamic::CreateValueDynamic<UDMMaterialValueMediaStreamDynamic>(InMaterialModelDynamic, this);
144 Вызывает SetFlags(RF_Public)
146 Если (MediaStream)
149   Вызывает MediaStream->SetFlags(RF_Public)
151   Если (UMediaStream* MediaStreamDynamic = ValueDynamic->GetMediaStream())
153     Объявляет — const FMediaStreamSource& Source = MediaStream->GetSource();
156     Если (Source.Object)
158       Вызывает Source.Object->SetFlags(RF_Public)
161     Вызывает MediaStreamDynamic->SetSource(Source)
165 Возвращает ValueDynamic
```

<a id="sym-232787"></a>

## UDMMaterialValueMediaStream::GetComponentPathComponent

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 170 · function

```
FString UDMMaterialValueMediaStream::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "MediaStream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает TEXT("MediaStream")
```

<a id="sym-232788"></a>

## UDMMaterialValueMediaStream::GetComponentDescription

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 175 · function

```
FText UDMMaterialValueMediaStream::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "MediaStream", "Video". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает LOCTEXT("MediaStream", "Video")
```

<a id="sym-232789"></a>

## UDMMaterialValueMediaStream::PostEditorDuplicate

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 180 · function

```
void UDMMaterialValueMediaStream::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 180–199

```
182 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
184 Если (IsValid(MediaStream))
186   Вызывает MediaStream->EnsurePlayer()
189 Вызывает UpdatePlayer()
191 Если (MediaStream)
193   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
195     Вызывает MediaStreamPlayer->ApplyTextureConfig()
196     Вызывает MediaStreamPlayer->ApplyPlayerConfig()
```

<a id="sym-232790"></a>

## UDMMaterialValueMediaStream::GetComponentIcon

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 201 · function

```
FSlateIcon UDMMaterialValueMediaStream::GetComponentIcon() const
```

Возвращает результат FSlateIconFinder::FindIcon с аргументами "ClassIcon.MediaPlayer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает FSlateIconFinder::FindIcon("ClassIcon.MediaPlayer")
```

<a id="sym-232791"></a>

## UDMMaterialValueMediaStream::PostEditChangeProperty

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 206 · function

```
void UDMMaterialValueMediaStream::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 206–216

```
208 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
210 Если (InPropertyChangedEvent.GetMemberPropertyName() == UMediaStream::GetSourcePropertyName())
212   Вызывает Update(this, EDMUpdateType::Structure | EDMUpdateType::RefreshDetailView)
215 Вызывает UpdatePlayer()
```

<a id="sym-232792"></a>

## UDMMaterialValueMediaStream::PostEditChangeChainProperty

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 218 · function

```
void UDMMaterialValueMediaStream::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeChainProperty с аргументами InPropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает Super::PostEditChangeChainProperty(InPropertyChangedEvent)
```

<a id="sym-232793"></a>

## UDMMaterialValueMediaStream::PostLoad

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 223 · function

```
void UDMMaterialValueMediaStream::PostLoad()
```

AST · строки 223–228

```
225 Вызывает Super::PostLoad()
227 Вызывает UpdatePlayer()
```

<a id="sym-232794"></a>

## UDMMaterialValueMediaStream::UpdateTextureFromMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 230 · function

```
void UDMMaterialValueMediaStream::UpdateTextureFromMediaStream()
```

AST · строки 230–249

```
232 Объявляет — UTexture* MediaTexture = nullptr;
234 Если (IsValid(MediaStream))
236   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
238     Записывает в MediaTexture значение MediaStreamPlayer->GetMediaTexture()
242 Если ((!MediaTexture && IsDefaultValue()) || (MediaTexture == GetValue()))
244   Завершает вызов без значения
247 Вызывает Update(this, EDMUpdateType::RefreshDetailView)
248 Вызывает SetValue(MediaTexture)
```

<a id="sym-232795"></a>

## UDMMaterialValueMediaStream::SubscribeToEvents

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 251 · function

```
void UDMMaterialValueMediaStream::SubscribeToEvents()
```

AST · строки 251–263

```
253 Если (IsValid(MediaStream))
255   Вызывает MediaStream->GetOnSourceChanged().AddDynamic(this, &UDMMaterialValueMediaStream::OnSourceChanged)
256   Вызывает MediaStream->GetOnPlayerChanged().AddDynamic(this, &UDMMaterialValueMediaStream::OnPlayerChanged)
257   Записывает в SubscribedStreamWeak значение MediaStream
259 Иначе
261   Вызывает SubscribedStreamWeak.Reset()
```

<a id="sym-232796"></a>

## UDMMaterialValueMediaStream::UnsubscribeFromEvents

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 265 · function

```
void UDMMaterialValueMediaStream::UnsubscribeFromEvents()
```

AST · строки 265–278

```
267 Если (UMediaStream* SubscribedStream = SubscribedStreamWeak.Get())
269   Вызывает SubscribedStream->GetOnSourceChanged().RemoveAll(this)
270   Вызывает SubscribedStream->GetOnPlayerChanged().RemoveAll(this)
273 Если (IsValid(MediaStream))
275   Вызывает MediaStream->GetOnSourceChanged().RemoveAll(this)
276   Вызывает MediaStream->GetOnPlayerChanged().RemoveAll(this)
```

<a id="sym-232797"></a>

## UDMMaterialValueMediaStream::OnSourceChanged

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 280 · function

```
void UDMMaterialValueMediaStream::OnSourceChanged(UMediaStream * InMediaStream)
```

Передаёт управление UpdatePlayer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает UpdatePlayer()
```

<a id="sym-232798"></a>

## UDMMaterialValueMediaStream::OnPlayerChanged

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 285 · function

```
void UDMMaterialValueMediaStream::OnPlayerChanged(UMediaStream * InMediaStream)
```

AST · строки 285–289

```
287 Вызывает UpdatePlayer()
288 Вызывает Update(this, EDMUpdateType::Value)
```

<a id="sym-232799"></a>

## UDMMaterialValueMediaStream::UpdatePlayer

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 291 · function

```
void UDMMaterialValueMediaStream::UpdatePlayer()
```

AST · строки 291–296

```
293 Вызывает UnsubscribeFromEvents()
294 Вызывает SubscribeToEvents()
295 Вызывает UpdateTextureFromMediaStream()
```

<a id="sym-232800"></a>

## UDMMaterialValueMediaStream::CopyParametersFrom_Implementation

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 298 · function

```
void UDMMaterialValueMediaStream::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 298–333

```
300 Объявляет — UDMMaterialValueMediaStream* Other = Cast<UDMMaterialValueMediaStream>(InOther);
302 Объявляет — UMediaStream* OtherMediaStream = Other->GetMediaStream();
304 Если (!MediaStream || !OtherMediaStream)
306   Завершает вызов без значения
309 Объявляет — IMediaStreamPlayer* OtherPlayer = OtherMediaStream->GetPlayer().GetInterface();
311 Если (OtherPlayer && !OtherPlayer->IsReadOnly())
313   Если (IMediaStreamPlayer* Player = MediaStream->GetPlayer().GetInterface())
315     Если (OtherPlayer->GetTextureConfig() != Player->GetTextureConfig())
317       Вызывает OtherPlayer->SetTextureConfig(Player->GetTextureConfig())
320     Если (OtherPlayer->GetPlayerConfig() != Player->GetPlayerConfig())
322       Вызывает OtherPlayer->SetPlayerConfig(Player->GetPlayerConfig())
327 Если (OtherMediaStream->GetSource() != MediaStream->GetSource())
329   Вызывает OtherMediaStream->SetSource(MediaStream->GetSource())
332 Вызывает UpdatePlayer()
```

<a id="sym-232801"></a>

## UDMMaterialValueMediaStream::OnComponentAdded

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 335 · function

```
void UDMMaterialValueMediaStream::OnComponentAdded()
```

AST · строки 335–340

```
337 Вызывает Super::OnComponentAdded()
339 Вызывает UpdatePlayer()
```

<a id="sym-232802"></a>

## UDMMaterialValueMediaStream::OnComponentRemoved

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStream.cpp, строка 342 · function

```
void UDMMaterialValueMediaStream::OnComponentRemoved()
```

AST · строки 342–349

```
344 Вызывает Super::OnComponentRemoved()
346 Вызывает UnsubscribeFromEvents()
348 Вызывает SetValue(nullptr)
```

<a id="sym-232803"></a>

## UDMMaterialValueMediaStreamDynamic::UDMMaterialValueMediaStreamDynamic

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 15 · function

```
UDMMaterialValueMediaStreamDynamic::UDMMaterialValueMediaStreamDynamic()
```

AST · строки 15–22

```
17 Записывает в MediaStream значение CreateDefaultSubobject<UMediaStream>("MediaStream")
19 Ветка препроцессора — #if WITH_EDITOR
20   Вызывает EditableProperties.Add(GET_MEMBER_NAME_CHECKED(UDMMaterialValueMediaStreamDynamic, MediaStream))
```

<a id="sym-232804"></a>

## UDMMaterialValueMediaStreamDynamic::JsonSerialize

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 25 · function

```
TSharedPtr<FJsonValue> UDMMaterialValueMediaStreamDynamic::JsonSerialize() const
```

AST · строки 25–49

```
27 Если (!MediaStream)
29   Возвращает nullptr
32 Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> Data;
34 Объявляет — const FMediaStreamSource& Source = MediaStream->GetSource();
36 Вызывает Data.Add(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(FMediaStreamSource, Scheme)), FDMJsonUtils::Serialize(Source.Scheme))
37 Вызывает Data.Add(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(FMediaStreamSource, Path)), FDMJsonUtils::Serialize(Source.Path))
39 Если (TScriptInterface<IMediaStreamPlayer> Player = MediaStream->GetPlayer())
41   Объявляет — const FMediaStreamPlayerConfig& PlayerConfig = Player->GetPlayerConfig();
42   Вызывает Data.Add(FJsonObject::FStringType(TEXT("PlayerConfig")), FDMJsonUtils::Serialize<FMediaStreamPlayerConfig>(PlayerConfig))
44   Объявляет — const FMediaStreamTextureConfig& TextureConfig = Player->GetTextureConfig();
45   Вызывает Data.Add(FJsonObject::FStringType(TEXT("TextureConfig")), FDMJsonUtils::Serialize<FMediaStreamTextureConfig>(TextureConfig))
48 Возвращает FDMJsonUtils::Serialize(Data)
```

<a id="sym-232805"></a>

## UDMMaterialValueMediaStreamDynamic::JsonDeserialize

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 51 · function

```
bool UDMMaterialValueMediaStreamDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

AST · строки 51–110

```
53 Если (!MediaStream)
55   Возвращает false
58 Объявляет — TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>> Data;
60 Если (!FDMJsonUtils::Deserialize(InJsonValue, Data))
62   Возвращает false
65 Объявляет — bool bSuccess = true;
67 Объявляет — FMediaStreamSource Source;
69 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(FMediaStreamSource, Scheme))))
71   Вызывает FDMJsonUtils::Deserialize(*JsonValue, Source.Scheme)
73 Иначе
75   Записывает в bSuccess значение false
78 Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(GET_MEMBER_NAME_STRING_CHECKED(FMediaStreamSource, Path))))
80   Вызывает FDMJsonUtils::Deserialize(*JsonValue, Source.Path)
82 Иначе
84   Записывает в bSuccess значение false
87 Если (bSuccess)
89   Вызывает MediaStream->SetSource(Source)
92 Если (TScriptInterface<IMediaStreamPlayer> Player = MediaStream->GetPlayer())
94   Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(TEXT("PlayerConfig"))))
96     Объявляет — FMediaStreamPlayerConfig PlayerConfig;
97     Вызывает FDMJsonUtils::Deserialize<FMediaStreamPlayerConfig>(*JsonValue, PlayerConfig)
98     Вызывает Player->SetPlayerConfig(PlayerConfig)
101   Если (const TSharedPtr<FJsonValue>* JsonValue = Data.Find(FJsonObject::FStringType(TEXT("TextureConfig"))))
103     Объявляет — FMediaStreamTextureConfig TextureConfig;
104     Вызывает FDMJsonUtils::Deserialize<FMediaStreamTextureConfig>(*JsonValue, TextureConfig)
105     Вызывает Player->SetTextureConfig(TextureConfig)
109 Возвращает bSuccess
```

<a id="sym-232806"></a>

## UDMMaterialValueMediaStreamDynamic::GetComponentPathComponent

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 112 · function

```
FString UDMMaterialValueMediaStreamDynamic::GetComponentPathComponent() const
```

Возвращает результат TEXT с аргументами "MediaStream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает TEXT("MediaStream")
```

<a id="sym-232807"></a>

## UDMMaterialValueMediaStreamDynamic::GetComponentDescription

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 117 · function

```
FText UDMMaterialValueMediaStreamDynamic::GetComponentDescription() const
```

Возвращает результат LOCTEXT с аргументами "MediaStream", "Video". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает LOCTEXT("MediaStream", "Video")
```

<a id="sym-232808"></a>

## UDMMaterialValueMediaStreamDynamic::PostEditorDuplicate

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 122 · function

```
void UDMMaterialValueMediaStreamDynamic::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

AST · строки 122–127

```
124 Вызывает Super::PostEditorDuplicate(InMaterialModel, InParent)
126 Вызывает UpdatePlayer()
```

<a id="sym-232809"></a>

## UDMMaterialValueMediaStreamDynamic::GetComponentIcon

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 129 · function

```
FSlateIcon UDMMaterialValueMediaStreamDynamic::GetComponentIcon() const
```

Возвращает результат FSlateIconFinder::FindIcon с аргументами "ClassIcon.MediaPlayer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает FSlateIconFinder::FindIcon("ClassIcon.MediaPlayer")
```

<a id="sym-232810"></a>

## UDMMaterialValueMediaStreamDynamic::PostEditChangeProperty

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 134 · function

```
void UDMMaterialValueMediaStreamDynamic::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 134–139

```
136 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
138 Вызывает UpdatePlayer()
```

<a id="sym-232811"></a>

## UDMMaterialValueMediaStreamDynamic::PostLoad

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 141 · function

```
void UDMMaterialValueMediaStreamDynamic::PostLoad()
```

AST · строки 141–146

```
143 Вызывает Super::PostLoad()
145 Вызывает UpdatePlayer()
```

<a id="sym-232812"></a>

## UDMMaterialValueMediaStreamDynamic::UpdateTextureFromMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 148 · function

```
void UDMMaterialValueMediaStreamDynamic::UpdateTextureFromMediaStream()
```

AST · строки 148–161

```
150 Объявляет — UTexture* MediaTexture = nullptr;
152 Если (IsValid(MediaStream))
154   Если (IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface())
156     Записывает в MediaTexture значение MediaStreamPlayer->GetMediaTexture()
160 Вызывает SetValue(MediaTexture)
```

<a id="sym-232813"></a>

## UDMMaterialValueMediaStreamDynamic::SubscribeToEvents

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 163 · function

```
void UDMMaterialValueMediaStreamDynamic::SubscribeToEvents()
```

AST · строки 163–175

```
165 Если (IsValid(MediaStream))
167   Вызывает MediaStream->GetOnSourceChanged().AddDynamic(this, &UDMMaterialValueMediaStreamDynamic::OnSourceChanged)
168   Вызывает MediaStream->GetOnPlayerChanged().AddDynamic(this, &UDMMaterialValueMediaStreamDynamic::OnPlayerChanged)
169   Записывает в SubscribedStreamWeak значение MediaStream
171 Иначе
173   Вызывает SubscribedStreamWeak.Reset()
```

<a id="sym-232814"></a>

## UDMMaterialValueMediaStreamDynamic::UnsubscribeFromEvents

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 177 · function

```
void UDMMaterialValueMediaStreamDynamic::UnsubscribeFromEvents()
```

AST · строки 177–190

```
179 Если (UMediaStream* SubscribedStream = SubscribedStreamWeak.Get())
181   Вызывает SubscribedStream->GetOnSourceChanged().RemoveAll(this)
182   Вызывает SubscribedStream->GetOnPlayerChanged().RemoveAll(this)
185 Если (IsValid(MediaStream))
187   Вызывает MediaStream->GetOnSourceChanged().RemoveAll(this)
188   Вызывает MediaStream->GetOnPlayerChanged().RemoveAll(this)
```

<a id="sym-232815"></a>

## UDMMaterialValueMediaStreamDynamic::OnSourceChanged

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 192 · function

```
void UDMMaterialValueMediaStreamDynamic::OnSourceChanged(UMediaStream * InMediaStream)
```

AST · строки 192–197

```
194 Вызывает UpdatePlayer()
196 Вызывает Update(this, EDMUpdateType::RefreshDetailView)
```

<a id="sym-232816"></a>

## UDMMaterialValueMediaStreamDynamic::OnPlayerChanged

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 199 · function

```
void UDMMaterialValueMediaStreamDynamic::OnPlayerChanged(UMediaStream * InMediaStream)
```

AST · строки 199–204

```
201 Вызывает UpdatePlayer()
203 Вызывает Update(this, EDMUpdateType::Value)
```

<a id="sym-232817"></a>

## UDMMaterialValueMediaStreamDynamic::UpdatePlayer

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 206 · function

```
void UDMMaterialValueMediaStreamDynamic::UpdatePlayer()
```

AST · строки 206–211

```
208 Вызывает UnsubscribeFromEvents()
209 Вызывает SubscribeToEvents()
210 Вызывает UpdateTextureFromMediaStream()
```

<a id="sym-232818"></a>

## UDMMaterialValueMediaStreamDynamic::OnComponentAdded

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 213 · function

```
void UDMMaterialValueMediaStreamDynamic::OnComponentAdded()
```

AST · строки 213–218

```
215 Вызывает Super::OnComponentAdded()
217 Вызывает UpdatePlayer()
```

<a id="sym-232819"></a>

## UDMMaterialValueMediaStreamDynamic::OnComponentRemoved

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 220 · function

```
void UDMMaterialValueMediaStreamDynamic::OnComponentRemoved()
```

AST · строки 220–227

```
222 Вызывает Super::OnComponentRemoved()
224 Вызывает UnsubscribeFromEvents()
226 Вызывает SetValue(nullptr)
```

<a id="sym-232820"></a>

## UDMMaterialValueMediaStreamDynamic::CopyParametersFrom_Implementation

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DMMaterialValueMediaStreamDynamic.cpp, строка 230 · function

```
void UDMMaterialValueMediaStreamDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

AST · строки 230–263

```
232 Объявляет — UDMMaterialValueMediaStream* Other = Cast<UDMMaterialValueMediaStream>(InOther);
234 Объявляет — UMediaStream* OtherMediaStream = Other->GetMediaStream();
236 Если (!MediaStream || !OtherMediaStream)
238   Завершает вызов без значения
241 Объявляет — IMediaStreamPlayer* OtherPlayer = OtherMediaStream->GetPlayer().GetInterface();
243 Если (OtherPlayer && !OtherPlayer->IsReadOnly())
245   Если (IMediaStreamPlayer* Player = MediaStream->GetPlayer().GetInterface())
247     Если (OtherPlayer->GetTextureConfig() != Player->GetTextureConfig())
249       Вызывает OtherPlayer->SetTextureConfig(Player->GetTextureConfig())
252     Если (OtherPlayer->GetPlayerConfig() != Player->GetPlayerConfig())
254       Вызывает OtherPlayer->SetPlayerConfig(Player->GetPlayerConfig())
259 Если (OtherMediaStream->GetSource() != MediaStream->GetSource())
261   Вызывает OtherMediaStream->SetSource(MediaStream->GetSource())
```

<a id="sym-232821"></a>

## FDynamicMaterialMediaStreamBridgeModule::StartupModule

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DynamicMaterialMediaStreamBridgeModule.cpp, строка 7 · function

```
void FDynamicMaterialMediaStreamBridgeModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-232822"></a>

## FDynamicMaterialMediaStreamBridgeModule::ShutdownModule

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DynamicMaterialMediaStreamBridgeModule.cpp, строка 11 · function

```
void FDynamicMaterialMediaStreamBridgeModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-232823"></a>

## FDynamicMaterialMediaStreamBridgeModule::StartupModule

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DynamicMaterialMediaStreamBridgeModule.h, строка 14 · prototype

```
void FDynamicMaterialMediaStreamBridgeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0233.md#sym-232821)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-232824"></a>

## FDynamicMaterialMediaStreamBridgeModule::ShutdownModule

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Private/DynamicMaterialMediaStreamBridgeModule.h, строка 15 · prototype

```
void FDynamicMaterialMediaStreamBridgeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0233.md#sym-232822)

<a id="sym-232825"></a>

## UDMMaterialValueMediaStream::UDMMaterialValueMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 21 · prototype

```
UDMMaterialValueMediaStream::UDMMaterialValueMediaStream()
```

[Разбор связанной реализации](symbols-0233.md#sym-232780)

<a id="sym-232826"></a>

## UDMMaterialValueMediaStream::GetMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 26 · prototype

```
UMediaStream * UDMMaterialValueMediaStream::GetMediaStream() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232782)

<a id="sym-232827"></a>

## UDMMaterialValueMediaStream::JsonSerialize

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 30 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueMediaStream::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232783)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-232828"></a>

## UDMMaterialValueMediaStream::JsonDeserialize

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 31 · prototype

```
bool UDMMaterialValueMediaStream::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0233.md#sym-232784)

<a id="sym-232829"></a>

## UDMMaterialValueMediaStream::AllowEditValue

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 35 · function

```
bool UDMMaterialValueMediaStream::AllowEditValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-232830"></a>

## UDMMaterialValueMediaStream::ResetDefaultValue

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 36 · prototype

```
void UDMMaterialValueMediaStream::ResetDefaultValue()
```

[Разбор связанной реализации](symbols-0233.md#sym-232785)

<a id="sym-232831"></a>

## UDMMaterialValueMediaStream::ToDynamic

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 37 · prototype

```
UDMMaterialValueDynamic * UDMMaterialValueMediaStream::ToDynamic(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

[Разбор связанной реализации](symbols-0233.md#sym-232786)

<a id="sym-232832"></a>

## UDMMaterialValueMediaStream::GetComponentPathComponent

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 41 · prototype

```
FString UDMMaterialValueMediaStream::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232787)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-232833"></a>

## UDMMaterialValueMediaStream::GetComponentDescription

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 42 · prototype

```
FText UDMMaterialValueMediaStream::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232788)

<a id="sym-232834"></a>

## UDMMaterialValueMediaStream::PostEditorDuplicate

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 43 · prototype

```
void UDMMaterialValueMediaStream::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0233.md#sym-232789)

<a id="sym-232835"></a>

## UDMMaterialValueMediaStream::GetComponentIcon

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 44 · prototype

```
FSlateIcon UDMMaterialValueMediaStream::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232790)

<a id="sym-232836"></a>

## UDMMaterialValueMediaStream::PostEditChangeProperty

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 48 · prototype

```
void UDMMaterialValueMediaStream::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0233.md#sym-232791)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-232837"></a>

## UDMMaterialValueMediaStream::PostEditChangeChainProperty

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 49 · prototype

```
void UDMMaterialValueMediaStream::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0233.md#sym-232792)

<a id="sym-232838"></a>

## UDMMaterialValueMediaStream::PostLoad

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 50 · prototype

```
void UDMMaterialValueMediaStream::PostLoad()
```

[Разбор связанной реализации](symbols-0233.md#sym-232793)

<a id="sym-232839"></a>

## UDMMaterialValueMediaStream::UpdateTextureFromMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 62 · prototype

```
void UDMMaterialValueMediaStream::UpdateTextureFromMediaStream()
```

[Разбор связанной реализации](symbols-0233.md#sym-232794)

<a id="sym-232840"></a>

## UDMMaterialValueMediaStream::SubscribeToEvents

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 64 · prototype

```
void UDMMaterialValueMediaStream::SubscribeToEvents()
```

[Разбор связанной реализации](symbols-0233.md#sym-232795)

<a id="sym-232841"></a>

## UDMMaterialValueMediaStream::UnsubscribeFromEvents

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 66 · prototype

```
void UDMMaterialValueMediaStream::UnsubscribeFromEvents()
```

[Разбор связанной реализации](symbols-0233.md#sym-232796)

<a id="sym-232842"></a>

## UDMMaterialValueMediaStream::OnSourceChanged

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 69 · prototype

```
void UDMMaterialValueMediaStream::OnSourceChanged(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0233.md#sym-232797)

<a id="sym-232843"></a>

## UDMMaterialValueMediaStream::OnPlayerChanged

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 72 · prototype

```
void UDMMaterialValueMediaStream::OnPlayerChanged(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0233.md#sym-232798)

<a id="sym-232844"></a>

## UDMMaterialValueMediaStream::UpdatePlayer

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 74 · prototype

```
void UDMMaterialValueMediaStream::UpdatePlayer()
```

[Разбор связанной реализации](symbols-0233.md#sym-232799)

<a id="sym-232845"></a>

## UDMMaterialValueMediaStream::CopyParametersFrom_Implementation

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 77 · prototype

```
void UDMMaterialValueMediaStream::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0233.md#sym-232800)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-232846"></a>

## UDMMaterialValueMediaStream::OnComponentAdded

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 81 · prototype

```
void UDMMaterialValueMediaStream::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0233.md#sym-232801)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-232847"></a>

## UDMMaterialValueMediaStream::OnComponentRemoved

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStream.h, строка 82 · prototype

```
void UDMMaterialValueMediaStream::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0233.md#sym-232802)

<a id="sym-232848"></a>

## UDMMaterialValueMediaStreamDynamic::UDMMaterialValueMediaStreamDynamic

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 25 · prototype

```
UDMMaterialValueMediaStreamDynamic::UDMMaterialValueMediaStreamDynamic()
```

[Разбор связанной реализации](symbols-0233.md#sym-232803)

<a id="sym-232849"></a>

## UDMMaterialValueMediaStreamDynamic::GetMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 28 · function

```
UMediaStream * UDMMaterialValueMediaStreamDynamic::GetMediaStream() const
```

AST · строки 28–28

```
28 Возвращает MediaStream
```

<a id="sym-232850"></a>

## UDMMaterialValueMediaStreamDynamic::JsonSerialize

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 32 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialValueMediaStreamDynamic::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232804)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-232851"></a>

## UDMMaterialValueMediaStreamDynamic::JsonDeserialize

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 33 · prototype

```
bool UDMMaterialValueMediaStreamDynamic::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0233.md#sym-232805)

<a id="sym-232852"></a>

## UDMMaterialValueMediaStreamDynamic::GetComponentPathComponent

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 37 · prototype

```
FString UDMMaterialValueMediaStreamDynamic::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232806)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-232853"></a>

## UDMMaterialValueMediaStreamDynamic::GetComponentDescription

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 38 · prototype

```
FText UDMMaterialValueMediaStreamDynamic::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232807)

<a id="sym-232854"></a>

## UDMMaterialValueMediaStreamDynamic::PostEditorDuplicate

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 39 · prototype

```
void UDMMaterialValueMediaStreamDynamic::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0233.md#sym-232808)

<a id="sym-232855"></a>

## UDMMaterialValueMediaStreamDynamic::GetComponentIcon

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 40 · prototype

```
FSlateIcon UDMMaterialValueMediaStreamDynamic::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232809)

<a id="sym-232856"></a>

## UDMMaterialValueMediaStreamDynamic::PostEditChangeProperty

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 44 · prototype

```
void UDMMaterialValueMediaStreamDynamic::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0233.md#sym-232810)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-232857"></a>

## UDMMaterialValueMediaStreamDynamic::PostLoad

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 45 · prototype

```
void UDMMaterialValueMediaStreamDynamic::PostLoad()
```

[Разбор связанной реализации](symbols-0233.md#sym-232811)

<a id="sym-232858"></a>

## UDMMaterialValueMediaStreamDynamic::UpdateTextureFromMediaStream

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 57 · prototype

```
void UDMMaterialValueMediaStreamDynamic::UpdateTextureFromMediaStream()
```

[Разбор связанной реализации](symbols-0233.md#sym-232812)

<a id="sym-232859"></a>

## UDMMaterialValueMediaStreamDynamic::SubscribeToEvents

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 59 · prototype

```
void UDMMaterialValueMediaStreamDynamic::SubscribeToEvents()
```

[Разбор связанной реализации](symbols-0233.md#sym-232813)

<a id="sym-232860"></a>

## UDMMaterialValueMediaStreamDynamic::UnsubscribeFromEvents

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 61 · prototype

```
void UDMMaterialValueMediaStreamDynamic::UnsubscribeFromEvents()
```

[Разбор связанной реализации](symbols-0233.md#sym-232814)

<a id="sym-232861"></a>

## UDMMaterialValueMediaStreamDynamic::OnSourceChanged

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 64 · prototype

```
void UDMMaterialValueMediaStreamDynamic::OnSourceChanged(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0233.md#sym-232815)

<a id="sym-232862"></a>

## UDMMaterialValueMediaStreamDynamic::OnPlayerChanged

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 67 · prototype

```
void UDMMaterialValueMediaStreamDynamic::OnPlayerChanged(UMediaStream * InMediaStream)
```

[Разбор связанной реализации](symbols-0233.md#sym-232816)

<a id="sym-232863"></a>

## UDMMaterialValueMediaStreamDynamic::UpdatePlayer

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 69 · prototype

```
void UDMMaterialValueMediaStreamDynamic::UpdatePlayer()
```

[Разбор связанной реализации](symbols-0233.md#sym-232817)

<a id="sym-232864"></a>

## UDMMaterialValueMediaStreamDynamic::OnComponentAdded

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 72 · prototype

```
void UDMMaterialValueMediaStreamDynamic::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0233.md#sym-232818)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-232865"></a>

## UDMMaterialValueMediaStreamDynamic::OnComponentRemoved

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 73 · prototype

```
void UDMMaterialValueMediaStreamDynamic::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0233.md#sym-232819)

<a id="sym-232866"></a>

## UDMMaterialValueMediaStreamDynamic::CopyParametersFrom_Implementation

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridge/Public/DMMaterialValueMediaStreamDynamic.h, строка 78 · prototype

```
void UDMMaterialValueMediaStreamDynamic::CopyParametersFrom_Implementation(UObject * InOther)
```

[Разбор связанной реализации](symbols-0233.md#sym-232820)

Комментарий исходника

```
~ Begin IDMParameterContainer
```

<a id="sym-232867"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::Get

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.cpp, строка 19 · function

```
const TSharedRef<FDMMaterialValueMediaStreamPropertyRowGenerator> & FDMMaterialValueMediaStreamPropertyRowGenerator::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static TSharedRef<FDMMaterialValueMediaStreamPropertyRowGenerator> Generator = MakeShared<FDMMaterialValueMediaStreamPropertyRowGenerator>();
22 Возвращает Generator
```

<a id="sym-232868"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddComponentProperties

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.cpp, строка 25 · function

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 25–71

```
27 Если (!IsValid(InParams.Object))
29   Завершает вызов без значения
32 Если (InParams.ProcessedObjects.Contains(InParams.Object))
34   Завершает вызов без значения
37 Объявляет — UDMMaterialValueMediaStream* MediaStreamValue = Cast<UDMMaterialValueMediaStream>(InParams.Object);
39 Если (!MediaStreamValue)
41   Завершает вызов без значения
44 Вызывает InParams.ProcessedObjects.Add(InParams.Object)
46 Объявляет — UMediaStream* MediaStream = MediaStreamValue->GetMediaStream();
48 Если (!MediaStream)
50   Завершает вызов без значения
53 Объявляет — FDMComponentPropertyRowGeneratorParams MediaStreamParams = InParams;
54 Записывает в MediaStreamParams.Object значение MediaStream
56 Объявляет — const bool bHasPlayer = !!MediaStream->GetPlayer().GetInterface();
58 Если (bHasPlayer)
60   Вызывает AddControlCategory(MediaStreamParams)
63 Вызывает AddSourceCategory(MediaStreamParams)
65 Если (bHasPlayer)
67   Вызывает AddDetailsCategory(MediaStreamParams)
68   Вызывает AddCacheCategory(MediaStreamParams)
69   Вызывает AddPlayerProperty(MediaStreamParams)
```

<a id="sym-232869"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddControlCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.cpp, строка 73 · function

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddControlCategory(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 73–115

```
75 Объявляет — FDMComponentPropertyRowGeneratorParams* Params = &InParams;
76 Объявляет — UMediaStream* PreviewMediaStream = Cast<UMediaStream>(InParams.Object);
78 Если (!PreviewMediaStream)
80   Завершает вызов без значения
83 Объявляет — const FString RelativePath = InParams.Object->GetPathName(InParams.PreviewMaterialModelBase);
84 Объявляет — UMediaStream* OriginalMediaStream = UDMMaterialModelFunctionLibrary::FindSubobject<UMediaStream>(InParams.OriginalMaterialModelBase, RelativePath);
86 Объявляет — TArray<UMediaStream*> MediaStreams = !!OriginalMediaStream ? TArray<UMediaStream*>({OriginalMediaStream, PreviewMediaStream}) : TArray<UMediaStream*>({PreviewMediaStream});
90 Объявляет — const FName CategoryName = "Media Controls";
92 Объявляет — FDMPropertyHandle& TrackHandle = Params->PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(Params->CreatePropertyHandleParams(TEXT("Track"))) );
95 Записывает в TrackHandle.CategoryOverrideName значение CategoryName
96 Записывает в TrackHandle.ValueWidget значение UE::MediaStreamEditor::FMediaStreamWidgets::CreateTrackWidget(MediaStreams)
97 Записывает в TrackHandle.ValueName значение "Track"
99 Объявляет — FDMPropertyHandle& ControlHandle = Params->PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(Params->CreatePropertyHandleParams(TEXT("Controls"))) );
102 Записывает в ControlHandle.CategoryOverrideName значение CategoryName
103 Записывает в ControlHandle.ValueWidget значение UE::MediaStreamEditor::FMediaStreamWidgets::CreateControlsWidget(MediaStreams)
104 Записывает в ControlHandle.ValueName значение "Controls"
106 Объявляет — FDMPropertyHandle& PlayOnOpenHandle = Params->PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(Params->CreatePropertyHandleParams(TEXT("bPlayOnOpen"))) );
109 Записывает в PlayOnOpenHandle.CategoryOverrideName значение CategoryName
111 Объявляет — FDMPropertyHandle& LoopingHandle = Params->PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(Params->CreatePropertyHandleParams(TEXT("bLooping"))) );
114 Записывает в LoopingHandle.CategoryOverrideName значение CategoryName
```

<a id="sym-232870"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddSourceCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.cpp, строка 117 · function

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddSourceCategory(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 117–147

```
119 Объявляет — const FName CategoryName = "Media Source";
121 Объявляет — UMediaStream* MediaStream = Cast<UMediaStream>(InParams.Object);
123 Если (!MediaStream)
125   Завершает вызов без значения
128 Объявляет — IMediaStreamSchemeHandler::FCustomWidgets Widgets = UE::MediaStreamEditor::FMediaStreamWidgets::GenerateSourceSchemeRows(MediaStream);
130 Перебор — for (const IMediaStreamSchemeHandler::FWidgetRow& WidgetRow : Widgets.CustomRows)
132   Если (WidgetRow.Visibility.Get() != EVisibility::Visible)
134     Переходит к следующей итерации — continue;
137   Объявляет — FDMPropertyHandle Handle = IDynamicMaterialEditorModule::Get().GetWidgetLibrary().GetPropertyHandle(InParams.CreatePropertyHandleParams(WidgetRow.SourceProperty->GetFName()));
138   Записывает в Handle.bEnabled значение WidgetRow.Enabled.Get()
139   Записывает в Handle.bKeyframeable значение false
140   Записывает в Handle.NameOverride значение WidgetRow.SourceProperty->GetDisplayNameText()
141   Записывает в Handle.ValueName значение *WidgetRow.Name.ToString()
142   Записывает в Handle.ValueWidget значение WidgetRow.Widget
143   Записывает в Handle.CategoryOverrideName значение CategoryName
145   Вызывает InParams.PropertyRows-> Add(Handle)
```

<a id="sym-232871"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddDetailsCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.cpp, строка 149 · function

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddDetailsCategory(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 149–161

```
151 Объявляет — const FName CategoryName = "Media Details";
153 Объявляет — UMediaStream* MediaStream = Cast<UMediaStream>(InParams.Object);
155 Объявляет — FDMPropertyHandle& DetailsHandle = InParams.PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(TEXT("Details"))) );
158 Записывает в DetailsHandle.CategoryOverrideName значение CategoryName
159 Записывает в DetailsHandle.ValueWidget значение UE::MediaStreamEditor::FMediaStreamWidgets::CreateTextureDetailsWidget(MediaStream)
160 Записывает в DetailsHandle.ValueName значение "Details"
```

<a id="sym-232872"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddTextureCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.cpp, строка 163 · function

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddTextureCategory(FDMComponentPropertyRowGeneratorParams & InParams,bool bInPreview)
```

AST · строки 163–204

```
166 Объявляет — FDMComponentPropertyRowGeneratorParams* Params = &InParams;
167 Объявляет — UMediaStream* MediaStream = nullptr;
168 Объявляет — FDMComponentPropertyRowGeneratorParams OriginalParams = InParams;
170 Если (bInPreview)
172   Записывает в MediaStream значение Cast<UMediaStream>(InParams.Object)
174 Иначе
176   Объявляет — const FString RelativePath = InParams.Object->GetPathName(InParams.PreviewMaterialModelBase);
177   Записывает в MediaStream значение UDMMaterialModelFunctionLibrary::FindSubobject<UMediaStream>(InParams.OriginalMaterialModelBase, RelativePath)
178   Записывает в OriginalParams.Object значение MediaStream
179   Записывает в Params значение &OriginalParams
182 Если (!MediaStream)
184   Завершает вызов без значения
187 Объявляет — const FName CategoryName = bInPreview ? "Preview Media Texture" : "Source Media Texture";
191 Объявляет — FDMPropertyHandle& MediaTextureHandle = Params->PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(Params->CreatePropertyHandleParams(TEXT("MediaTexture"))) );
194 Записывает в MediaTextureHandle.CategoryOverrideName значение CategoryName
195 Записывает в MediaTextureHandle.ValueName значение bInPreview ? "MediaTexturePreview" : "MediaTextureSource"
197 Если (bInPreview)
199   Объявляет — FDMPropertyHandle& TextureConfigHandle = Params->PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(Params->CreatePropertyHandleParams(TEXT("TextureConfig"))) );
202   Записывает в TextureConfigHandle.CategoryOverrideName значение CategoryName
```

<a id="sym-232873"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddCacheCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.cpp, строка 206 · function

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddCacheCategory(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 206–229

```
208 Объявляет — const FName CategoryName = "Media Cache";
210 Объявляет — FDMPropertyHandle& UseLocalCacheHandle = InParams.PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(TEXT("bUseLocalCache"))) );
213 Записывает в UseLocalCacheHandle.CategoryOverrideName значение CategoryName
215 Объявляет — FDMPropertyHandle& CacheAheadHandle = InParams.PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(TEXT("CacheAhead"))) );
218 Записывает в CacheAheadHandle.CategoryOverrideName значение CategoryName
220 Объявляет — FDMPropertyHandle& CacheBehindHandle = InParams.PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(TEXT("CacheBehind"))) );
223 Записывает в CacheBehindHandle.CategoryOverrideName значение CategoryName
225 Объявляет — FDMPropertyHandle& CacheBehindGameHandle = InParams.PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(TEXT("CacheBehindGame"))) );
228 Записывает в CacheBehindGameHandle.CategoryOverrideName значение CategoryName
```

<a id="sym-232874"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddPlayerProperty

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.cpp, строка 231 · function

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddPlayerProperty(FDMComponentPropertyRowGeneratorParams & InParams)
```

AST · строки 231–239

```
233 Объявляет — const FName CategoryName = "Media Player";
235 Объявляет — FDMPropertyHandle& PlayerConfigHandle = InParams.PropertyRows->Add_GetRef( IDMWidgetLibrary::Get().GetPropertyHandle(InParams.CreatePropertyHandleParams(TEXT("PlayerConfig"))) );
238 Записывает в PlayerConfigHandle.CategoryOverrideName значение CategoryName
```

<a id="sym-232875"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::Get

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 12 · prototype

```
const TSharedRef<FDMMaterialValueMediaStreamPropertyRowGenerator> & FDMMaterialValueMediaStreamPropertyRowGenerator::Get()
```

[Разбор связанной реализации](symbols-0233.md#sym-232867)

<a id="sym-232876"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::~FDMMaterialValueMediaStreamPropertyRowGenerator

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 14 · prototype

```
FDMMaterialValueMediaStreamPropertyRowGenerator::~FDMMaterialValueMediaStreamPropertyRowGenerator()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-232877"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddComponentProperties

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 17 · prototype

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddComponentProperties(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0233.md#sym-232868)

Комментарий исходника

```
~ Begin FDMComponentPropertyRowGenerator
```

<a id="sym-232878"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddControlCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 20 · prototype

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddControlCategory(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0233.md#sym-232869)

<a id="sym-232879"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddSourceCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 22 · prototype

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddSourceCategory(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0233.md#sym-232870)

<a id="sym-232880"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddDetailsCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 24 · prototype

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddDetailsCategory(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0233.md#sym-232871)

<a id="sym-232881"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddTextureCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 26 · prototype

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddTextureCategory(FDMComponentPropertyRowGeneratorParams & InParams,bool bInPreview)
```

[Разбор связанной реализации](symbols-0233.md#sym-232872)

<a id="sym-232882"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddCacheCategory

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 28 · prototype

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddCacheCategory(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0233.md#sym-232873)

<a id="sym-232883"></a>

## FDMMaterialValueMediaStreamPropertyRowGenerator::AddPlayerProperty

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMaterialValueMediaStreamPropertyRowGenerator.h, строка 30 · prototype

```
void FDMMaterialValueMediaStreamPropertyRowGenerator::AddPlayerProperty(FDMComponentPropertyRowGeneratorParams & InParams)
```

[Разбор связанной реализации](symbols-0233.md#sym-232874)

<a id="sym-232884"></a>

## FDMMediaStreamStageSourceMenuExtender::Integrate

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.cpp, строка 22 · function

```
void FDMMediaStreamStageSourceMenuExtender::Integrate()
```

AST · строки 22–77

```
24 Если (bIntegrated)
26   Завершает вызов без значения
29 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
31 Если (!ToolMenus)
33   Завершает вызов без значения
36 Если (UToolMenu* AdvancedMenu = ToolMenus->ExtendMenu(TEXT("MaterialDesigner.MaterialStage.ChangeSource")))
38   Объявляет — FToolMenuSection& NewSection = AdvancedMenu->FindOrAddSection(TEXT("ChangeStageSource"), LOCTEXT("ChangeStageSource", "Change Stage Source"));
40   Вызывает NewSection.AddDynamicEntry( TEXT("MediaStream"), FNewToolMenuSectionDelegate::CreateRaw(this, &FDMMediaStreamStageSourceMenuExtender::ExtendMenu_ChangeSource) )
46 Если (UToolMenu* AdvancedMenu = ToolMenus->ExtendMenu(TEXT("MaterialDesigner.MaterialStage")))
48   Объявляет — FToolMenuSection& NewSection = AdvancedMenu->FindOrAddSection(TEXT("ChangeStageSource"), LOCTEXT("ChangeStageSource", "Change Stage Source"));
50   Вызывает NewSection.AddDynamicEntry( TEXT("MediaStream"), FNewToolMenuSectionDelegate::CreateRaw(this, &FDMMediaStreamStageSourceMenuExtender::ExtendMenu_ChangeSource) )
56 Если (UToolMenu* AdvancedMenu = ToolMenus->ExtendMenu(TEXT("MaterialDesigner.MaterialSlot.Layer")))
58   Объявляет — FToolMenuSection& NewSection = AdvancedMenu->FindOrAddSection(TEXT("AddLayer"), LOCTEXT("AddLayer", "Add Layer"));
60   Вызывает NewSection.AddDynamicEntry( TEXT("MediaStream"), FNewToolMenuSectionDelegate::CreateRaw(this, &FDMMediaStreamStageSourceMenuExtender::ExtendMenu_AddLayer) )
66 Если (UToolMenu* AdvancedMenu = ToolMenus->ExtendMenu(TEXT("MaterialDesigner.MaterialSlot.AddLayer")))
68   Объявляет — FToolMenuSection& NewSection = AdvancedMenu->FindOrAddSection(TEXT("AddLayer"), LOCTEXT("AddLayer", "Add Layer"));
70   Вызывает NewSection.AddDynamicEntry( TEXT("MediaStream"), FNewToolMenuSectionDelegate::CreateRaw(this, &FDMMediaStreamStageSourceMenuExtender::ExtendMenu_AddLayer) )
76 Записывает в bIntegrated значение true
```

<a id="sym-232885"></a>

## FDMMediaStreamStageSourceMenuExtender::ExtendMenu_ChangeSource

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.cpp, строка 79 · function

```
void FDMMediaStreamStageSourceMenuExtender::ExtendMenu_ChangeSource(FToolMenuSection & InSection)
```

AST · строки 79–101

```
81 Объявляет — UDMMenuContext* MenuContext = InSection.FindContext<UDMMenuContext>();
83 Если (!ensure(MenuContext))
85   Завершает вызов без значения
88 Объявляет — FToolMenuEntry& NewEntry = InSection.AddMenuEntry("MediaStream", LOCTEXT("ChangeSourceMediaStream", "Media"), LOCTEXT("ChangeSourceMediaStreamTooltip", "Change the source of this stage to a Media Stream."), GetDefault<UDMMaterialValueMediaStream>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FDMMediaStreamStageSourceMenuExtender::ChangeSourceToMediaStreamFromContext, MenuContext ) ) );
100 Записывает в NewEntry.InsertPosition значение FToolMenuInsert(TEXT("Noise"), EToolMenuInsertType::After)
```

<a id="sym-232886"></a>

## FDMMediaStreamStageSourceMenuExtender::ExtendMenu_AddLayer

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.cpp, строка 103 · function

```
void FDMMediaStreamStageSourceMenuExtender::ExtendMenu_AddLayer(FToolMenuSection & InSection)
```

AST · строки 103–125

```
105 Объявляет — UDMMenuContext* MenuContext = InSection.FindContext<UDMMenuContext>();
107 Если (!ensure(MenuContext))
109   Завершает вызов без значения
112 Объявляет — FToolMenuEntry& NewEntry = InSection.AddMenuEntry("MediaStream", LOCTEXT("AddLayerMediaStream", "Media"), LOCTEXT("AddLayerMediaStreamTooltip", "Add a new layer based on a Media Stream."), GetDefault<UDMMaterialValueMediaStream>()->GetComponentIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FDMMediaStreamStageSourceMenuExtender::AddMediaStreamLayerFromContext, MenuContext ) ) );
124 Записывает в NewEntry.InsertPosition значение FToolMenuInsert(TEXT("Noise"), EToolMenuInsertType::Before)
```

<a id="sym-232887"></a>

## FDMMediaStreamStageSourceMenuExtender::ChangeSourceToMediaStreamFromContext

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.cpp, строка 127 · function

```
void FDMMediaStreamStageSourceMenuExtender::ChangeSourceToMediaStreamFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 127–222

```
129 Если (!IsValid(InMenuContext))
131   Завершает вызов без значения
134 Объявляет — UDMMaterialStage* const Stage = InMenuContext->GetStage();
136 Если (!Stage)
138   Завершает вызов без значения
141 Объявляет — UDMMaterialStageSource* const StageSource = Stage->GetSource();
143 Если (!StageSource)
145   Завершает вызов без значения
148 Объявляет — UDMMaterialStageInputExpression* InputExpression = nullptr;
150 Если (StageSource->IsA<UDMMaterialStageBlend>())
152   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputBase", "Set Material Designer Base Source"));
153   Вызывает Stage->Modify()
155   Записывает в InputExpression значение UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
164   Если (UDMMaterialLayerObject* Layer = Stage->GetLayer())
166     Если (UDMMaterialStage* MaskStage = Layer->GetStage(EDMMaterialLayerStage::Mask))
168       Если (UDMMaterialStageThroughputLayerBlend* MaskLayerBlend = Cast<UDMMaterialStageThroughputLayerBlend>(MaskStage->GetSource()))
170         Если (UDMMaterialStageInputExpression* MaskInputExpression = Cast<UDMMaterialStageInputExpression>(MaskLayerBlend->GetInputMask()))
172           Объявляет — UDMMaterialStageExpressionTextureSample* MaskTextureSample = Cast<UDMMaterialStageExpressionTextureSample>(MaskInputExpression->GetMaterialStageExpression());
174           Если (!MaskTextureSample)
176             Вызывает MaskInputExpression->SetMaterialStageExpressionClass(UDMMaterialStageExpressionTextureSample::StaticClass())
177             Записывает в MaskTextureSample значение Cast<UDMMaterialStageExpressionTextureSample>(MaskInputExpression->GetMaterialStageExpression())
180           Если (MaskTextureSample)
182             Вызывает MaskTextureSample->SetUseBaseTexture(true)
189 Иначе
189   Если (StageSource->IsA<UDMMaterialStageThroughputLayerBlend>())
191     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStageInputMask", "Set Material Designer Mask Source"));
192     Вызывает Stage->Modify()
194     Записывает в InputExpression значение UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
203   Иначе
205     Вызывает ensureMsgf(false, TEXT("Invalid stage type (%s)"), *StageSource->GetClass()->GetName())
208 Если (!InputExpression)
210   Завершает вызов без значения
213 Объявляет — UDMMaterialSubStage* SubStage = InputExpression->GetSubStage();
215 Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, /* Texture input */ 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, UDMMaterialValueMediaStream::StaticClass(), FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
```

<a id="sym-232888"></a>

## FDMMediaStreamStageSourceMenuExtender::AddMediaStreamLayerFromContext

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.cpp, строка 224 · function

```
void FDMMediaStreamStageSourceMenuExtender::AddMediaStreamLayerFromContext(UDMMenuContext * InMenuContext)
```

AST · строки 224–331

```
226 Если (!IsValid(InMenuContext))
228   Завершает вызов без значения
231 Объявляет — UDMMaterialSlot* Slot = InMenuContext->GetSlot();
233 Если (!Slot)
235   Завершает вызов без значения
238 Объявляет — EDMMaterialPropertyType PropertyType = EDMMaterialPropertyType::None;
240 Если (UDMMaterialLayerObject* Layer = InMenuContext->GetLayer())
242   Записывает в PropertyType значение Layer->GetMaterialProperty()
244 Иначе
246   Объявляет — const TArray<TObjectPtr<UDMMaterialLayerObject>>& Layers = Slot->GetLayers();
248   Если (Layers.IsEmpty())
250     Завершает вызов без значения
253   Записывает в PropertyType значение Layers.Last()->GetMaterialProperty()
256 Если (GUndo)
258   Вызывает Slot->Modify()
261 Объявляет — UDMMaterialLayerObject* NewLayer = nullptr;
263 Объявляет — const FDMUpdateGuard Guard;
265 Записывает в NewLayer значение Slot->AddDefaultLayer(PropertyType)
267 Если (!ensure(NewLayer))
269   Завершает вызов без значения
272 Объявляет — UDMMaterialStage* Stage = NewLayer->GetStage(EDMMaterialLayerStage::Base);
274 Если (!ensure(Stage))
276   Завершает вызов без значения
279 Объявляет — UDMMaterialStageInputExpression* NewExpression = UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
288 Если (!ensure(NewExpression))
290   Завершает вызов без значения
293 Объявляет — UDMMaterialSubStage* SubStage = NewExpression->GetSubStage();
295 Если (!ensure(SubStage))
297   Завершает вызов без значения
300 Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, UDMMaterialValueMediaStream::StaticClass(), FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
308 Вызывает NewLayer->Update(NewLayer, EDMUpdateType::Structure)
310 Если (UDMMaterialStage* MaskStage = NewLayer->GetStage(EDMMaterialLayerStage::Mask))
312   Если (UDMMaterialStageThroughputLayerBlend* MaskLayerBlend = Cast<UDMMaterialStageThroughputLayerBlend>(MaskStage->GetSource()))
314     Если (UDMMaterialStageInputExpression* MaskInputExpression = Cast<UDMMaterialStageInputExpression>(MaskLayerBlend->GetInputMask()))
316       Объявляет — UDMMaterialStageExpressionTextureSample* MaskTextureSample = Cast<UDMMaterialStageExpressionTextureSample>(MaskInputExpression->GetMaterialStageExpression());
318       Если (!MaskTextureSample)
320         Вызывает MaskInputExpression->SetMaterialStageExpressionClass(UDMMaterialStageExpressionTextureSample::StaticClass())
321         Записывает в MaskTextureSample значение Cast<UDMMaterialStageExpressionTextureSample>(MaskInputExpression->GetMaterialStageExpression())
324       Если (MaskTextureSample)
326         Вызывает MaskTextureSample->SetUseBaseTexture(true)
```

<a id="sym-232889"></a>

## FDMMediaStreamStageSourceMenuExtender::Get

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.cpp, строка 333 · function

```
FDMMediaStreamStageSourceMenuExtender & FDMMediaStreamStageSourceMenuExtender::Get()
```

Границы Ctags · строки 333–337

```
335 Объявляет — static FDMMediaStreamStageSourceMenuExtender MenuExtension;
336 Возвращает MenuExtension
```

<a id="sym-232890"></a>

## FDMMediaStreamStageSourceMenuExtender::Get

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.h, строка 11 · prototype

```
FDMMediaStreamStageSourceMenuExtender & FDMMediaStreamStageSourceMenuExtender::Get()
```

[Разбор связанной реализации](symbols-0233.md#sym-232889)

<a id="sym-232891"></a>

## FDMMediaStreamStageSourceMenuExtender::Integrate

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.h, строка 13 · prototype

```
void FDMMediaStreamStageSourceMenuExtender::Integrate()
```

[Разбор связанной реализации](symbols-0233.md#sym-232884)

<a id="sym-232892"></a>

## FDMMediaStreamStageSourceMenuExtender::ExtendMenu_ChangeSource

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.h, строка 18 · prototype

```
void FDMMediaStreamStageSourceMenuExtender::ExtendMenu_ChangeSource(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0233.md#sym-232885)

<a id="sym-232893"></a>

## FDMMediaStreamStageSourceMenuExtender::ExtendMenu_AddLayer

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.h, строка 20 · prototype

```
void FDMMediaStreamStageSourceMenuExtender::ExtendMenu_AddLayer(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0233.md#sym-232886)

<a id="sym-232894"></a>

## FDMMediaStreamStageSourceMenuExtender::ChangeSourceToMediaStreamFromContext

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.h, строка 22 · prototype

```
void FDMMediaStreamStageSourceMenuExtender::ChangeSourceToMediaStreamFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0233.md#sym-232887)

<a id="sym-232895"></a>

## FDMMediaStreamStageSourceMenuExtender::AddMediaStreamLayerFromContext

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DMMediaStreamStageSourceMenuExtender.h, строка 24 · prototype

```
void FDMMediaStreamStageSourceMenuExtender::AddMediaStreamLayerFromContext(UDMMenuContext * InMenuContext)
```

[Разбор связанной реализации](symbols-0233.md#sym-232888)

<a id="sym-232896"></a>

## FDynamicMaterialMediaStreamBridgeEditorModule::StartupModule

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DynamicMaterialMediaStreamBridgeEditorModule.cpp, строка 11 · function

```
void FDynamicMaterialMediaStreamBridgeEditorModule::StartupModule()
```

AST · строки 11–17

```
13 Объявляет — IDynamicMaterialEditorModule& DMEditorModule = IDynamicMaterialEditorModule::Get();
14 Вызывает DMEditorModule.RegisterComponentPropertyRowGeneratorDelegate<UDMMaterialValueMediaStream, FDMMaterialValueMediaStreamPropertyRowGenerator>()
16 Вызывает FDMMediaStreamStageSourceMenuExtender::Get().Integrate()
```

<a id="sym-232897"></a>

## FDynamicMaterialMediaStreamBridgeEditorModule::StartupModule

Plugins/Experimental/DynamicMaterialMediaStreamBridge/Source/DynamicMaterialMediaStreamBridgeEditor/Private/DynamicMaterialMediaStreamBridgeEditorModule.h, строка 14 · prototype

```
void FDynamicMaterialMediaStreamBridgeEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0233.md#sym-232896)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-232898"></a>

## GetBoneDataAddress

Plugins/Experimental/DynamicWind/Shaders/DynamicWindEval.usf, строка 58 · function

```
uint GetBoneDataAddress(uint BoneDataOffset,uint BoneIndex)
```

AST · строки 58–61

```
60 Возвращает (BoneDataOffset + BoneIndex) * uint(sizeof(FDynamicWindBoneData))
```

<a id="sym-232899"></a>

## RemapValue

Plugins/Experimental/DynamicWind/Shaders/DynamicWindEval.usf, строка 63 · function

```
float RemapValue(float Value,float InLow,float InHigh,float OutLow,float OutHigh)
```

AST · строки 63–66

```
65 Возвращает OutLow + (Value - InLow) * (OutHigh - OutLow) / (InHigh - InLow)
```

<a id="sym-232900"></a>

## QuatAttenuate

Plugins/Experimental/DynamicWind/Shaders/DynamicWindEval.usf, строка 68 · function

```
FQuat QuatAttenuate(FQuat Q1,half Attenuation)
```

AST · строки 68–73

```
70 Объявляет — const FQuat Q0 = QuatIdentity();
71 Объявляет — const half C = dot(Q0, Q1);
72 Возвращает normalize(lerp(Q0, C < 0.0f ? -Q1 : Q1, Attenuation))
```

<a id="sym-232901"></a>

## WindFlow

Plugins/Experimental/DynamicWind/Shaders/DynamicWindEval.usf, строка 75 · function

```
float WindFlow(const float RandomValue,const float Distance=0.0f,const float BlendByGroup=0.0f,const float ChainLength=0.0f,float TrunkBlend=0.0f)
```

AST · строки 75–93

```
78 Объявляет — const float RemappedBranchLength = RemapValue(ChainLength, DYNAMIC_WIND_LONG_BRANCH_MAX, DYNAMIC_WIND_LONG_BRANCH_MIN, DYNAMIC_WIND_LONG_BRANCH_SPEED_MOD, 1.0f);
79 Объявляет — const float SpeedByLengthModulation = max(TrunkBlend, clamp(RemappedBranchLength, DYNAMIC_WIND_LONG_BRANCH_SPEED_MOD, 1.0f));
82 Объявляет — const float BiasedWindSpeed = WindSpeed / 100.0f;
83 Объявляет — const float FlowSpeed = Time * BiasedWindSpeed * SpeedByLengthModulation * DYNAMIC_WIND_SPEED_MOD;
84 Объявляет — const float2 UV = float2(RandomValue, frac(Distance * RandomValue)) - float2(frac(FlowSpeed), 0.0f);
86 Объявляет — const float4 Sample = WindTexture.SampleLevel(WindSampler, UV, 0);
89 Объявляет — float FinalIntensity = Sample.x + lerp(0.0f, Sample.w * 0.5f, BlendByGroup);
90 Записывает в FinalIntensity значение (DYNAMIC_WIND_BEND_OFFSET + FinalIntensity) * DYNAMIC_WIND_AMPLITUDE_MOD * WindSpeed / 100.0f
92 Возвращает FinalIntensity
```

<a id="sym-232902"></a>

## WindWave

Plugins/Experimental/DynamicWind/Shaders/DynamicWindEval.usf, строка 95 · function

```
float WindWave(float T)
```

AST · строки 95–98

```
97 Возвращает cos(PI * T) * cos(3.0f * PI * T) * cos(5.0f * PI * T) * cos(7.0f * PI * T)
```

<a id="sym-232903"></a>

## RampStrength

Plugins/Experimental/DynamicWind/Shaders/DynamicWindEval.usf, строка 100 · function

```
float RampStrength(float X)
```

AST · строки 100–103

```
102 Возвращает X / (X * X + 1.0f)
```

<a id="sym-232904"></a>

## SetMaxSimulationGroupIndex

Plugins/Experimental/DynamicWind/Shaders/Shared/DynamicWindCommon.ush, строка 80 · function

```
void SetMaxSimulationGroupIndex(FDynamicWindSkeletonData & S,uint32 V)
```

AST · строки 80–80

```
80 Записывает в S.PackedSimGroupAndGroundCover значение (S.PackedSimGroupAndGroundCover & 0x80000000u) | (V & 0x7FFFFFFFu)
```

<a id="sym-232905"></a>

## SetIsGroundCover

Plugins/Experimental/DynamicWind/Shaders/Shared/DynamicWindCommon.ush, строка 81 · function

```
void SetIsGroundCover(FDynamicWindSkeletonData & S,uint32 V)
```

AST · строки 81–81

```
81 Записывает в S.PackedSimGroupAndGroundCover значение (S.PackedSimGroupAndGroundCover & 0x7FFFFFFFu) | (V << 31)
```

<a id="sym-232906"></a>

## SetBlockNumBones

Plugins/Experimental/DynamicWind/Shaders/Shared/DynamicWindCommon.ush, строка 83 · function

```
void SetBlockNumBones(FDynamicWindBlockHeader & H,uint32 V)
```

AST · строки 83–83

```
83 Записывает в H.PackedNumBonesAndOffset значение (H.PackedNumBonesAndOffset & 0xFFFFFF00u) | (V & 0xFFu)
```

<a id="sym-232907"></a>

## SetBlockBoneOffset

Plugins/Experimental/DynamicWind/Shaders/Shared/DynamicWindCommon.ush, строка 84 · function

```
void SetBlockBoneOffset(FDynamicWindBlockHeader & H,uint32 V)
```

AST · строки 84–84

```
84 Записывает в H.PackedNumBonesAndOffset значение (H.PackedNumBonesAndOffset & 0xFFu) | (V << 8)
```

<a id="sym-232908"></a>

## SetBlockDirectionalityIndex

Plugins/Experimental/DynamicWind/Shaders/Shared/DynamicWindCommon.ush, строка 86 · function

```
void SetBlockDirectionalityIndex(FDynamicWindBlockHeader & H,uint32 V)
```

AST · строки 86–86

```
86 Записывает в H.PackedDirectionalityAndTransformCount значение (H.PackedDirectionalityAndTransformCount & 0xFFFFFF00u) | (V & 0xFFu)
```

<a id="sym-232909"></a>

## SetTotalTransformCount

Plugins/Experimental/DynamicWind/Shaders/Shared/DynamicWindCommon.ush, строка 87 · function

```
void SetTotalTransformCount(FDynamicWindBlockHeader & H,uint32 V)
```

AST · строки 87–87

```
87 Записывает в H.PackedDirectionalityAndTransformCount значение (H.PackedDirectionalityAndTransformCount & 0xFFu) | (V << 8)
```

<a id="sym-232910"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/DynamicWind/Source/DynamicWind/Internal/DynamicWindLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDynamicWind,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-232911"></a>

## UDynamicWindData::IsEnabled

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 19 · function

```
bool UDynamicWindData::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-232912"></a>

## UDynamicWindData::GetTransformProviderID

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 24 · function

```
const FGuid & UDynamicWindData::GetTransformProviderID() const
```

Границы Ctags · строки 24–28

```
26 Объявляет — static FGuid DynamicWindProviderId(DYNAMIC_WIND_TRANSFORM_PROVIDER_GUID);
27 Возвращает DynamicWindProviderId
```

<a id="sym-232913"></a>

## UDynamicWindData::UsesSkeletonBatching

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 30 · function

```
bool UDynamicWindData::UsesSkeletonBatching() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-232914"></a>

## UDynamicWindData::GetUniqueAnimationCount

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 35 · function

```
uint32 UDynamicWindData::GetUniqueAnimationCount() const
```

AST · строки 35–38

```
37 Возвращает DYNAMIC_WIND_DIRECTIONALITY_SLICES
```

<a id="sym-232915"></a>

## UDynamicWindData::HasAnimationBounds

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 40 · function

```
bool UDynamicWindData::HasAnimationBounds() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-232916"></a>

## UDynamicWindData::GetAnimationBounds

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 45 · function

```
bool UDynamicWindData::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-232917"></a>

## UDynamicWindData::GetSkinningDataOffset

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 50 · function

```
uint32 UDynamicWindData::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

AST · строки 50–61

```
52 Объявляет — FTransform WorldSpaceTransform = FTransform(InstanceData.Transform) * ComponentTransform;
53 Объявляет — const FVector EulerRotation = WorldSpaceTransform.GetRotation().Euler();
54 Объявляет — int32 DirectionalityIndex = 0;
56 Объявляет — const int32 ZRoundDown = FMath::RoundToInt32(float(EulerRotation.Z) / 45.0f) * 45u;
57 Записывает в DirectionalityIndex значение ((ZRoundDown + 360u) % 360u) / 45u
60 Возвращает DirectionalityIndex * 2u
```

<a id="sym-232918"></a>

## UDynamicWindData::CreateRenderProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 63 · function

```
FTransformProviderRenderProxy * UDynamicWindData::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy) const
```

AST · строки 63–66

```
65 Возвращает new FDynamicWindDataProxy(this, SceneExtensionProxy)
```

<a id="sym-232919"></a>

## FDynamicWindDataProxy::FDynamicWindDataProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 68 · function

```
FDynamicWindDataProxy::FDynamicWindDataProxy(const UDynamicWindData * BankData,FInstancedSkinningSceneExtensionProxy * InSceneExtensionProxy)
```

AST · строки 68–78

```
69 Инициализирует — : SceneExtensionProxy(InSceneExtensionProxy)
71 Объявляет — const USkinnedAsset* SkinnedAsset = SceneExtensionProxy->GetSkinnedAsset();
72 Вызывает check(SkinnedAsset != nullptr)
74 Объявляет — const USkeletalMesh* SkeletalMesh = CastChecked<USkeletalMesh>(SkinnedAsset);
75 Записывает в SkeletalData значение const_cast<USkeletalMesh*>(SkeletalMesh)->GetAssetUserData<UDynamicWindSkeletalData>()
```

<a id="sym-232920"></a>

## FDynamicWindDataProxy::~FDynamicWindDataProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 80 · function

```
FDynamicWindDataProxy::~FDynamicWindDataProxy()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-232921"></a>

## FDynamicWindDataProxy::CreateRenderThreadResources

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 84 · function

```
void FDynamicWindDataProxy::CreateRenderThreadResources(FSceneInterface & InScene,FRHICommandListBase & RHICmdList)
```

AST · строки 84–91

```
86 Записывает в TransformProvider значение FDynamicWindTransformProvider::FindForScene(&InScene)
87 Если (TransformProvider)
89   Вызывает TransformProvider->RegisterProxy(SceneExtensionProxy, SkeletalData)
```

<a id="sym-232922"></a>

## FDynamicWindDataProxy::DestroyRenderThreadResources

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindData.cpp, строка 93 · function

```
void FDynamicWindDataProxy::DestroyRenderThreadResources()
```

AST · строки 93–100

```
95 Если (TransformProvider)
97   Вызывает TransformProvider->UnregisterProxy(SceneExtensionProxy)
98   Записывает в TransformProvider значение nullptr
```

<a id="sym-232923"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogDynamicWind)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-232924"></a>

## FDynamicWindModule::StartupModule

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindModule.cpp, строка 13 · function

```
void FDynamicWindModule::StartupModule()
```

AST · строки 13–20

```
15 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FDynamicWindModule::OnPostEngineInit)
16 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FDynamicWindModule::OnEnginePreExit)
18 Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("DynamicWind"))->GetBaseDir(), TEXT("Shaders"));
19 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/DynamicWind"), PluginShaderDir)
```

<a id="sym-232925"></a>

## FDynamicWindModule::ShutdownModule

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindModule.cpp, строка 22 · function

```
void FDynamicWindModule::ShutdownModule()
```

AST · строки 22–26

```
24 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
25 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-232926"></a>

## FDynamicWindModule::OnPostEngineInit

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindModule.cpp, строка 29 · function

```
void FDynamicWindModule::OnPostEngineInit()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-232927"></a>

## FDynamicWindModule::OnEnginePreExit

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindModule.cpp, строка 33 · function

```
void FDynamicWindModule::OnEnginePreExit()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-232928"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindModule.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FDynamicWindModule,DynamicWind)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-232929"></a>

## GDynamicWindTransformProviderId

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 21 · prototype

```
FGuid GDynamicWindTransformProviderId(DYNAMIC_WIND_TRANSFORM_PROVIDER_GUID)
```

Реализация для этой записи пока не установлена.

<a id="sym-232930"></a>

## DECLARE_GPU_STAT

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 23 · prototype

```
DECLARE_GPU_STAT(DynamicWind)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-232931"></a>

## __anond09d4bfc0111::DynamicWindTransformProviderId

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 28 · prototype

```
const FGuid __anond09d4bfc0111::DynamicWindTransformProviderId(DYNAMIC_WIND_TRANSFORM_PROVIDER_GUID)
```

Реализация для этой записи пока не установлена.

<a id="sym-232932"></a>

## __anond09d4bfc0111::IsValidBoneOffset

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 67 · function

```
bool __anond09d4bfc0111::IsValidBoneOffset(const uint32 BoneOffset)
```

Результат определяет оператор != для левого операнда BoneOffset и правого операнда INVALID_BONE_OFFSET.

AST · строки 67–70

```
69 Возвращает BoneOffset != INVALID_BONE_OFFSET
```

<a id="sym-232933"></a>

## __anond09d4bfc0111::IsDynamicWindOnAsyncCompute

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 72 · function

```
bool __anond09d4bfc0111::IsDynamicWindOnAsyncCompute()
```

AST · строки 72–75

```
74 Возвращает GSupportsEfficientAsyncCompute && CVarDynamicWindPreferAsyncCompute.GetValueOnAnyThread()
```

<a id="sym-232934"></a>

## FDynamicWindEvalCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 85 · prototype

```
FDynamicWindEvalCS::DECLARE_GLOBAL_SHADER(FDynamicWindEvalCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-232935"></a>

## FDynamicWindEvalCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 86 · prototype

```
FDynamicWindEvalCS::SHADER_USE_PARAMETER_STRUCT(FDynamicWindEvalCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-232936"></a>

## FDynamicWindEvalCS::ShouldCompilePermutation

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 91 · function

```
bool FDynamicWindEvalCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-232937"></a>

## FDynamicWindEvalCS::ModifyCompilationEnvironment

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 96 · function

```
void FDynamicWindEvalCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 96–105

```
98 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
100 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_WarningsAsErrors)
101 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_HLSL2021)
102 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_AllowTypedUAVLoads)
104 Вызывает OutEnvironment.SetDefine(TEXT("BONES_PER_GROUP"), BonesPerGroup)
```

<a id="sym-232938"></a>

## FDynamicWindTransformProvider::FindForScene

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 128 · function

```
FDynamicWindTransformProvider * FDynamicWindTransformProvider::FindForScene(const FSceneInterface * InScene)
```

AST · строки 128–138

```
130 Если (const FScene* RenderScene = InScene ? InScene->GetRenderScene() : nullptr)
132   Если (auto* Found = SceneProviderMap.Find(RenderScene))
134     Возвращает *Found
137 Возвращает nullptr
```

<a id="sym-232939"></a>

## FDynamicWindTransformProvider::FDynamicWindTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 140 · function

```
FDynamicWindTransformProvider::FDynamicWindTransformProvider(FScene & InScene)
```

AST · строки 140–143

```
141 Инициализирует — : Scene(InScene) , BoneDataBuffer(1, TEXT("DynamicWind.BoneDataBuffer"))
143 Пустое тело функции.
```

<a id="sym-232940"></a>

## FDynamicWindTransformProvider::~FDynamicWindTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 145 · function

```
FDynamicWindTransformProvider::~FDynamicWindTransformProvider()
```

Передаёт управление check с аргументами !bIsRegistered. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает check(!bIsRegistered)
```

<a id="sym-232941"></a>

## FDynamicWindTransformProvider::Register

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 150 · function

```
bool FDynamicWindTransformProvider::Register()
```

AST · строки 150–170

```
152 Вызывает check(!bIsRegistered)
154 Если (auto TransformProvider = Scene.GetExtensionPtr<FSkinningTransformProvider>())
157   Вызывает TransformProvider->RegisterProvider( GDynamicWindTransformProviderId, FSkinningTransformProvider::FOnProvideTransforms::CreateRaw(this, &FDynamicWindTransformProvider::ProvideTransforms), true /* Use skeleton batching */ )
163   Вызывает SceneProviderMap.Add(&Scene, this)
165   Записывает в bIsRegistered значение true
166   Возвращает true
169 Возвращает false
```

<a id="sym-232942"></a>

## FDynamicWindTransformProvider::Unregister

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 172 · function

```
bool FDynamicWindTransformProvider::Unregister()
```

AST · строки 172–188

```
174 Если (bIsRegistered)
176   Если (auto TransformProvider = Scene.GetExtensionPtr<FSkinningTransformProvider>())
178     Вызывает TransformProvider->UnregisterProvider(DynamicWindTransformProviderId)
181   Вызывает SceneProviderMap.Remove(&Scene)
183   Записывает в bIsRegistered значение false
184   Возвращает true
187 Возвращает false
```

<a id="sym-232943"></a>

## FDynamicWindTransformProvider::RegisterProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 190 · function

```
void FDynamicWindTransformProvider::RegisterProxy(const FSkinningSceneExtensionProxy * ExtensionProxy,const UDynamicWindSkeletalData * InSkeletalData)
```

AST · строки 190–275

```
192 Если (!bIsRegistered)
194   Вызывает UE_LOGF(LogDynamicWind, Verbose, "Trying to register proxy (SkinnedAsset=%ls), when the provider is not registered.", *GetNameSafe(ExtensionProxy->GetSkinnedAsset()))
195   Завершает вызов без значения
198 Объявляет — const USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(ExtensionProxy->GetSkinnedAsset());
199 Если (SkeletalMesh == nullptr)
201   Завершает вызов без значения
204 Объявляет — const USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
205 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
206 Объявляет — const uint32 NumBonesInSkeleton = RefSkeleton.GetNum();
208 Объявляет — const UDynamicWindSkeletalData* Data = InSkeletalData;
209 Если (Data == nullptr)
212   Завершает вызов без значения
215 Объявляет — const uint64 UserDataHash = Data->GetSkeletalDataHash();
217 Объявляет — const bool bUsesBoneMap = ExtensionProxy->GetBoneTransformStorageMode() == EBoneTransformStorageMode::BoneMap;
218 Объявляет — FSkeletonEntry& SkeletonEntry = SkeletonLookup.FindOrAdd(FSkeletonKey{ Skeleton->GetGuid(), bUsesBoneMap });
220 Операция — ++SkeletonEntry.ReferenceCount
221 Если (SkeletonEntry.ReferenceCount == 1)
223   Записывает в SkeletonEntry.Data.BoneDataOffset значение BoneDataAllocator.Allocate(NumBonesInSkeleton)
224   Записывает в SkeletonEntry.NumBones значение NumBonesInSkeleton
225   Ветка препроцессора — #if DYNAMIC_WIND_DEBUG_SKELETON_NAMES
226     Записывает в SkeletonEntry.SkeletonName значение Skeleton->GetFName()
229 Иначе
231   Вызывает check(SkeletonEntry.Data.BoneDataOffset != INDEX_NONE)
232   Вызывает check(SkeletonEntry.NumBones == NumBonesInSkeleton)
233   Если (SkeletonEntry.UserDataHash == UserDataHash)
236     Завершает вызов без значения
240 Объявляет — const FBoxSphereBounds Bounds = SkeletalMesh->GetBounds();
242 Записывает в SkeletonEntry.UserDataHash значение UserDataHash
243 Записывает в SkeletonEntry.Data.PackedSimGroupAndGroundCover значение 0
244 Вызывает SetMaxSimulationGroupIndex(SkeletonEntry.Data, uint32(FMath::Max(Data->SimulationGroups.Num() - 1, 0)))
245 Вызывает SetIsGroundCover(SkeletonEntry.Data, Data->bIsGroundCover ? 1u : 0u)
246 Записывает в SkeletonEntry.Data.SkeletonHeight значение Bounds.BoxExtent.Z + Bounds.Origin.Z
247 Записывает в SkeletonEntry.Data.GustAttenuation значение Data->GustAttenuation
249 Вызывает SkeletonEntry.PendingBoneData.SetNumUninitialized(NumBonesInSkeleton)
250 Объявляет — TArrayView<FDynamicWindBoneData> BoneData = SkeletonEntry.PendingBoneData;
251 Цикл — for (uint32 BoneIndex = 0; BoneIndex < NumBonesInSkeleton; ++BoneIndex)
253   Объявляет — const uint32 ParentBoneIndex = FMath::Min<uint32>(RefSkeleton.GetParentIndex(BoneIndex), DYNAMIC_WIND_INVALID_BONE_INDEX);
254   Объявляет — const FTransform AbsoluteTransform = RefSkeleton.GetBoneAbsoluteTransform(BoneIndex);
255   Объявляет — const FQuat AbsoluteRotation = AbsoluteTransform.GetRotation();
256   Объявляет — const FVector3f BindPosePosition = FVector3f(AbsoluteTransform.GetLocation());
257   Объявляет — const FVector4f BindPoseRotation = FVector4f( AbsoluteRotation.X, AbsoluteRotation.Y, AbsoluteRotation.Z, AbsoluteRotation.W );
264   Записывает в BoneData[BoneIndex] значение FDynamicWindBoneData { .ParentBoneIndex = ParentBoneIndex, .Influence = Data->GetBoneInfluence(BoneIndex), .SimulationGroupIndex = Data->GetBoneSimulationGroupIndex(BoneIndex), .BoneChainLength = Data->GetBoneChainLength(BoneIndex), .BindPoseRotation = BindPoseRotation, .BindPosePosition = BindPosePosition, .bIsTrunkBone = Data->IsTrunkBone(BoneIndex) ? 1u : 0u, }
```

<a id="sym-232944"></a>

## FDynamicWindTransformProvider::UnregisterProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 277 · function

```
void FDynamicWindTransformProvider::UnregisterProxy(const FSkinningSceneExtensionProxy * ExtensionProxy)
```

AST · строки 277–318

```
279 Если (ExtensionProxy == nullptr)
281   Завершает вызов без значения
284 Если (!bIsRegistered)
286   Вызывает UE_LOGF(LogDynamicWind, Verbose, "Trying to unregister proxy (SkinnedAsset=%ls), when the provider is not registered.", *GetNameSafe(ExtensionProxy->GetSkinnedAsset()))
287   Завершает вызов без значения
290 Объявляет — const USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(ExtensionProxy->GetSkinnedAsset());
291 Если (!SkeletalMesh)
293   Завершает вызов без значения
296 Объявляет — const USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
297 Если (!Skeleton)
299   Завершает вызов без значения
302 Объявляет — const bool bUsesBoneMap = ExtensionProxy->GetBoneTransformStorageMode() == EBoneTransformStorageMode::BoneMap;
303 Объявляет — auto EntryID = SkeletonLookup.FindId(FSkeletonKey{ Skeleton->GetGuid(), bUsesBoneMap });
305 Если (!SkeletonLookup.IsValidId(EntryID))
307   Завершает вызов без значения
310 Объявляет — FSkeletonEntry& SkeletonEntry = SkeletonLookup.Get(EntryID).Value;
311 Операция — --SkeletonEntry.ReferenceCount
312 Если (SkeletonEntry.ReferenceCount == 0)
315   Вызывает BoneDataAllocator.Free(SkeletonEntry.Data.BoneDataOffset, SkeletonEntry.NumBones)
316   Вызывает SkeletonLookup.Remove(EntryID)
```

<a id="sym-232945"></a>

## FDynamicWindTransformProvider::UpdateParameters

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 320 · function

```
int32 FDynamicWindTransformProvider::UpdateParameters(const FDynamicWindParameters & Parameters)
```

AST · строки 320–324

```
322 Записывает в WindParameters значение Parameters
323 Возвращает INDEX_NONE
```

<a id="sym-232946"></a>

## FDynamicWindTransformProvider::GetBlendedWindAmplitude

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 326 · function

```
float FDynamicWindTransformProvider::GetBlendedWindAmplitude() const
```

AST · строки 326–329

```
328 Возвращает BlendedWindAmplitude
```

<a id="sym-232947"></a>

## FDynamicWindTransformProvider::ProvideTransforms

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 331 · function

```
void FDynamicWindTransformProvider::ProvideTransforms(FSkinningTransformProvider::FProviderContext & Context)
```

AST · строки 331–557

```
333 Объявляет — const bool bHasAlreadySimulatedThisFrame = LastSimulatedFrameNumber == Scene.GetFrameNumber();
337 Если (bHasAlreadySimulatedThisFrame || SkeletonLookup.IsEmpty())
339   Завершает вызов без значения
342 Объявляет — const uint32 BonesPerGroup = FDynamicWindEvalCS::BonesPerGroup;
343 Объявляет — uint32 BlockCount = 0;
344 Перебор — for (const FSkinningTransformProvider::FProviderIndirection Indirection : Context.Indirections)
346   Объявляет — const FSkeletonBatch& SkeletonBatch = Context.SkeletonBatches[Indirection.Index];
347   Объявляет — const uint32 TransformCount = SkeletonBatch.MaxBoneTransforms;
348   Обновляет BlockCount операцией += с FMath::DivideAndRoundUp(TransformCount, BonesPerGroup) * SkeletonBatch.UniqueAnimationCount
351 Если (BlockCount == 0)
354   Завершает вызов без значения
357 Объявляет — FRDGBuilder& GraphBuilder = Context.GraphBuilder;
360 Объявляет — const int32 SkeletonCount = SkeletonLookup.Num();
361 Объявляет — UE::HLSL::FDynamicWindSkeletonData* SkeletonData = GraphBuilder.AllocPODArray<UE::HLSL::FDynamicWindSkeletonData>(SkeletonCount);
362 Объявляет — UE::HLSL::FDynamicWindBlockHeader* BlockHeaders = GraphBuilder.AllocPODArray<UE::HLSL::FDynamicWindBlockHeader>(BlockCount);
364 Вызывает GraphBuilder.AddSetupTask( [ BlockHeaders, SkeletonData, SkeletonLookup = TMap<FSkeletonKey, FSkeletonEntry, SceneRenderingSetAllocator>(SkeletonLookup), // Copy for task Indirections = Context.Indirections, SkeletonBatches = Context.SkeletonBatches ] { TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicWindTransformProvider::ProvideTransforms); int32 SkeletonIndex = 0; for (const auto& [_, SkeletonEntry] : SkeletonLookup) { SkeletonData[SkeletonIndex] = SkeletonEntry.Data; ++SkeletonIndex; } uint32 BlockWrite = 0; for (const FSkinningTransformProvider::FProviderIndirection Indirection : Indirections) { const FSkeletonBatch& SkinnedAnimationBatch = SkeletonBatches[Indirection.Index]; const uint32 TransformCount = SkinnedAnimationBatch.MaxBoneTransforms; const uint32 UniqueAnimationCount = SkinnedAnimationBatch.UniqueAnimationCount; const uint32 FullBlockCount = TransformCount / BonesPerGroup; const uint32 PartialTransformCount = TransformCount - (FullBlockCount * BonesPerGroup); uint32 DstTransformOffset = Indirection.CurrentTransformOffset; const bool bUsesBoneMap = Indirection.BoneMapOffset != INDEX_NONE; FSetElementId SkeletonId = SkeletonLookup.FindId(FSkeletonKey{ SkinnedAnimationBatch.SkeletonGuid, bUsesBoneMap }); const uint32 BoneMapBufferOffset = Indirection.BoneMapOffset; for (uint32 DirectionalityIndex = 0; DirectionalityIndex < UniqueAnimationCount; ++DirectionalityIndex) { uint32 BoneOffset = 0; for (uint32 BlockIndex = 0; BlockIndex < FullBlockCount; ++BlockIndex) { FDynamicWindBlockHeader& Header = BlockHeaders[BlockWrite]; Header.SkeletonDataIndex = SkeletonId.AsInteger(); // NOTE: Can be INDEX_NONE Header.BlockDstTransformOffset = DstTransformOffset; Header.PackedNumBonesAndOffset = 0; SetBlockNumBones(Header, BonesPerGroup); SetBlockBoneOffset(Header, BoneOffset); Header.PackedDirectionalityAndTransformCount = 0; SetBlockDirectionalityIndex(Header, DirectionalityIndex); SetTotalTransformCount(Header, TransformCount); Header.BoneMapBufferOffset = BoneMapBufferOffset; BoneOffset += BonesPerGroup; DstTransformOffset += (BonesPerGroup * sizeof(FCompressedBoneTransform)); ++BlockWrite; } if (PartialTransformCount > 0) { FDynamicWindBlockHeader& Header = BlockHeaders[BlockWrite]; Header.SkeletonDataIndex = SkeletonId.AsInteger(); // NOTE: Can be INDEX_NONE Header.BlockDstTransformOffset = DstTransformOffset; Header.PackedNumBonesAndOffset = 0; SetBlockNumBones(Header, PartialTransformCount); SetBlockBoneOffset(Header, BoneOffset); Header.PackedDirectionalityAndTransformCount = 0; SetBlockDirectionalityIndex(Header, DirectionalityIndex); SetTotalTransformCount(Header, TransformCount); Header.BoneMapBufferOffset = BoneMapBufferOffset; BoneOffset += PartialTransformCount; DstTransformOffset += (PartialTransformCount * sizeof(FCompressedBoneTransform)); ++BlockWrite; } // Advance past all the previous transforms as well DstTransformOffset += (sizeof(FCompressedBoneTransform) * TransformCount); } } }, UE::Tasks::ETaskPriority::High )
448 Объявляет — FRDGBufferRef SkeletonBuffer = CreateStructuredBuffer( GraphBuilder, TEXT("DynamicWind.SkeletonData"), MakeConstArrayView(SkeletonData, SkeletonCount), ERDGInitialDataFlags::NoCopy // The buffer data is allocated above on the RDG timeline );
455 Объявляет — FRDGBufferRef BlockHeaderBuffer = CreateStructuredBuffer( GraphBuilder, TEXT("DynamicWind.ScatterHeaders"), MakeConstArrayView(BlockHeaders, BlockCount), ERDGInitialDataFlags::NoCopy // The buffer data is allocated above on the RDG timeline );
462 Объявляет — FBoneDataUploader BoneDataUploader;
463 Перебор — for (auto& [_, SkeletonEntry] : SkeletonLookup)
465   Если (!SkeletonEntry.PendingBoneData.IsEmpty())
467     Вызывает BoneDataUploader.AddMultiple(SkeletonEntry.PendingBoneData, SkeletonEntry.Data.BoneDataOffset)
468     Вызывает SkeletonEntry.PendingBoneData.Reset()
472 Объявляет — FRDGBufferRef BoneDataBufferRDG = nullptr;
473 Если (BoneDataUploader.GetNumScatters() > 0)
475   Записывает в BoneDataBufferRDG значение BoneDataUploader.ResizeAndUploadTo( GraphBuilder, BoneDataBuffer, BoneDataAllocator.GetMaxSize() )
481 Иначе
483   Записывает в BoneDataBufferRDG значение BoneDataBuffer.Register(GraphBuilder)
486 Объявляет — FTextureRHIRef WindTextureRHI = nullptr;
487 Объявляет — FSamplerStateRHIRef WindSampler = nullptr;
488 Если (WindParameters.WindTexture)
490   Если (FTextureResource* WindTextureResource = WindParameters.WindTexture->GetResource())
492     Записывает в WindTextureRHI значение WindTextureResource->GetTextureRHI()
493     Записывает в WindSampler значение WindTextureResource->SamplerStateRHI
496 Если (WindTextureRHI == nullptr)
498   Записывает в WindTextureRHI значение GWhiteTexture->TextureRHI.GetReference()
501 Если (WindSampler == nullptr)
503   Записывает в WindSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
506 Объявляет — auto WindTextureRef = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(WindTextureRHI, TEXT("DynamicWind.WindTexture")));
508 Объявляет — const float WindSpeedOverride = CVarDynamicWindOverrideSpeed.GetValueOnAnyThread();
509 Объявляет — const float WindSpeed = WindSpeedOverride < 0.0f ? WindParameters.WindSpeed : WindSpeedOverride;
511 Объявляет — const float WindAmplitudeOverride = CVarDynamicWindOverrideAmplitude.GetValueOnAnyThread();
512 Если (!FMath::IsNearlyEqual(WindAmplitudeOverride, BlendedWindAmplitude, 1.e-2f))
514   Объявляет — const float RateOfChange = CVarDynamicWindOverrideRateOfChange.GetValueOnAnyThread();
515   Обновляет BlendedWindAmplitude операцией += с FMath::Sign(WindAmplitudeOverride - BlendedWindAmplitude) * RateOfChange * Scene.GetWorld()->GetDeltaSeconds()
517 Иначе
519   Записывает в BlendedWindAmplitude значение WindAmplitudeOverride
522 Объявляет — const float WindAmplitude = BlendedWindAmplitude < 0.0f ? WindParameters.WindAmplitude : BlendedWindAmplitude;
525 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, DynamicWind, "DynamicWind")
527 Объявляет — FDynamicWindEvalCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FDynamicWindEvalCS::FParameters>();
528 Записывает в PassParameters->SkeletonBuffer значение GraphBuilder.CreateSRV(SkeletonBuffer)
529 Записывает в PassParameters->HeaderBuffer значение GraphBuilder.CreateSRV(BlockHeaderBuffer)
530 Записывает в PassParameters->BoneDataBuffer значение GraphBuilder.CreateSRV(BoneDataBufferRDG)
531 Записывает в PassParameters->BoneMapBuffer значение Context.BoneMapBufferSRV
532 Записывает в PassParameters->TransformBuffer значение GetCompressedBoneTransformUAV(GraphBuilder, Context.TransformBuffer)
533 Записывает в PassParameters->WindTexture значение GraphBuilder.CreateSRV(WindTextureRef)
534 Записывает в PassParameters->WindSampler значение WindSampler
535 Записывает в PassParameters->Time значение Scene.GetWorld()->GetTimeSeconds()
536 Записывает в PassParameters->DeltaTime значение Scene.GetWorld()->GetDeltaSeconds()
537 Записывает в PassParameters->WindSpeed значение WindSpeed
538 Записывает в PassParameters->WindAmplitude значение WindAmplitude
539 Записывает в PassParameters->WindDirection значение FVector3f(WindParameters.WindDirection)
540 Записывает в PassParameters->Debug значение WindParameters.DebugModulation
542 Объявляет — FDynamicWindEvalCS::FPermutationDomain PermutationVectorCS;
543 Вызывает PermutationVectorCS.Set<FDynamicWindEvalCS::FUseSinFunctionDim>(CVarDynamicWindUseSine.GetValueOnAnyThread())
545 Объявляет — auto ComputeShader = GetGlobalShaderMap(GMaxRHIFeatureLevel)->GetShader<FDynamicWindEvalCS>(PermutationVectorCS);
546 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("DynamicWind Simulate [BlockCount: %d]", BlockCount), IsDynamicWindOnAsyncCompute() ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute, ComputeShader, PassParameters, FIntVector(BlockCount, 1, 1) )
556 Записывает в LastSimulatedFrameNumber значение Scene.GetFrameNumber()
```

<a id="sym-232948"></a>

## FDynamicWindTransformProvider::ProvideTransforms::__anond09d4bfc0202

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.cpp, строка 372 · function

```
FDynamicWindTransformProvider::ProvideTransforms::__anond09d4bfc0202
```

Лямбда AST · строки 372–444

```
365 Захват лямбды — [ BlockHeaders, SkeletonData, SkeletonLookup = TMap<FSkeletonKey, FSkeletonEntry, SceneRenderingSetAllocator>(SkeletonLookup), // Copy for task Indirections = Context.Indirections, SkeletonBatches = Context.SkeletonBatches ]
373 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicWindTransformProvider::ProvideTransforms)
375 Объявляет — int32 SkeletonIndex = 0;
376 Перебор — for (const auto& [_, SkeletonEntry] : SkeletonLookup)
378   Записывает в SkeletonData[SkeletonIndex] значение SkeletonEntry.Data
379   Операция — ++SkeletonIndex
382 Объявляет — uint32 BlockWrite = 0;
383 Перебор — for (const FSkinningTransformProvider::FProviderIndirection Indirection : Indirections)
385   Объявляет — const FSkeletonBatch& SkinnedAnimationBatch = SkeletonBatches[Indirection.Index];
387   Объявляет — const uint32 TransformCount = SkinnedAnimationBatch.MaxBoneTransforms;
388   Объявляет — const uint32 UniqueAnimationCount = SkinnedAnimationBatch.UniqueAnimationCount;
390   Объявляет — const uint32 FullBlockCount = TransformCount / BonesPerGroup;
391   Объявляет — const uint32 PartialTransformCount = TransformCount - (FullBlockCount * BonesPerGroup);
393   Объявляет — uint32 DstTransformOffset = Indirection.CurrentTransformOffset;
395   Объявляет — const bool bUsesBoneMap = Indirection.BoneMapOffset != INDEX_NONE;
396   Объявляет — FSetElementId SkeletonId = SkeletonLookup.FindId(FSkeletonKey{ SkinnedAnimationBatch.SkeletonGuid, bUsesBoneMap });
398   Объявляет — const uint32 BoneMapBufferOffset = Indirection.BoneMapOffset;
400   Цикл — for (uint32 DirectionalityIndex = 0; DirectionalityIndex < UniqueAnimationCount; ++DirectionalityIndex)
402     Объявляет — uint32 BoneOffset = 0;
404     Цикл — for (uint32 BlockIndex = 0; BlockIndex < FullBlockCount; ++BlockIndex)
406       Объявляет — FDynamicWindBlockHeader& Header = BlockHeaders[BlockWrite];
407       Записывает в Header.SkeletonDataIndex значение SkeletonId.AsInteger()
408       Записывает в Header.BlockDstTransformOffset значение DstTransformOffset
409       Записывает в Header.PackedNumBonesAndOffset значение 0
410       Вызывает SetBlockNumBones(Header, BonesPerGroup)
411       Вызывает SetBlockBoneOffset(Header, BoneOffset)
412       Записывает в Header.PackedDirectionalityAndTransformCount значение 0
413       Вызывает SetBlockDirectionalityIndex(Header, DirectionalityIndex)
414       Вызывает SetTotalTransformCount(Header, TransformCount)
415       Записывает в Header.BoneMapBufferOffset значение BoneMapBufferOffset
417       Обновляет BoneOffset операцией += с BonesPerGroup
418       Обновляет DstTransformOffset операцией += с (BonesPerGroup * sizeof(FCompressedBoneTransform))
419       Операция — ++BlockWrite
422     Если (PartialTransformCount > 0)
424       Объявляет — FDynamicWindBlockHeader& Header = BlockHeaders[BlockWrite];
425       Записывает в Header.SkeletonDataIndex значение SkeletonId.AsInteger()
426       Записывает в Header.BlockDstTransformOffset значение DstTransformOffset
427       Записывает в Header.PackedNumBonesAndOffset значение 0
428       Вызывает SetBlockNumBones(Header, PartialTransformCount)
429       Вызывает SetBlockBoneOffset(Header, BoneOffset)
430       Записывает в Header.PackedDirectionalityAndTransformCount значение 0
431       Вызывает SetBlockDirectionalityIndex(Header, DirectionalityIndex)
432       Вызывает SetTotalTransformCount(Header, TransformCount)
433       Записывает в Header.BoneMapBufferOffset значение BoneMapBufferOffset
435       Обновляет BoneOffset операцией += с PartialTransformCount
436       Обновляет DstTransformOffset операцией += с (PartialTransformCount * sizeof(FCompressedBoneTransform))
437       Операция — ++BlockWrite
441     Обновляет DstTransformOffset операцией += с (sizeof(FCompressedBoneTransform) * TransformCount)
```

<a id="sym-232949"></a>

## FDynamicWindTransformProvider::FDynamicWindTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 24 · prototype

```
FDynamicWindTransformProvider::FDynamicWindTransformProvider(FScene & InScene)
```

[Разбор связанной реализации](symbols-0233.md#sym-232939)

<a id="sym-232950"></a>

## FDynamicWindTransformProvider::FDynamicWindTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 25 · prototype

```
FDynamicWindTransformProvider::FDynamicWindTransformProvider()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-232951"></a>

## FDynamicWindTransformProvider::~FDynamicWindTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 26 · prototype

```
FDynamicWindTransformProvider::~FDynamicWindTransformProvider()
```

[Разбор связанной реализации](symbols-0233.md#sym-232940)

<a id="sym-232952"></a>

## FDynamicWindTransformProvider::Register

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 28 · prototype

```
bool FDynamicWindTransformProvider::Register()
```

[Разбор связанной реализации](symbols-0233.md#sym-232941)

<a id="sym-232953"></a>

## FDynamicWindTransformProvider::Unregister

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 29 · prototype

```
bool FDynamicWindTransformProvider::Unregister()
```

[Разбор связанной реализации](symbols-0233.md#sym-232942)

<a id="sym-232954"></a>

## FDynamicWindTransformProvider::FindForScene

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 31 · prototype

```
FDynamicWindTransformProvider * FDynamicWindTransformProvider::FindForScene(const FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-0233.md#sym-232938)

<a id="sym-232955"></a>

## FDynamicWindTransformProvider::RegisterProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 33 · prototype

```
void FDynamicWindTransformProvider::RegisterProxy(const FSkinningSceneExtensionProxy * ExtensionProxy,const UDynamicWindSkeletalData * InSkeletalData)
```

[Разбор связанной реализации](symbols-0233.md#sym-232943)

<a id="sym-232956"></a>

## FDynamicWindTransformProvider::UnregisterProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 34 · prototype

```
void FDynamicWindTransformProvider::UnregisterProxy(const FSkinningSceneExtensionProxy * ExtensionProxy)
```

[Разбор связанной реализации](symbols-0233.md#sym-232944)

<a id="sym-232957"></a>

## FDynamicWindTransformProvider::UpdateParameters

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 35 · prototype

```
int32 FDynamicWindTransformProvider::UpdateParameters(const FDynamicWindParameters & Parameters)
```

[Разбор связанной реализации](symbols-0233.md#sym-232945)

<a id="sym-232958"></a>

## FDynamicWindTransformProvider::GetBlendedWindAmplitude

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 37 · prototype

```
float FDynamicWindTransformProvider::GetBlendedWindAmplitude() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232946)

<a id="sym-232959"></a>

## FDynamicWindTransformProvider::FSkeletonKey::operator ==

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 48 · function

```
bool FDynamicWindTransformProvider::FSkeletonKey::operator ==(const FSkeletonKey & Other) const
```

AST · строки 48–51

```
50 Возвращает SkeletonGuid == Other.SkeletonGuid && bUsesBoneMap == Other.bUsesBoneMap
```

<a id="sym-232960"></a>

## FDynamicWindTransformProvider::GetTypeHash

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 53 · function

```
uint32 FDynamicWindTransformProvider::GetTypeHash(const FSkeletonKey & Key)
```

AST · строки 53–56

```
55 Возвращает HashCombine(GetTypeHash(Key.SkeletonGuid), GetTypeHash(Key.bUsesBoneMap))
```

<a id="sym-232961"></a>

## FDynamicWindTransformProvider::ProvideTransforms

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindProvider.h, строка 72 · prototype

```
void FDynamicWindTransformProvider::ProvideTransforms(FSkinningTransformProvider::FProviderContext & Context)
```

[Разбор связанной реализации](symbols-0233.md#sym-232947)

<a id="sym-232962"></a>

## UDynamicWindSkeletalData::GetBoneSimulationGroupIndex

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSkeletalData.cpp, строка 7 · function

```
int32 UDynamicWindSkeletalData::GetBoneSimulationGroupIndex(const int32 BoneIndex) const
```

AST · строки 7–18

```
9 Перебор — for (const auto& [SimulationGroupIndex, BoneIndices] : SimulationGroupBones)
11   Если (BoneIndices.Contains(BoneIndex))
13     Возвращает SimulationGroupIndex
17 Возвращает INDEX_NONE
```

<a id="sym-232963"></a>

## UDynamicWindSkeletalData::GetBoneInfluence

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSkeletalData.cpp, строка 20 · function

```
float UDynamicWindSkeletalData::GetBoneInfluence(const int32 BoneIndex) const
```

AST · строки 20–51

```
22 Объявляет — const FDynamicWindExtraBoneData* ExtraBoneData = ExtraBonesData.Find(BoneIndex);
23 Если (ExtraBoneData == nullptr)
25   Возвращает 0.0f
28 Объявляет — const int32 SimulationGroupIndex = GetBoneSimulationGroupIndex(BoneIndex);
29 Если (!SimulationGroups.IsValidIndex(SimulationGroupIndex))
31   Возвращает 1.0f
34 Объявляет — const FDynamicWindSimulationGroupData& SimulationGroup = SimulationGroups[SimulationGroupIndex];
35 Если (!SimulationGroup.bUseDualInfluence)
37   Возвращает SimulationGroup.Influence
40 Объявляет — float InfluenceBlend = 0.0f;
41 Если (const FDynamicWindBoneChainData* BoneChain = BoneChains.Find(ExtraBoneData->BoneChainOriginBoneIndex))
43   Записывает в InfluenceBlend значение BoneChain->NumBones > 1 ? ExtraBoneData->IndexInBoneChain / (BoneChain->NumBones - 1.0f) : 0.0f
47   Записывает в InfluenceBlend значение FMath::Pow(InfluenceBlend, 1.0f / (1.0f - FMath::Min(SimulationGroup.ShiftTop, 0.99f)))
50 Возвращает FMath::Lerp(SimulationGroup.MinInfluence, SimulationGroup.MaxInfluence, InfluenceBlend)
```

<a id="sym-232964"></a>

## UDynamicWindSkeletalData::IsTrunkBone

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSkeletalData.cpp, строка 53 · function

```
bool UDynamicWindSkeletalData::IsTrunkBone(const int32 BoneIndex) const
```

AST · строки 53–62

```
55 Если (!ExtraBonesData.Contains(BoneIndex))
57   Возвращает false
60 Объявляет — const int32 SimulationGroupIndex = GetBoneSimulationGroupIndex(BoneIndex);
61 Возвращает SimulationGroups.IsValidIndex(SimulationGroupIndex) ? SimulationGroups[SimulationGroupIndex].bIsTrunkGroup : false
```

<a id="sym-232965"></a>

## UDynamicWindSkeletalData::GetBoneChainLength

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSkeletalData.cpp, строка 64 · function

```
float UDynamicWindSkeletalData::GetBoneChainLength(const int32 BoneIndex) const
```

AST · строки 64–78

```
66 Объявляет — const FDynamicWindExtraBoneData* ExtraBoneData = ExtraBonesData.Find(BoneIndex);
67 Если (ExtraBoneData == nullptr)
69   Возвращает 0.0f
72 Если (const FDynamicWindBoneChainData* BoneChain = BoneChains.Find(ExtraBoneData->BoneChainOriginBoneIndex))
74   Возвращает BoneChain->ChainLength
77 Возвращает 0.0f
```

<a id="sym-232966"></a>

## UDynamicWindSkeletalData::RecalculateSkeletalDataHash

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSkeletalData.cpp, строка 80 · function

```
void UDynamicWindSkeletalData::RecalculateSkeletalDataHash()
```

AST · строки 80–88

```
82 Объявляет — TMemoryHasher<FXxHash64Builder, FXxHash64> Ar;
83 Вызывает Ar.SetIsPersistent(true)
85 Вызывает Serialize(Ar)
87 Записывает в SkeletalDataHash значение Ar.Finalize().Hash
```

<a id="sym-232967"></a>

## UDynamicWindSkeletalData::PostLoad

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSkeletalData.cpp, строка 90 · function

```
void UDynamicWindSkeletalData::PostLoad()
```

AST · строки 90–94

```
92 Вызывает Super::PostLoad()
93 Вызывает RecalculateSkeletalDataHash()
```

<a id="sym-232968"></a>

## UDynamicWindSkeletalData::PostEditChangeProperty

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSkeletalData.cpp, строка 98 · function

```
void UDynamicWindSkeletalData::PostEditChangeProperty(FPropertyChangedEvent & Event)
```

AST · строки 98–102

```
100 Вызывает Super::PostEditChangeProperty(Event)
101 Вызывает RecalculateSkeletalDataHash()
```

<a id="sym-232969"></a>

## UDynamicWindSubsystem::ShouldCreateSubsystem

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 33 · function

```
bool UDynamicWindSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Возвращает результат CVarDynamicWindEnable.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает CVarDynamicWindEnable.GetValueOnAnyThread()
```

<a id="sym-232970"></a>

## UDynamicWindSubsystem::PostInitialize

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 38 · function

```
void UDynamicWindSubsystem::PostInitialize()
```

AST · строки 38–67

```
40 Вызывает Super::PostInitialize()
42 Если (UWorld* World = GetWorld())
44   Вызывает CreateTransformProvider(*World)
47 Ветка препроцессора — #if WITH_EDITOR
48   Записывает в OnPreRecreateScene значение FWorldDelegates::OnPreRecreateScene.AddLambda( [this](UWorld* World) { if (World == GetWorld()) { ReleaseTransformProvider(); } } )
57   Записывает в OnPostRecreateScene значение FWorldDelegates::OnPostRecreateScene.AddLambda( [this](UWorld* World) { if (World == GetWorld()) { CreateTransformProvider(*World); } } )
```

<a id="sym-232971"></a>

## UDynamicWindSubsystem::PostInitialize::__anon1bb8e1a00202

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 50 · function

```
UDynamicWindSubsystem::PostInitialize::__anon1bb8e1a00202(UWorld* World)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — [this]
51 Если (World == GetWorld())
53   Вызывает ReleaseTransformProvider()
```

<a id="sym-232972"></a>

## UDynamicWindSubsystem::PostInitialize::__anon1bb8e1a00302

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 59 · function

```
UDynamicWindSubsystem::PostInitialize::__anon1bb8e1a00302(UWorld* World)
```

Лямбда AST · строки 59–64

```
58 Захват лямбды — [this]
60 Если (World == GetWorld())
62   Вызывает CreateTransformProvider(*World)
```

<a id="sym-232973"></a>

## UDynamicWindSubsystem::PreDeinitialize

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 69 · function

```
void UDynamicWindSubsystem::PreDeinitialize()
```

AST · строки 69–87

```
71 Вызывает ReleaseTransformProvider()
73 Ветка препроцессора — #if WITH_EDITOR
74   Если (OnPreRecreateScene.IsValid())
76     Вызывает FWorldDelegates::OnPreRecreateScene.Remove(OnPreRecreateScene)
77     Вызывает OnPreRecreateScene.Reset()
79   Если (OnPostRecreateScene.IsValid())
81     Вызывает FWorldDelegates::OnPostRecreateScene.Remove(OnPostRecreateScene)
82     Вызывает OnPostRecreateScene.Reset()
86 Вызывает Super::PreDeinitialize()
```

<a id="sym-232974"></a>

## UDynamicWindSubsystem::GetBlendedWindAmplitude

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 89 · function

```
float UDynamicWindSubsystem::GetBlendedWindAmplitude() const
```

AST · строки 89–97

```
91 Если (TransformProvider.IsValid())
93   Возвращает TransformProvider->GetBlendedWindAmplitude()
96 Возвращает -1.0f
```

<a id="sym-232975"></a>

## UDynamicWindSubsystem::UpdateWindParameters

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 99 · function

```
void UDynamicWindSubsystem::UpdateWindParameters(const FDynamicWindParameters & Parameters)
```

AST · строки 99–111

```
101 Если (TransformProvider.IsValid())
103   Вызывает ENQUEUE_RENDER_COMMAND(UpdateDynamicWindParameters) ( [WindProvider=TransformProvider, WindParameters=Parameters](FRHICommandListImmediate&) mutable { WindProvider->UpdateParameters(WindParameters); } )
```

<a id="sym-232976"></a>

## UDynamicWindSubsystem::UpdateWindParameters::__anon1bb8e1a00402

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 106 · function

```
UDynamicWindSubsystem::UpdateWindParameters::__anon1bb8e1a00402(FRHICommandListImmediate&)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [WindProvider=TransformProvider, WindParameters=Parameters]
107 Вызывает WindProvider->UpdateParameters(WindParameters)
```

<a id="sym-232977"></a>

## UDynamicWindSubsystem::CreateTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 113 · function

```
void UDynamicWindSubsystem::CreateTransformProvider(UWorld & World)
```

AST · строки 113–131

```
115 Если (FSceneInterface* Scene = World.Scene)
117   Если (FScene* RenderScene = Scene->GetRenderScene())
119     Записывает в TransformProvider значение MakeShared<FDynamicWindTransformProvider, ESPMode::ThreadSafe>(*RenderScene)
122     Вызывает ENQUEUE_RENDER_COMMAND(RegisterDynamicWindProvider) ( [ProviderToRegister = TransformProvider](FRHICommandListImmediate&) { ProviderToRegister->Register(); } )
```

<a id="sym-232978"></a>

## UDynamicWindSubsystem::CreateTransformProvider::__anon1bb8e1a00502

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 125 · function

```
UDynamicWindSubsystem::CreateTransformProvider::__anon1bb8e1a00502(FRHICommandListImmediate&)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [ProviderToRegister = TransformProvider]
126 Вызывает ProviderToRegister->Register()
```

<a id="sym-232979"></a>

## UDynamicWindSubsystem::ReleaseTransformProvider

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 133 · function

```
void UDynamicWindSubsystem::ReleaseTransformProvider()
```

AST · строки 133–147

```
135 Если (TransformProvider.IsValid())
138   Вызывает ENQUEUE_RENDER_COMMAND(UnregisterAndDestroyDynamicWindProvider) ( [ProviderToDestroy = MoveTemp(TransformProvider)](FRHICommandListImmediate&) mutable { ProviderToDestroy->Unregister(); ProviderToDestroy.Reset(); // should be the last reference out } )
```

<a id="sym-232980"></a>

## UDynamicWindSubsystem::ReleaseTransformProvider::__anon1bb8e1a00602

Plugins/Experimental/DynamicWind/Source/DynamicWind/Private/DynamicWindSubsystem.cpp, строка 141 · function

```
UDynamicWindSubsystem::ReleaseTransformProvider::__anon1bb8e1a00602(FRHICommandListImmediate&)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — [ProviderToDestroy = MoveTemp(TransformProvider)]
142 Вызывает ProviderToDestroy->Unregister()
143 Вызывает ProviderToDestroy.Reset()
```

<a id="sym-232981"></a>

## UDynamicWindData::IsEnabled

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 15 · prototype

```
bool UDynamicWindData::IsEnabled() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232911)

<a id="sym-232982"></a>

## UDynamicWindData::IsGpuOnly

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 16 · function

```
bool UDynamicWindData::IsGpuOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-232983"></a>

## UDynamicWindData::GetTransformProviderID

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 17 · prototype

```
const FGuid & UDynamicWindData::GetTransformProviderID() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232912)

<a id="sym-232984"></a>

## UDynamicWindData::GetUniqueAnimationCount

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 18 · prototype

```
uint32 UDynamicWindData::GetUniqueAnimationCount() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232914)

<a id="sym-232985"></a>

## UDynamicWindData::UsesSkeletonBatching

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 19 · prototype

```
bool UDynamicWindData::UsesSkeletonBatching() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232913)

<a id="sym-232986"></a>

## UDynamicWindData::HasAnimationBounds

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 20 · prototype

```
bool UDynamicWindData::HasAnimationBounds() const
```

[Разбор связанной реализации](symbols-0233.md#sym-232915)

<a id="sym-232987"></a>

## UDynamicWindData::GetAnimationBounds

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 21 · prototype

```
bool UDynamicWindData::GetAnimationBounds(uint32 AnimationIndex,FRenderBounds & OutBounds) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232916)

<a id="sym-232988"></a>

## UDynamicWindData::GetSkinningDataOffset

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 22 · prototype

```
uint32 UDynamicWindData::GetSkinningDataOffset(int32 InstanceIndex,const FTransform & ComponentTransform,const FSkinnedMeshInstanceData & InstanceData) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232917)

<a id="sym-232989"></a>

## UDynamicWindData::CreateRenderProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 23 · prototype

```
FTransformProviderRenderProxy * UDynamicWindData::CreateRenderProxy(FInstancedSkinningSceneExtensionProxy * ExtensionProxy) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232918)

<a id="sym-232990"></a>

## FDynamicWindDataProxy::FDynamicWindDataProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 31 · prototype

```
FDynamicWindDataProxy::FDynamicWindDataProxy(const UDynamicWindData * BankData,FInstancedSkinningSceneExtensionProxy * SceneExtensionProxy)
```

[Разбор связанной реализации](symbols-0233.md#sym-232919)

<a id="sym-232991"></a>

## FDynamicWindDataProxy::~FDynamicWindDataProxy

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 32 · prototype

```
FDynamicWindDataProxy::~FDynamicWindDataProxy()
```

[Разбор связанной реализации](symbols-0233.md#sym-232920)

<a id="sym-232992"></a>

## FDynamicWindDataProxy::CreateRenderThreadResources

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 33 · prototype

```
void FDynamicWindDataProxy::CreateRenderThreadResources(FSceneInterface & Scene,FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0233.md#sym-232921)

<a id="sym-232993"></a>

## FDynamicWindDataProxy::DestroyRenderThreadResources

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindData.h, строка 34 · prototype

```
void FDynamicWindDataProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-0233.md#sym-232922)

<a id="sym-232994"></a>

## UDynamicWindSkeletalData::GetBoneSimulationGroupIndex

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSkeletalData.h, строка 100 · prototype

```
int32 UDynamicWindSkeletalData::GetBoneSimulationGroupIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232962)

<a id="sym-232995"></a>

## UDynamicWindSkeletalData::GetBoneInfluence

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSkeletalData.h, строка 101 · prototype

```
float UDynamicWindSkeletalData::GetBoneInfluence(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232963)

<a id="sym-232996"></a>

## UDynamicWindSkeletalData::IsTrunkBone

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSkeletalData.h, строка 102 · prototype

```
bool UDynamicWindSkeletalData::IsTrunkBone(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232964)

<a id="sym-232997"></a>

## UDynamicWindSkeletalData::GetBoneChainLength

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSkeletalData.h, строка 103 · prototype

```
float UDynamicWindSkeletalData::GetBoneChainLength(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0233.md#sym-232965)

<a id="sym-232998"></a>

## UDynamicWindSkeletalData::RecalculateSkeletalDataHash

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSkeletalData.h, строка 104 · prototype

```
void UDynamicWindSkeletalData::RecalculateSkeletalDataHash()
```

[Разбор связанной реализации](symbols-0233.md#sym-232966)

<a id="sym-232999"></a>

## UDynamicWindSkeletalData::GetSkeletalDataHash

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSkeletalData.h, строка 105 · function

```
uint64 UDynamicWindSkeletalData::GetSkeletalDataHash() const
```

AST · строки 105–105

```
105 Возвращает SkeletalDataHash
```

<a id="sym-233000"></a>

## UDynamicWindSkeletalData::PostLoad

Plugins/Experimental/DynamicWind/Source/DynamicWind/Public/DynamicWindSkeletalData.h, строка 108 · prototype

```
void UDynamicWindSkeletalData::PostLoad()
```

[Разбор связанной реализации](symbols-0233.md#sym-232967)

