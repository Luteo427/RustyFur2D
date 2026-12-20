# Записи 1175001–1176000

[По модулям](README.md) · [Предыдущий том](symbols-1175.md) · [Следующий том](symbols-1177.md)

<a id="sym-1175001"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::WaitForIdle

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 704 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::WaitForIdle(double EndTimeSeconds)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174496)

Комментарий исходника

```
Wait (joining in on the tick) until all currently monitored paths have been scanned.
```

<a id="sym-1175002"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 705 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsIdle() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174497)

<a id="sym-1175003"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnInitialSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 706 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnInitialSearchCompleted()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174480)

<a id="sym-1175004"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnAdditionalMountSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 707 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnAdditionalMountSearchCompleted()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174481)

<a id="sym-1175005"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 710 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait(TArrayView<FPathExistence> QueryPaths,bool bAddToAllowList,bool bForceRescan,bool bIgnoreDenyListScanFilters)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174508)

Комментарий исходника

```
Optionally set some scan properties for the given paths and then wait for their scans to finish.
```

<a id="sym-1175006"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsOnAllowList

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 713 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsOnAllowList(FStringView LocalAbsPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174516)

Комментарий исходника

```
Return whether the given path is allowed due to e.g. TrySetDirectoryProperties with IsOnAllowList.
```

<a id="sym-1175007"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsOnDenyList

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 715 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsOnDenyList(FStringView LocalAbsPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174517)

Комментарий исходника

```
Return whether the given path matches the deny list and has not been marked IgnoreDenyList.
```

<a id="sym-1175008"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 717 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsMonitored(FStringView LocalAbsPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174518)

Комментарий исходника

```
Return whether the path should or has been scanned because it is on the AllowList and not on the DenyList.
```

<a id="sym-1175009"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsCacheWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 719 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsCacheWriteEnabled() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174519)

Комментарий исходника

```
Return whether the discovery cache can be written.
```

<a id="sym-1175010"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 721 · prototype

```
SIZE_T UE::AssetDataGather::Private::FAssetDataDiscovery::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174521)

Комментарий исходника

```
Return the memory used by *this. sizeof(*this) is not included.
```

<a id="sym-1175011"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::AddMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 728 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::AddMountPoint(const FString & LocalAbsPath,FStringView LongPackageName,bool & bOutAlreadyExisted)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174527)

Комментарий исходника

```
Register the given LocalAbsPath/LongPackageName pair that came from FPackageName's list of mount points as
a mountpoint to track. Will not be scanned until allow listed.
```

<a id="sym-1175012"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::RemoveMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 730 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::RemoveMountPoint(const FString & LocalAbsPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174529)

Комментарий исходника

```
Remove the mountpoint because FPackageName has removed it.
```

<a id="sym-1175013"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 732 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::PrioritizeSearchPath(const FString & LocalAbsPath,EPriority Priority)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174512)

Комментарий исходника

```
Raise the priority until completion of scans of the given path and its subdirs.
```

<a id="sym-1175014"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TrySetDirectoryProperties

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 734 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::TrySetDirectoryProperties(const FString & LocalAbsPath,const FSetPathProperties & Properties,bool bConfirmedExists)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174514)

Комментарий исходника

```
Set properties on the directory, called when files are requested to be on an allow/deny list or rescanned.
```

<a id="sym-1175015"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnDirectoryCreated

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 737 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnDirectoryCreated(FStringView LocalAbsPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174531)

Комментарий исходника

```
Event called from the directory watcher when a directory is created. It will be scanned if IsMonitored.
```

<a id="sym-1175016"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnFilesCreated

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 739 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnFilesCreated(TConstArrayView<FString> LocalAbsPaths)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174532)

Комментарий исходника

```
Event called from the directory watcher when files are created. Each will be reported if IsMonitored.
```

<a id="sym-1175017"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindContainingMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 743 · prototype

```
FMountDir * UE::AssetDataGather::Private::FAssetDataDiscovery::FindContainingMountPoint(FStringView LocalAbsPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174534)

Комментарий исходника

```
Find the MountDir with a root that contains LocalAbsPath, finding the lowest child if there are multiple.
```

<a id="sym-1175018"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindContainingMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 744 · prototype

```
const FMountDir * UE::AssetDataGather::Private::FAssetDataDiscovery::FindContainingMountPoint(FStringView LocalAbsPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174535)

<a id="sym-1175019"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 746 · prototype

```
FMountDir * UE::AssetDataGather::Private::FAssetDataDiscovery::FindMountPoint(FStringView LocalAbsPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174536)

Комментарий исходника

```
Find the mountpoint with the given root.
```

<a id="sym-1175020"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindOrAddMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 751 · prototype

```
FMountDir & UE::AssetDataGather::Private::FAssetDataDiscovery::FindOrAddMountPoint(FStringView LocalAbsPath,FStringView LongPackageName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174537)

Комментарий исходника

```
Find the mountpoint with the given root, creating it if it does not already exist.
Handle registration of child mountdirs.
```

<a id="sym-1175021"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindLowerBoundMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 753 · prototype

```
int32 UE::AssetDataGather::Private::FAssetDataDiscovery::FindLowerBoundMountPoint(FStringView LocalAbsPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174538)

Комментарий исходника

```
Execute the search on the sorted-by-path mountdirs, returning the first mountdir with root >= the given path.
```

<a id="sym-1175022"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 756 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal(bool bTickAll)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174482)

Комментарий исходника

```
Run the tick, either called from the async Run or called on thread from a thread executing a synchronous wait.
```

<a id="sym-1175023"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::UpdateAll

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 758 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::UpdateAll(TArray<FScanDirAndParentData> & OutScanRequests)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174491)

Комментарий исходника

```
Update all incomplete ScanDirs under all MountDirs and add any that need to be scanned to OutScanRequests.
```

<a id="sym-1175024"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 760 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle(bool bInIdle)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174492)

Комментарий исходника

```
Mark whether this discoverer has finished and is idle. Update properties dependent upon the idle state.
```

<a id="sym-1175025"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 761 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle(bool bInIdle,double & TickStartTime)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174493)

<a id="sym-1175026"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::AddDiscovered

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 764 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::AddDiscovered(FStringView DirAbsPath,FStringView DirPackagePath,TConstArrayView<FDiscoveredPathData> SubDirs,TConstArrayView<FDiscoveredPathData> Files)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174540)

Комментарий исходника

```
Store the given discovered files and directories in the results.
```

<a id="sym-1175027"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::AddDiscoveredFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 767 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::AddDiscoveredFile(FDiscoveredPathData && File)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174541)

Комментарий исходника

```
Store the given specially reported single file in the results.
```

<a id="sym-1175028"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::GetFileType

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 774 · prototype

```
EGatherableFileType UE::AssetDataGather::Private::FAssetDataDiscovery::GetFileType(FStringView FilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174542)

Комментарий исходника

```
For a given file path, determine the type it should be gathered as.
For Verse files, this does _not_ verify the file matches Verse naming conventions, and you probably want to call
`DoesPathContainInvalidCharacters` instead.
```

<a id="sym-1175029"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnFileCreated

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 777 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnFileCreated(const FString & LocalPaths)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174533)

Комментарий исходника

```
Handle the actions necessary for a single created file.
```

<a id="sym-1175030"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TrySetDirectoryPropertiesInternal

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 779 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::TrySetDirectoryPropertiesInternal(FPathExistence & QueryPath,const FSetPathProperties & Properties)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174515)

Комментарий исходника

```
Helper for TrySetDirectoryProperties, called from within the critical section.
```

<a id="sym-1175031"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::AddMountPointInternal

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 782 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::AddMountPointInternal(const FString & LocalAbsPath,FStringView LongPackageName,bool & bOutAlreadyExisted)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174528)

Комментарий исходника

```
Add the given path as a MountPoint and update child registrations.
```

<a id="sym-1175032"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::RemoveMountPointInternal

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 784 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::RemoveMountPointInternal(const FString & LocalAbsPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174530)

Комментарий исходника

```
Remove the given path as a MountPoint and update child registrations.
```

<a id="sym-1175033"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 787 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::Shrink()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174526)

Комментарий исходника

```
Minimize memory usage in the buffers used during gathering.
```

<a id="sym-1175034"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FScopedPause::FScopedPause

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 792 · prototype

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FScopedPause::FScopedPause(const FAssetDataDiscovery & InOwner)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174475)

<a id="sym-1175035"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FScopedPause::~FScopedPause

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 793 · prototype

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FScopedPause::~FScopedPause()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174476)

<a id="sym-1175036"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirectoryResult::FDirectoryResult

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 862 · prototype

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FDirectoryResult::FDirectoryResult(FStringView InDirAbsPath,TConstArrayView<FDiscoveredPathData> InFiles)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174543)

<a id="sym-1175037"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirectoryResult::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 865 · prototype

```
SIZE_T UE::AssetDataGather::Private::FAssetDataDiscovery::FDirectoryResult::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174525)

<a id="sym-1175038"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanData::Reset

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 922 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanData::Reset()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174522)

<a id="sym-1175039"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanData::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 923 · prototype

```
SIZE_T UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanData::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174523)

<a id="sym-1175040"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanBuffer::Reset

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 932 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanBuffer::Reset()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174524)

<a id="sym-1175041"></a>

## UE::AssetDataGather::Private::FGatherSettings::Initialize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 996 · prototype

```
void UE::AssetDataGather::Private::FGatherSettings::Initialize()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174363)

<a id="sym-1175042"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsInitialized

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 997 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsInitialized() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175062)

<a id="sym-1175043"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsAsyncEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 998 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsAsyncEnabled() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175063)

<a id="sym-1175044"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsGatherCacheReadEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 999 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsGatherCacheReadEnabled() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175064)

<a id="sym-1175045"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsGatherCacheWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1000 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsGatherCacheWriteEnabled() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175065)

<a id="sym-1175046"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheReadEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1001 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheReadEnabled() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175066)

<a id="sym-1175047"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1002 · prototype

```
EFeatureEnabled UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheWriteEnabled() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175067)

<a id="sym-1175048"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheInvalidateEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1003 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheInvalidateEnabled() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175068)

<a id="sym-1175049"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsPreloadGatherCache

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1004 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsPreloadGatherCache() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175069)

<a id="sym-1175050"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsPreloadDiscoveryCache

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1005 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsPreloadDiscoveryCache() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175070)

<a id="sym-1175051"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsGatherDependsData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1006 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsGatherDependsData() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175071)

<a id="sym-1175052"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsForceDependsGathering

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1007 · prototype

```
bool UE::AssetDataGather::Private::FGatherSettings::IsForceDependsGathering() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175072)

<a id="sym-1175053"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetEditorGameScanMode

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1008 · prototype

```
EEditorGameScanMode UE::AssetDataGather::Private::FGatherSettings::GetEditorGameScanMode() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175073)

<a id="sym-1175054"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetCacheDirectory

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1009 · prototype

```
FString UE::AssetDataGather::Private::FGatherSettings::GetCacheDirectory() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175074)

<a id="sym-1175055"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetCacheBaseFilename

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1010 · prototype

```
const FString & UE::AssetDataGather::Private::FGatherSettings::GetCacheBaseFilename() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175075)

<a id="sym-1175056"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetLegacyCacheBaseFilename

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1011 · prototype

```
const FString & UE::AssetDataGather::Private::FGatherSettings::GetLegacyCacheBaseFilename() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175076)

<a id="sym-1175057"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetAssetRegistryCacheRootFolder

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1012 · prototype

```
const FString & UE::AssetDataGather::Private::FGatherSettings::GetAssetRegistryCacheRootFolder() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175077)

<a id="sym-1175058"></a>

## UE::AssetDataGather::Private::FGatherSettings::FindShardedCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1013 · prototype

```
TArray<FString> UE::AssetDataGather::Private::FGatherSettings::FindShardedCacheFiles() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174370)

<a id="sym-1175059"></a>

## UE::AssetDataGather::Private::FGatherSettings::FindLegacyShardedCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1014 · prototype

```
TArray<FString> UE::AssetDataGather::Private::FGatherSettings::FindLegacyShardedCacheFiles() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174371)

<a id="sym-1175060"></a>

## UE::AssetDataGather::Private::CleanupOrphanedCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1039 · prototype

```
void UE::AssetDataGather::Private::CleanupOrphanedCacheFiles(const FString & CacheBaseFilename,ECacheCleanupContext Context)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174369)

<a id="sym-1175061"></a>

## UE::AssetDataGather::Private::DoesPathContainInvalidCharacters

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1042 · prototype

```
bool UE::AssetDataGather::Private::DoesPathContainInvalidCharacters(const EGatherableFileType FileType,FStringView FilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174710)

Комментарий исходника

```
Checks if the given path, for a given file type, matches the naming conventions for said type.
```

<a id="sym-1175062"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsInitialized

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1048 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsInitialized() const
```

AST · строки 1048–1051

```
1050 Возвращает bInitialized
```

<a id="sym-1175063"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsAsyncEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1053 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsAsyncEnabled() const
```

AST · строки 1053–1056

```
1055 Возвращает bAsyncEnabled
```

<a id="sym-1175064"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsGatherCacheReadEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1058 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsGatherCacheReadEnabled() const
```

AST · строки 1058–1061

```
1060 Возвращает bGatherCacheReadEnabled
```

<a id="sym-1175065"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsGatherCacheWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1063 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsGatherCacheWriteEnabled() const
```

AST · строки 1063–1066

```
1065 Возвращает bGatherCacheWriteEnabled
```

<a id="sym-1175066"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheReadEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1068 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheReadEnabled() const
```

AST · строки 1068–1071

```
1070 Возвращает bDiscoveryCacheReadEnabled
```

<a id="sym-1175067"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1073 · function

```
EFeatureEnabled UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheWriteEnabled() const
```

AST · строки 1073–1076

```
1075 Возвращает DiscoveryCacheWriteEnabled
```

<a id="sym-1175068"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheInvalidateEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1078 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsDiscoveryCacheInvalidateEnabled() const
```

AST · строки 1078–1081

```
1080 Возвращает bDiscoveryCacheInvalidateEnabled
```

<a id="sym-1175069"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsPreloadGatherCache

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1083 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsPreloadGatherCache() const
```

AST · строки 1083–1086

```
1085 Возвращает bGatherCacheReadEnabled && bPreloadGatherCache
```

<a id="sym-1175070"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsPreloadDiscoveryCache

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1088 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsPreloadDiscoveryCache() const
```

AST · строки 1088–1091

```
1090 Возвращает IsDiscoveryCacheReadEnabled() && bPreloadGatherCache
```

<a id="sym-1175071"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsGatherDependsData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1093 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsGatherDependsData() const
```

AST · строки 1093–1096

```
1095 Возвращает bGatherDependsData
```

<a id="sym-1175072"></a>

## UE::AssetDataGather::Private::FGatherSettings::IsForceDependsGathering

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1098 · function

```
bool UE::AssetDataGather::Private::FGatherSettings::IsForceDependsGathering() const
```

AST · строки 1098–1101

```
1100 Возвращает bForceDependsGathering
```

<a id="sym-1175073"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetEditorGameScanMode

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1103 · function

```
EEditorGameScanMode UE::AssetDataGather::Private::FGatherSettings::GetEditorGameScanMode() const
```

AST · строки 1103–1106

```
1105 Возвращает EditorGameScanMode
```

<a id="sym-1175074"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetCacheDirectory

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1108 · function

```
FString UE::AssetDataGather::Private::FGatherSettings::GetCacheDirectory() const
```

AST · строки 1108–1111

```
1110 Возвращает GetAssetRegistryCacheRootFolder() / TEXT("CachedAssetRegistry")
```

<a id="sym-1175075"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetCacheBaseFilename

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1113 · function

```
const FString & UE::AssetDataGather::Private::FGatherSettings::GetCacheBaseFilename() const
```

Границы Ctags · строки 1113–1116

```
1115 Возвращает CacheBaseFilename
```

<a id="sym-1175076"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetLegacyCacheBaseFilename

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1118 · function

```
const FString & UE::AssetDataGather::Private::FGatherSettings::GetLegacyCacheBaseFilename() const
```

Границы Ctags · строки 1118–1121

```
1120 Возвращает LegacyCacheBaseFilename
```

<a id="sym-1175077"></a>

## UE::AssetDataGather::Private::FGatherSettings::GetAssetRegistryCacheRootFolder

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1123 · function

```
const FString & UE::AssetDataGather::Private::FGatherSettings::GetAssetRegistryCacheRootFolder() const
```

Границы Ctags · строки 1123–1126

```
1125 Возвращает AssetRegistryCacheRootFolder
```

<a id="sym-1175078"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::IsAssetPackageDataGatherEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1127 · function

```
bool UE::AssetDataGather::Private::FFileReadScheduler::IsAssetPackageDataGatherEnabled() const
```

AST · строки 1127–1130

```
1129 Возвращает bGatherAssetPackageData
```

<a id="sym-1175079"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::IsDependsDataGatherEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 1131 · function

```
bool UE::AssetDataGather::Private::FFileReadScheduler::IsDependsDataGatherEnabled() const
```

AST · строки 1131–1134

```
1133 Возвращает bGatherDependsData
```

<a id="sym-1175080"></a>

## UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::FAssetObjectNameKeyFuncs

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 16 · function

```
UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::FAssetObjectNameKeyFuncs(const FAssetDataMap & InOwner)
```

AST · строки 16–19

```
17 Инициализирует — : Owner(&InOwner)
18 Пустое тело функции.
```

<a id="sym-1175081"></a>

## UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::GetInvalidElement

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 20 · function

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::GetInvalidElement()
```

AST · строки 20–23

```
22 Возвращает AssetDataPtrIndexInvalid
```

<a id="sym-1175082"></a>

## UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::IsInvalid

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 24 · function

```
bool UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::IsInvalid(FAssetDataPtrIndex Value)
```

Результат определяет оператор == для левого операнда Value и правого операнда AssetDataPtrIndexInvalid.

AST · строки 24–27

```
26 Возвращает Value == AssetDataPtrIndexInvalid
```

<a id="sym-1175083"></a>

## UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::GetTypeHash

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 28 · function

```
uint32 UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::GetTypeHash(FAssetDataPtrIndex Value)
```

Возвращает результат Owner->AssetByObjectNameValueToTypeHash с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Owner->AssetByObjectNameValueToTypeHash(Value)
```

<a id="sym-1175084"></a>

## UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::GetTypeHash

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 32 · function

```
uint32 UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::GetTypeHash(const FCachedAssetKey & Key)
```

Возвращает результат UE::AssetRegistry::Private::GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает UE::AssetRegistry::Private::GetTypeHash(Key)
```

<a id="sym-1175085"></a>

## UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::Matches

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 36 · function

```
bool UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::Matches(FAssetDataPtrIndex A,FAssetDataPtrIndex B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 36–39

```
38 Возвращает A == B
```

<a id="sym-1175086"></a>

## UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::Matches

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 40 · function

```
bool UE::AssetRegistry::Private::FAssetObjectNameKeyFuncs::Matches(FAssetDataPtrIndex Value,const FCachedAssetKey & Key)
```

Возвращает результат Owner->AssetByObjectNameValueMatches с аргументами Value, Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Owner->AssetByObjectNameValueMatches(Value, Key)
```

<a id="sym-1175087"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FAssetDataMap

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 48 · function

```
UE::AssetRegistry::Private::FAssetDataMap::FAssetDataMap()
```

AST · строки 48–51

```
50 Вызывает AssetByObjectName.Reset(new FAssetObjectNameSet(FAssetObjectNameKeyFuncs(*this)))
```

<a id="sym-1175088"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FAssetDataMap

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 53 · function

```
UE::AssetRegistry::Private::FAssetDataMap::FAssetDataMap(FAssetDataMap && Other)
```

AST · строки 53–58

```
56 Вызывает AssetByObjectName.Reset(new FAssetObjectNameSet(FAssetObjectNameKeyFuncs(*this)))
57 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1175089"></a>

## UE::AssetRegistry::Private::FAssetDataMap::operator =

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 60 · function

```
FAssetDataMap & UE::AssetRegistry::Private::FAssetDataMap::operator =(FAssetDataMap && Other)
```

Границы Ctags · строки 60–74

```
65 Вызывает Swap(AssetByObjectName, Other.AssetByObjectName)
67 Вызывает AssetByObjectName->SetKeyFuncs(FAssetObjectNameKeyFuncs(*this))
68 Вызывает Other.AssetByObjectName->SetKeyFuncs(FAssetObjectNameKeyFuncs(Other))
69 Вызывает Swap(AssetDatas, Other.AssetDatas)
70 Вызывает Swap(FreeIndex, Other.FreeIndex)
71 Вызывает Swap(NumFree, Other.NumFree)
73 Возвращает *this
```

<a id="sym-1175090"></a>

## UE::AssetRegistry::Private::FAssetDataMap::~FAssetDataMap

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 76 · prototype

```
UE::AssetRegistry::Private::FAssetDataMap::~FAssetDataMap()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1175091"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Empty

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 78 · function

```
void UE::AssetRegistry::Private::FAssetDataMap::Empty(int32 ReservedSize)
```

AST · строки 78–84

```
80 Вызывает AssetDatas.Empty(ReservedSize)
81 Вызывает AssetByObjectName->Empty(ReservedSize)
82 Записывает в FreeIndex значение AssetDataPtrIndexInvalid
83 Записывает в NumFree значение 0
```

<a id="sym-1175092"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Add

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 86 · function

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetDataMap::Add(FAssetData * AssetData,bool * bAlreadyInSet)
```

AST · строки 86–120

```
88 Вызывает checkf(IsAligned(AssetData, 4), TEXT("Pointers stored in FAssetDataMap must be 4-byte aligned, because we set the low bits to indicate the data in our containers is not an added pointer."))
91 Объявляет — FCachedAssetKey Key(AssetData);
92 Объявляет — uint32 HashKey = GetTypeHash(Key);
93 Объявляет — const FAssetDataPtrIndex* ExistingValue = AssetByObjectName->FindByHash(HashKey, Key);
94 Если (ExistingValue)
96   Если (bAlreadyInSet)
98     Записывает в *bAlreadyInSet значение true
100   Возвращает *ExistingValue
103 Объявляет — FAssetDataPtrIndex AssignedIndex = AssetDataPtrIndexInvalid;
104 Если (FreeIndex != AssetDataPtrIndexInvalid)
106   Записывает в AssignedIndex значение PopFreeIndex()
107   Записывает в AssetDatas[AssignedIndex] значение AssetData
109 Иначе
111   Записывает в AssignedIndex значение AssetDatas.Add(AssetData)
113 Вызывает AssetByObjectName->AddByHash(HashKey, AssignedIndex)
115 Если (bAlreadyInSet)
117   Записывает в *bAlreadyInSet значение false
119 Возвращает AssignedIndex
```

<a id="sym-1175093"></a>

## UE::AssetRegistry::Private::FAssetDataMap::AddKeyLookup

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 122 · function

```
void UE::AssetRegistry::Private::FAssetDataMap::AddKeyLookup(FAssetData * AssetData,FAssetDataPtrIndex AssetIndex,bool * bAlreadyInSet)
```

AST · строки 122–145

```
124 Вызывает checkf(IsAligned(AssetData, 4), TEXT("Pointers stored in FAssetDataMap must be 4-byte aligned, because we set the low bits to indicate the data in our containers is not an added pointer."))
127 Объявляет — FCachedAssetKey Key(AssetData);
128 Объявляет — uint32 HashKey = GetTypeHash(Key);
129 Объявляет — const FAssetDataPtrIndex* ExistingValue = AssetByObjectName->FindByHash(HashKey, Key);
130 Если (ExistingValue)
132   Если (bAlreadyInSet)
134     Записывает в *bAlreadyInSet значение true
136   Завершает вызов без значения
139 Вызывает AssetByObjectName->AddByHash(HashKey, AssetIndex)
141 Если (bAlreadyInSet)
143   Записывает в *bAlreadyInSet значение false
```

<a id="sym-1175094"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Remove

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 147 · function

```
int32 UE::AssetRegistry::Private::FAssetDataMap::Remove(const FCachedAssetKey & Key)
```

AST · строки 147–160

```
149 Объявляет — uint32 HashKey = GetTypeHash(Key);
150 Объявляет — const FAssetDataPtrIndex* ExistingValue = AssetByObjectName->FindByHash(HashKey, Key);
151 Если (!ExistingValue)
153   Возвращает 0
155 Объявляет — FAssetDataPtrIndex ExistingIndex = *ExistingValue;
156 Вызывает AssetByObjectName->RemoveByHash(HashKey, *ExistingValue)
158 Вызывает AddToFreeList(ExistingIndex)
159 Возвращает 1
```

<a id="sym-1175095"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 162 · function

```
void UE::AssetRegistry::Private::FAssetDataMap::Shrink()
```

Передаёт управление AssetDatas.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает AssetDatas.Shrink()
```

<a id="sym-1175096"></a>

## UE::AssetRegistry::Private::FAssetDataMap::RemoveOnlyKeyLookup

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 167 · function

```
int32 UE::AssetRegistry::Private::FAssetDataMap::RemoveOnlyKeyLookup(const FCachedAssetKey & Key)
```

AST · строки 167–177

```
169 Объявляет — uint32 HashKey = GetTypeHash(Key);
170 Объявляет — const FAssetDataPtrIndex* ExistingValue = AssetByObjectName->FindByHash(HashKey, Key);
171 Если (!ExistingValue)
173   Возвращает 0
175 Вызывает AssetByObjectName->RemoveByHash(HashKey, *ExistingValue)
176 Возвращает 1
```

<a id="sym-1175097"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Num

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 179 · function

```
int32 UE::AssetRegistry::Private::FAssetDataMap::Num() const
```

AST · строки 179–182

```
181 Возвращает AssetDatas.Num() - NumFree
```

<a id="sym-1175098"></a>

## UE::AssetRegistry::Private::FAssetDataMap::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 184 · function

```
SIZE_T UE::AssetRegistry::Private::FAssetDataMap::GetAllocatedSize() const
```

AST · строки 184–187

```
186 Возвращает AssetDatas.GetAllocatedSize() + sizeof(*AssetByObjectName) + AssetByObjectName->GetAllocatedSize()
```

<a id="sym-1175099"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Array

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 189 · function

```
TArray<FAssetData * > UE::AssetRegistry::Private::FAssetDataMap::Array() const
```

AST · строки 189–198

```
191 Объявляет — TArray<FAssetData*> Result;
192 Вызывает Result.Reserve(Num())
193 Перебор — for (FAssetData* AssetData : *this)
195   Вызывает Result.Add(AssetData)
197 Возвращает Result
```

<a id="sym-1175100"></a>

## UE::AssetRegistry::Private::FAssetDataMap::GetMaxIndex

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 200 · function

```
int32 UE::AssetRegistry::Private::FAssetDataMap::GetMaxIndex() const
```

Возвращает результат AssetDatas.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает AssetDatas.Num()
```

<a id="sym-1175101"></a>

## UE::AssetRegistry::Private::FAssetDataMap::IsValidId

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 205 · function

```
bool UE::AssetRegistry::Private::FAssetDataMap::IsValidId(FSetElementId SetId) const
```

AST · строки 205–209

```
207 Объявляет — int32 Index = SetId.AsInteger();
208 Возвращает 0 <= Index && Index < AssetDatas.Num() && IsInUse(AssetDatas[Index])
```

<a id="sym-1175102"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Get

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 211 · function

```
FAssetData * UE::AssetRegistry::Private::FAssetDataMap::Get(FSetElementId SetId) const
```

AST · строки 211–214

```
213 Возвращает AssetDatas[SetId.AsInteger()]
```

<a id="sym-1175103"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Contains

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 216 · function

```
bool UE::AssetRegistry::Private::FAssetDataMap::Contains(const FCachedAssetKey & Key) const
```

AST · строки 216–219

```
218 Возвращает FindId(Key) != AssetDataPtrIndexInvalid
```

<a id="sym-1175104"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Find

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 221 · function

```
FAssetData * const * UE::AssetRegistry::Private::FAssetDataMap::Find(const FCachedAssetKey & Key) const
```

AST · строки 221–225

```
223 Объявляет — FAssetDataPtrIndex AssetIndex = FindId(Key);
224 Возвращает AssetIndex != AssetDataPtrIndexInvalid ? &AssetDatas[AssetIndex] : nullptr
```

<a id="sym-1175105"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FindId

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 227 · function

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetDataMap::FindId(const FCachedAssetKey & Key) const
```

AST · строки 227–235

```
229 Объявляет — const uint32* StoredValue = AssetByObjectName->Find(Key);
230 Если (StoredValue)
232   Возвращает static_cast<FAssetDataPtrIndex>(*StoredValue)
234 Возвращает AssetDataPtrIndexInvalid
```

<a id="sym-1175106"></a>

## UE::AssetRegistry::Private::FAssetDataMap::operator []

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 237 · function

```
FAssetData * UE::AssetRegistry::Private::FAssetDataMap::operator [](FAssetDataPtrIndex AssetIndex) const
```

AST · строки 237–240

```
239 Возвращает AssetDatas[static_cast<int32>(AssetIndex)]
```

<a id="sym-1175107"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Enumerate

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 242 · function

```
void UE::AssetRegistry::Private::FAssetDataMap::Enumerate(TFunctionRef<bool (FAssetData & AssetData,FAssetDataPtrIndex AssetIndex)> Callback) const
```

AST · строки 242–259

```
245 Объявляет — FAssetData*const* Start = AssetDatas.GetData();
246 Объявляет — FAssetData*const* End = AssetDatas.GetData() + AssetDatas.Num();
247 Цикл — for (FAssetData*const* Current = Start; Current < End; ++Current)
249   Объявляет — FAssetData* AssetData = *Current;
250   Если (IsInUse(AssetData))
252     Объявляет — FAssetDataPtrIndex AssetIndex = static_cast<FAssetDataPtrIndex>(Current - Start);
253     Если (!Callback(*AssetData, AssetIndex))
255       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1175108"></a>

## UE::AssetRegistry::Private::FAssetDataMap::begin

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 261 · function

```
FAssetDataMap::FIterator UE::AssetRegistry::Private::FAssetDataMap::begin() const
```

Возвращает результат FIterator с аргументами *this, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает FIterator(*this, -1)
```

<a id="sym-1175109"></a>

## UE::AssetRegistry::Private::FAssetDataMap::end

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 266 · function

```
FAssetDataMap::FIterator UE::AssetRegistry::Private::FAssetDataMap::end() const
```

AST · строки 266–269

```
268 Возвращает FIterator(*this, AssetDatas.Num())
```

<a id="sym-1175110"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FIterator::FIterator

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 271 · function

```
UE::AssetRegistry::Private::FAssetDataMap::FIterator::FIterator(const FAssetDataMap & InOwner,int32 InIndex)
```

Границы Ctags с фрагментами · строки 271–279

```
275 Если (Index < 0)
277   Вызывает this->operator++()
```

<a id="sym-1175111"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator *

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 281 · function

```
FAssetData * UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator *() const
```

Возвращает результат индексирования Owner.AssetDatas значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Owner.AssetDatas.

Границы Ctags · строки 281–284

```
283 Возвращает Owner.AssetDatas[Index]
```

<a id="sym-1175112"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator ++

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 286 · function

```
FAssetDataMap::FIterator & UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator ++()
```

Границы Ctags · строки 286–294

```
288 Операция — ++Index
289 Цикл с условием — while (Index < Owner.AssetDatas.Num() && !Owner.IsInUse(Owner.AssetDatas[Index]))
291   Операция — ++Index
293 Возвращает *this
```

<a id="sym-1175113"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator !=

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 296 · function

```
bool UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator !=(const FIterator & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

Границы Ctags · строки 296–299

```
298 Возвращает Index != Other.Index
```

<a id="sym-1175114"></a>

## UE::AssetRegistry::Private::FAssetDataMap::IsInUse

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 301 · function

```
bool UE::AssetRegistry::Private::FAssetDataMap::IsInUse(const FAssetData * DataFromAssetDatas)
```

AST · строки 301–304

```
303 Возвращает (reinterpret_cast<const UPTRINT>(DataFromAssetDatas) & 0x1) == 0
```

<a id="sym-1175115"></a>

## UE::AssetRegistry::Private::FAssetDataMap::AddToFreeList

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 306 · function

```
void UE::AssetRegistry::Private::FAssetDataMap::AddToFreeList(FAssetDataPtrIndex Index)
```

AST · строки 306–314

```
308 Операция — static_assert(sizeof(UPTRINT) > sizeof(FAssetDataPtrIndex), "We assume we can fit the entire FAssetDataPtrIndex, plus one additional bit, into a UPTRINT");
310 Объявляет — UPTRINT& IntValue = reinterpret_cast<UPTRINT&>(AssetDatas[Index]);
311 Записывает в IntValue значение 0x1 | (static_cast<UPTRINT>(FreeIndex) << 1)
312 Записывает в FreeIndex значение Index
313 Операция — ++NumFree
```

<a id="sym-1175116"></a>

## UE::AssetRegistry::Private::FAssetDataMap::PopFreeIndex

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 316 · function

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetDataMap::PopFreeIndex()
```

AST · строки 316–323

```
318 Объявляет — FAssetDataPtrIndex Result = FreeIndex;
319 Объявляет — const UPTRINT& IntValue = reinterpret_cast<const UPTRINT&>(AssetDatas[FreeIndex]);
320 Записывает в FreeIndex значение static_cast<FAssetDataPtrIndex>(IntValue >> 1)
321 Операция — --NumFree
322 Возвращает Result
```

<a id="sym-1175117"></a>

## UE::AssetRegistry::Private::FAssetDataMap::AssetByObjectNameValueToTypeHash

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 325 · function

```
uint32 UE::AssetRegistry::Private::FAssetDataMap::AssetByObjectNameValueToTypeHash(FAssetDataPtrIndex Value) const
```

AST · строки 325–337

```
327 Если (static_cast<uint32>(AssetDatas.Num()) <= Value)
329   Возвращает 0
331 Объявляет — const FAssetData* AssetData = AssetDatas[static_cast<int32>(Value)];
332 Если (!IsInUse(AssetData))
334   Возвращает 0
336 Возвращает GetTypeHash(FCachedAssetKey(AssetData))
```

<a id="sym-1175118"></a>

## UE::AssetRegistry::Private::FAssetDataMap::AssetByObjectNameValueMatches

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 339 · function

```
bool UE::AssetRegistry::Private::FAssetDataMap::AssetByObjectNameValueMatches(FAssetDataPtrIndex Value,const FCachedAssetKey & Key) const
```

AST · строки 339–355

```
341 Если (static_cast<uint32>(AssetDatas.Num()) <= Value)
343   Возвращает false
345 Объявляет — FAssetData* AssetData = AssetDatas[static_cast<int32>(Value)];
346 Если (IsInUse(AssetData))
348   Объявляет — FCachedAssetKey ExistingKey(AssetData);
349   Если (ExistingKey == Key)
351     Возвращает true
354 Возвращает false
```

<a id="sym-1175119"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::AddElement

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 357 · function

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::AddElement(FAssetDataOrArrayIndex & Array,FAssetDataPtrIndex AssetIndex)
```

AST · строки 357–389

```
359 Если (Array.IsEmptyList())
361   Записывает в Array значение FAssetDataOrArrayIndex::CreateAssetDataPtrIndex(AssetIndex)
363 Иначе
363   Если (Array.IsAssetDataPtrIndex())
365     Объявляет — int32 Index = AllocateArrayIndex();
366     Вызывает check(Arrays[Index].bArray)
367     Объявляет — TArray<FAssetDataPtrIndex>& IndirectArray = Arrays[Index].Array;
368     Вызывает IndirectArray.Add(Array.AsAssetDataPtrIndex())
369     Вызывает IndirectArray.Add(AssetIndex)
370     Записывает в Array значение FAssetDataOrArrayIndex::CreateArrayIndex(static_cast<FAssetDataArrayIndex>(Index))
372   Иначе
374     Вызывает check(Array.IsAssetDataArrayIndex())
375     Объявляет — int32 Index = static_cast<int32>(Array.AsAssetDataArrayIndex());
376     Если (Index < 0 || Arrays.Num() <= Index || !Arrays[Index].bArray)
378       Вызывает ensureMsgf(false, TEXT("Invalid Index %d passed as Array into AddElement. Valid values are [0, %d)."), Index, Arrays.Num())
381       Записывает в Array значение FAssetDataOrArrayIndex::CreateAssetDataPtrIndex(AssetIndex)
383     Иначе
385       Объявляет — TArray<FAssetDataPtrIndex>& IndirectArray = Arrays[Index].Array;
386       Вызывает IndirectArray.Add(AssetIndex)
```

<a id="sym-1175120"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::RemoveElement

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 391 · function

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::RemoveElement(FAssetDataOrArrayIndex & Array,FAssetDataPtrIndex AssetIndex)
```

AST · строки 391–446

```
393 Если (Array.IsEmptyList())
397 Иначе
397   Если (Array.IsAssetDataPtrIndex())
399     Объявляет — FAssetDataPtrIndex ExistingElement = Array.AsAssetDataPtrIndex();
400     Если (ExistingElement == AssetIndex)
403       Записывает в Array значение FAssetDataOrArrayIndex::CreateEmptyList()
405     Иначе
410   Иначе
412     Вызывает check(Array.IsAssetDataArrayIndex())
413     Объявляет — int32 Index = static_cast<int32>(Array.AsAssetDataArrayIndex());
414     Если (Index < 0 || Arrays.Num() <= Index || !Arrays[Index].bArray)
416       Вызывает ensureMsgf(false, TEXT("Invalid Index %d passed as Array into RemoveElement. Valid values are [0, %d)."), Index, Arrays.Num())
419       Записывает в Array значение FAssetDataOrArrayIndex::CreateEmptyList()
421     Иначе
423       Объявляет — TArray<FAssetDataPtrIndex>& IndirectArray = Arrays[Index].Array;
424       Вызывает IndirectArray.RemoveSwap(AssetIndex, EAllowShrinking::No)
425       Если (IndirectArray.Num() <= 1)
427         Если (IndirectArray.Num() == 1)
429           Записывает в Array значение FAssetDataOrArrayIndex::CreateAssetDataPtrIndex(IndirectArray[0])
431         Иначе
435           Записывает в Array значение FAssetDataOrArrayIndex::CreateEmptyList()
437         Вызывает IndirectArray.Empty()
438         Вызывает ReleaseArrayIndex(Index)
440       Иначе
```

<a id="sym-1175121"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::RemoveAllElements

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 448 · function

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::RemoveAllElements(FAssetDataOrArrayIndex & Array)
```

AST · строки 448–471

```
450 Если (Array.IsEmptyList())
454 Иначе
456   Если (Array.IsAssetDataArrayIndex())
458     Объявляет — int32 Index = static_cast<int32>(Array.AsAssetDataArrayIndex());
459     Если (Index < 0 || Arrays.Num() <= Index || !Arrays[Index].bArray)
461       Вызывает ensureMsgf(false, TEXT("Invalid Index %d passed as Array into RemoveAllElements. Valid values are [0, %d)."), Index, Arrays.Num())
464     Иначе
466       Вызывает ReleaseArrayIndex(Index)
469   Записывает в Array значение FAssetDataOrArrayIndex::CreateEmptyList()
```

<a id="sym-1175122"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::Iterate

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 473 · function

```
TConstArrayView<FAssetDataPtrIndex> UE::AssetRegistry::Private::FIndirectAssetDataArrays::Iterate(const FAssetDataOrArrayIndex * ArrayPtr) const
```

AST · строки 473–496

```
475 Если (!ArrayPtr || ArrayPtr->IsEmptyList())
477   Возвращает TConstArrayView<FAssetDataPtrIndex>()
479 Иначе
479   Если (ArrayPtr->IsAssetDataPtrIndex())
481     Операция — static_assert(FAssetDataOrArrayIndex::AssetDataType == 0, "We rely on the converted value for an FAssetDataOrArrayIndex to FAssetDataPtrIndex being the same bits so we can do a reinterpret_cast on the pointer.");
483     Объявляет — const FAssetDataPtrIndex* AssetIndexPtr = reinterpret_cast<const FAssetDataPtrIndex*>(ArrayPtr);
484     Возвращает TConstArrayView<FAssetDataPtrIndex>(AssetIndexPtr, 1)
486   Иначе
488     Вызывает check(ArrayPtr->IsAssetDataArrayIndex())
489     Объявляет — int32 Index = static_cast<int32>(ArrayPtr->AsAssetDataArrayIndex());
490     Если (Index < 0 || Arrays.Num() <= Index || !Arrays[Index].bArray)
492       Возвращает TConstArrayView<FAssetDataPtrIndex>()
494     Возвращает Arrays[Index].Array
```

<a id="sym-1175123"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 498 · function

```
SIZE_T UE::AssetRegistry::Private::FIndirectAssetDataArrays::GetAllocatedSize() const
```

AST · строки 498–509

```
500 Объявляет — SIZE_T Result = Arrays.GetAllocatedSize();
501 Перебор — for (const FArrayOrNextIndex& ArrayOrNextIndex : Arrays)
503   Если (ArrayOrNextIndex.bArray)
505     Обновляет Result операцией += с ArrayOrNextIndex.Array.GetAllocatedSize()
508 Возвращает Result
```

<a id="sym-1175124"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::Empty

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 511 · function

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::Empty()
```

Передаёт управление Arrays.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает Arrays.Empty()
```

<a id="sym-1175125"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 516 · function

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::Shrink()
```

Передаёт управление Arrays.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает Arrays.Shrink()
```

<a id="sym-1175126"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::AllocateArrayIndex

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 521 · function

```
int32 UE::AssetRegistry::Private::FIndirectAssetDataArrays::AllocateArrayIndex()
```

AST · строки 521–541

```
523 Объявляет — int32 Index;
524 Если (FreeList != UnusedIndex)
526   Записывает в Index значение static_cast<int32>(FreeList)
527   Вызывает check(0 <= Index && Index < Arrays.Num())
528   Записывает в FreeList значение Arrays[Index].NextIndex
530 Иначе
532   Записывает в Index значение Arrays.Num()
533   Вызывает Arrays.Emplace()
535 Объявляет — FArrayOrNextIndex& ArrayOrNextIndex = Arrays[Index];
536 Вызывает check(!ArrayOrNextIndex.bArray)
537 Записывает в ArrayOrNextIndex.bArray значение true
538 Операция — new (&ArrayOrNextIndex.Array) TArray<FAssetDataPtrIndex>()
540 Возвращает Index
```

<a id="sym-1175127"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::ReleaseArrayIndex

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 543 · function

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::ReleaseArrayIndex(int32 Index)
```

AST с фрагментами · строки 543–557

```
545 Если (Index < 0 || Arrays.Num() <= Index || !Arrays[Index].bArray)
547   Вызывает ensureMsgf(false, TEXT("Invalid Index %d passed. Arrays.Num() == %d. Arrays[Index].bArray == %s"), Index, Arrays.Num(), 0 <= Index && Index < Arrays.Num() ? (Arrays[Index].bArray ? TEXT("true") : TEXT("false")) : TEXT("<Invalid>"))
550   Завершает вызов без значения
552 Объявляет — FArrayOrNextIndex& ArrayOrNextIndex = Arrays[Index];
553 Операция — ArrayOrNextIndex.Array.~TArray<FAssetDataPtrIndex>()
554 Записывает в ArrayOrNextIndex.bArray значение false
555 Записывает в ArrayOrNextIndex.NextIndex значение FreeList
556 Записывает в FreeList значение static_cast<uint32>(Index)
```

<a id="sym-1175128"></a>

## UE::AssetRegistry::Private::AssetRegistryPrivateGetTypeHash

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 563 · function

```
uint32 UE::AssetRegistry::Private::AssetRegistryPrivateGetTypeHash(FName Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает GetTypeHash(Key)
```

<a id="sym-1175129"></a>

## UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::FAssetPackageNameKeyFuncs

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 570 · function

```
UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::FAssetPackageNameKeyFuncs(const FAssetPackageNameMap & InOwner)
```

AST · строки 570–573

```
571 Инициализирует — : Owner(&InOwner)
572 Пустое тело функции.
```

<a id="sym-1175130"></a>

## UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::GetInvalidElement

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 574 · function

```
FAssetDataOrArrayIndex UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::GetInvalidElement()
```

Возвращает результат FAssetDataOrArrayIndex::CreateEmptyList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает FAssetDataOrArrayIndex::CreateEmptyList()
```

<a id="sym-1175131"></a>

## UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::IsInvalid

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 578 · function

```
bool UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::IsInvalid(FAssetDataOrArrayIndex Value)
```

Возвращает результат Value.IsEmptyList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает Value.IsEmptyList()
```

<a id="sym-1175132"></a>

## UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::GetTypeHash

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 582 · function

```
uint32 UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::GetTypeHash(FAssetDataOrArrayIndex Value)
```

Возвращает результат Owner->AssetOrArrayByPackageNameValueToTypeHash с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает Owner->AssetOrArrayByPackageNameValueToTypeHash(Value)
```

<a id="sym-1175133"></a>

## UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::GetTypeHash

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 586 · function

```
uint32 UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::GetTypeHash(FName Key)
```

Возвращает результат AssetRegistryPrivateGetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает AssetRegistryPrivateGetTypeHash(Key)
```

<a id="sym-1175134"></a>

## UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::Matches

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 590 · function

```
bool UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::Matches(FAssetDataOrArrayIndex A,FAssetDataOrArrayIndex B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 590–593

```
592 Возвращает A == B
```

<a id="sym-1175135"></a>

## UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::Matches

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 594 · function

```
bool UE::AssetRegistry::Private::FAssetPackageNameKeyFuncs::Matches(FAssetDataOrArrayIndex Value,FName PackageName)
```

Возвращает результат Owner->AssetOrArrayByPackageNameValueMatches с аргументами Value, PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает Owner->AssetOrArrayByPackageNameValueMatches(Value, PackageName)
```

<a id="sym-1175136"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FAssetPackageNameMap

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 602 · function

```
UE::AssetRegistry::Private::FAssetPackageNameMap::FAssetPackageNameMap(FAssetDataMap & InAssetDataMap,FIndirectAssetDataArrays & InIndirectAssetDataArrays)
```

AST · строки 602–607

```
603 Инициализирует — : AssetOrArrayByPackageName(new FAssetPackageNameSet(FAssetPackageNameKeyFuncs(*this))) , AssetDataMap(InAssetDataMap) , IndirectArrays(InIndirectAssetDataArrays)
606 Пустое тело функции.
```

<a id="sym-1175137"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::operator =

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 609 · function

```
FAssetPackageNameMap & UE::AssetRegistry::Private::FAssetPackageNameMap::operator =(FAssetPackageNameMap && Other)
```

Границы Ctags · строки 609–622

```
611 Вызывает Swap(AssetOrArrayByPackageName, Other.AssetOrArrayByPackageName)
614 Вызывает AssetOrArrayByPackageName->SetKeyFuncs(FAssetPackageNameKeyFuncs(*this))
615 Вызывает Other.AssetOrArrayByPackageName->SetKeyFuncs(FAssetPackageNameKeyFuncs(Other))
621 Возвращает *this
```

<a id="sym-1175138"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::~FAssetPackageNameMap

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 624 · function

```
UE::AssetRegistry::Private::FAssetPackageNameMap::~FAssetPackageNameMap()
```

Передаёт управление Empty с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает Empty(0)
```

<a id="sym-1175139"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Empty

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 629 · function

```
void UE::AssetRegistry::Private::FAssetPackageNameMap::Empty(int32 ReservedSize)
```

AST · строки 629–636

```
631 Перебор — for (FAssetDataOrArrayIndex DataOrArray : *AssetOrArrayByPackageName)
633   Вызывает IndirectArrays.RemoveAllElements(DataOrArray)
635 Вызывает AssetOrArrayByPackageName->Empty(ReservedSize)
```

<a id="sym-1175140"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 638 · function

```
void UE::AssetRegistry::Private::FAssetPackageNameMap::Shrink()
```

AST · строки 638–642

```
639 Пустое тело функции.
```

<a id="sym-1175141"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Add

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 644 · function

```
void UE::AssetRegistry::Private::FAssetPackageNameMap::Add(FName PackageName,FAssetDataPtrIndex AssetIndex)
```

AST · строки 644–673

```
646 Объявляет — uint32 PackageNameTypeHash = GetTypeHash(PackageName);
647 Объявляет — FAssetDataOrArrayIndex OldStoredValue;
648 Объявляет — const FAssetDataOrArrayIndex* OldPtr = AssetOrArrayByPackageName->FindByHash(PackageNameTypeHash, PackageName);
649 Если (OldPtr)
651   Записывает в OldStoredValue значение *OldPtr
653 Иначе
655   Записывает в OldStoredValue значение FAssetDataOrArrayIndex::CreateEmptyList()
658 Объявляет — FAssetDataOrArrayIndex NewStoredValue = OldStoredValue;
659 Вызывает IndirectArrays.AddElement(NewStoredValue, AssetIndex)
660 Если (NewStoredValue != OldStoredValue)
662   Если (!OldStoredValue.IsEmptyList())
664     Вызывает AssetOrArrayByPackageName->RemoveByHash(PackageNameTypeHash, OldStoredValue)
668   Если (ensure(!NewStoredValue.IsEmptyList()))
670     Вызывает AssetOrArrayByPackageName->AddByHash(PackageNameTypeHash, NewStoredValue)
```

<a id="sym-1175142"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Remove

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 675 · function

```
int32 UE::AssetRegistry::Private::FAssetPackageNameMap::Remove(FName PackageName,FAssetDataPtrIndex AssetIndex)
```

AST · строки 675–695

```
677 Объявляет — uint32 PackageNameTypeHash = GetTypeHash(PackageName);
678 Объявляет — const FAssetDataOrArrayIndex* OldPtr = AssetOrArrayByPackageName->FindByHash(PackageNameTypeHash, PackageName);
679 Если (OldPtr)
681   Объявляет — FAssetDataOrArrayIndex OldStoredValue = *OldPtr;
682   Объявляет — FAssetDataOrArrayIndex NewStoredValue = OldStoredValue;
683   Вызывает IndirectArrays.RemoveElement(NewStoredValue, AssetIndex)
684   Если (NewStoredValue != OldStoredValue)
686     Вызывает AssetOrArrayByPackageName->RemoveByHash(PackageNameTypeHash, OldStoredValue)
687     Если (!NewStoredValue.IsEmptyList())
689       Вызывает AssetOrArrayByPackageName->AddByHash(PackageNameTypeHash, NewStoredValue)
691     Возвращает 1
694 Возвращает 0
```

<a id="sym-1175143"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Num

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 697 · function

```
int32 UE::AssetRegistry::Private::FAssetPackageNameMap::Num() const
```

Возвращает результат AssetOrArrayByPackageName->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает AssetOrArrayByPackageName->Num()
```

<a id="sym-1175144"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 702 · function

```
SIZE_T UE::AssetRegistry::Private::FAssetPackageNameMap::GetAllocatedSize() const
```

AST · строки 702–705

```
704 Возвращает sizeof(*AssetOrArrayByPackageName) + AssetOrArrayByPackageName->GetAllocatedSize()
```

<a id="sym-1175145"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::GenerateKeyArray

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 707 · function

```
void UE::AssetRegistry::Private::FAssetPackageNameMap::GenerateKeyArray(TArray<FName> & OutKeys) const
```

AST · строки 707–717

```
709 Вызывает OutKeys.Reserve(OutKeys.Num() + Num())
710 Перебор — for (const FIteratorValue& Pair : *this)
712   Если (!Pair.Key.IsNone())
714     Вызывает OutKeys.Add(Pair.Key)
```

<a id="sym-1175146"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Find

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 719 · function

```
TOptional<TConstArrayView<FAssetDataPtrIndex>> UE::AssetRegistry::Private::FAssetPackageNameMap::Find(FName PackageName) const
```

AST · строки 719–727

```
721 Объявляет — const FAssetDataOrArrayIndex* DataOrArrayIndex = AssetOrArrayByPackageName->Find(PackageName);
722 Если (DataOrArrayIndex)
724   Возвращает TOptional<TConstArrayView<FAssetDataPtrIndex>>(IndirectArrays.Iterate(DataOrArrayIndex))
726 Возвращает TOptional<TConstArrayView<FAssetDataPtrIndex>>()
```

<a id="sym-1175147"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::Contains

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 729 · function

```
bool UE::AssetRegistry::Private::FAssetPackageNameMap::Contains(FName PackageName) const
```

AST · строки 729–732

```
731 Возвращает Find(PackageName).IsSet()
```

<a id="sym-1175148"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::begin

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 734 · function

```
FAssetPackageNameMap::FIterator UE::AssetRegistry::Private::FAssetPackageNameMap::begin() const
```

Возвращает результат FIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает FIterator(*this)
```

<a id="sym-1175149"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::end

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 739 · function

```
FAssetPackageNameMap::FIterationSentinel UE::AssetRegistry::Private::FAssetPackageNameMap::end() const
```

Возвращает результат FIterationSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает FIterationSentinel()
```

<a id="sym-1175150"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayByPackageNameValueToTypeHash

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 744 · function

```
uint32 UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayByPackageNameValueToTypeHash(FAssetDataOrArrayIndex Value) const
```

AST · строки 744–754

```
748 Объявляет — const FAssetData* AssetData = AssetOrArrayIndexToFirstAssetDataPtr(Value);
749 Если (!AssetData)
751   Возвращает 0
753 Возвращает GetTypeHash(AssetData->PackageName)
```

<a id="sym-1175151"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayByPackageNameValueMatches

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 756 · function

```
bool UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayByPackageNameValueMatches(FAssetDataOrArrayIndex Value,FName PackageName) const
```

AST · строки 756–768

```
758 Объявляет — TConstArrayView<FAssetDataPtrIndex> AssetIndexArray = IndirectArrays.Iterate(&Value);
760 Если (!AssetIndexArray.IsEmpty())
765   Возвращает AssetDataMap[AssetIndexArray[0]]->PackageName == PackageName
767 Возвращает false
```

<a id="sym-1175152"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayIndexToFirstAssetDataPtr

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 770 · function

```
FAssetData * UE::AssetRegistry::Private::FAssetPackageNameMap::AssetOrArrayIndexToFirstAssetDataPtr(FAssetDataOrArrayIndex DataOrArrayIndex) const
```

AST · строки 770–778

```
772 Объявляет — TConstArrayView<FAssetDataPtrIndex> AssetIndices = IndirectArrays.Iterate(&DataOrArrayIndex);
773 Если (AssetIndices.Num() > 0)
775   Возвращает AssetDataMap[AssetIndices[0]]
777 Возвращает nullptr
```

<a id="sym-1175153"></a>

## UE::AssetRegistry::Private::HashIter

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 784 · function

```
const FAssetPackageNameSet::FIterator & UE::AssetRegistry::Private::HashIter(const FAssetPackageNameSetIteratorBytes & HashIterBytes)
```

Границы Ctags · строки 784–787

```
786 Возвращает reinterpret_cast<const FAssetPackageNameSet::FIterator&>(HashIterBytes)
```

<a id="sym-1175154"></a>

## UE::AssetRegistry::Private::HashIter

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 789 · function

```
FAssetPackageNameSet::FIterator & UE::AssetRegistry::Private::HashIter(FAssetPackageNameSetIteratorBytes & HashIterBytes)
```

Границы Ctags · строки 789–795

```
791 Операция — static_assert(sizeof(FAssetPackageNameSetIteratorBytes) >= sizeof(FAssetPackageNameSet::FIterator) && alignof(FAssetPackageNameSetIteratorBytes) >= alignof(FAssetPackageNameSet::FIterator), "FAssetMapHashSetIteratorBytes is a forward declare proxy of FAssetMapHashSetIterator and has to be sized to handle it.");
794 Возвращает reinterpret_cast<FAssetPackageNameSet::FIterator&>(HashIterBytes)
```

<a id="sym-1175155"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::FIterator

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 797 · function

```
UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::FIterator(const FAssetPackageNameMap & InOwner)
```

Границы Ctags · строки 797–801

```
800 Операция — new (&HashIter(HashIterBytes)) FAssetPackageNameSet::FIterator(*Owner.AssetOrArrayByPackageName)
```

<a id="sym-1175156"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::~FIterator

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 803 · function

```
UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::~FIterator()
```

Границы Ctags · строки 803–806

```
805 Вызывает HashIter(HashIterBytes).~FIterator()
```

<a id="sym-1175157"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator *

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 808 · function

```
FAssetPackageNameMap::FIteratorValue UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator *() const
```

Границы Ctags · строки 808–817

```
810 Объявляет — FAssetDataOrArrayIndex Value = *HashIter(HashIterBytes);
813 Объявляет — FAssetData* AssetData = Owner.AssetOrArrayIndexToFirstAssetDataPtr(Value);
814 Объявляет — FIteratorValue Result;
815 Записывает в Result.Key значение AssetData ? AssetData->PackageName : NAME_None
816 Возвращает Result
```

<a id="sym-1175158"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator ++

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 819 · function

```
FAssetPackageNameMap::FIterator & UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator ++()
```

Границы Ctags · строки 819–823

```
821 Операция — ++HashIter(HashIterBytes)
822 Возвращает *this
```

<a id="sym-1175159"></a>

## UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator !=

Source/Runtime/AssetRegistry/Private/AssetDataMap.cpp, строка 825 · function

```
bool UE::AssetRegistry::Private::FAssetPackageNameMap::FIterator::operator !=(FIterationSentinel) const
```

Границы Ctags · строки 825–830

```
829 Возвращает HashIter(HashIterBytes) != FAssetPackageNameSet::FIterationSentinel()
```

<a id="sym-1175160"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::FRegisteredAssetDependencyGatherer

Source/Runtime/AssetRegistry/Private/AssetDependencyGatherer.cpp, строка 14 · function

```
UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::FRegisteredAssetDependencyGatherer()
```

AST · строки 14–19

```
15 Инициализирует — : GlobalListLink(this)
17 Вызывает GlobalListLink.LinkHead(GetRegisteredList())
18 Вызывает OnAssetDependencyGathererRegistered.Broadcast()
```

<a id="sym-1175161"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::~FRegisteredAssetDependencyGatherer

Source/Runtime/AssetRegistry/Private/AssetDependencyGatherer.cpp, строка 21 · function

```
UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::~FRegisteredAssetDependencyGatherer()
```

Передаёт управление GlobalListLink.Unlink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает GlobalListLink.Unlink()
```

<a id="sym-1175162"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GetRegisteredList

Source/Runtime/AssetRegistry/Private/AssetDependencyGatherer.cpp, строка 26 · function

```
TLinkedList<FRegisteredAssetDependencyGatherer * > * & UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GetRegisteredList()
```

Границы Ctags · строки 26–29

```
28 Возвращает GRegisteredAssetDependencyGathererList
```

<a id="sym-1175163"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::ForEach

Source/Runtime/AssetRegistry/Private/AssetDependencyGatherer.cpp, строка 31 · function

```
void UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::ForEach(TFunctionRef<void (FRegisteredAssetDependencyGatherer *)> Func)
```

AST · строки 31–37

```
33 Цикл — for (TLinkedList<FRegisteredAssetDependencyGatherer*>::TIterator It(GetRegisteredList()); It; It.Next())
35   Вызывает Func(*It)
```

<a id="sym-1175164"></a>

## UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GatherDependenciesForGatherer

Source/Runtime/AssetRegistry/Private/AssetDependencyGatherer.cpp, строка 44 · function

```
void UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::GatherDependenciesForGatherer(IAssetDependencyGatherer * GathererInterface,IAssetDependencyGatherer::FGatherDependenciesContext & Context,const char * InGathererClass) const
```

AST с фрагментами · строки 44–70

```
47 Записывает в Context.bInterfaceGatherDependenciesCalled значение false
48 Вызывает GathererInterface->GatherDependencies(Context)
50 Если (Context.bInterfaceGatherDependenciesCalled)
52   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // We call the deprecated implementation if we detect a call that directly ended in IAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext&) // This shows the IAssetDependencyGatherer we have is still using the old interface. GathererInterface->GatherDependencies(Context.AssetData, Context.AssetRegistryState, Context.CompileFilterFunc, Context.OutDependencies, Context.OutDependencyDirectories);
58   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!bCalledOnce)
63   Вызывает UE_LOGF(LogAssetRegistry, Warning, "%s is overriding a deprecated function, GatherDependencies(const FAssetData& , const FAssetRegistryState&, TArray&, TArray&). " "Override GatherDependencies that takes an FGatherDependenciesContext instead. " "Deprecation handling will be removed in a future version and your code will no longer compile.", InGathererClass)
67   Записывает в bCalledOnce значение true
```

<a id="sym-1175165"></a>

## IAssetDependencyGatherer::GatherDependencies

Source/Runtime/AssetRegistry/Private/AssetDependencyGatherer.cpp, строка 75 · function

```
void IAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

Выполняет присваивание Context.bInterfaceGatherDependenciesCalled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–80

```
79 Записывает в Context.bInterfaceGatherDependenciesCalled значение true
```

<a id="sym-1175166"></a>

## IAssetDependencyGatherer::GatherDependencies

Source/Runtime/AssetRegistry/Private/AssetDependencyGatherer.cpp, строка 82 · function

```
void IAssetDependencyGatherer::GatherDependencies(const FAssetData & AssetData,const FAssetRegistryState & AssetRegistryState,TFunctionRef<FARCompiledFilter (const FARFilter &)> CompileFilterFunc,TArray<FGathereredDependency> & OutDependencies,TArray<FString> & OutDependencyDirectories) const
```

AST · строки 82–85

```
84 Вызывает checkf(false, TEXT("Implement IAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext& Context) in your class, this class currently appears to not be implementing any."))
```

<a id="sym-1175167"></a>

## UE::AssetRegistry::LexToString

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 154 · function

```
FString UE::AssetRegistry::LexToString(EScanFlags Flags)
```

AST · строки 154–185

```
156 Объявляет — const TCHAR* Names[] = { TEXT("ForceRescan"), TEXT("IgnoreDenyListScanFilters"), TEXT("WaitForInMemoryObjects"), TEXT("IgnoreInvalidPathWarning") };
163 Если (Flags == EScanFlags::None)
165   Возвращает TEXT("None")
168 Объявляет — uint32 AllKnownFlags = (1 << (UE_ARRAY_COUNT(Names)+1)) - 1;
169 Вызывает ensureMsgf(EnumHasAllFlags((EScanFlags)AllKnownFlags, Flags), TEXT("LexToString(UE::AssetRegistry::EScanFlags) is missing some cases"))
171 Объявляет — TStringBuilder<256> Builder;
172 Цикл — for (uint32 i=0; i < UE_ARRAY_COUNT(Names); ++i)
174   Если (EnumHasAllFlags(Flags, (EScanFlags)(1 << i)))
176     Если (Builder.Len() != 0)
178       Операция — Builder << TEXT("|")
180     Операция — Builder << Names[i]
184 Возвращает Builder.ToString()
```

<a id="sym-1175168"></a>

## UE::AssetRegistry::Impl::IsDirectoryWatcherEnabled

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 223 · function

```
bool UE::AssetRegistry::Impl::IsDirectoryWatcherEnabled()
```

AST · строки 223–227

```
226 Возвращает !bDisableDirectoryWatcher && GIsEditor && !IsRunningCommandlet()
```

<a id="sym-1175169"></a>

## FAssetRegistryInterface::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 239 · function

```
void FAssetRegistryInterface::GetDependencies(FName InPackageName,TArray<FName> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ())
```

AST · строки 239–244

```
243 Вызывает IAssetRegistry::GetChecked().GetDependencies(InPackageName, OutDependencies, Category, Flags)
```

<a id="sym-1175170"></a>

## FAssetRegistryInterface::TryGetAssetByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 246 · function

```
UE::AssetRegistry::EExists FAssetRegistryInterface::TryGetAssetByObjectPath(const FSoftObjectPath & ObjectPath,FAssetData & OutAssetData) const
```

AST · строки 246–254

```
248 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
249 Если (!AssetRegistry)
251   Возвращает UE::AssetRegistry::EExists::Unknown
253 Возвращает AssetRegistry->TryGetAssetByObjectPath(ObjectPath, OutAssetData)
```

<a id="sym-1175171"></a>

## FAssetRegistryInterface::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 256 · function

```
UE::AssetRegistry::EExists FAssetRegistryInterface::TryGetAssetPackageData(FName PackageName,class FAssetPackageData & OutPackageData,bool bFailIfLockHeld) const
```

AST · строки 256–260

```
258 Объявляет — FName OutCorrectCasePackageName;
259 Возвращает TryGetAssetPackageData(PackageName, OutPackageData, OutCorrectCasePackageName, bFailIfLockHeld)
```

<a id="sym-1175172"></a>

## FAssetRegistryInterface::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 262 · function

```
UE::AssetRegistry::EExists FAssetRegistryInterface::TryGetAssetPackageData(FName PackageName,class FAssetPackageData & OutPackageData,FName & OutCorrectCasePackageName,bool bFailIfLockHeld) const
```

AST · строки 262–270

```
264 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
265 Если (!AssetRegistry)
267   Возвращает UE::AssetRegistry::EExists::Unknown
269 Возвращает AssetRegistry->TryGetAssetPackageData(PackageName, OutPackageData, OutCorrectCasePackageName, bFailIfLockHeld)
```

<a id="sym-1175173"></a>

## FAssetRegistryInterface::EnumerateAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 272 · function

```
bool FAssetRegistryInterface::EnumerateAssets(const FARFilter & Filter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 272–281

```
275 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
276 Если (!AssetRegistry)
278   Возвращает false
280 Возвращает AssetRegistry->EnumerateAssets(Filter, Callback, InEnumerateFlags)
```

<a id="sym-1175174"></a>

## FAssetRegistryInterface::RegisterOnAssetsAddedDelegate

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 283 · function

```
bool FAssetRegistryInterface::RegisterOnAssetsAddedDelegate(const TFunction<void (TConstArrayView<FAssetData>)> & Function,FDelegateHandle & OutHandle)
```

AST · строки 283–292

```
285 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
286 Если (!AssetRegistry)
288   Возвращает false
290 Записывает в OutHandle значение AssetRegistry->OnAssetsAdded().AddLambda(Function)
291 Возвращает true
```

<a id="sym-1175175"></a>

## FAssetRegistryInterface::UnregisterOnAssetsAddedDelegate

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 294 · function

```
bool FAssetRegistryInterface::UnregisterOnAssetsAddedDelegate(const FDelegateHandle & Handle)
```

AST · строки 294–302

```
296 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
297 Если (!AssetRegistry)
299   Возвращает false
301 Возвращает AssetRegistry->OnAssetsAdded().Remove(Handle)
```

<a id="sym-1175176"></a>

## FAssetRegistryInterface::RegisterOnAssetsRemovedDelegate

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 304 · function

```
bool FAssetRegistryInterface::RegisterOnAssetsRemovedDelegate(const TFunction<void (TConstArrayView<FAssetData>)> & Function,FDelegateHandle & OutHandle)
```

AST · строки 304–313

```
306 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
307 Если (!AssetRegistry)
309   Возвращает false
311 Записывает в OutHandle значение AssetRegistry->OnAssetsRemoved().AddLambda(Function)
312 Возвращает true
```

<a id="sym-1175177"></a>

## FAssetRegistryInterface::UnregisterOnAssetsRemovedDelegate

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 315 · function

```
bool FAssetRegistryInterface::UnregisterOnAssetsRemovedDelegate(const FDelegateHandle & Handle)
```

AST · строки 315–323

```
317 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
318 Если (!AssetRegistry)
320   Возвращает false
322 Возвращает AssetRegistry->OnAssetsRemoved().Remove(Handle)
```

<a id="sym-1175178"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 330 · prototype

```
DEFINE_LOG_CATEGORY(LogAssetRegistry)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1175179"></a>

## UE::AssetRegistry::DependsNode::FGatherDependencyDataScratchpad::Reset

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 355 · function

```
void UE::AssetRegistry::DependsNode::FGatherDependencyDataScratchpad::Reset()
```

AST · строки 355–360

```
357 Вызывает AssetNameToConstructDataMap.Reset()
358 Вызывает CachedDepToRedirect.Reset()
359 Вызывает ModifiedDependNodes.Reset()
```

<a id="sym-1175180"></a>

## UE::AssetRegistry::DependsNode::FGatherDependencyDataScratchpad::Shrink

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 362 · function

```
void UE::AssetRegistry::DependsNode::FGatherDependencyDataScratchpad::Shrink()
```

AST · строки 362–367

```
364 Вызывает AssetNameToConstructDataMap.Shrink()
365 Вызывает CachedDepToRedirect.Shrink()
366 Вызывает ModifiedDependNodes.Shrink()
```

<a id="sym-1175181"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConditionalLoadPremadeAssetRegistry

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 372 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ConditionalLoadPremadeAssetRegistry(UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext)
```

Передаёт управление AsyncConsumer.Wait с аргументами ScopeLock. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает AsyncConsumer.Wait(ScopeLock)
```

<a id="sym-1175182"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 377 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade(UAssetRegistryImpl & UARI,Impl::FEventContext & EventContext,Impl::FActiveMountEvents & ActiveMountEvents,FInterfaceWriteScopeLock & ProofOfWriteLock)
```

AST · строки 377–428

```
381 Объявляет — using namespace UE::AssetRegistry::Premade;
382 Если (!Premade::IsEnabled())
386   Записывает в bPreloadingComplete значение true
387   Завершает вызов без значения
390 Если (Premade::CanLoadAsync())
392   Объявляет — FPreloader::FConsumeFunction ConsumeFromAsyncThread = [this, &UARI](Premade::ELoadResult LoadResult, UE::AssetRegistry::Impl::FAssetProviderInitData&& StateInitData) { Impl::FEventContext EventContext; Impl::FActiveMountEvents ActiveMountEvents; { UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(UARI.InterfaceLock); AsyncConsumer.Consume(UARI, EventContext, ActiveMountEvents, InterfaceScopeLock, LoadResult, MoveTemp(StateInitData)); } UARI.Broadcast(EventContext); ActiveMountEvents.Broadcast(); };
405   Объявляет — auto ConsumeOnCurrentThread = [ConsumeFromAsyncThread](Premade::ELoadResult LoadResult, UE::AssetRegistry::Impl::FAssetProviderInitData&& StateInitData) mutable { Async(EAsyncExecution::TaskGraph, [LoadResult, StateInitData=MoveTemp(StateInitData), ConsumeFromAsyncThread=MoveTemp(ConsumeFromAsyncThread)]() mutable { ConsumeFromAsyncThread(LoadResult, MoveTemp(StateInitData)); }); };
415   Вызывает AsyncConsumer.PrepareForConsume()
416   Вызывает GPreloader.ConsumeOrDefer(MoveTemp(ConsumeOnCurrentThread), MoveTemp(ConsumeFromAsyncThread))
418 Иначе
420   Вызывает GPreloader.Consume( [this, &UARI, &EventContext, &ProofOfWriteLock, &ActiveMountEvents](Premade::ELoadResult LoadResult, UE::AssetRegistry::Impl::FAssetProviderInitData&& StateInitData) { LoadPremadeAssetRegistry(UARI, EventContext, ActiveMountEvents, ProofOfWriteLock, LoadResult, MoveTemp(StateInitData)); })
```

<a id="sym-1175183"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade::__anon4346b7b40102

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 394 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade::__anon4346b7b40102(Premade::ELoadResult LoadResult, UE::AssetRegistry::Impl::FAssetProviderInitData&& StateInitData)
```

Лямбда AST · строки 394–404

```
392 Захват лямбды — [this, &UARI]
395 Объявляет — Impl::FEventContext EventContext;
396 Объявляет — Impl::FActiveMountEvents ActiveMountEvents;
398 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(UARI.InterfaceLock);
399 Вызывает AsyncConsumer.Consume(UARI, EventContext, ActiveMountEvents, InterfaceScopeLock, LoadResult, MoveTemp(StateInitData))
402 Вызывает UARI.Broadcast(EventContext)
403 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175184"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade::__anon4346b7b40202

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 407 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade::__anon4346b7b40202(Premade::ELoadResult LoadResult, UE::AssetRegistry::Impl::FAssetProviderInitData&& StateInitData)
```

Лямбда AST · строки 407–413

```
405 Захват лямбды — [ConsumeFromAsyncThread]
408 Вызывает Async(EAsyncExecution::TaskGraph, [LoadResult, StateInitData=MoveTemp(StateInitData), ConsumeFromAsyncThread=MoveTemp(ConsumeFromAsyncThread)]() mutable { ConsumeFromAsyncThread(LoadResult, MoveTemp(StateInitData)); })
```

<a id="sym-1175185"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade::__anon4346b7b40202::__anon4346b7b40302

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 410 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade::__anon4346b7b40202::__anon4346b7b40302()
```

Лямбда AST · строки 410–412

```
408 Захват лямбды — [LoadResult, StateInitData=MoveTemp(StateInitData), ConsumeFromAsyncThread=MoveTemp(ConsumeFromAsyncThread)]
411 Вызывает ConsumeFromAsyncThread(LoadResult, MoveTemp(StateInitData))
```

<a id="sym-1175186"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade::__anon4346b7b40402

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 423 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade::__anon4346b7b40402(Premade::ELoadResult LoadResult, UE::AssetRegistry::Impl::FAssetProviderInitData&& StateInitData)
```

Лямбда AST · строки 423–426

```
421 Захват лямбды — [this, &UARI, &EventContext, &ProofOfWriteLock, &ActiveMountEvents]
424 Вызывает LoadPremadeAssetRegistry(UARI, EventContext, ActiveMountEvents, ProofOfWriteLock, LoadResult, MoveTemp(StateInitData))
```

<a id="sym-1175187"></a>

## GetChunkAvailabilityProgressType

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 432 · function

```
EChunkProgressReportingType::Type GetChunkAvailabilityProgressType(EAssetAvailabilityProgressReportingType::Type ReportType)
```

AST · строки 432–449

```
434 Объявляет — EChunkProgressReportingType::Type ChunkReportType;
435 Выбор ветви — switch (ReportType)
437   Ветка EAssetAvailabilityProgressReportingType::ETA
438     Записывает в ChunkReportType значение EChunkProgressReportingType::ETA
439     Выходит из ближайшего цикла или switch — break;
440   Ветка EAssetAvailabilityProgressReportingType::PercentageComplete
441     Записывает в ChunkReportType значение EChunkProgressReportingType::PercentageComplete
442     Выходит из ближайшего цикла или switch — break;
443   Ветка default
444     Записывает в ChunkReportType значение EChunkProgressReportingType::PercentageComplete
445     Вызывает UE_LOGF(LogAssetRegistry, Error, "Unsupported assetregistry report type: %i", (int)ReportType)
446     Выходит из ближайшего цикла или switch — break;
448 Возвращает ChunkReportType
```

<a id="sym-1175188"></a>

## GetDevelopmentAssetRegistryFilename

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 451 · function

```
const TCHAR * GetDevelopmentAssetRegistryFilename()
```

Возвращает результат TEXT с аргументами "DevelopmentAssetRegistry.bin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает TEXT("DevelopmentAssetRegistry.bin")
```

<a id="sym-1175189"></a>

## IAssetRegistry::K2_GetAssetByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 456 · function

```
FAssetData IAssetRegistry::K2_GetAssetByObjectPath(const FSoftObjectPath & ObjectPath,bool bIncludeOnlyOnDiskAssets,bool bSkipARFilteredAssets) const
```

Возвращает результат GetAssetByObjectPath с аргументами ObjectPath, bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает GetAssetByObjectPath(ObjectPath, bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets)
```

<a id="sym-1175190"></a>

## IAssetRegistry::InitializeSerializationOptions

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 461 · function

```
void IAssetRegistry::InitializeSerializationOptions(FAssetRegistrySerializationOptions & Options,const FString & PlatformIniName,UE::AssetRegistry::ESerializationTarget Target) const
```

AST · строки 461–481

```
465 Ветка препроцессора — #if WITH_EDITOR
466   Если (ITargetPlatformManagerModule* TargetPlatformManager = GetTargetPlatformManager())
468     Перебор — for (ITargetPlatform* TargetPlatform : TargetPlatformManager->GetActiveTargetPlatforms())
470       Если (TargetPlatform->IniPlatformName() == PlatformIniName)
472         Возвращает InitializeSerializationOptions(Options, TargetPlatform, Target)
478 Если (ensureMsgf(PlatformIniName.IsEmpty(), TEXT("Couldn't find TargetPlatform from ini `%s`"), *PlatformIniName))
479   Возвращает InitializeSerializationOptions(Options, nullptr, Target)
```

<a id="sym-1175191"></a>

## IAssetRegistry::FLoadPackageRegistryData::FLoadPackageRegistryData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 483 · function

```
IAssetRegistry::FLoadPackageRegistryData::FLoadPackageRegistryData(bool bInGetDependencies)
```

Границы Ctags · строки 483–486

```
485 Пустое тело функции.
```

<a id="sym-1175192"></a>

## IAssetRegistry::FLoadPackageRegistryData::~FLoadPackageRegistryData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 488 · prototype

```
IAssetRegistry::FLoadPackageRegistryData::~FLoadPackageRegistryData()
```

Явное объявление · строки 488–488

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1175193"></a>

## UAssetRegistry::UAssetRegistry

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 491 · function

```
UAssetRegistry::UAssetRegistry(const FObjectInitializer & ObjectInitializer)
```

AST · строки 491–494

```
492 Инициализирует — : Super(ObjectInitializer)
493 Пустое тело функции.
```

<a id="sym-1175194"></a>

## UAssetRegistryImpl::UAssetRegistryImpl

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 514 · function

```
UAssetRegistryImpl::UAssetRegistryImpl(const FObjectInitializer & ObjectInitializer)
```

AST · строки 514–539

```
515 Инициализирует — : Super(ObjectInitializer)
517 Вызывает SCOPED_BOOT_TIMING("UAssetRegistryImpl::UAssetRegistryImpl")
519 Объявляет — UE::AssetRegistry::Impl::FInitializeContext Context{ *this };
521 Если (HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(RF_ImmutableDefaultObject))
523   Вызывает check(UE::AssetRegistry::Private::IAssetRegistrySingleton::Singleton == nullptr && IAssetRegistryInterface::Default == nullptr)
524   Записывает в UE::AssetRegistry::Private::IAssetRegistrySingleton::Singleton значение this
525   Записывает в IAssetRegistryInterface::Default значение &GAssetRegistryInterface
529 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
530 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
531 Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, Context.InheritanceContext, Context.InheritanceBuffer)
534 Вызывает GuardedData.Initialize(InterfaceScopeLock, Context)
535 Вызывает InitializeEvents(Context)
537 Вызывает Broadcast(Context.Events)
538 Вызывает Context.ActiveMountEvents.Broadcast()
```

<a id="sym-1175195"></a>

## UAssetRegistryImpl::IsPathBeautificationNeeded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 541 · function

```
bool UAssetRegistryImpl::IsPathBeautificationNeeded(const FString & InAssetPath) const
```

AST · строки 541–544

```
543 Возвращает InAssetPath.Contains(FPackagePath::GetExternalActorsFolderName()) || InAssetPath.Contains(FPackagePath::GetExternalObjectsFolderName())
```

<a id="sym-1175196"></a>

## UE::AssetRegistry::FAssetRegistryImpl::FAssetRegistryImpl

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 549 · function

```
UE::AssetRegistry::FAssetRegistryImpl::FAssetRegistryImpl()
```

AST · строки 549–551

```
550 Пустое тело функции.
```

<a id="sym-1175197"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadPremadeAssetRegistry

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 553 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::LoadPremadeAssetRegistry(UAssetRegistryImpl & UARI,Impl::FEventContext & EventContext,Impl::FActiveMountEvents & ActiveMountEvents,FInterfaceWriteScopeLock & ProofOfWriteLock,Premade::ELoadResult LoadResult,Impl::FAssetProviderInitData && StateInitData)
```

AST · строки 553–664

```
557 Вызывает SCOPED_BOOT_TIMING("LoadPremadeAssetRegistry")
558 Вызывает UE_SCOPED_ENGINE_ACTIVITY("Loading premade asset registry")
560 Объявляет — const bool bEmitAssetEvents = GIsEditor;
562 Если (SerializationOptions.bSerializeAssetRegistry)
564   Вызывает SCOPED_BOOT_TIMING("LoadPremadeAssetRegistry_Main")
565   Если (LoadResult == Premade::ELoadResult::Succeeded)
567     Вызывает UARI.ActiveMountsLoader.InitialProviderReport(UARI, ActiveMountEvents, StateInitData)
569     Если (State.GetNumAssets() == 0)
573       Вызывает UARI.ActiveMountsLoader.InitialProviderConditionalRegister(UARI, ActiveMountEvents, StateInitData.ARState)
576       Записывает в State значение MoveTemp(StateInitData.ARState)
577       Вызывает CachePathsFromState(EventContext, State)
578       Если (bEmitAssetEvents)
580         Вызывает EventContext.AssetEvents.Reserve(State.GetNumAssets())
581         Вызывает State.EnumerateAllAssets([&EventContext](const FAssetData& AssetData) { EventContext.AssetEvents.Emplace(AssetData, UE::AssetRegistry::Impl::FEventContext::EEvent::Added); })
588     Иначе
596       Вызывает UARI.ActiveMountsLoader.InitialProviderOnReadyForRegister(UARI, ActiveMountEvents, Impl::EInitialProviderRegisterReason::EarlierState)
598       Вызывает UARI.ActiveMountsLoader.InitialProviderConditionalRegister(UARI, ActiveMountEvents, StateInitData.ARState)
601       Если (State.GetNumAssets() < StateInitData.ARState.GetNumAssets())
603         Объявляет — FAssetRegistryState ExistingState = MoveTemp(State);
604         Записывает в State значение MoveTemp(StateInitData.ARState)
605         Вызывает CachePathsFromState(EventContext, State)
606         Если (bEmitAssetEvents)
608           Вызывает EventContext.AssetEvents.Reserve(State.GetNumAssets())
609           Вызывает State.EnumerateAllAssets([&EventContext](const FAssetData& AssetData) { EventContext.AssetEvents.Emplace(AssetData, UE::AssetRegistry::Impl::FEventContext::EEvent::Added); })
615         Вызывает AppendState(EventContext, ExistingState)
617       Иначе
619         Вызывает AppendState(EventContext, StateInitData.ARState, FAssetRegistryState::EInitializationMode::OnlyUpdateNew, bEmitAssetEvents)
623     Вызывает UpdatePersistentMountPoints()
624     Записывает в State.bCookedGlobalAssetRegistryState значение true
626   Иначе
628     Вызывает UE_CLOGF(FPlatformProperties::RequiresCookedData() && (IsRunningGame() || IsRunningDedicatedServer()), LogAssetRegistry, Error, "Failed to load premade asset registry. LoadResult == %d.", static_cast<int32>(LoadResult))
634 Вызывает SCOPED_BOOT_TIMING("LoadPremadeAssetRegistry_Plugins")
635 Объявляет — FPakPlatformFile* PakPlatformFile = (FPakPlatformFile*)(FPlatformFileManager::Get().FindPlatformFile(FPakPlatformFile::GetTypeName()));
636 Объявляет — TArray<TSharedRef<IPlugin>> ContentPlugins = IPluginManager::Get().GetEnabledPluginsWithContent();
637 Перебор — for (const TSharedRef<IPlugin>& ContentPlugin : ContentPlugins)
639   Если (ContentPlugin->CanContainContent())
641     Объявляет — FAssetRegistryState PluginState;
642     Объявляет — FString PluginAssetRegistry = ContentPlugin->GetBaseDir() / TEXT("AssetRegistry.bin");
644     Если (UARI.ActiveMountsLoader.TryLoadStateAndRegisterAssetProvider(UARI, ActiveMountEvents, ProofOfWriteLock, PakPlatformFile, PluginAssetRegistry, PluginState))
647       Ветка препроцессора — #if WITH_EDITOR
653         Вызывает AppendState(EventContext, PluginState, FAssetRegistryState::EInitializationMode::OnlyUpdateNew, bEmitAssetEvents)
654         Ветка препроцессора — #else
655           Вызывает AppendState(EventContext, PluginState, FAssetRegistryState::EInitializationMode::Append, bEmitAssetEvents)
663 Записывает в bPreloadingComplete значение true
```

<a id="sym-1175198"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadPremadeAssetRegistry::__anon4346b7b40502

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 582 · function

```
UE::AssetRegistry::FAssetRegistryImpl::LoadPremadeAssetRegistry::__anon4346b7b40502(const FAssetData& AssetData)
```

Лямбда AST · строки 582–585

```
581 Захват лямбды — [&EventContext]
583 Вызывает EventContext.AssetEvents.Emplace(AssetData, UE::AssetRegistry::Impl::FEventContext::EEvent::Added)
```

<a id="sym-1175199"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadPremadeAssetRegistry::__anon4346b7b40602

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 610 · function

```
UE::AssetRegistry::FAssetRegistryImpl::LoadPremadeAssetRegistry::__anon4346b7b40602(const FAssetData& AssetData)
```

Лямбда AST · строки 610–613

```
609 Захват лямбды — [&EventContext]
611 Вызывает EventContext.AssetEvents.Emplace(AssetData, UE::AssetRegistry::Impl::FEventContext::EEvent::Added)
```

<a id="sym-1175200"></a>

## UE::AssetRegistry::FAssetRegistryImpl::Initialize

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 666 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::Initialize(UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock,Impl::FInitializeContext & Context)
```

AST · строки 666–793

```
668 Если (bInitializationComplete)
670   Завершает вызов без значения
673 Объявляет — const double StartupStartTime = FPlatformTime::Seconds();
675 Вызывает bInitialSearchCompleted.store(true, std::memory_order_relaxed)
676 Вызывает bAdditionalMountSearchInProgress.store(false, std::memory_order_relaxed)
677 Ветка препроцессора — #if WITH_EDITOR
678   Вызывает SetGameThreadTakeOverGatherEachTick(false)
681 Вызывает UpdateMaxSecondsPerFrame()
682 Записывает в GatherStatus значение Impl::EGatherStatus::TickActiveGatherActive
683 Записывает в PerformanceMode значение Impl::EPerformanceMode::MostlyStatic
685 Записывает в bSearchAllAssets значение false
686 Ветка препроцессора — #if NO_LOGGING
687   Записывает в bVerboseLogging значение false
688   Ветка препроцессора — #else
689     Записывает в bVerboseLogging значение LogAssetRegistry.GetVerbosity() >= ELogVerbosity::Verbose
691 Записывает в StoreGatherResultsTimeSeconds значение 0.f
694 Ветка препроцессора — #if !WITH_EDITOR
695   Записывает в Context.bUpdateDiskCacheAfterLoad значение false
696   Ветка препроцессора — #else
697     Если (IsRunningCookCommandlet())
699       Записывает в Context.bUpdateDiskCacheAfterLoad значение false
701     Иначе
703       Записывает в Context.bUpdateDiskCacheAfterLoad значение true
704       Если (GConfig)
706         Вызывает GConfig->GetBool(TEXT("AssetRegistry"), TEXT("bUpdateDiskCacheAfterLoad"), Context.bUpdateDiskCacheAfterLoad, GEngineIni)
711 Записывает в bIsTempCachingAlwaysEnabled значение ASSETREGISTRY_CACHE_ALWAYS_ENABLED
712 Записывает в bIsTempCachingEnabled значение bIsTempCachingAlwaysEnabled
713 Записывает в TempCachedInheritanceBuffer.bDirty значение true
715 Записывает в SavedGeneratorClassesVersionNumber значение MAX_uint64
716 Записывает в SavedAllClassesVersionNumber значение MAX_uint64
719 Записывает в bVerifyMountPointAfterGather значение false
721 Ветка препроцессора — #if WITH_EDITOR
722   Если (GIsEditor)
725     Записывает в bVerifyMountPointAfterGather значение true
730 Вызывает CollectCodeGeneratorClasses()
731 Ветка препроцессора — #if WITH_ENGINE && WITH_EDITOR
733   Объявляет — UE::TWriteScopeLock WriteLock(SkipClassesLock);
734   Вызывает Utils::PopulateSkipClasses(SkipUncookedClasses, SkipCookedClasses)
739 Объявляет — const bool bSuppressWarnings = true;
740 Вызывает Utils::InitializeSerializationOptionsFromIni(SerializationOptions, &CachedParsedFilterRules, nullptr, UE::AssetRegistry::ESerializationTarget::ForGame, bSuppressWarnings)
741 Вызывает Utils::InitializeSerializationOptionsFromIni(DevelopmentSerializationOptions, nullptr, nullptr, UE::AssetRegistry::ESerializationTarget::ForDevelopment, bSuppressWarnings)
743 Объявляет — bool bStartedAsyncGather = false;
744 Если (ShouldSearchAllAssetsAtStart())
746   Вызывает verify(TryConstructGathererIfNeeded())
748   Если (GlobalGatherer->IsAsyncEnabled())
750     Вызывает SearchAllAssetsInitialAsync(Context.Events, Context.InheritanceContext)
751     Записывает в bStartedAsyncGather значение true
753   Иначе
757     Ветка препроцессора — #if WITH_EDITOR
758       Записывает в Context.bNeedsSearchAllAssetsAtStartSynchronous значение !IsRunningCommandlet()
759       Ветка препроцессора — #else
760         Записывает в Context.bNeedsSearchAllAssetsAtStartSynchronous значение false
765 Вызывает Context.UARI.ActiveMountsLoader.InitializeConfig()
767 Вызывает ConsumeOrDeferPreloadedPremade(Context.UARI, Context.Events, Context.ActiveMountEvents, ScopeLock)
770 Объявляет — double StartupDuration = FPlatformTime::Seconds() - StartupStartTime;
771 Вызывает UE_LOGF(LogAssetRegistry, Log, "FAssetRegistry took %0.4f seconds to start up", StartupDuration)
773 Вызывает FTelemetryRouter::Get().ProvideTelemetry<UE::Telemetry::AssetRegistry::FStartupTelemetry>({ StartupDuration, bStartedAsyncGather })
779 Вызывает FPackageName::QueryRootContentPaths(Context.RootContentPaths, false, false, true)
780 Перебор — for (const FString& AssetPath : Context.RootContentPaths)
782   Вызывает AddPath(Context.Events, AssetPath)
785 Вызывает InitRedirectors(Context.Events, Context.InheritanceContext, Context.bRedirectorsNeedSubscribe)
787 Ветка препроцессора — #if WITH_EDITOR
789   Записывает в bRegisteredDependencyGathererClassesDirty значение true
792 Записывает в bInitializationComplete значение true
```

<a id="sym-1175201"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnAssetCollision_Private

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 797 · function

```
IAssetRegistry::FAssetCollisionEvent & UE::AssetRegistry::FAssetRegistryImpl::OnAssetCollision_Private()
```

Границы Ctags · строки 797–800

```
799 Возвращает AssetCollisionEvent
```

<a id="sym-1175202"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RebuildAssetDependencyGathererMapIfNeeded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 806 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::RebuildAssetDependencyGathererMapIfNeeded()
```

AST · строки 806–834

```
808 Если (!bRegisteredDependencyGathererClassesDirty)
810   Завершает вызов без значения
813 Объявляет — FWriteScopeLock ScopeLock(RegisteredDependencyGathererClassesLock);
815 Вызывает RegisteredDependencyGathererClasses.Reset()
817 Объявляет — TArray<UObject*> Classes;
818 Вызывает GetObjectsOfClass(UClass::StaticClass(), Classes)
821 Вызывает UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::ForEach([&](UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer* RegisteredAssetDependencyGatherer) { UClass* AssetClass = RegisteredAssetDependencyGatherer->GetAssetClass(); for (UObject* ClassObject : Classes) { if (UClass* Class = Cast<UClass>(ClassObject); Class && Class->IsChildOf(AssetClass) && !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists)) { RegisteredDependencyGathererClasses.Add(FTopLevelAssetPath(Class), RegisteredAssetDependencyGatherer); } } })
833 Записывает в bRegisteredDependencyGathererClassesDirty значение false
```

<a id="sym-1175203"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RebuildAssetDependencyGathererMapIfNeeded::__anon4346b7b40702

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 822 · function

```
UE::AssetRegistry::FAssetRegistryImpl::RebuildAssetDependencyGathererMapIfNeeded::__anon4346b7b40702(UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer* RegisteredAssetDependencyGatherer)
```

Лямбда AST · строки 822–831

```
821 Захват лямбды — [&]
823 Объявляет — UClass* AssetClass = RegisteredAssetDependencyGatherer->GetAssetClass();
824 Перебор — for (UObject* ClassObject : Classes)
826   Если (UClass* Class = Cast<UClass>(ClassObject); Class && Class->IsChildOf(AssetClass) && !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
828     Вызывает RegisteredDependencyGathererClasses.Add(FTopLevelAssetPath(Class), RegisteredAssetDependencyGatherer)
```

<a id="sym-1175204"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ResolveRedirectionsInCachedBPInheritanceMap

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 836 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ResolveRedirectionsInCachedBPInheritanceMap()
```

AST · строки 836–848

```
838 Перебор — for (TPair<FTopLevelAssetPath, FTopLevelAssetPath>& Pair : CachedBPInheritanceMap)
840   Объявляет — FSoftObjectPath BaseClassPath(Pair.Value);
841   Объявляет — FSoftObjectPath TargetBaseClassPath = GRedirectCollector.GetAssetPathRedirection(BaseClassPath);
842   Если (TargetBaseClassPath.IsAsset())
844     Записывает в Pair.Value значение TargetBaseClassPath.GetAssetPath()
845     Записывает в TempCachedInheritanceBuffer.bDirty значение true
```

<a id="sym-1175205"></a>

## UAssetRegistryImpl::InitializeEvents

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 854 · function

```
void UAssetRegistryImpl::InitializeEvents(UE::AssetRegistry::Impl::FInitializeContext & Context)
```

AST · строки 854–969

```
856 Если (Context.bRedirectorsNeedSubscribe)
858   Объявляет — TDelegate<bool(const FString&, FString&)> PackageResolveDelegate;
859   Вызывает PackageResolveDelegate.BindUObject(this, &UAssetRegistryImpl::OnResolveRedirect)
860   Вызывает FCoreDelegates::PackageNameResolvers.Add(PackageResolveDelegate)
863 Ветка препроцессора — #if WITH_EDITOR
864   Если (UE::AssetRegistry::Impl::IsDirectoryWatcherEnabled())
866     Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
867     Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
869     Если (DirectoryWatcher)
879       Ветка препроцессора — #if UE_ENABLE_DIRECTORYWATCH_ROOTS
880         Объявляет — const FString ProjectPluginDir = UE::AssetRegistry::CreateStandardFilename(FPaths::ProjectPluginsDir());
881         Если (IPlatformFile::GetPlatformPhysical().DirectoryExists(*ProjectPluginDir))
883           Вызывает DirectoryWatchRoots.Add(ProjectPluginDir)
885         Объявляет — const FString EnginePluginDir = UE::AssetRegistry::CreateStandardFilename(FPaths::EnginePluginsDir());
886         Если (IPlatformFile::GetPlatformPhysical().DirectoryExists(*EnginePluginDir))
888           Вызывает DirectoryWatchRoots.Add(EnginePluginDir)
891         Перебор — for (FString& WatchRoot : DirectoryWatchRoots)
893           Объявляет — FDelegateHandle NewHandle;
894           Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( WatchRoot, IDirectoryWatcher::FDirectoryChanged::CreateUObject(this, &UAssetRegistryImpl::OnDirectoryChanged), NewHandle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges)
900           Вызывает OnDirectoryChangedDelegateHandles.Add(WatchRoot, NewHandle)
904       Объявляет — FString ContentFolder;
905       Цикл — for (TArray<FString>::TConstIterator RootPathIt(Context.RootContentPaths); RootPathIt; ++RootPathIt)
907         Объявляет — const FString& RootPath = *RootPathIt;
908         Записывает в ContentFolder значение UE::AssetRegistry::CreateStandardFilename(FPackageName::LongPackageNameToFilename(RootPath))
909         Если (IsDirAlreadyWatchedByRootWatchers(ContentFolder))
911           Переходит к следующей итерации — continue;
917         Вызывает IPlatformFile::GetPlatformPhysical().CreateDirectoryTree(*ContentFolder)
918         Объявляет — FDelegateHandle NewHandle;
919         Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( ContentFolder, IDirectoryWatcher::FDirectoryChanged::CreateUObject(this, &UAssetRegistryImpl::OnDirectoryChanged), NewHandle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges)
925         Вызывает OnDirectoryChangedDelegateHandles.Add(RootPath, NewHandle)
930   Записывает в bUpdateDiskCacheAfterLoad значение Context.bUpdateDiskCacheAfterLoad
931   Если (bUpdateDiskCacheAfterLoad)
933     Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddUObject(this, &UAssetRegistryImpl::OnAssetLoaded)
936   Если (bAddMetaDataTagsToOnGetExtraObjectTags)
938     Вызывает UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.AddUObject(this, &UAssetRegistryImpl::OnGetExtraObjectTags)
940   Если (Context.bNeedsSearchAllAssetsAtStartSynchronous)
942     Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddUObject(this, &UAssetRegistryImpl::OnFEngineLoopInitCompleteSearchAllAssets)
945   Вызывает UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::OnAssetDependencyGathererRegistered.AddUObject(this, &UAssetRegistryImpl::OnAssetDependencyGathererRegistered)
950 Вызывает FCoreDelegates::OnPreExit.AddUObject(this, &UAssetRegistryImpl::OnPreExit)
954 Вызывает FPackageName::OnMountPointMounted().AddUObject(this, &UAssetRegistryImpl::OnMountPointMounted)
955 Вызывает FPackageName::OnMountPointDismounted().AddUObject(this, &UAssetRegistryImpl::OnMountPointDismounted)
958 Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UAssetRegistryImpl::OnPostEngineInit)
960 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
961 Если (!IsEngineStartupModuleLoadingComplete())
963   Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddUObject(this, &UAssetRegistryImpl::OnInitialPluginLoadingComplete)
965 Иначе
967   Вызывает OnInitialPluginLoadingComplete()
```

<a id="sym-1175206"></a>

## UAssetRegistryImpl::UAssetRegistryImpl

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 971 · function

```
UAssetRegistryImpl::UAssetRegistryImpl(FVTableHelper & Helper)
```

AST · строки 971–974

```
972 Инициализирует — : Super(Helper)
973 Пустое тело функции.
```

<a id="sym-1175207"></a>

## UAssetRegistryImpl::OnResolveRedirect

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 976 · function

```
bool UAssetRegistryImpl::OnResolveRedirect(const FString & InPackageName,FString & OutPackageName)
```

AST · строки 976–980

```
978 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
979 Возвращает GuardedData.ResolveRedirect(InPackageName, OutPackageName)
```

<a id="sym-1175208"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ResolveRedirect

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 985 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::ResolveRedirect(const FString & InPackageName,FString & OutPackageName) const
```

AST · строки 985–1007

```
987 Объявляет — int32 DotIndex = InPackageName.Find(TEXT("."), ESearchCase::CaseSensitive);
989 Объявляет — FString ContainerPackageName;
990 Объявляет — const FString* PackageNamePtr = &InPackageName;
991 Если (DotIndex != INDEX_NONE)
993   Записывает в ContainerPackageName значение InPackageName.Left(DotIndex)
994   Записывает в PackageNamePtr значение &ContainerPackageName
996 Объявляет — const FString& PackageName = *PackageNamePtr;
998 Перебор — for (const FAssetRegistryPackageRedirect& PackageRedirect : PackageRedirects)
1000   Если (PackageName.Compare(PackageRedirect.SourcePackageName) == 0)
1002     Записывает в OutPackageName значение InPackageName.Replace(*PackageRedirect.SourcePackageName, *PackageRedirect.DestPackageName)
1003     Возвращает true
1006 Возвращает false
```

<a id="sym-1175209"></a>

## UE::AssetRegistry::FAssetRegistryImpl::InitRedirectors

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1009 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::InitRedirectors(Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,bool & bOutRedirectorsNeedSubscribe)
```

AST · строки 1009–1063

```
1012 Записывает в bOutRedirectorsNeedSubscribe значение false
1015 Если ( GIsEditor )
1017   Завершает вызов без значения
1020 Объявляет — TArray<TSharedRef<IPlugin>> EnabledPlugins = IPluginManager::Get().GetEnabledPlugins();
1021 Перебор — for (const TSharedRef<IPlugin>& Plugin : EnabledPlugins)
1023   Объявляет — FString PluginConfigFilename = FConfigCacheIni::NormalizeConfigIniPath(FString::Printf(TEXT("%s%s/%s.ini"), *FPaths::GeneratedConfigDir(), ANSI_TO_TCHAR(FPlatformProperties::PlatformName()), *Plugin->GetName() ));
1025   Объявляет — bool bShouldRemap = false;
1027   Если ( !GConfig->GetBool(TEXT("PluginSettings"), TEXT("RemapPluginContentToGame"), bShouldRemap, PluginConfigFilename) )
1029     Переходит к следующей итерации — continue;
1032   Если (!bShouldRemap)
1034     Переходит к следующей итерации — continue;
1038   Если (!FPlatformProperties::RequiresCookedData() && (IsRunningGame() || IsRunningDedicatedServer()))
1040     Объявляет — TArray<FString> PathsToSearch;
1042     Объявляет — FString RootPackageName = FString::Printf(TEXT("/%s/"), *Plugin->GetName());
1043     Вызывает PathsToSearch.Add(RootPackageName)
1045     Объявляет — Impl::FScanPathContext Context(EventContext, InheritanceContext, PathsToSearch, TArray<FString>());
1046     Вызывает ScanPathsSynchronous(nullptr /*ScopeLock*/, Context)
1049   Объявляет — FName PluginPackageName = FName(*FString::Printf(TEXT("/%s/"), *Plugin->GetName()));
1050   Вызывает EnumerateAssetsByPathNoTags(PluginPackageName, [&Plugin, this](const FAssetData& PartialAssetData) { FString NewPackageNameString = PartialAssetData.PackageName.ToString(); FString RootPackageName = FString::Printf(TEXT("/%s/"), *Plugin->GetName()); FString OriginalPackageNameString = NewPackageNameString.Replace(*RootPackageName, TEXT("/Game/")); PackageRedirects.Add(FAssetRegistryPackageRedirect(OriginalPackageNameString, NewPackageNameString)); return true; }, true, false)
1061   Записывает в bOutRedirectorsNeedSubscribe значение true
```

<a id="sym-1175210"></a>

## UE::AssetRegistry::FAssetRegistryImpl::InitRedirectors::__anon4346b7b40802

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1052 · function

```
UE::AssetRegistry::FAssetRegistryImpl::InitRedirectors::__anon4346b7b40802(const FAssetData& PartialAssetData)
```

Лямбда AST · строки 1052–1059

```
1051 Захват лямбды — [&Plugin, this]
1053 Объявляет — FString NewPackageNameString = PartialAssetData.PackageName.ToString();
1054 Объявляет — FString RootPackageName = FString::Printf(TEXT("/%s/"), *Plugin->GetName());
1055 Объявляет — FString OriginalPackageNameString = NewPackageNameString.Replace(*RootPackageName, TEXT("/Game/"));
1057 Вызывает PackageRedirects.Add(FAssetRegistryPackageRedirect(OriginalPackageNameString, NewPackageNameString))
1058 Возвращает true
```

<a id="sym-1175211"></a>

## UAssetRegistryImpl::OnInitialPluginLoadingComplete

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1067 · function

```
void UAssetRegistryImpl::OnInitialPluginLoadingComplete()
```

AST · строки 1067–1078

```
1070 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1071 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
1072 Объявляет — const bool bSuppressWarnings = !UE::AssetRegistry::Utils::HasEngineModuleLoaded();
1073 Вызывает UE::AssetRegistry::Utils::UpdateSerializationOptions(GuardedData.SerializationOptions, GuardedData.CachedParsedFilterRules, bSuppressWarnings)
1074 Вызывает GuardedData.OnPluginLoadingComplete(true)
1077 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
```

<a id="sym-1175212"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnPluginLoadingComplete

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1083 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::OnPluginLoadingComplete(bool bPhaseSuccessful)
```

AST · строки 1083–1100

```
1087 Если (GlobalGatherer.IsValid())
1089   Вызывает ReadScriptPackages()
1094 Ветка препроцессора — #if WITH_ENGINE && WITH_EDITOR
1096   Объявляет — UE::TWriteScopeLock WriteLock(SkipClassesLock);
1097   Вызывает Utils::PopulateSkipClasses(SkipUncookedClasses, SkipCookedClasses)
```

<a id="sym-1175213"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ReadScriptPackages

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1102 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ReadScriptPackages()
```

AST · строки 1102–1127

```
1104 Вызывает GlobalGatherer->SetInitialPluginsLoaded()
1105 Если (GlobalGatherer->IsGatheringDependencies())
1111   Цикл — for (TObjectIterator<UPackage> It; It; ++It)
1113     Объявляет — UPackage* Package = *It;
1114     Если (Package)
1116       Если (Package && FPackageName::IsScriptPackage(Package->GetName()))
1118         Объявляет — FAssetPackageData* ScriptPackageData = State.CreateOrGetAssetPackageData(Package->GetFName());
1119         Ветка препроцессора — #if WITH_EDITORONLY_DATA
1121           Вызывает ScriptPackageData->SetPackageSavedHash(Package->GetSavedHash())
```

<a id="sym-1175214"></a>

## UAssetRegistryImpl::InitializeSerializationOptions

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1131 · function

```
void UAssetRegistryImpl::InitializeSerializationOptions(FAssetRegistrySerializationOptions & Options,const ITargetPlatform * TargetPlatform,UE::AssetRegistry::ESerializationTarget Target) const
```

AST · строки 1131–1146

```
1133 Если (!TargetPlatform)
1135   Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
1137   Вызывает GuardedData.CopySerializationOptions(Options, Target)
1139 Иначе
1142   Объявляет — UE::AssetRegistry::Impl::FFilterTagRules TempParsedFilterRules;
1143   Объявляет — const bool bSuppressWarnings = !UE::AssetRegistry::Utils::HasEngineModuleLoaded();
1144   Вызывает UE::AssetRegistry::Utils::InitializeSerializationOptionsFromIni(Options, &TempParsedFilterRules, TargetPlatform, Target, bSuppressWarnings)
```

<a id="sym-1175215"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CopySerializationOptions

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1151 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::CopySerializationOptions(FAssetRegistrySerializationOptions & OutOptions,ESerializationTarget Target) const
```

AST · строки 1151–1161

```
1153 Если (Target == UE::AssetRegistry::ESerializationTarget::ForGame)
1155   Записывает в OutOptions значение SerializationOptions
1157 Иначе
1159   Записывает в OutOptions значение DevelopmentSerializationOptions
```

<a id="sym-1175216"></a>

## UE::AssetRegistry::Utils::MakeNameSet

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1166 · function

```
TSet<FName> UE::AssetRegistry::Utils::MakeNameSet(const TArray<FString> & Strings)
```

AST · строки 1166–1176

```
1168 Объявляет — TSet<FName> Out;
1169 Вызывает Out.Reserve(Strings.Num())
1170 Перебор — for (const FString& String : Strings)
1172   Вызывает Out.Add(FName(*String))
1175 Возвращает Out
```

<a id="sym-1175217"></a>

## UE::AssetRegistry::Utils::InitializeSerializationOptionsFromIni

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1178 · function

```
void UE::AssetRegistry::Utils::InitializeSerializationOptionsFromIni(FAssetRegistrySerializationOptions & Options,Impl::FFilterTagRules * OutRules,const ITargetPlatform * TargetPlatform,UE::AssetRegistry::ESerializationTarget Target,bool bSuppressWarnings)
```

AST · строки 1178–1273

```
1185 Объявляет — FString PlatformIniName;
1186 Объявляет — EBuildTargetType TargetType = EBuildTargetType::Game;
1187 Если (TargetPlatform)
1189   Ветка препроцессора — #if WITH_EDITOR
1190     Записывает в PlatformIniName значение TargetPlatform->IniPlatformName()
1191     Записывает в TargetType значение TargetPlatform->GetRuntimePlatformType()
1194 Иначе
1196   Записывает в PlatformIniName значение ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName())
1197   Записывает в TargetType значение FPlatformProperties::IsClientOnly() ? EBuildTargetType::Client : FPlatformProperties::IsServerOnly() ? EBuildTargetType::Server : EBuildTargetType::Game
1202 Объявляет — FConfigFile LocalEngineIni;
1203 Объявляет — FConfigFile* EngineIni = FConfigCacheIni::FindOrLoadPlatformConfig(LocalEngineIni, TEXT("Engine"), *PlatformIniName);
1205 Записывает в Options значение FAssetRegistrySerializationOptions(Target)
1207 Объявляет — const bool bForDevelopment = Target == UE::AssetRegistry::ESerializationTarget::ForDevelopment;
1208 Если (!bForDevelopment)
1210   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bSerializeAssetRegistry"), Options.bSerializeAssetRegistry)
1211   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bSerializeDependencies"), Options.bSerializeDependencies)
1212   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bSerializeNameDependencies"), Options.bSerializeSearchableNameDependencies)
1213   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bSerializeManageDependencies"), Options.bSerializeManageDependencies)
1214   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bSerializePackageData"), Options.bSerializePackageData)
1215   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bFilterAssetDataWithNoTags"), Options.bFilterAssetDataWithNoTags)
1216   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bFilterDependenciesWithNoTags"), Options.bFilterDependenciesWithNoTags)
1217   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bFilterSearchableNames"), Options.bFilterSearchableNames)
1220   Объявляет — TArray<FString> AssetBundlesDenyList;
1221   Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("AssetBundlesDenyList"), AssetBundlesDenyList)
1222   Вызывает Options.AssetBundlesDenyList.Append(AssetBundlesDenyList)
1224   Если (TargetType == EBuildTargetType::Server)
1226     Объявляет — TArray<FString> AssetBundlesDenyList;
1227     Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("ServerAssetBundlesDenyList"), AssetBundlesDenyList)
1228     Вызывает Options.AssetBundlesDenyList.Append(AssetBundlesDenyList)
1230   Если (TargetType == EBuildTargetType::Client)
1232     Объявляет — TArray<FString> AssetBundlesDenyList;
1233     Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("ClientAssetBundlesDenyList"), AssetBundlesDenyList)
1234     Вызывает Options.AssetBundlesDenyList.Append(AssetBundlesDenyList)
1238 Если (OutRules)
1240   Вызывает EngineIni->GetBool(TEXT("AssetRegistry"), TEXT("bUseAssetRegistryTagsWhitelistInsteadOfBlacklist"), Options.bUseAssetRegistryTagsAllowListInsteadOfDenyList)
1241   Объявляет — TArray<FString> FilterListItems;
1242   Если (Options.bUseAssetRegistryTagsAllowListInsteadOfDenyList)
1244     Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("CookedTagsWhitelist"), FilterListItems)
1246   Иначе
1248     Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("CookedTagsBlacklist"), FilterListItems)
1251   Объявляет — const bool bKeepDevelopmentTags = bForDevelopment || FParse::Param(FCommandLine::Get(), TEXT("ARKeepDevTags"));
1252   Объявляет — const bool bLoadClasses = true;
1253   Объявляет — const bool bIsFilteringDevelopmentAR = bKeepDevelopmentTags;
1254   Записывает в OutRules->Rules значение ParseFilterTags(FilterListItems, bKeepDevelopmentTags, Options.bUseAssetRegistryTagsAllowListInsteadOfDenyList)
1255   Вызывает UpdateSerializationOptions(Options, *OutRules, bSuppressWarnings)
1257 Иначе
1260   Записывает в Options.bUseAssetRegistryTagsAllowListInsteadOfDenyList значение false
1265 Объявляет — TArray<FString> AsFName;
1266 Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("CookedTagsAsFName"), AsFName)
1267 Записывает в Options.CookTagsAsName значение MakeNameSet(AsFName)
1269 Объявляет — TArray<FString> AsPathName;
1270 Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("CookedTagsAsPathName"), AsPathName)
1271 Записывает в Options.CookTagsAsPath значение MakeNameSet(AsPathName)
```

<a id="sym-1175218"></a>

## UE::AssetRegistry::Utils::UpdateSerializationOptions

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1275 · function

```
void UE::AssetRegistry::Utils::UpdateSerializationOptions(FAssetRegistrySerializationOptions & InOutOptions,Impl::FFilterTagRules & InOutFilterRules,bool bSuppressWarnings)
```

AST · строки 1275–1284

```
1280 Если (InOutFilterRules.bContainsAnyUnresolvedRule || (InOutFilterRules.ClassesFingerprint != GetRegisteredNativeClassesVersionNumber()))
1282   Записывает в InOutOptions.CookFilterlistTagsByClass значение ResolveFilterTags(InOutFilterRules, bSuppressWarnings)
```

<a id="sym-1175219"></a>

## UE::AssetRegistry::Utils::CalculateInheritanceDepth

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1286 · function

```
int32 UE::AssetRegistry::Utils::CalculateInheritanceDepth(const UClass * Class)
```

AST · строки 1286–1297

```
1288 Объявляет — int32 InheritanceDepth = 0;
1289 Если (Class)
1291   Цикл — for (auto Iter = Class->GetSuperStructIterator(); Iter; ++Iter)
1293     Операция — ++InheritanceDepth
1296 Возвращает InheritanceDepth
```

<a id="sym-1175220"></a>

## UE::AssetRegistry::Utils::ParseFilterTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1299 · function

```
TMap<FName,Impl::FParsedFilterTagRules> UE::AssetRegistry::Utils::ParseFilterTags(const TArray<FString> & FilterListItems,bool bIsFilteringDevelopmentAR,bool bUseAllowListInsteadOfDenyList)
```

AST · строки 1299–1433

```
1301 Объявляет — TMap<FName, Impl::FParsedFilterTagRules> TagsOrder;
1305 Перебор — for (const FString& FilterEntry : FilterListItems)
1307   Объявляет — FString TrimmedEntry = FilterEntry;
1308   Вызывает TrimmedEntry.TrimStartAndEndInline()
1309   Если (TrimmedEntry.Left(1) == TEXT("("))
1311     Вызывает TrimmedEntry.RightChopInline(1, EAllowShrinking::No)
1313   Если (TrimmedEntry.Right(1) == TEXT(")"))
1315     Вызывает TrimmedEntry.LeftChopInline(1, EAllowShrinking::No)
1318   Объявляет — TArray<FString> Tokens;
1319   Вызывает TrimmedEntry.ParseIntoArray(Tokens, TEXT(","))
1320   Объявляет — FString ClassName;
1321   Объявляет — FString TagName;
1322   Объявляет — bool bKeepInDevOnly = false;
1324   Перебор — for (const FString& Token : Tokens)
1326     Объявляет — FString KeyString;
1327     Объявляет — FString ValueString;
1328     Если (Token.Split(TEXT("="), &KeyString, &ValueString))
1330       Вызывает KeyString.TrimStartAndEndInline()
1331       Вызывает ValueString.TrimStartAndEndInline()
1332       Если (KeyString.Equals(TEXT("Class"), ESearchCase::IgnoreCase))
1334         Записывает в ClassName значение ValueString
1336       Иначе
1336         Если (KeyString.Equals(TEXT("Tag"), ESearchCase::IgnoreCase))
1338           Записывает в TagName значение ValueString
1341     Иначе
1343       Записывает в KeyString значение Token.TrimStartAndEnd()
1344       Если (KeyString.Equals(TEXT("KeepInDevOnly"), ESearchCase::IgnoreCase))
1346         Записывает в bKeepInDevOnly значение true
1351   Объявляет — bool bAddToList;
1352   Если (bUseAllowListInsteadOfDenyList)
1354     Записывает в bAddToList значение !bKeepInDevOnly || bIsFilteringDevelopmentAR
1356   Иначе
1363     Записывает в bAddToList значение !bKeepInDevOnly || !bIsFilteringDevelopmentAR
1366   Если (!ClassName.IsEmpty() && !TagName.IsEmpty())
1368     Объявляет — Impl::FParsedFilterTagRules& Rules = TagsOrder.FindOrAdd(FName(TagName.Len(), *TagName));
1369     Объявляет — TArray<Impl::FParsedFilterTagRules::FFilterTagsRule>& OrderedList = Rules.OrderedList;
1370     Объявляет — const UClass* FilterlistClass = nullptr;
1372     Если (ClassName != TEXTVIEW("*"))
1374       Записывает в FilterlistClass значение Cast<UClass>(StaticFindObject(UClass::StaticClass(), nullptr, *ClassName))
1377     Если (FilterlistClass)
1379       Объявляет — const int32 InheritanceDepth = CalculateInheritanceDepth(FilterlistClass);
1384       Вызывает OrderedList.Emplace(FilterlistClass->GetClassPathName(), FilterlistClass, InheritanceDepth, bAddToList)
1385       Если (!Rules.bContainsAnyUnresolvedRule)
1387         Вызывает AlgoImpl::HeapSiftUp( OrderedList.GetData(), 0, OrderedList.Num() - 1, [](const Impl::FParsedFilterTagRules::FFilterTagsRule& Info) { return Info.InheritanceDepth; }, TLess<int32>())
1398     Иначе
1400       Объявляет — FTopLevelAssetPath ClassPathName;
1401       Если (ClassName == TEXTVIEW("*"))
1403         Записывает в ClassPathName значение UE::AssetRegistry::WildcardPathName
1405       Иначе
1405         Если (FPackageName::IsShortPackageName(ClassName))
1407           Записывает в ClassPathName значение UClass::TryConvertShortTypeNameToPathName<UClass>(ClassName, ELogVerbosity::Warning, TEXT("Parsing [AssetRegistry] CookedTagsWhitelist or CookedTagsBlacklist"))
1408           Вызывает UE_CLOGF(ClassPathName.IsNull(), LogAssetRegistry, Warning, "Failed to convert short class name \"%ls\" when parsing ini [AssetRegistry] CookedTagsWhitelist or CookedTagsBlacklist", *ClassName)
1410         Иначе
1412           Записывает в ClassPathName значение FTopLevelAssetPath(ClassName)
1415       Если (!ClassPathName.IsValid())
1417         Вызывает UE_LOGF(LogAssetRegistry, Warning, "There is a rule to %ls tag \"%ls\" for class \"%ls\", which is not a valid class path. Ignoring.", bAddToList ? TEXT("included") : TEXT("excluded"), *TagName, *ClassName )
1423         Переходит к следующей итерации — continue;
1426       Записывает в Rules.bContainsAnyUnresolvedRule значение true
1427       Вызывает OrderedList.Emplace(ClassPathName, nullptr, -1, bAddToList)
1432 Возвращает TagsOrder
```

<a id="sym-1175221"></a>

## UE::AssetRegistry::Utils::ParseFilterTags::__anon4346b7b40902

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1392 · function

```
UE::AssetRegistry::Utils::ParseFilterTags::__anon4346b7b40902(const Impl::FParsedFilterTagRules::FFilterTagsRule& Info)
```

Лямбда AST · строки 1392–1394

```
1391 Захват лямбды — []
1393 Возвращает Info.InheritanceDepth
```

<a id="sym-1175222"></a>

## UE::AssetRegistry::Utils::HasEngineModuleLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1435 · function

```
bool UE::AssetRegistry::Utils::HasEngineModuleLoaded()
```

AST · строки 1435–1444

```
1437 Объявляет — static bool bIsEngineModuleAvaliable = false;
1438 Если (bIsEngineModuleAvaliable)
1440   Возвращает true
1442 Записывает в bIsEngineModuleAvaliable значение FModuleManager::Get().IsModuleLoaded(TEXT("Engine"))
1443 Возвращает bIsEngineModuleAvaliable
```

<a id="sym-1175223"></a>

## UE::AssetRegistry::Utils::ResolveRules

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1446 · function

```
void UE::AssetRegistry::Utils::ResolveRules(FStringView TagName,TArray<Impl::FParsedFilterTagRules::FFilterTagsRule> & OrderedList,bool bSuppressWarnings,bool * bAreRulesResolved)
```

AST · строки 1446–1511

```
1452 Объявляет — auto RuleIt = OrderedList.CreateIterator();
1453 Если (RuleIt->ClassPath == UE::AssetRegistry::WildcardPathName)
1456   Цикл — for (++RuleIt; RuleIt; ++RuleIt)
1458     Объявляет — const bool bIsDuplicate = (OrderedList[0].bInclude == RuleIt->bInclude);
1459     Вызывает UE_CLOGF(!bSuppressWarnings && !bIsDuplicate, LogAssetRegistry, Warning, "There is a wildcard rule to %ls tag \"%.*ls\", " "but there is another rule to %ls that tag for class \"%ls\". " "Only wildcard rule is accepted. Ignoring another rule.", OrderedList[0].bInclude ? TEXT("include") : TEXT("exclude"), TagName.Len(), TagName.GetData(), RuleIt->bInclude ? TEXT("include") : TEXT("exclude"), *RuleIt->ClassPath.ToString() )
1466     Вызывает RuleIt.RemoveCurrentSwap()
1469   Если (bAreRulesResolved)
1471     Записывает в *bAreRulesResolved значение true
1473   Завершает вызов без значения
1476 Объявляет — bool bContainAnyUnresolvedRules = false;
1477 Цикл — for (; RuleIt; ++RuleIt)
1481   Объявляет — constexpr bool bLoadClasses = true;
1482   Записывает в RuleIt->ClassPtr значение bLoadClasses ? StaticLoadClass(UObject::StaticClass(), nullptr, RuleIt->ClassPath.ToString(), {}, LOAD_Quiet) : Cast<UClass>(StaticFindObject(UClass::StaticClass(), RuleIt->ClassPath))
1485   Если (RuleIt->ClassPtr)
1487     Записывает в RuleIt->InheritanceDepth значение CalculateInheritanceDepth(RuleIt->ClassPtr)
1489   Иначе
1492     Объявляет — const bool bIsDuplicate = (RuleIt.GetIndex() != 0) && (OrderedList[RuleIt.GetIndex()-1].bInclude == RuleIt->bInclude);
1493     Вызывает UE_CLOGF(!bSuppressWarnings && !bIsDuplicate, LogAssetRegistry, Warning, "There is a rule to %ls tag \"%.*ls\" for class \"%ls\". Class is unknown. Ignoring.", RuleIt->bInclude ? TEXT("include") : TEXT("exclude"), TagName.Len(), TagName.GetData(), *RuleIt->ClassPath.ToString() )
1500     Записывает в RuleIt->InheritanceDepth значение MAX_int32
1501     Записывает в bContainAnyUnresolvedRules значение true
1505 Вызывает Algo::HeapSortBy(OrderedList, [](const Impl::FParsedFilterTagRules::FFilterTagsRule& Info) { return Info.InheritanceDepth; }, TLess<int32>())
1507 Если (bAreRulesResolved)
1509   Записывает в *bAreRulesResolved значение !bContainAnyUnresolvedRules
```

<a id="sym-1175224"></a>

## UE::AssetRegistry::Utils::ResolveRules::__anon4346b7b40a02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1505 · function

```
UE::AssetRegistry::Utils::ResolveRules::__anon4346b7b40a02(const Impl::FParsedFilterTagRules::FFilterTagsRule& Info)
```

Лямбда AST · строки 1505–1505

```
1505 Захват лямбды — []
1505 Возвращает Info.InheritanceDepth
```

<a id="sym-1175225"></a>

## UE::AssetRegistry::Utils::ResolveFilterTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1513 · function

```
TMap<FTopLevelAssetPath,TSet<FName>> UE::AssetRegistry::Utils::ResolveFilterTags(Impl::FFilterTagRules & InOutRules,bool bSuppressWarnings)
```

AST · строки 1513–1581

```
1515 Объявляет — TMap<FTopLevelAssetPath, TSet<FName>> Result;
1517 Объявляет — TSet<const UClass*> ClassesToAdd;
1518 Записывает в InOutRules.bContainsAnyUnresolvedRule значение false
1520 Перебор — for (TTuple<FName, Impl::FParsedFilterTagRules>& Pair : InOutRules.Rules)
1522   Объявляет — const FName Tag = Pair.Key;
1523   Объявляет — TStringBuilder<512> TagNameBuilder;
1524   Вызывает Pair.Key.ToString(TagNameBuilder)
1525   Объявляет — const FStringView TagName = TagNameBuilder.ToView();
1526   Объявляет — Impl::FParsedFilterTagRules& TagRules = Pair.Value;
1527   Объявляет — TArray<Impl::FParsedFilterTagRules::FFilterTagsRule>& OrderedList = TagRules.OrderedList;
1528   Если (TagRules.bContainsAnyUnresolvedRule)
1530     Объявляет — bool bAreRulesResolved = false;
1531     Вызывает ResolveRules(TagName, OrderedList, bSuppressWarnings, &bAreRulesResolved)
1532     Записывает в TagRules.bContainsAnyUnresolvedRule значение !bAreRulesResolved
1534   Если (TagRules.bContainsAnyUnresolvedRule)
1536     Записывает в InOutRules.bContainsAnyUnresolvedRule значение true
1539   Вызывает ClassesToAdd.Reset()
1542   Объявляет — TArray<UClass*> Temp;
1543   Перебор — for (const Impl::FParsedFilterTagRules::FFilterTagsRule& Info : OrderedList)
1545     Если (!Info.ClassPtr)
1547       Если (Info.bInclude)
1549         Вызывает Result.FindOrAdd(Info.ClassPath).Add(Tag)
1551       Выходит из ближайшего цикла или switch — break;
1554     Вызывает Temp.Reset()
1555     Вызывает GetDerivedClasses(Info.ClassPtr, Temp, true)
1556     Если (Info.bInclude)
1558       Вызывает ClassesToAdd.Reserve(ClassesToAdd.Num() + Temp.Num() + 1)
1559       Вызывает ClassesToAdd.Add(Info.ClassPtr)
1560       Вызывает ClassesToAdd.Append(Temp)
1562     Иначе
1564       Перебор — for (UClass* Derived : Temp)
1566         Вызывает ClassesToAdd.Remove(Derived)
1568       Вызывает ClassesToAdd.Remove(Info.ClassPtr)
1573   Перебор — for (const UClass* Class : ClassesToAdd)
1575     Вызывает Result.FindOrAdd(Class->GetClassPathName()).Add(Tag)
1578 Записывает в InOutRules.ClassesFingerprint значение GetRegisteredNativeClassesVersionNumber()
1580 Возвращает Result
```

<a id="sym-1175226"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetCurrentGeneratorClassesVersionNumber

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1585 · function

```
uint64 UE::AssetRegistry::FAssetRegistryImpl::GetCurrentGeneratorClassesVersionNumber()
```

Возвращает результат GetRegisteredNativeClassesVersionNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1585–1591

```
1590 Возвращает GetRegisteredNativeClassesVersionNumber()
```

<a id="sym-1175227"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetCurrentAllClassesVersionNumber

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1593 · function

```
uint64 UE::AssetRegistry::FAssetRegistryImpl::GetCurrentAllClassesVersionNumber()
```

Возвращает результат GetRegisteredClassesVersionNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1593–1596

```
1595 Возвращает GetRegisteredClassesVersionNumber()
```

<a id="sym-1175228"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CollectCodeGeneratorClasses

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1598 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::CollectCodeGeneratorClasses()
```

AST · строки 1598–1665

```
1600 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1602 Объявляет — uint64 CurrentGeneratorClassesVersionNumber = GetCurrentGeneratorClassesVersionNumber();
1603 Если (SavedGeneratorClassesVersionNumber == CurrentGeneratorClassesVersionNumber)
1605   Завершает вызов без значения
1607 Записывает в SavedGeneratorClassesVersionNumber значение CurrentGeneratorClassesVersionNumber
1609 Объявляет — TArray<UClass*> BlueprintCoreDerivedClasses;
1610 Объявляет — FTopLevelAssetPath BlueprintCorePathName(GetClassPathBlueprintCore());
1611 Объявляет — UClass* BlueprintCoreClass = nullptr;
1619 Объявляет — FGCScopeGuard NoGCScopeGuard;
1622 Записывает в BlueprintCoreClass значение FindObject<UClass>(BlueprintCorePathName)
1623 Если (!BlueprintCoreClass)
1625   Завершает вызов без значения
1627 Вызывает GetDerivedClasses(BlueprintCoreClass, BlueprintCoreDerivedClasses)
1630 Вызывает ClassGeneratorNames.Add(BlueprintCoreClass->GetClassPathName())
1631 Перебор — for (UClass* BPCoreClass : BlueprintCoreDerivedClasses)
1633   Объявляет — bool bAlreadyRecorded;
1634   Объявляет — FTopLevelAssetPath BPCoreClassName = BPCoreClass->GetClassPathName();
1635   Вызывает ClassGeneratorNames.Add(BPCoreClassName, &bAlreadyRecorded)
1636   Если (bAlreadyRecorded)
1638     Переходит к следующей итерации — continue;
1645   Вызывает State.EnumerateAssetsByClassPathName(BPCoreClassName, [this](const FAssetData* AssetData) { const FString GeneratedClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath); const FString ParentClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::ParentClassPath); if (!GeneratedClass.IsEmpty() && !ParentClass.IsEmpty()) { const FTopLevelAssetPath GeneratedClassPathName(FPackageName::ExportTextPathToObjectPath(GeneratedClass)); const FTopLevelAssetPath ParentClassPathName(FPackageName::ExportTextPathToObjectPath(ParentClass)); if (!CachedBPInheritanceMap.Contains(GeneratedClassPathName)) { AddCachedBPClassParent(GeneratedClassPathName, ParentClassPathName); // Invalidate caching because CachedBPInheritanceMap got modified TempCachedInheritanceBuffer.bDirty = true; } } return true; // Keep iterating the assets for the class })
```

<a id="sym-1175229"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CollectCodeGeneratorClasses::__anon4346b7b40b02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1646 · function

```
UE::AssetRegistry::FAssetRegistryImpl::CollectCodeGeneratorClasses::__anon4346b7b40b02(const FAssetData* AssetData)
```

Лямбда AST · строки 1646–1663

```
1645 Захват лямбды — [this]
1647 Объявляет — const FString GeneratedClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
1648 Объявляет — const FString ParentClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
1649 Если (!GeneratedClass.IsEmpty() && !ParentClass.IsEmpty())
1651   Объявляет — const FTopLevelAssetPath GeneratedClassPathName(FPackageName::ExportTextPathToObjectPath(GeneratedClass));
1652   Объявляет — const FTopLevelAssetPath ParentClassPathName(FPackageName::ExportTextPathToObjectPath(ParentClass));
1654   Если (!CachedBPInheritanceMap.Contains(GeneratedClassPathName))
1656     Вызывает AddCachedBPClassParent(GeneratedClassPathName, ParentClassPathName)
1659     Записывает в TempCachedInheritanceBuffer.bDirty значение true
1662 Возвращает true
```

<a id="sym-1175230"></a>

## UAssetRegistryImpl::OnPostEngineInit

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1669 · function

```
void UAssetRegistryImpl::OnPostEngineInit()
```

AST · строки 1669–1674

```
1671 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1672 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
1673 Вызывает GuardedData.RefreshNativeClasses()
```

<a id="sym-1175231"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RefreshNativeClasses

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1679 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::RefreshNativeClasses()
```

AST · строки 1679–1685

```
1683 Вызывает CollectCodeGeneratorClasses()
1684 Записывает в TempCachedInheritanceBuffer.bDirty значение true
```

<a id="sym-1175232"></a>

## UAssetRegistryImpl::OnFEngineLoopInitCompleteSearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1690 · function

```
void UAssetRegistryImpl::OnFEngineLoopInitCompleteSearchAllAssets()
```

Передаёт управление SearchAllAssets с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 1690–1693

```
1692 Вызывает SearchAllAssets(true)
```

<a id="sym-1175233"></a>

## UAssetRegistryImpl::OnAssetDependencyGathererRegistered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1695 · function

```
void UAssetRegistryImpl::OnAssetDependencyGathererRegistered()
```

AST · строки 1695–1700

```
1697 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1698 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
1699 Вызывает GuardedData.OnAssetDependencyGathererRegistered()
```

<a id="sym-1175234"></a>

## UAssetRegistryImpl::OnPreExit

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1703 · function

```
void UAssetRegistryImpl::OnPreExit()
```

AST · строки 1703–1723

```
1705 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1707 Объявляет — TUniquePtr<FAssetDataGatherer> GlobalGatherer;
1709 Объявляет — FScopeLock GatheredDataGuard(&GatheredDataProcessingLock);
1710 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
1711 Записывает в GlobalGatherer значение MoveTemp(GuardedData.AccessGlobalGatherer())
1712 Если (GlobalGatherer.IsValid())
1714   Вызывает GlobalGatherer->Stop()
1718 Вызывает GlobalGatherer.Reset()
1720 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
1721 Вызывает ActiveMountsLoader.Shutdown(*this, ActiveMountEvents)
1722 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175235"></a>

## UAssetRegistryImpl::FinishDestroy

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1725 · function

```
void UAssetRegistryImpl::FinishDestroy()
```

AST · строки 1725–1816

```
1727 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1730 Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
1731 Вызывает ClearRequestTick()
1734 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
1737 Вызывает FPackageName::OnMountPointMounted().RemoveAll(this)
1738 Вызывает FPackageName::OnMountPointDismounted().RemoveAll(this)
1739 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
1740 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
1741 Вызывает IPluginManager::Get().OnLoadingPhaseComplete().RemoveAll(this)
1743 Ветка препроцессора — #if WITH_EDITOR
1744   Если (UE::AssetRegistry::Impl::IsDirectoryWatcherEnabled())
1747     Если (FModuleManager::Get().IsModuleLoaded("DirectoryWatcher"))
1749       Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::GetModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
1750       Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
1752       Если (DirectoryWatcher)
1754         Объявляет — TArray<FString> RootContentPaths;
1755         Вызывает FPackageName::QueryRootContentPaths(RootContentPaths)
1756         Цикл — for (TArray<FString>::TConstIterator RootPathIt(RootContentPaths); RootPathIt; ++RootPathIt)
1758           Объявляет — const FString& RootPath = *RootPathIt;
1759           Объявляет — const FString ContentFolder = UE::AssetRegistry::CreateStandardFilename(FPackageName::LongPackageNameToFilename(RootPath));
1760           Если (!IsDirAlreadyWatchedByRootWatchers(ContentFolder))
1762             Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(ContentFolder, OnDirectoryChangedDelegateHandles.FindRef(RootPath))
1766         Цикл — for (TArray<FString>::TConstIterator RootPathIt(DirectoryWatchRoots); RootPathIt; ++RootPathIt)
1768           Объявляет — const FString& RootPath = *RootPathIt;
1769           Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(RootPath, OnDirectoryChangedDelegateHandles.FindRef(RootPath))
1771         Вызывает DirectoryWatchRoots.Empty()
1776   Если (bUpdateDiskCacheAfterLoad)
1778     Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
1781   Если (bAddMetaDataTagsToOnGetExtraObjectTags)
1783     Вызывает UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.RemoveAll(this)
1785   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
1787   Вызывает UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer::OnAssetDependencyGathererRegistered.RemoveAll(this)
1790 Если (HasAnyFlags(RF_ClassDefaultObject) && !HasAnyFlags(RF_ImmutableDefaultObject))
1792   Вызывает check(UE::AssetRegistry::Private::IAssetRegistrySingleton::Singleton == this && IAssetRegistryInterface::Default == &GAssetRegistryInterface)
1793   Записывает в UE::AssetRegistry::Private::IAssetRegistrySingleton::Singleton значение nullptr
1794   Записывает в IAssetRegistryInterface::Default значение nullptr
1798 Вызывает PathAddedEvent.Clear()
1799 Вызывает PathRemovedEvent.Clear()
1800 Вызывает AssetAddedEvent.Clear()
1801 Вызывает AssetRemovedEvent.Clear()
1802 Вызывает AssetRenamedEvent.Clear()
1803 Вызывает AssetUpdatedEvent.Clear()
1804 Вызывает AssetUpdatedOnDiskEvent.Clear()
1805 Перебор — for (FAssetsEvent& Event : BatchedAssetEvents)
1807   Вызывает Event.Clear()
1809 Вызывает InMemoryAssetCreatedEvent.Clear()
1810 Вызывает InMemoryAssetDeletedEvent.Clear()
1811 Вызывает FileLoadedEvent.Clear()
1812 Вызывает FileLoadProgressUpdatedEvent.Clear()
1815 Вызывает Super::FinishDestroy()
```

<a id="sym-1175236"></a>

## UAssetRegistryImpl::~UAssetRegistryImpl

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1818 · function

```
UAssetRegistryImpl::~UAssetRegistryImpl()
```

AST · строки 1818–1820

```
1819 Пустое тело функции.
```

<a id="sym-1175237"></a>

## UAssetRegistryImpl::Get

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1822 · function

```
UAssetRegistryImpl & UAssetRegistryImpl::Get()
```

Границы Ctags · строки 1822–1826

```
1824 Вызывает check(UE::AssetRegistry::Private::IAssetRegistrySingleton::Singleton)
1825 Возвращает static_cast<UAssetRegistryImpl&>(*UE::AssetRegistry::Private::IAssetRegistrySingleton::Singleton)
```

<a id="sym-1175238"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TryConstructGathererIfNeeded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1831 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::TryConstructGathererIfNeeded()
```

AST · строки 1831–1854

```
1833 Если (GlobalGatherer.IsValid())
1835   Возвращает true
1837 Иначе
1837   Если (IsEngineExitRequested())
1839     Возвращает false
1842 Записывает в GlobalGatherer значение MakeUnique<FAssetDataGatherer>(UAssetRegistryImpl::Get())
1843 Вызывает GatherDependencyDataScratchPad.Reset(new UE::AssetRegistry::DependsNode::FGatherDependencyDataScratchpad())
1845 Вызывает UpdateMaxSecondsPerFrame()
1848 Объявляет — ELoadingPhase::Type LoadingPhase = IPluginManager::Get().GetLastCompletedLoadingPhase();
1849 Если (LoadingPhase != ELoadingPhase::None && LoadingPhase >= ELoadingPhase::PostEngineInit)
1851   Вызывает ReadScriptPackages()
1853 Возвращает true
```

<a id="sym-1175239"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SearchAllAssetsInitialAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1856 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::SearchAllAssetsInitialAsync(Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext)
```

AST · строки 1856–1861

```
1859 Вызывает SetPerformanceMode(Impl::EPerformanceMode::BulkLoading)
1860 Вызывает SearchAllAssets(EventContext, InheritanceContext, false /* bSynchronousSearch */)
```

<a id="sym-1175240"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetPerformanceMode

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1863 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::SetPerformanceMode(Impl::EPerformanceMode NewMode)
```

AST · строки 1863–1880

```
1865 Если (PerformanceMode != NewMode)
1867   Объявляет — const bool bWereDependenciesSorted = ShouldSortDependencies();
1868   Объявляет — const bool bWereReferencersSorted = ShouldSortReferencers();
1870   Записывает в PerformanceMode значение NewMode
1872   Объявляет — const bool bShouldSortDependencies = ShouldSortDependencies();
1873   Объявляет — const bool bShouldSortReferencers = ShouldSortReferencers();
1875   Если ((bWereDependenciesSorted != bShouldSortDependencies) || (bWereReferencersSorted != bShouldSortReferencers))
1877     Вызывает State.SetDependencyNodeSorting(bShouldSortDependencies, bShouldSortReferencers)
```

<a id="sym-1175241"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSortDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1882 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSortDependencies() const
```

AST · строки 1882–1886

```
1885 Возвращает (PerformanceMode == Impl::MostlyStatic || (PerformanceMode == Impl::BulkLoading && !Impl::bDeferDependencySort))
```

<a id="sym-1175242"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSortReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1888 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSortReferencers() const
```

AST · строки 1888–1892

```
1891 Возвращает (PerformanceMode == Impl::MostlyStatic || (PerformanceMode == Impl::BulkLoading && !Impl::bDeferReferencerSort))
```

<a id="sym-1175243"></a>

## UAssetRegistryImpl::SearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1896 · function

```
void UAssetRegistryImpl::SearchAllAssets(bool bSynchronousSearch)
```

AST · строки 1896–1928

```
1898 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UAssetRegistryImpl::SearchAllAssets")
1899 Объявляет — using namespace UE::AssetRegistry::Impl;
1901 Если (bSynchronousSearch)
1904   Вызывает WaitForCompletion()
1907 Объявляет — FEventContext EventContext;
1909 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1910 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
1911 Объявляет — FClassInheritanceContext InheritanceContext;
1912 Объявляет — FClassInheritanceBuffer InheritanceBuffer;
1913 Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
1914 Если (bSynchronousSearch)
1917   Вызывает GuardedData.ConditionalLoadPremadeAssetRegistry(InterfaceScopeLock, EventContext)
1919 Вызывает GuardedData.SearchAllAssets(EventContext, InheritanceContext, bSynchronousSearch)
1921 Вызывает Broadcast(EventContext)
1923 Если (bSynchronousSearch)
1926   Вызывает WaitForCompletion()
```

<a id="sym-1175244"></a>

## UAssetRegistryImpl::IsSearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1930 · function

```
bool UAssetRegistryImpl::IsSearchAllAssets() const
```

AST · строки 1930–1934

```
1932 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
1933 Возвращает GuardedData.IsSearchAllAssets()
```

<a id="sym-1175245"></a>

## UAssetRegistryImpl::IsSearchAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1936 · function

```
bool UAssetRegistryImpl::IsSearchAsync() const
```

AST · строки 1936–1940

```
1938 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
1939 Возвращает GuardedData.IsInitialSearchStarted()
```

<a id="sym-1175246"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 1945 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::SearchAllAssets(Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,bool bSynchronousSearch)
```

AST · строки 1945–1998

```
1948 Записывает в EventContext.bScanStartedEventBroadcast значение true
1950 Если (!TryConstructGathererIfNeeded())
1952   Завершает вызов без значения
1955 Если (!bInitialSearchStarted)
1957   Вызывает CSV_TRACE_REGION_BEGIN(TEXT("Scan"), TEXT("AssetRegistry"))
1958   Записывает в InitialSearchStartTime значение FPlatformTime::Seconds()
1959   Записывает в bInitialSearchStarted значение true
1960   Вызывает bInitialSearchCompleted.store(false, std::memory_order_relaxed)
1961   Ветка препроцессора — #if WITH_EDITOR
1962     Записывает в bGatherNeedsApplyObjectRedirects значение true
1964   Вызывает UpdateMaxSecondsPerFrame()
1967 Объявляет — FAssetDataGatherer& Gatherer = *GlobalGatherer;
1968 Если (!Gatherer.IsAsyncEnabled())
1970   Вызывает UE_CLOGF(!bSynchronousSearch, LogAssetRegistry, Warning, "SearchAllAssets: Gatherer is in synchronous mode; forcing bSynchronousSearch=true.")
1971   Записывает в bSynchronousSearch значение true
1976 Объявляет — TArray<FString> PackagePathsToSearch;
1977 Вызывает FPackageName::QueryRootContentPaths(PackagePathsToSearch)
1978 Перебор — for (const FString& PackagePath : PackagePathsToSearch)
1980   Объявляет — const FString& MountLocalPath = FPackageName::LongPackageNameToFilename(PackagePath);
1981   Вызывает Gatherer.AddMountPoint(MountLocalPath, PackagePath)
1982   Вызывает Gatherer.SetIsOnAllowList(MountLocalPath, true)
1984 Записывает в bSearchAllAssets значение true
1986 Если (bSynchronousSearch)
1988   Вызывает Gatherer.WaitForIdle()
1989   Объявляет — Impl::FTickContext TickContext(*this, EventContext, InheritanceContext);
1990   Записывает в TickContext.bHandleDeferred значение true
1991   Записывает в TickContext.bHandleCompletion значение false
1992   Объявляет — Impl::EGatherStatus UnusedStatus = TickGatherer(TickContext);
1994 Иначе
1996   Вызывает Gatherer.StartAsync()
```

<a id="sym-1175247"></a>

## UAssetRegistryImpl::WaitForCompletion

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2002 · function

```
void UAssetRegistryImpl::WaitForCompletion()
```

AST · строки 2002–2154

```
2004 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetRegistryImpl::WaitForCompletion)
2006 Объявляет — using namespace UE::AssetRegistry::Impl;
2008 Объявляет — bool bInitialSearchStarted = false;
2009 Объявляет — bool bInitialSearchCompleted = false;
2010 Объявляет — bool bAsyncGathering = false;
2016 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
2019 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
2020 Объявляет — FClassInheritanceContext InheritanceContext;
2021 Объявляет — FClassInheritanceBuffer InheritanceBuffer;
2022 Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
2023 Объявляет — constexpr float TimeToJoinSeconds = 0.100f;
2024 Вызывает GuardedData.WaitForGathererIdle(TimeToJoinSeconds)
2025 Записывает в bInitialSearchStarted значение GuardedData.IsInitialSearchStarted()
2026 Записывает в bInitialSearchCompleted значение GuardedData.IsInitialSearchCompleted()
2027 Записывает в bAsyncGathering значение GuardedData.GlobalGatherer && GuardedData.GlobalGatherer->IsAsyncEnabled()
2030 Ветка препроцессора — #if WITH_EDITOR
2031   Если (IsGathering())
2036     Если (UE::AssetRegistry::Impl::IsDirectoryWatcherEnabled())
2038       Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
2039       Вызывает DirectoryWatcherModule.Get()->Tick(-1.f)
2044 Объявляет — bool bLocalHasSentFileLoadedEventBroadcast = bInitialSearchCompleted;
2045 Цикл — for (;;)
2047   Объявляет — FEventContext EventContext;
2048   Объявляет — EGatherStatus Status;
2051   Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
2052   Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
2053   Объявляет — FClassInheritanceContext InheritanceContext;
2054   Объявляет — FClassInheritanceBuffer InheritanceBuffer;
2055   Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
2056   Если (IsInGameThread())
2059     Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
2060     Записывает в EventContext значение MoveTemp(DeferredEvents)
2061     Вызывает DeferredEvents.Clear()
2064   Вызывает GuardedData.WaitForGathererIdleIfSynchronous()
2066   Объявляет — UE::AssetRegistry::Impl::FTickContext TickContext(GuardedData, EventContext, InheritanceContext);
2067   Записывает в TickContext.bHandleCompletion значение true
2068   Записывает в TickContext.bHandleDeferred значение true
2069   Записывает в Status значение GuardedData.TickGatherer(TickContext)
2071   Ветка препроцессора — #if WITH_EDITOR
2072     Объявляет — UE::AssetRegistry::Impl::FInterruptionContext InterruptionContext;
2073     Вызывает ProcessLoadedAssetsToUpdateCache(EventContext, Status, InterruptionContext)
2075   Вызывает Broadcast(EventContext, true /* bAllowFileLoadedEvent */)
2076   Обновляет bLocalHasSentFileLoadedEventBroadcast операцией |= с EventContext.bHasSentFileLoadedEventBroadcast
2077   Если (!IsTickActive(Status) && Status != EGatherStatus::WaitingForEvents)
2079     Если (Status == EGatherStatus::UnableToProgress)
2081       Вызывает UE_LOGF(LogAssetRegistry, Display, "UAssetRegistryImpl::WaitForCompletion exiting without completing because TickGatherer returned UnableToProgress. " "IsInGameThread() == %ls; IsEngineStartupModuleLoadingComplete() == %ls", IsInGameThread() ? TEXT("TRUE") : TEXT("FALSE"), IsEngineStartupModuleLoadingComplete() ? TEXT("TRUE") : TEXT("FALSE"))
2087     Иначе
2087       Если (Status == EGatherStatus::Complete && bInitialSearchStarted)
2091         Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
2092         Если (!GuardedData.IsInitialSearchCompleted())
2094           Вызывает UE_LOGF(LogAssetRegistry, Error, "Exiting from UAssetRegistryImpl::WaitForCompletion but IsInitialSearchCompleted is still false." "EventContext.bHasSentFileLoadedEventBroadcast == %ls; IsInGameThread() == %ls", EventContext.bHasSentFileLoadedEventBroadcast ? TEXT("TRUE") : TEXT("FALSE"), IsInGameThread() ? TEXT("TRUE") : TEXT("FALSE"))
2100         Иначе
2107           Вызывает ensureMsgf(bLocalHasSentFileLoadedEventBroadcast || bInitialSearchCompleted || !IsInGameThread(), TEXT("Exiting from UAssetRegistryImpl::WaitForCompletion in an inconsistent state. " "bLocalHasSentFileLoadedEventBroadcast == %s; EventContext.bHasSentFileLoadedEventBroadcast == %s; bInitialSearchCompleted == %s; IsInGameThread() == %s"), bLocalHasSentFileLoadedEventBroadcast ? TEXT("TRUE") : TEXT("FALSE"), EventContext.bHasSentFileLoadedEventBroadcast ? TEXT("TRUE") : TEXT("FALSE"), bInitialSearchCompleted ? TEXT("TRUE") : TEXT("FALSE"), IsInGameThread() ? TEXT("TRUE") : TEXT("FALSE"))
2116     Выходит из ближайшего цикла или switch — break;
2118   Иначе
2118     Если (Status == EGatherStatus::WaitingForEvents)
2124       Если (!CanBroadcastEvents())
2126         Объявляет — const TCHAR* Reason = nullptr;
2127         Если (!IsInGameThread())
2129           Записывает в Reason значение TEXT("caller is !IsInGameThread()")
2131         Иначе
2131           Если (FUObjectThreadContext::Get().IsRoutingPostLoad)
2133             Записывает в Reason значение TEXT("caller is IsRoutingPostLoad")
2135           Иначе
2137             Записывает в Reason значение TEXT("<unknownreason>")
2140         Вызывает UE_LOGF(LogAssetRegistry, Warning, "Exiting from UAssetRegistryImpl::WaitForCompletion with gather almost completed " "but missing the final broadcast of events, so IsInitialSearchCompleted is still false. " "We cannot execute the broadcast because %ls.", Reason)
2142         Выходит из ближайшего цикла или switch — break;
2146   Вызывает FThreadHeartBeat::Get().HeartBeat()
2147   Если (Status == EGatherStatus::TickActiveGatherActive && bAsyncGathering)
2150     Объявляет — constexpr float SleepTimeSeconds = 0.010f;
2151     Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
```

<a id="sym-1175248"></a>

## UAssetRegistryImpl::WaitForPremadeAssetRegistry

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2156 · function

```
void UAssetRegistryImpl::WaitForPremadeAssetRegistry()
```

AST · строки 2156–2171

```
2158 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetRegistryImpl::WaitForPremadeAssetRegistry)
2159 Объявляет — using namespace UE::AssetRegistry::Impl;
2161 Объявляет — FEventContext EventContext;
2163 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
2164 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
2165 Объявляет — FClassInheritanceContext InheritanceContext;
2166 Объявляет — FClassInheritanceBuffer InheritanceBuffer;
2167 Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
2168 Вызывает GuardedData.ConditionalLoadPremadeAssetRegistry(InterfaceScopeLock, EventContext)
2170 Вызывает Broadcast(EventContext)
```

<a id="sym-1175249"></a>

## UAssetRegistryImpl::ClearGathererCache

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2173 · function

```
void UAssetRegistryImpl::ClearGathererCache()
```

AST · строки 2173–2178

```
2175 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
2176 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
2177 Вызывает GuardedData.ClearGathererCache()
```

<a id="sym-1175250"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ClearGathererCache

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2183 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ClearGathererCache()
```

AST · строки 2183–2189

```
2185 Если (GlobalGatherer)
2187   Вызывает GlobalGatherer->ClearCache()
```

<a id="sym-1175251"></a>

## UAssetRegistryImpl::WaitForPackage

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2193 · function

```
void UAssetRegistryImpl::WaitForPackage(const FString & PackageName)
```

AST · строки 2193–2218

```
2195 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetRegistryImpl::WaitForPackage)
2197 Если (!GuardedData.IsGathering())
2203   Завершает вызов без значения
2205 Объявляет — FString LocalPath;
2206 Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageName, LocalPath))
2208   Завершает вызов без значения
2211 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
2213 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
2214 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
2215 Вызывает GuardedData.TickGatherPackage(InterfaceScopeLock, EventContext, PackageName, LocalPath)
2217 Вызывает Broadcast(EventContext)
```

<a id="sym-1175252"></a>

## UAssetRegistryImpl::HasAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2220 · function

```
bool UAssetRegistryImpl::HasAssets(const FName PackagePath,const bool bRecursive) const
```

AST · строки 2220–2224

```
2222 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2223 Возвращает GuardedData.HasAssets(PackagePath, bRecursive)
```

<a id="sym-1175253"></a>

## UE::AssetRegistry::FAssetRegistryImpl::HasAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2229 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::HasAssets(const FName PackagePath,const bool bRecursive) const
```

AST · строки 2229–2243

```
2231 Объявляет — bool bHasAssets = State.HasAssets(PackagePath, true /*bARFiltering*/);
2233 Если (!bHasAssets && bRecursive)
2235   Вызывает CachedPathTree.EnumerateSubPaths(PackagePath, [this, &bHasAssets](FName SubPath) { bHasAssets = State.HasAssets(SubPath, true /*bARFiltering*/); return !bHasAssets; })
2242 Возвращает bHasAssets
```

<a id="sym-1175254"></a>

## UE::AssetRegistry::FAssetRegistryImpl::HasAssets::__anon4346b7b40c02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2236 · function

```
UE::AssetRegistry::FAssetRegistryImpl::HasAssets::__anon4346b7b40c02(FName SubPath)
```

Лямбда AST · строки 2236–2239

```
2235 Захват лямбды — [this, &bHasAssets]
2237 Записывает в bHasAssets значение State.HasAssets(SubPath, true /*bARFiltering*/)
2238 Возвращает !bHasAssets
```

<a id="sym-1175255"></a>

## UAssetRegistryImpl::GetAssetsByPackageName

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2247 · function

```
bool UAssetRegistryImpl::GetAssetsByPackageName(FName PackageName,TArray<FAssetData> & OutAssetData,bool bIncludeOnlyOnDiskAssets,bool bSkipARFilteredAssets) const
```

AST · строки 2247–2253

```
2249 Объявляет — FARFilter Filter;
2250 Вызывает Filter.PackageNames.Add(PackageName)
2251 Записывает в Filter.bIncludeOnlyOnDiskAssets значение bIncludeOnlyOnDiskAssets
2252 Возвращает GetAssets(Filter, OutAssetData, bSkipARFilteredAssets)
```

<a id="sym-1175256"></a>

## UAssetRegistryImpl::GetAssetsByPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2255 · function

```
bool UAssetRegistryImpl::GetAssetsByPath(FName PackagePath,TArray<FAssetData> & OutAssetData,bool bRecursive,bool bIncludeOnlyOnDiskAssets) const
```

AST · строки 2255–2262

```
2257 Объявляет — FARFilter Filter;
2258 Записывает в Filter.bRecursivePaths значение bRecursive
2259 Вызывает Filter.PackagePaths.Add(PackagePath)
2260 Записывает в Filter.bIncludeOnlyOnDiskAssets значение bIncludeOnlyOnDiskAssets
2261 Возвращает GetAssets(Filter, OutAssetData)
```

<a id="sym-1175257"></a>

## UAssetRegistryImpl::GetAssetsByPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2264 · function

```
bool UAssetRegistryImpl::GetAssetsByPaths(TArray<FName> PackagePaths,TArray<FAssetData> & OutAssetData,bool bRecursive,bool bIncludeOnlyOnDiskAssets) const
```

AST · строки 2264–2271

```
2266 Объявляет — FARFilter Filter;
2267 Записывает в Filter.bRecursivePaths значение bRecursive
2268 Записывает в Filter.PackagePaths значение MoveTemp(PackagePaths)
2269 Записывает в Filter.bIncludeOnlyOnDiskAssets значение bIncludeOnlyOnDiskAssets
2270 Возвращает GetAssets(Filter, OutAssetData)
```

<a id="sym-1175258"></a>

## UE::AssetRegistry::FAssetRegistryImpl::EnumerateAssetsByPathNoTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2276 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::EnumerateAssetsByPathNoTags(FName PackagePath,TFunctionRef<bool (const FAssetData &)> Callback,bool bRecursive,bool bIncludeOnlyOnDiskAssets) const
```

AST · строки 2276–2308

```
2279 Если (PackagePath.IsNone())
2281   Завершает вызов без значения
2283 Объявляет — FARFilter Filter;
2284 Записывает в Filter.bRecursivePaths значение bRecursive
2285 Вызывает Filter.PackagePaths.Add(PackagePath)
2286 Записывает в Filter.bIncludeOnlyOnDiskAssets значение bIncludeOnlyOnDiskAssets
2289 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext EmptyInheritanceContext;
2290 Объявляет — FARCompiledFilter CompiledFilter;
2291 Вызывает CompileFilter(EmptyInheritanceContext, Filter, CompiledFilter)
2293 Объявляет — TSet<FName> PackagesToSkip;
2294 Если (!bIncludeOnlyOnDiskAssets)
2296   Объявляет — bool bStopIteration;
2297   Вызывает Utils::EnumerateMemoryAssetsHelper(CompiledFilter, PackagesToSkip, bStopIteration, [&Callback](const UObject* Object, FAssetData&& PartialAssetData) { return Callback(PartialAssetData); }, true /* bSkipARFilteredAssets */)
2302   Если (bStopIteration)
2304     Завершает вызов без значения
2307 Вызывает EnumerateDiskAssets(CompiledFilter, PackagesToSkip, Callback, UE::AssetRegistry::EEnumerateAssetsFlags::None)
```

<a id="sym-1175259"></a>

## UE::AssetRegistry::FAssetRegistryImpl::EnumerateAssetsByPathNoTags::__anon4346b7b40d02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2299 · function

```
UE::AssetRegistry::FAssetRegistryImpl::EnumerateAssetsByPathNoTags::__anon4346b7b40d02(const UObject* Object, FAssetData&& PartialAssetData)
```

Лямбда AST · строки 2299–2301

```
2298 Захват лямбды — [&Callback]
2300 Возвращает Callback(PartialAssetData)
```

<a id="sym-1175260"></a>

## TryConvertShortTypeNameToPathName

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2312 · function

```
FTopLevelAssetPath TryConvertShortTypeNameToPathName(FName ClassName)
```

AST · строки 2312–2322

```
2314 Объявляет — FTopLevelAssetPath ClassPathName;
2315 Если (ClassName != NAME_None)
2317   Объявляет — FString ShortClassName = ClassName.ToString();
2318   Записывает в ClassPathName значение UClass::TryConvertShortTypeNameToPathName<UStruct>(*ShortClassName, ELogVerbosity::Warning, TEXT("AssetRegistry using deprecated function"))
2319   Вызывает UE_CLOGF(ClassPathName.IsNull(), LogClass, Error, "Failed to convert short class name %ls to class path name.", *ShortClassName)
2321 Возвращает ClassPathName
```

<a id="sym-1175261"></a>

## UAssetRegistryImpl::GetAssetsByClass

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2324 · function

```
bool UAssetRegistryImpl::GetAssetsByClass(FTopLevelAssetPath ClassPathName,TArray<FAssetData> & OutAssetData,bool bSearchSubClasses) const
```

AST · строки 2324–2330

```
2326 Объявляет — FARFilter Filter;
2327 Вызывает Filter.ClassPaths.Add(ClassPathName)
2328 Записывает в Filter.bRecursiveClasses значение bSearchSubClasses
2329 Возвращает GetAssets(Filter, OutAssetData)
```

<a id="sym-1175262"></a>

## UAssetRegistryImpl::GetAssetsByTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2332 · function

```
bool UAssetRegistryImpl::GetAssetsByTags(const TArray<FName> & AssetTags,TArray<FAssetData> & OutAssetData) const
```

AST · строки 2332–2340

```
2334 Объявляет — FARFilter Filter;
2335 Перебор — for (const FName& AssetTag : AssetTags)
2337   Вызывает Filter.TagsAndValues.Add(AssetTag)
2339 Возвращает GetAssets(Filter, OutAssetData)
```

<a id="sym-1175263"></a>

## UAssetRegistryImpl::GetAssetsByTagValues

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2342 · function

```
bool UAssetRegistryImpl::GetAssetsByTagValues(const TMultiMap<FName,FString> & AssetTagsAndValues,TArray<FAssetData> & OutAssetData) const
```

AST · строки 2342–2350

```
2344 Объявляет — FARFilter Filter;
2345 Перебор — for (const auto& AssetTagsAndValue : AssetTagsAndValues)
2347   Вызывает Filter.TagsAndValues.Add(AssetTagsAndValue.Key, AssetTagsAndValue.Value)
2349 Возвращает GetAssets(Filter, OutAssetData)
```

<a id="sym-1175264"></a>

## UAssetRegistryImpl::GetAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2352 · function

```
bool UAssetRegistryImpl::GetAssets(const FARFilter & InFilter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets) const
```

AST · строки 2352–2364

```
2355 Объявляет — using namespace UE::AssetRegistry::Utils;
2357 Объявляет — FARCompiledFilter CompiledFilter;
2358 Вызывает CompileFilter(InFilter, CompiledFilter)
2359 Если (CompiledFilter.IsEmpty() || !IsFilterValid(CompiledFilter))
2361   Возвращает false
2363 Возвращает GetAssets(CompiledFilter, OutAssetData, bSkipARFilteredAssets)
```

<a id="sym-1175265"></a>

## UAssetRegistryImpl::GetAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2366 · function

```
bool UAssetRegistryImpl::GetAssets(const FARCompiledFilter & CompiledFilter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets) const
```

AST · строки 2366–2397

```
2369 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetRegistryImpl::GetAssets)
2370 Объявляет — using namespace UE::AssetRegistry::Utils;
2372 Объявляет — const UE::AssetRegistry::EEnumerateAssetsFlags Flags = bSkipARFilteredAssets ? UE::AssetRegistry::EEnumerateAssetsFlags::None : UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets;
2373 Вызывает EnumerateAssetsEvent.Broadcast(CompiledFilter, Flags)
2375 Объявляет — TSet<FName> PackagesToSkip;
2376 Если (!CompiledFilter.bIncludeOnlyOnDiskAssets)
2378   Объявляет — bool bStopIterationUnused;
2379   Вызывает EnumerateMemoryAssets(CompiledFilter, PackagesToSkip, bStopIterationUnused, InterfaceLock, GuardedData.GetState(), [&OutAssetData](FAssetData&& AssetData) { OutAssetData.Add(MoveTemp(AssetData)); return true; }, bSkipARFilteredAssets)
2389 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2390 Вызывает GuardedData.EnumerateDiskAssets(CompiledFilter, PackagesToSkip, [&OutAssetData](const FAssetData& AssetData) { OutAssetData.Emplace(AssetData); return true; }, Flags)
2396 Возвращает true
```

<a id="sym-1175266"></a>

## UAssetRegistryImpl::GetAssets::__anon4346b7b40e02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2382 · function

```
UAssetRegistryImpl::GetAssets::__anon4346b7b40e02(FAssetData&& AssetData)
```

Лямбда AST · строки 2382–2385

```
2381 Захват лямбды — [&OutAssetData]
2383 Вызывает OutAssetData.Add(MoveTemp(AssetData))
2384 Возвращает true
```

<a id="sym-1175267"></a>

## UAssetRegistryImpl::GetAssets::__anon4346b7b40f02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2391 · function

```
UAssetRegistryImpl::GetAssets::__anon4346b7b40f02(const FAssetData& AssetData)
```

Лямбда AST · строки 2391–2394

```
2390 Захват лямбды — [&OutAssetData]
2392 Вызывает OutAssetData.Emplace(AssetData)
2393 Возвращает true
```

<a id="sym-1175268"></a>

## UAssetRegistryImpl::GetInMemoryAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2399 · function

```
bool UAssetRegistryImpl::GetInMemoryAssets(const FARFilter & InFilter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets) const
```

AST · строки 2399–2410

```
2401 Объявляет — using namespace UE::AssetRegistry::Utils;
2403 Объявляет — FARCompiledFilter CompiledFilter;
2404 Вызывает CompileFilter(InFilter, CompiledFilter)
2405 Если (CompiledFilter.IsEmpty() || !IsFilterValid(CompiledFilter))
2407   Возвращает false
2409 Возвращает GetInMemoryAssets(CompiledFilter, OutAssetData, bSkipARFilteredAssets)
```

<a id="sym-1175269"></a>

## UAssetRegistryImpl::GetInMemoryAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2412 · function

```
bool UAssetRegistryImpl::GetInMemoryAssets(const FARCompiledFilter & CompiledFilter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets) const
```

AST · строки 2412–2426

```
2414 Объявляет — using namespace UE::AssetRegistry::Utils;
2416 Объявляет — TSet<FName> PackagesToSkipUnused;
2417 Объявляет — bool bStopIterationUnused;
2418 Вызывает EnumerateMemoryAssets(CompiledFilter, PackagesToSkipUnused, bStopIterationUnused, InterfaceLock, GuardedData.GetState(), [&OutAssetData](FAssetData&& AssetData) { OutAssetData.Add(MoveTemp(AssetData)); return true; }, bSkipARFilteredAssets)
2425 Возвращает true
```

<a id="sym-1175270"></a>

## UAssetRegistryImpl::GetInMemoryAssets::__anon4346b7b41002

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2421 · function

```
UAssetRegistryImpl::GetInMemoryAssets::__anon4346b7b41002(FAssetData&& AssetData)
```

Лямбда AST · строки 2421–2424

```
2420 Захват лямбды — [&OutAssetData]
2422 Вызывает OutAssetData.Add(MoveTemp(AssetData))
2423 Возвращает true
```

<a id="sym-1175271"></a>

## UAssetRegistryImpl::EnumerateAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2428 · function

```
bool UAssetRegistryImpl::EnumerateAssets(const FARFilter & InFilter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 2428–2434

```
2431 Объявляет — FARCompiledFilter CompiledFilter;
2432 Вызывает CompileFilter(InFilter, CompiledFilter)
2433 Возвращает EnumerateAssets(CompiledFilter, Callback, InEnumerateFlags)
```

<a id="sym-1175272"></a>

## UAssetRegistryImpl::EnumerateAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2436 · function

```
bool UAssetRegistryImpl::EnumerateAssets(const FARCompiledFilter & InFilter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 2436–2482

```
2439 Объявляет — using namespace UE::AssetRegistry::Utils;
2442 Если (InFilter.IsEmpty() || !IsFilterValid(InFilter))
2444   Возвращает false
2447 Вызывает EnumerateAssetsEvent.Broadcast(InFilter, InEnumerateFlags)
2449 Объявляет — TSet<FName> PackagesToSkip;
2450 Если (!InFilter.bIncludeOnlyOnDiskAssets)
2452   Объявляет — bool bStopIteration;
2453   Вызывает EnumerateMemoryAssets(InFilter, PackagesToSkip, bStopIteration, InterfaceLock, GuardedData.GetState(), [&Callback](FAssetData&& AssetData) { return Callback(AssetData); }, !EnumHasAnyFlags(InEnumerateFlags, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets))
2459   Если (bStopIteration)
2461     Возвращает true
2465 Объявляет — TArray<FAssetData, TInlineAllocator<128>> FoundAssets;
2467 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2468 Вызывает GuardedData.EnumerateDiskAssets(InFilter, PackagesToSkip, [&FoundAssets](const FAssetData& AssetData) { FoundAssets.Emplace(AssetData); return true; }, InEnumerateFlags)
2474 Перебор — for (const FAssetData& AssetData : FoundAssets)
2476   Если (!Callback(AssetData))
2478     Выходит из ближайшего цикла или switch — break;
2481 Возвращает true
```

<a id="sym-1175273"></a>

## UAssetRegistryImpl::EnumerateAssets::__anon4346b7b41102

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2456 · function

```
UAssetRegistryImpl::EnumerateAssets::__anon4346b7b41102(FAssetData&& AssetData)
```

Лямбда AST · строки 2456–2458

```
2455 Захват лямбды — [&Callback]
2457 Возвращает Callback(AssetData)
```

<a id="sym-1175274"></a>

## UAssetRegistryImpl::EnumerateAssets::__anon4346b7b41202

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2469 · function

```
UAssetRegistryImpl::EnumerateAssets::__anon4346b7b41202(const FAssetData& AssetData)
```

Лямбда AST · строки 2469–2472

```
2468 Захват лямбды — [&FoundAssets]
2470 Вызывает FoundAssets.Emplace(AssetData)
2471 Возвращает true
```

<a id="sym-1175275"></a>

## UE::AssetRegistry::Utils::AddNonOverlappingTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2490 · function

```
TOptional<FAssetDataTagMap> UE::AssetRegistry::Utils::AddNonOverlappingTags(FAssetData & ExistingAssetData,const FAssetData & NewAssetData)
```

AST · строки 2490–2512

```
2492 Объявляет — TOptional<FAssetDataTagMap> ModifiedTags;
2493 Вызывает NewAssetData.TagsAndValues.ForEach([&ExistingAssetData, &ModifiedTags](const TPair<FName, FAssetTagValueRef>& TagPair) { if (ModifiedTags) { if (!ModifiedTags->Contains(TagPair.Key)) { ModifiedTags->Add(TagPair.Key, TagPair.Value.GetStorageString()); } } else { if (!ExistingAssetData.TagsAndValues.Contains(TagPair.Key)) { ModifiedTags.Emplace(ExistingAssetData.TagsAndValues.CopyMap()); ModifiedTags->Add(TagPair.Key, TagPair.Value.GetStorageString()); } } })
2511 Возвращает ModifiedTags
```

<a id="sym-1175276"></a>

## UE::AssetRegistry::Utils::AddNonOverlappingTags::__anon4346b7b41302

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2494 · function

```
UE::AssetRegistry::Utils::AddNonOverlappingTags::__anon4346b7b41302(const TPair<FName, FAssetTagValueRef>& TagPair)
```

Лямбда AST · строки 2494–2510

```
2493 Захват лямбды — [&ExistingAssetData, &ModifiedTags]
2495 Если (ModifiedTags)
2497   Если (!ModifiedTags->Contains(TagPair.Key))
2499     Вызывает ModifiedTags->Add(TagPair.Key, TagPair.Value.GetStorageString())
2502 Иначе
2504   Если (!ExistingAssetData.TagsAndValues.Contains(TagPair.Key))
2506     Вызывает ModifiedTags.Emplace(ExistingAssetData.TagsAndValues.CopyMap())
2507     Вызывает ModifiedTags->Add(TagPair.Key, TagPair.Value.GetStorageString())
```

<a id="sym-1175277"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2514 · function

```
void UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper(const FARCompiledFilter & InFilter,TSet<FName> & OutPackageNamesWithAssets,bool & bOutStopIteration,TFunctionRef<bool (const UObject * Object,FAssetData && PartialAssetData)> Callback,bool bSkipARFilteredAssets)
```

AST · строки 2514–2711

```
2518 Вызывает checkf(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread(), TEXT("Enumerating in-memory assets can only be done on the game thread or in the loader, there are too many GetAssetRegistryTags() still not thread-safe."))
2519 Записывает в bOutStopIteration значение false
2520 Вызывает UE_TRACK_REFERENCING_OPNAME_SCOPED(PackageAccessTrackingOps::NAME_ResetContext)
2523 Объявляет — const uint32 FilterWithoutPackageFlags = InFilter.WithoutPackageFlags | PKG_ForDiffing;
2524 Объявляет — const uint32 FilterWithPackageFlags = InFilter.WithPackageFlags;
2526 Операция — struct FFilterData { const UObject* Object; const UPackage* Package; FString PackageNameStr; FSoftObjectPath ObjectPath; }
2539 Объявляет — auto PassesLockSafeFilter = [&InFilter, bSkipARFilteredAssets, FilterWithoutPackageFlags, FilterWithPackageFlags] (const UObject* Obj, FFilterData& FilterData) { if (!Obj->IsAsset()) { return false; } // Skip assets that are currently loading if (Obj->HasAnyFlags(RF_NeedLoad)) { return false; } check(!Obj->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor)); check(!Obj->GetOutermostObject()->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor)); FilterData.Package = Obj->GetOutermost(); // Skip assets with any of the specified 'without' package flags if (FilterData.Package->HasAnyPackageFlags(FilterWithoutPackageFlags)) { return false; } // Skip assets without any the specified 'with' packages flags if (!FilterData.Package->HasAllPackagesFlags(FilterWithPackageFlags)) { return false; } // Skip classes that report themselves as assets but that the editor AssetRegistry is currently not counting as assets if (bSkipARFilteredAssets && UE::AssetRegistry::FFiltering::ShouldSkipAsset(Obj)) { return false; } // Package name const FName PackageName = FilterData.Package->GetFName(); if (InFilter.PackageNames.Num() && !InFilter.PackageNames.Contains(PackageName)) { return false; } // Asset Path FilterData.ObjectPath = FSoftObjectPath::ConstructFromObject(Obj); if (InFilter.SoftObjectPaths.Num() > 0) { if (!InFilter.SoftObjectPaths.Contains(FilterData.ObjectPath)) { return false; } } // Package path PackageName.ToString(FilterData.PackageNameStr); if (InFilter.PackagePaths.Num() > 0) { const FName PackagePath = FName(*FPackageName::GetLongPackagePath(FilterData.PackageNameStr)); if (!InFilter.PackagePaths.Contains(PackagePath)) { return false; } } FilterData.Object = Obj; return true; };
2610 Объявляет — auto RunUnsafeFilterAndCallback = [&Callback, &OutPackageNamesWithAssets] (FFilterData& FilterData, bool& bOutContinue) { // We mark the package found for this passing asset, so that any followup search for assets on disk will not // add a duplicate of this Asset. We do this here for convenience; it would be more correct to call it only for assets that // pass the callers remaining filters inside of Callback OutPackageNamesWithAssets.Add(FilterData.Package->GetFName()); // Could perhaps save some FName -> String conversions by creating this a bit earlier using the UObject constructor // to get package name and path. FAssetData PartialAssetData(MoveTemp(FilterData.PackageNameStr), FilterData.ObjectPath.ToString(), FilterData.Object->GetClass()->GetClassPathName(), FAssetDataTagMap(), FilterData.Package->GetChunkIDs(), FilterData.Package->GetPackageFlags()); // All filters passed, except for AssetRegistry filter; caller must check that one bOutContinue = Callback(FilterData.Object, MoveTemp(PartialAssetData)); };
2630 Если (InFilter.ClassPaths.Num() > 0 || InFilter.PackageNames.Num() > 0)
2632   Объявляет — TArray<UObject*, TInlineAllocator<10>> InMemoryObjects;
2633   Если (InFilter.ClassPaths.Num())
2635     Перебор — for (FTopLevelAssetPath ClassName : InFilter.ClassPaths)
2637       Объявляет — UClass* Class = FindObject<UClass>(ClassName);
2638       Если (Class != nullptr)
2640         Вызывает ForEachObjectOfClass(Class, [&InMemoryObjects](UObject* Object) { InMemoryObjects.Add(Object); }, false /* bIncludeDerivedClasses */, RF_NoFlags)
2647   Иначе
2649     Перебор — for (FName PackageName : InFilter.PackageNames)
2651       Объявляет — UPackage* Package = FindObjectFast<UPackage>(nullptr, PackageName);
2652       Если (Package != nullptr)
2657         Вызывает ForEachObjectWithPackage(Package, [&InMemoryObjects](UObject* Object) { // Avoid adding an element to InMemoryObjects for every UObject // There could be many UObjects (thousands) but only a single Asset if (Object->IsAsset()) { InMemoryObjects.Add(Object); } return true; })
2671   Объявляет — FFilterData ScratchFilterData;
2672   Перебор — for (const UObject* Object : InMemoryObjects)
2674     Если (PassesLockSafeFilter(Object, ScratchFilterData))
2676       Объявляет — bool bContinue = true;
2677       Вызывает RunUnsafeFilterAndCallback(ScratchFilterData, bContinue)
2678       Если (!bContinue)
2680         Записывает в bOutStopIteration значение true
2681         Завершает вызов без значения
2686 Иначе
2688   Объявляет — TArray<FFilterData> FirstPassFilterResults;
2689   Объявляет — FFilterData ScratchFilterData;
2690   Цикл — for (FThreadSafeObjectIterator ObjIt; ObjIt; ++ObjIt)
2692     Если (PassesLockSafeFilter(*ObjIt, ScratchFilterData))
2694       Вызывает FirstPassFilterResults.Add(MoveTemp(ScratchFilterData))
2698   Перебор — for (FFilterData& FilterData : FirstPassFilterResults)
2700     Объявляет — bool bContinue = true;
2701     Вызывает RunUnsafeFilterAndCallback(FilterData, bContinue)
2702     Если (!bContinue)
2704       Записывает в bOutStopIteration значение true
2705       Завершает вызов без значения
2708     Вызывает FPlatformMisc::PumpEssentialAppMessages()
```

<a id="sym-1175278"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper::__anon4346b7b41402

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2542 · function

```
UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper::__anon4346b7b41402(const UObject* Obj, FFilterData& FilterData)
```

Лямбда AST · строки 2542–2608

```
2540 Захват лямбды — [&InFilter, bSkipARFilteredAssets, FilterWithoutPackageFlags, FilterWithPackageFlags]
2543 Если (!Obj->IsAsset())
2545   Возвращает false
2549 Если (Obj->HasAnyFlags(RF_NeedLoad))
2551   Возвращает false
2554 Вызывает check(!Obj->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
2555 Вызывает check(!Obj->GetOutermostObject()->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
2557 Записывает в FilterData.Package значение Obj->GetOutermost()
2560 Если (FilterData.Package->HasAnyPackageFlags(FilterWithoutPackageFlags))
2562   Возвращает false
2566 Если (!FilterData.Package->HasAllPackagesFlags(FilterWithPackageFlags))
2568   Возвращает false
2572 Если (bSkipARFilteredAssets && UE::AssetRegistry::FFiltering::ShouldSkipAsset(Obj))
2574   Возвращает false
2578 Объявляет — const FName PackageName = FilterData.Package->GetFName();
2580 Если (InFilter.PackageNames.Num() && !InFilter.PackageNames.Contains(PackageName))
2582   Возвращает false
2586 Записывает в FilterData.ObjectPath значение FSoftObjectPath::ConstructFromObject(Obj)
2587 Если (InFilter.SoftObjectPaths.Num() > 0)
2589   Если (!InFilter.SoftObjectPaths.Contains(FilterData.ObjectPath))
2591     Возвращает false
2596 Вызывает PackageName.ToString(FilterData.PackageNameStr)
2597 Если (InFilter.PackagePaths.Num() > 0)
2599   Объявляет — const FName PackagePath = FName(*FPackageName::GetLongPackagePath(FilterData.PackageNameStr));
2600   Если (!InFilter.PackagePaths.Contains(PackagePath))
2602     Возвращает false
2606 Записывает в FilterData.Object значение Obj
2607 Возвращает true
```

<a id="sym-1175279"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper::__anon4346b7b41502

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2613 · function

```
UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper::__anon4346b7b41502(FFilterData& FilterData, bool& bOutContinue)
```

Лямбда AST · строки 2613–2627

```
2611 Захват лямбды — [&Callback, &OutPackageNamesWithAssets]
2617 Вызывает OutPackageNamesWithAssets.Add(FilterData.Package->GetFName())
2621 Объявляет — FAssetData PartialAssetData(MoveTemp(FilterData.PackageNameStr), FilterData.ObjectPath.ToString(), FilterData.Object->GetClass()->GetClassPathName(), FAssetDataTagMap(), FilterData.Package->GetChunkIDs(), FilterData.Package->GetPackageFlags());
2626 Записывает в bOutContinue значение Callback(FilterData.Object, MoveTemp(PartialAssetData))
```

<a id="sym-1175280"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper::__anon4346b7b41602

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2641 · function

```
UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper::__anon4346b7b41602(UObject* Object)
```

Лямбда AST · строки 2641–2643

```
2640 Захват лямбды — [&InMemoryObjects]
2642 Вызывает InMemoryObjects.Add(Object)
```

<a id="sym-1175281"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper::__anon4346b7b41702

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2658 · function

```
UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper::__anon4346b7b41702(UObject* Object)
```

Лямбда AST · строки 2658–2666

```
2657 Захват лямбды — [&InMemoryObjects]
2661 Если (Object->IsAsset())
2663   Вызывает InMemoryObjects.Add(Object)
2665 Возвращает true
```

<a id="sym-1175282"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2713 · function

```
void UE::AssetRegistry::Utils::EnumerateMemoryAssets(const FARCompiledFilter & InFilter,TSet<FName> & OutPackageNamesWithAssets,bool & bOutStopIteration,UE::AssetRegistry::Private::FInterfaceRWLock & InterfaceLock,const FAssetRegistryState & GuardedDataState,TFunctionRef<bool (FAssetData &&)> Callback,bool bSkipARFilteredAssets)
```

AST · строки 2713–2777

```
2717 Вызывает check(!InFilter.IsEmpty() && Utils::IsFilterValid(InFilter))
2720 Объявляет — IAssetRegistry::FPauseBackgroundProcessingScope PauseProcessingScopeGuard;
2722 Вызывает EnumerateMemoryAssetsHelper(InFilter, OutPackageNamesWithAssets, bOutStopIteration, [&InFilter, &Callback, &InterfaceLock, &GuardedDataState](const UObject* Object, FAssetData&& PartialAssetData) { FAssetRegistryTagsContextData Context(Object, EAssetRegistryTagsCaller::AssetRegistryQuery); Object->GetAssetRegistryTags(Context, PartialAssetData); { // GetAssetRegistryTags with EAssetRegistryTagsCaller::AssetRegistryQuery does not add some tags that // are too expensive to regularly compute but that exist in the on-disk Asset from SavePackage. // Our contract for on-disk versus in-memory tags is that in-memory tags override on-disk tags, but we // keep any on-disk tags that do not exist in the in-memory tags because they may be extended tags. UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock); const FAssetData* OnDiskAssetData = GuardedDataState.GetAssetByObjectPath(FSoftObjectPath::ConstructFromObject(Object)); if (OnDiskAssetData) { TOptional<FAssetDataTagMap> ModifiedTags = Utils::AddNonOverlappingTags(PartialAssetData, *OnDiskAssetData); if (ModifiedTags) { PartialAssetData.TagsAndValues = FAssetDataTagMapSharedView(MoveTemp(*ModifiedTags)); } #if !WITH_EDITORONLY_DATA // In non-editor builds, UObject::GetChunkIds returns an empty set. // Like our contract for tags, when the information is missing from the UObject, our contract // for that information in AssetRegistry queries is that we return the on-disk version of the data. // The on-disk version of the data for GetChunkIds is the data that was stored in the generated // AssetRegistry by calling AddChunkId for each chunkID that the cooker found the Asset to be in. PartialAssetData.SetChunkIDs(OnDiskAssetData->GetChunkIDs()); #endif } } // After adding tags, PartialAssetData is now a full AssetData // Tags and values if (InFilter.TagsAndValues.Num() > 0) { bool bMatch = false; for (const TPair<FName, TOptional<FString>>& FilterPair : InFilter.TagsAndValues) { FAssetTagValueRef RegistryValue = PartialAssetData.TagsAndValues.FindTag(FilterPair.Key); if (RegistryValue.IsSet() && (!FilterPair.Value.IsSet() || RegistryValue == FilterPair.Value.GetValue())) { bMatch = true; break; } } if (!bMatch) { return true; } } // All filters passed return Callback(MoveTemp(PartialAssetData)); }, bSkipARFilteredAssets)
```

<a id="sym-1175283"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssets::__anon4346b7b41802

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2724 · function

```
UE::AssetRegistry::Utils::EnumerateMemoryAssets::__anon4346b7b41802(const UObject* Object, FAssetData&& PartialAssetData)
```

Лямбда AST · строки 2724–2776

```
2723 Захват лямбды — [&InFilter, &Callback, &InterfaceLock, &GuardedDataState]
2725 Объявляет — FAssetRegistryTagsContextData Context(Object, EAssetRegistryTagsCaller::AssetRegistryQuery);
2726 Вызывает Object->GetAssetRegistryTags(Context, PartialAssetData)
2732 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2733 Объявляет — const FAssetData* OnDiskAssetData = GuardedDataState.GetAssetByObjectPath(FSoftObjectPath::ConstructFromObject(Object));
2734 Если (OnDiskAssetData)
2736   Объявляет — TOptional<FAssetDataTagMap> ModifiedTags = Utils::AddNonOverlappingTags(PartialAssetData, *OnDiskAssetData);
2737   Если (ModifiedTags)
2739     Записывает в PartialAssetData.TagsAndValues значение FAssetDataTagMapSharedView(MoveTemp(*ModifiedTags))
2741   Ветка препроцессора — #if !WITH_EDITORONLY_DATA
2747     Вызывает PartialAssetData.SetChunkIDs(OnDiskAssetData->GetChunkIDs())
2754 Если (InFilter.TagsAndValues.Num() > 0)
2756   Объявляет — bool bMatch = false;
2757   Перебор — for (const TPair<FName, TOptional<FString>>& FilterPair : InFilter.TagsAndValues)
2759     Объявляет — FAssetTagValueRef RegistryValue = PartialAssetData.TagsAndValues.FindTag(FilterPair.Key);
2761     Если (RegistryValue.IsSet() && (!FilterPair.Value.IsSet() || RegistryValue == FilterPair.Value.GetValue()))
2763       Записывает в bMatch значение true
2764       Выходит из ближайшего цикла или switch — break;
2768   Если (!bMatch)
2770     Возвращает true
2775 Возвращает Callback(MoveTemp(PartialAssetData))
```

<a id="sym-1175284"></a>

## UE::AssetRegistry::FAssetRegistryImpl::EnumerateDiskAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2781 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::EnumerateDiskAssets(const FARCompiledFilter & InFilter,TSet<FName> & PackagesToSkip,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 2781–2787

```
2784 Вызывает check(!InFilter.IsEmpty() && Utils::IsFilterValid(InFilter))
2785 Вызывает PackagesToSkip.Append(CachedEmptyPackages)
2786 Вызывает State.EnumerateAssets(InFilter, PackagesToSkip, Callback, InEnumerateFlags)
```

<a id="sym-1175285"></a>

## UAssetRegistryImpl::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2791 · function

```
FAssetData UAssetRegistryImpl::GetAssetByObjectPath(const FSoftObjectPath & ObjectPath,bool bIncludeOnlyOnDiskAssets,bool bSkipARFilteredAssets) const
```

AST · строки 2791–2820

```
2793 Если (!bIncludeOnlyOnDiskAssets)
2795   Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
2796   Вызывает ObjectPath.ToString(Builder)
2797   Объявляет — UObject* Asset = FindObject<UObject>(nullptr, *Builder);
2799   Если (Asset)
2801     Если (!bSkipARFilteredAssets || !UE::AssetRegistry::FFiltering::ShouldSkipAsset(Asset))
2803       Возвращает FAssetData(Asset, FAssetData::ECreationFlags::None /** Do not allow blueprint classes */, EAssetRegistryTagsCaller::AssetRegistryQuery)
2806     Иначе
2808       Возвращает FAssetData()
2814 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2815 Объявляет — const FAssetRegistryState& State = GuardedData.GetState();
2816 Объявляет — const FAssetData* FoundData = State.GetAssetByObjectPath(ObjectPath);
2817 Возвращает (FoundData && !State.IsPackageUnmountedAndFiltered(FoundData->PackageName) && (!bSkipARFilteredAssets || !GuardedData.ShouldSkipAsset(FoundData->AssetClassPath, FoundData->PackageFlags))) ? *FoundData : FAssetData()
```

<a id="sym-1175286"></a>

## UAssetRegistryImpl::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2822 · function

```
FAssetData UAssetRegistryImpl::GetAssetByObjectPath(const FName ObjectPath,bool bIncludeOnlyOnDiskAssets) const
```

AST · строки 2822–2827

```
2824 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2825 Возвращает GetAssetByObjectPath(FSoftObjectPath(ObjectPath.ToString()), bIncludeOnlyOnDiskAssets)
2826 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1175287"></a>

## UAssetRegistryImpl::TryGetAssetByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2829 · function

```
UE::AssetRegistry::EExists UAssetRegistryImpl::TryGetAssetByObjectPath(const FSoftObjectPath & ObjectPath,FAssetData & OutAssetData) const
```

AST · строки 2829–2845

```
2831 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2832 Объявляет — const bool bAssetRegistryHasFullKnowledge = GuardedData.IsSearchAllAssets() && !GuardedData.IsGathering();
2833 Объявляет — const FAssetRegistryState& State = GuardedData.GetState();
2834 Объявляет — const FAssetData* FoundData = State.GetAssetByObjectPath(ObjectPath);
2835 Если (!FoundData)
2837   Если (!bAssetRegistryHasFullKnowledge)
2839     Возвращает UE::AssetRegistry::EExists::Unknown
2841   Возвращает UE::AssetRegistry::EExists::DoesNotExist
2843 Записывает в OutAssetData значение *FoundData
2844 Возвращает UE::AssetRegistry::EExists::Exists
```

<a id="sym-1175288"></a>

## UAssetRegistryImpl::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2847 · function

```
UE::AssetRegistry::EExists UAssetRegistryImpl::TryGetAssetPackageData(const FName PackageName,FAssetPackageData & OutAssetPackageData,bool bFailIfLockHeld) const
```

AST · строки 2847–2851

```
2849 Объявляет — FName OutCorrectCasePackageName;
2850 Возвращает TryGetAssetPackageData(PackageName, OutAssetPackageData, OutCorrectCasePackageName, bFailIfLockHeld)
```

<a id="sym-1175289"></a>

## UAssetRegistryImpl::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2853 · function

```
UE::AssetRegistry::EExists UAssetRegistryImpl::TryGetAssetPackageData(const FName PackageName,FAssetPackageData & OutAssetPackageData,FName & OutCorrectCasePackageName,bool bFailIfLockHeld) const
```

AST с фрагментами · строки 2853–2891

```
2855 Если (!InterfaceLock.TryReadLock())
2857   Если (bFailIfLockHeld)
2859     Возвращает UE::AssetRegistry::EExists::Unknown
2861   Вызывает InterfaceLock.ReadLock()
2863 Операция — ON_SCOPE_EXIT { InterfaceLock.ReadUnlock(); }
2868 Объявляет — const bool bLocalIsGathering = GuardedData.IsGathering();
2869 Объявляет — const bool bAssetRegistryHasFullKnowledge = GuardedData.IsSearchAllAssets() && !bLocalIsGathering;
2870 Объявляет — const FAssetRegistryState& State = GuardedData.GetState();
2871 Объявляет — const FAssetPackageData* FoundData = State.GetAssetPackageData(PackageName, OutCorrectCasePackageName);
2872 Если (!FoundData)
2874   Если (!bAssetRegistryHasFullKnowledge)
2876     Возвращает UE::AssetRegistry::EExists::Unknown
2878   Возвращает UE::AssetRegistry::EExists::DoesNotExist
2885 Иначе
2885   Если (FoundData->GetPackageLocation() == FPackageName::EPackageLocationFilter::IoDispatcher && (bLocalIsGathering || !IsEngineStartupModuleLoadingComplete()))
2887     Возвращает UE::AssetRegistry::EExists::Unknown
2889 Записывает в OutAssetPackageData значение *FoundData
2890 Возвращает UE::AssetRegistry::EExists::Exists
```

<a id="sym-1175290"></a>

## UAssetRegistryImpl::GetAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2893 · function

```
bool UAssetRegistryImpl::GetAllAssets(TArray<FAssetData> & OutAssetData,bool bIncludeOnlyOnDiskAssets) const
```

AST · строки 2893–2922

```
2895 Объявляет — const double GetAllAssetsStartTime = FPlatformTime::Seconds();
2896 Объявляет — TSet<FName> PackageNamesToSkip;
2899 Если (!bIncludeOnlyOnDiskAssets)
2901   Объявляет — bool bStopIterationUnused;
2902   Вызывает UE::AssetRegistry::Utils::EnumerateAllMemoryAssets(PackageNamesToSkip, bStopIterationUnused, [&OutAssetData](FAssetData&& AssetData) { OutAssetData.Add(MoveTemp(AssetData)); return true; })
2911 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2912 Вызывает GuardedData.EnumerateAllDiskAssets(PackageNamesToSkip, [&OutAssetData](const FAssetData& AssetData) { OutAssetData.Add(AssetData); return true; })
2920 Вызывает UE_LOGF(LogAssetRegistry, VeryVerbose, "GetAllAssets completed in %0.4f seconds", FPlatformTime::Seconds() - GetAllAssetsStartTime)
2921 Возвращает true
```

<a id="sym-1175291"></a>

## UAssetRegistryImpl::GetAllAssets::__anon4346b7b41902

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2904 · function

```
UAssetRegistryImpl::GetAllAssets::__anon4346b7b41902(FAssetData&& AssetData)
```

Лямбда AST · строки 2904–2907

```
2903 Захват лямбды — [&OutAssetData]
2905 Вызывает OutAssetData.Add(MoveTemp(AssetData))
2906 Возвращает true
```

<a id="sym-1175292"></a>

## UAssetRegistryImpl::GetAllAssets::__anon4346b7b41a02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2914 · function

```
UAssetRegistryImpl::GetAllAssets::__anon4346b7b41a02(const FAssetData& AssetData)
```

Лямбда AST · строки 2914–2917

```
2913 Захват лямбды — [&OutAssetData]
2915 Вызывает OutAssetData.Add(AssetData)
2916 Возвращает true
```

<a id="sym-1175293"></a>

## UAssetRegistryImpl::EnumerateAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2924 · function

```
bool UAssetRegistryImpl::EnumerateAllAssets(TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 2924–3003

```
2926 Объявляет — using namespace UE::AssetRegistry;
2927 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UAssetRegistryImpl::EnumerateAllAssets")
2929 Объявляет — TSet<FName> PackageNamesToSkip;
2931 Если (!EnumHasAnyFlags(InEnumerateFlags, EEnumerateAssetsFlags::OnlyOnDiskAssets))
2933   Объявляет — bool bStopIteration;
2934   Вызывает UE::AssetRegistry::Utils::EnumerateAllMemoryAssets(PackageNamesToSkip, bStopIteration, [&Callback](FAssetData&& AssetData) { return Callback(AssetData); })
2939   Если (bStopIteration)
2941     Возвращает true
2945 Если (EnumHasAnyFlags(InEnumerateFlags, EEnumerateAssetsFlags::Parallel))
2948   Объявляет — TMpscQueue<FAssetData> OnDiskAssetDatasQueue;
2949   Объявляет — TArray<FAssetData, TInlineAllocator<128>> OnDiskAssetDatas;
2951   Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2952   Вызывает GuardedData.EnumerateAllDiskAssets(PackageNamesToSkip, [&OnDiskAssetDatasQueue](const FAssetData& AssetData) { OnDiskAssetDatasQueue.Enqueue(AssetData); return true; }, InEnumerateFlags)
2958   Вызывает OnDiskAssetDatas.Reserve(GuardedData.State.GetNumAssets())
2960   Объявляет — FAssetData AssetData;
2961   Цикл с условием — while (OnDiskAssetDatasQueue.Dequeue(AssetData))
2963     Вызывает OnDiskAssetDatas.Add(MoveTemp(AssetData))
2966   Вызывает ParallelFor(OnDiskAssetDatas.Num(), [&OnDiskAssetDatas, &Callback](int32 Index) { const FAssetData& AssetData = OnDiskAssetDatas[Index]; // The Callback returns bContinueIterating, and it would be nice to have a contract that we never // call the Callback again after it returns bContinueIterating. But guaranteeing that contract in // multithreaded code is not possible without taking a lock which is prohibitively expensive. So // for the parallel version of EnumerateAllAssets, we require that the caller handle the Callback // being called again even after it returns false. Since we have that requirement, and we don't // expect it to be important for performance to early exit as soon as possible, we omit early exiting // entirely to get a performance benefit from not needing to frequently test a contended atomic. (void)Callback(AssetData); })
2979 Иначе
2982   Объявляет — TArray<FAssetData, TInlineAllocator<128>> OnDiskAssetDatas;
2984   Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
2985   Вызывает OnDiskAssetDatas.Reserve(GuardedData.State.GetNumAssets())
2986   Вызывает GuardedData.EnumerateAllDiskAssets(PackageNamesToSkip, [&OnDiskAssetDatas](const FAssetData& AssetData) { OnDiskAssetDatas.Add(AssetData); return true; }, InEnumerateFlags)
2994   Перебор — for (const FAssetData& AssetData : OnDiskAssetDatas)
2996     Если (!Callback(AssetData))
2998       Возвращает true
3002 Возвращает true
```

<a id="sym-1175294"></a>

## UAssetRegistryImpl::EnumerateAllAssets::__anon4346b7b41b02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2936 · function

```
UAssetRegistryImpl::EnumerateAllAssets::__anon4346b7b41b02(FAssetData&& AssetData)
```

Лямбда AST · строки 2936–2938

```
2935 Захват лямбды — [&Callback]
2937 Возвращает Callback(AssetData)
```

<a id="sym-1175295"></a>

## UAssetRegistryImpl::EnumerateAllAssets::__anon4346b7b41c02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2954 · function

```
UAssetRegistryImpl::EnumerateAllAssets::__anon4346b7b41c02(const FAssetData& AssetData)
```

Лямбда AST · строки 2954–2957

```
2953 Захват лямбды — [&OnDiskAssetDatasQueue]
2955 Вызывает OnDiskAssetDatasQueue.Enqueue(AssetData)
2956 Возвращает true
```

<a id="sym-1175296"></a>

## UAssetRegistryImpl::EnumerateAllAssets::__anon4346b7b41d02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2967 · function

```
UAssetRegistryImpl::EnumerateAllAssets::__anon4346b7b41d02(int32 Index)
```

Лямбда AST · строки 2967–2977

```
2966 Захват лямбды — [&OnDiskAssetDatas, &Callback]
2968 Объявляет — const FAssetData& AssetData = OnDiskAssetDatas[Index];
2976 Операция — (void)Callback(AssetData)
```

<a id="sym-1175297"></a>

## UAssetRegistryImpl::EnumerateAllAssets::__anon4346b7b41e02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 2988 · function

```
UAssetRegistryImpl::EnumerateAllAssets::__anon4346b7b41e02(const FAssetData& AssetData)
```

Лямбда AST · строки 2988–2991

```
2987 Захват лямбды — [&OnDiskAssetDatas]
2989 Вызывает OnDiskAssetDatas.Add(AssetData)
2990 Возвращает true
```

<a id="sym-1175298"></a>

## UE::AssetRegistry::Utils::EnumerateAllMemoryAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3011 · function

```
void UE::AssetRegistry::Utils::EnumerateAllMemoryAssets(TSet<FName> & OutPackageNamesWithAssets,bool & bOutStopIteration,TFunctionRef<bool (FAssetData &&)> Callback)
```

AST · строки 3011–3029

```
3014 Вызывает checkf(IsInGameThread() || IsInAsyncLoadingThread() || IsInParallelLoadingThread(), TEXT("Enumerating memory assets can only be done on the game thread or in the loader, there are too many GetAssetRegistryTags() still not thread-safe."))
3015 Записывает в bOutStopIteration значение false
3016 Цикл — for (FThreadSafeObjectIterator ObjIt; ObjIt; ++ObjIt)
3018   Если (ObjIt->IsAsset() && !UE::AssetRegistry::FFiltering::ShouldSkipAsset(*ObjIt))
3020     Объявляет — FAssetData AssetData(*ObjIt, true /* bAllowBlueprintClass */);
3021     Вызывает OutPackageNamesWithAssets.Add(AssetData.PackageName)
3022     Если (!Callback(MoveTemp(AssetData)))
3024       Записывает в bOutStopIteration значение true
3025       Завершает вызов без значения
```

<a id="sym-1175299"></a>

## UE::AssetRegistry::FAssetRegistryImpl::EnumerateAllDiskAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3033 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::EnumerateAllDiskAssets(TSet<FName> & PackageNamesToSkip,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 3033–3037

```
3035 Вызывает PackageNamesToSkip.Append(CachedEmptyPackages)
3036 Вызывает State.EnumerateAllAssets(PackageNamesToSkip, Callback, InEnumerateFlags)
```

<a id="sym-1175300"></a>

## UAssetRegistryImpl::GetPackagesByName

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3041 · function

```
void UAssetRegistryImpl::GetPackagesByName(FStringView PackageName,TArray<FName> & OutPackageNames) const
```

AST · строки 3041–3049

```
3043 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3044 Объявляет — const FAssetRegistryState& State = GuardedData.GetState();
3045 Вызывает UE_CLOGF(GuardedData.IsInitialSearchStarted() && !GuardedData.IsInitialSearchCompleted(), LogAssetRegistry, Warning, "GetPackagesByName has been called before AssetRegistry gather is complete and it does not wait. " "The search may return incomplete results.")
3047 Вызывает State.GetPackagesByName(PackageName, OutPackageNames)
```

<a id="sym-1175301"></a>

## UAssetRegistryImpl::GetFirstPackageByName

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3051 · function

```
FName UAssetRegistryImpl::GetFirstPackageByName(FStringView PackageName) const
```

AST · строки 3051–3083

```
3053 Объявляет — FName LongPackageName;
3054 Объявляет — bool bSearchAllAssets;
3056 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3057 Объявляет — const FAssetRegistryState& State = GuardedData.GetState();
3058 Вызывает UE_CLOGF(GuardedData.IsInitialSearchStarted() && !GuardedData.IsInitialSearchCompleted(), LogAssetRegistry, Warning, "GetFirstPackageByName has been called before AssetRegistry gather is complete and it does not wait. " "The search may fail to find the package.")
3060 Записывает в LongPackageName значение State.GetFirstPackageByName(PackageName)
3061 Записывает в bSearchAllAssets значение GuardedData.IsSearchAllAssets()
3063 Ветка препроцессора — #if WITH_EDITOR
3064   Если (!GIsEditor && !bSearchAllAssets)
3070     Если (LongPackageName.IsNone())
3072       Вызывает UE_LOGF(LogAssetRegistry, Warning, "GetFirstPackageByName is being called in `-game` to resolve partial package name. " "This may cause a slow scan on disk. " "Consider using the fully qualified package name for better performance. ")
3074       Объявляет — FString LongPackageNameString;
3075       Если (FPackageName::SearchForPackageOnDisk(FString(PackageName), &LongPackageNameString))
3077         Записывает в LongPackageName значение FName(*LongPackageNameString)
3082 Возвращает LongPackageName
```

<a id="sym-1175302"></a>

## UAssetRegistryImpl::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3085 · function

```
bool UAssetRegistryImpl::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 3085–3089

```
3087 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3088 Возвращает GuardedData.GetState().GetDependencies(AssetIdentifier, OutDependencies, Category, Flags)
```

<a id="sym-1175303"></a>

## UAssetRegistryImpl::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3091 · function

```
bool UAssetRegistryImpl::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 3091–3095

```
3093 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3094 Возвращает GuardedData.GetState().GetDependencies(AssetIdentifier, OutDependencies, Category, Flags)
```

<a id="sym-1175304"></a>

## ConvertAssetIdentifiersToPackageNames

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3097 · function

```
void ConvertAssetIdentifiersToPackageNames(const TArray<FAssetIdentifier> & AssetIdentifiers,TArray<FName> & OutPackageNames)
```

AST · строки 3097–3114

```
3100 Вызывает OutPackageNames.Reserve(OutPackageNames.Num() + AssetIdentifiers.Num())
3101 Перебор — for (const FAssetIdentifier& AssetId : AssetIdentifiers)
3103   Если (AssetId.PackageName != NAME_None)
3105     Вызывает OutPackageNames.Add(AssetId.PackageName)
3110 Вызывает OutPackageNames.Sort( FNameFastLess() )
3112 Объявляет — int UniqueNum = Algo::Unique( OutPackageNames );
3113 Вызывает OutPackageNames.SetNum(UniqueNum, EAllowShrinking::No)
```

<a id="sym-1175305"></a>

## UAssetRegistryImpl::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3116 · function

```
bool UAssetRegistryImpl::GetDependencies(FName PackageName,TArray<FName> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 3116–3125

```
3118 Объявляет — TArray<FAssetIdentifier> TempDependencies;
3119 Если (!GetDependencies(FAssetIdentifier(PackageName), TempDependencies, Category, Flags))
3121   Возвращает false
3123 Вызывает ConvertAssetIdentifiersToPackageNames(TempDependencies, OutDependencies)
3124 Возвращает true
```

<a id="sym-1175306"></a>

## UAssetRegistryImpl::ContainsDependency

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3127 · function

```
bool UAssetRegistryImpl::ContainsDependency(FName PackageName,FName QueryDependencyName,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 3127–3133

```
3130 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3131 Возвращает GuardedData.GetState().ContainsDependency(FAssetIdentifier(PackageName), FAssetIdentifier(QueryDependencyName), Category, Flags)
```

<a id="sym-1175307"></a>

## IAssetRegistry::K2_GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3135 · function

```
bool IAssetRegistry::K2_GetDependencies(FName PackageName,const FAssetRegistryDependencyOptions & DependencyOptions,TArray<FName> & OutDependencies) const
```

AST · строки 3135–3152

```
3137 Объявляет — UE::AssetRegistry::FDependencyQuery Flags;
3138 Объявляет — bool bResult = false;
3139 Если (DependencyOptions.GetPackageQuery(Flags))
3141   Записывает в bResult значение GetDependencies(PackageName, OutDependencies, UE::AssetRegistry::EDependencyCategory::Package, Flags) || bResult
3143 Если (DependencyOptions.GetSearchableNameQuery(Flags))
3145   Записывает в bResult значение GetDependencies(PackageName, OutDependencies, UE::AssetRegistry::EDependencyCategory::SearchableName, Flags) || bResult
3147 Если (DependencyOptions.GetManageQuery(Flags))
3149   Записывает в bResult значение GetDependencies(PackageName, OutDependencies, UE::AssetRegistry::EDependencyCategory::Manage, Flags) || bResult
3151 Возвращает bResult
```

<a id="sym-1175308"></a>

## UAssetRegistryImpl::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3154 · function

```
bool UAssetRegistryImpl::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 3154–3158

```
3156 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3157 Возвращает GuardedData.GetState().GetReferencers(AssetIdentifier, OutReferencers, Category, Flags)
```

<a id="sym-1175309"></a>

## UAssetRegistryImpl::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3160 · function

```
bool UAssetRegistryImpl::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 3160–3164

```
3162 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3163 Возвращает GuardedData.GetState().GetReferencers(AssetIdentifier, OutReferencers, Category, Flags)
```

<a id="sym-1175310"></a>

## UAssetRegistryImpl::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3166 · function

```
bool UAssetRegistryImpl::GetReferencers(FName PackageName,TArray<FName> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 3166–3176

```
3168 Объявляет — TArray<FAssetIdentifier> TempReferencers;
3170 Если (!GetReferencers(FAssetIdentifier(PackageName), TempReferencers, Category, Flags))
3172   Возвращает false
3174 Вызывает ConvertAssetIdentifiersToPackageNames(TempReferencers, OutReferencers)
3175 Возвращает true
```

<a id="sym-1175311"></a>

## IAssetRegistry::K2_GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3178 · function

```
bool IAssetRegistry::K2_GetReferencers(FName PackageName,const FAssetRegistryDependencyOptions & ReferenceOptions,TArray<FName> & OutReferencers) const
```

AST · строки 3178–3196

```
3180 Объявляет — UE::AssetRegistry::FDependencyQuery Flags;
3181 Объявляет — bool bResult = false;
3182 Если (ReferenceOptions.GetPackageQuery(Flags))
3184   Записывает в bResult значение GetReferencers(PackageName, OutReferencers, UE::AssetRegistry::EDependencyCategory::Package, Flags) || bResult
3186 Если (ReferenceOptions.GetSearchableNameQuery(Flags))
3188   Записывает в bResult значение GetReferencers(PackageName, OutReferencers, UE::AssetRegistry::EDependencyCategory::SearchableName, Flags) || bResult
3190 Если (ReferenceOptions.GetManageQuery(Flags))
3192   Записывает в bResult значение GetReferencers(PackageName, OutReferencers, UE::AssetRegistry::EDependencyCategory::Manage, Flags) || bResult
3195 Возвращает bResult
```

<a id="sym-1175312"></a>

## UAssetRegistryImpl::GetAssetPackageDataCopy

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3198 · function

```
TOptional<FAssetPackageData> UAssetRegistryImpl::GetAssetPackageDataCopy(FName PackageName) const
```

AST · строки 3198–3203

```
3200 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3201 Объявляет — const FAssetPackageData* AssetPackageData = GuardedData.GetState().GetAssetPackageData(PackageName);
3202 Возвращает AssetPackageData ? *AssetPackageData : TOptional<FAssetPackageData>()
```

<a id="sym-1175313"></a>

## UAssetRegistryImpl::GetAssetPackageDatasCopy

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3205 · function

```
TArray<TOptional<FAssetPackageData>> UAssetRegistryImpl::GetAssetPackageDatasCopy(TArrayView<FName> PackageNames) const
```

AST · строки 3205–3224

```
3207 Объявляет — TArray<TOptional<FAssetPackageData>> OutAssetPackagesData;
3208 Вызывает OutAssetPackagesData.Reserve(PackageNames.Num())
3210 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3211 Перебор — for (FName PackageName : PackageNames)
3213   Если (const FAssetPackageData* AssetPackageData = GuardedData.GetState().GetAssetPackageData(PackageName))
3215     Вызывает OutAssetPackagesData.Emplace(*AssetPackageData)
3217   Иначе
3219     Вызывает OutAssetPackagesData.Add(TOptional<FAssetPackageData>())
3223 Возвращает OutAssetPackagesData
```

<a id="sym-1175314"></a>

## UAssetRegistryImpl::EnumerateAllPackages

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3226 · function

```
void UAssetRegistryImpl::EnumerateAllPackages(TFunctionRef<void (FName PackageName,const FAssetPackageData & PackageData)> Callback,UE::AssetRegistry::EEnumeratePackagesFlags InEnumerateFlags) const
```

AST · строки 3226–3250

```
3228 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3229 Если (EnumHasAnyFlags(InEnumerateFlags, UE::AssetRegistry::EEnumeratePackagesFlags::Parallel))
3231   Объявляет — const TMap<FName, const FAssetPackageData*>& DataMap = GuardedData.GetState().GetAssetPackageDataMap();
3232   Объявляет — int32 MaxId = DataMap.GetMaxIndex();
3233   Вызывает ParallelFor(MaxId, [&DataMap, &Callback](int32 Index) { FSetElementId Id = FSetElementId::FromInteger(Index); if (DataMap.IsValidId(Id)) { const TPair<FName, const FAssetPackageData*>& Pair = DataMap.Get(Id); Callback(Pair.Key, *Pair.Value); } })
3243 Иначе
3245   Перебор — for (const TPair<FName, const FAssetPackageData*>& Pair : GuardedData.GetState().GetAssetPackageDataMap())
3247     Вызывает Callback(Pair.Key, *Pair.Value)
```

<a id="sym-1175315"></a>

## UAssetRegistryImpl::EnumerateAllPackages::__anon4346b7b41f02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3234 · function

```
UAssetRegistryImpl::EnumerateAllPackages::__anon4346b7b41f02(int32 Index)
```

Лямбда AST · строки 3234–3241

```
3233 Захват лямбды — [&DataMap, &Callback]
3235 Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
3236 Если (DataMap.IsValidId(Id))
3238   Объявляет — const TPair<FName, const FAssetPackageData*>& Pair = DataMap.Get(Id);
3239   Вызывает Callback(Pair.Key, *Pair.Value)
```

<a id="sym-1175316"></a>

## UAssetRegistryImpl::DoesPackageExistOnDisk

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3252 · function

```
bool UAssetRegistryImpl::DoesPackageExistOnDisk(FName PackageName,FString * OutCorrectCasePackageName,FString * OutExtension) const
```

AST с фрагментами · строки 3252–3380

```
3254 Объявляет — auto CalculateExtension = [](const FString& PackageNameStr, TConstArrayView<FAssetData> Assets) -> FString { FTopLevelAssetPath ClassRedirector = UE::AssetRegistry::GetClassPathObjectRedirector(); bool bContainsMap = false; bool bContainsRedirector = false; for (const FAssetData& Asset : Assets) { bContainsMap |= ((Asset.PackageFlags & PKG_ContainsMap) != 0); bContainsRedirector |= (Asset.AssetClassPath == ClassRedirector); } if (!bContainsMap && bContainsRedirector) { // presence of map -> .umap // But we can only assume lack of map -> .uasset if we know the type of every object in the package. // If we don't, because there was a redirector, we have to check the package on disk

			// Note, the 'internal' version of DoesPackageExist must be used to avoid re-entering the AssetRegistry's lock resulting in deadlock FPackagePath PackagePath; if (FPackageName::InternalDoesPackageExistEx(PackageNameStr, FPackageName::EPackageLocationFilter::Any, false /*bMatchCaseOnDisk*/, &PackagePath) != FPackageName::EPackageLocationFilter::None) { return FString(PackagePath.GetExtensionString(EPackageSegment::Header)); } } return bContainsMap ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension(); };
3281 Ветка препроцессора — #if WITH_EDITOR
3282   Если (GIsEditor)
3286     Объявляет — FString PackageNameStr = PackageName.ToString();
3287     Если (FPackageName::IsScriptPackage(PackageNameStr))
3290       Возвращает false
3293     Объявляет — FName CorrectCasePackageName;
3294     Объявляет — const FAssetPackageData* AssetPackageData;
3296     Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3297     Записывает в AssetPackageData значение GuardedData.GetState().GetAssetPackageData(PackageName, CorrectCasePackageName)
3299     Объявляет — const static bool bVerifyNegativeResults = FParse::Param(FCommandLine::Get(), TEXT("AssetRegistryValidatePackageExists"));
3300     Если (bVerifyNegativeResults && !AssetPackageData)
3303       Объявляет — FPackagePath PackagePath;
3304       Если (FPackageName::InternalDoesPackageExistEx(PackageNameStr, FPackageName::EPackageLocationFilter::Any, false /*bMatchCaseOnDisk*/, &PackagePath) != FPackageName::EPackageLocationFilter::None)
3307         Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package %ls exists on disk but does not exist in the AssetRegistry", *PackageNameStr)
3308         Если (OutCorrectCasePackageName)
3310           Записывает в *OutCorrectCasePackageName значение PackagePath.GetLocalFullPath()
3312         Если (OutExtension)
3314           Записывает в *OutExtension значение PackagePath.GetExtensionString(EPackageSegment::Header)
3316         Возвращает true
3320     Если (!AssetPackageData)
3322       Возвращает false
3325     Если (OutCorrectCasePackageName)
3327       Записывает в *OutCorrectCasePackageName значение CorrectCasePackageName.ToString()
3329     Если (OutExtension)
3331       Если (AssetPackageData->Extension == EPackageExtension::Unspecified || AssetPackageData->Extension == EPackageExtension::Custom)
3334         Объявляет — FPackagePath PackagePath;
3335         Если (FPackageName::InternalDoesPackageExistEx(PackageNameStr, FPackageName::EPackageLocationFilter::Any, false /* bMatchCaseOnDisk*/, &PackagePath) != FPackageName::EPackageLocationFilter::None)
3338           Записывает в *OutExtension значение PackagePath.GetExtensionString(EPackageSegment::Header)
3340         Иначе
3342           Вызывает UE_LOGF(LogAssetRegistry, Error, "UAssetRegistryImpl::DoesPackageExistOnDisk failed to find the extension for %ls. The package exists in the AssetRegistry but does not exist on disk.", *PackageNameStr)
3345           Объявляет — TArray<FAssetData> Assets;
3346           Вызывает GetAssetsByPackageName(PackageName, Assets, /*bIncludeOnlyDiskAssets*/ true)
3347           Записывает в *OutExtension значение CalculateExtension(PackageNameStr, Assets)
3350       Иначе
3352         Записывает в *OutExtension значение LexToString(AssetPackageData->Extension)
3355     Возвращает true
3357   Фрагмент с неоднозначным синтаксисом — else
3362 Объявляет — TArray<FAssetData> Assets;
3363 Вызывает GetAssetsByPackageName(PackageName, Assets, /*bIncludeOnlyDiskAssets*/ true)
3364 Если (Assets.Num() == 0)
3366   Возвращает false
3368 Объявляет — FString PackageNameStr = PackageName.ToString();
3369 Если (OutCorrectCasePackageName)
3372   Записывает в *OutCorrectCasePackageName значение PackageNameStr
3374 Если (OutExtension)
3376   Записывает в *OutExtension значение CalculateExtension(PackageNameStr, Assets)
3378 Возвращает true
```

<a id="sym-1175317"></a>

## UAssetRegistryImpl::DoesPackageExistOnDisk::__anon4346b7b42002

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3255 · function

```
FString UAssetRegistryImpl::DoesPackageExistOnDisk::__anon4346b7b42002(const FString& PackageNameStr, TConstArrayView<FAssetData> Assets)
```

Лямбда AST · строки 3255–3279

```
3254 Захват лямбды — []
3256 Объявляет — FTopLevelAssetPath ClassRedirector = UE::AssetRegistry::GetClassPathObjectRedirector();
3257 Объявляет — bool bContainsMap = false;
3258 Объявляет — bool bContainsRedirector = false;
3259 Перебор — for (const FAssetData& Asset : Assets)
3261   Обновляет bContainsMap операцией |= с ((Asset.PackageFlags & PKG_ContainsMap) != 0)
3262   Обновляет bContainsRedirector операцией |= с (Asset.AssetClassPath == ClassRedirector)
3264 Если (!bContainsMap && bContainsRedirector)
3271   Объявляет — FPackagePath PackagePath;
3272   Если (FPackageName::InternalDoesPackageExistEx(PackageNameStr, FPackageName::EPackageLocationFilter::Any, false /*bMatchCaseOnDisk*/, &PackagePath) != FPackageName::EPackageLocationFilter::None)
3275     Возвращает FString(PackagePath.GetExtensionString(EPackageSegment::Header))
3278 Возвращает bContainsMap ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension()
```

<a id="sym-1175318"></a>

## UAssetRegistryImpl::GetRedirectedObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3382 · function

```
FSoftObjectPath UAssetRegistryImpl::GetRedirectedObjectPath(const FSoftObjectPath & ObjectPath)
```

AST · строки 3382–3408

```
3386 Если (!GuardedData.IsGathering())
3388   Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock ReadScopeLock(InterfaceLock);
3389   Если (GuardedData.IsSearchAllAssets())
3391     Возвращает GuardedData.GetRedirectedObjectPath(ReadScopeLock, ObjectPath)
3395 Объявляет — FSoftObjectPath RedirectedObjectPath;
3396 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
3397 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
3398 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
3400 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
3401 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock WriteScopeLock(InterfaceLock);
3402 Вызывает GetInheritanceContextWithRequiredLock(WriteScopeLock, InheritanceContext, InheritanceBuffer)
3403 Записывает в RedirectedObjectPath значение GuardedData.GetAndScanRedirectedObjectPath(WriteScopeLock, ObjectPath, &EventContext, &InheritanceContext)
3405 Вызывает Broadcast(EventContext)
3407 Возвращает RedirectedObjectPath
```

<a id="sym-1175319"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3413 · function

```
FSoftObjectPath UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath(FInterfaceReadScopeLock & ScopeLock,const FSoftObjectPath & ObjectPath)
```

Возвращает результат GetRedirectedObjectPath с аргументами ScopeLock, ObjectPath, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3413–3416

```
3415 Возвращает GetRedirectedObjectPath(ScopeLock, ObjectPath, nullptr, nullptr)
```

<a id="sym-1175320"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetAndScanRedirectedObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3418 · function

```
FSoftObjectPath UE::AssetRegistry::FAssetRegistryImpl::GetAndScanRedirectedObjectPath(FInterfaceWriteScopeLock & ScopeLock,const FSoftObjectPath & ObjectPath,UE::AssetRegistry::Impl::FEventContext * EventContext,UE::AssetRegistry::Impl::FClassInheritanceContext * InheritanceContext)
```

Возвращает результат GetRedirectedObjectPath с аргументами ScopeLock, ObjectPath, EventContext, InheritanceContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3418–3422

```
3421 Возвращает GetRedirectedObjectPath(ScopeLock, ObjectPath, EventContext, InheritanceContext)
```

<a id="sym-1175321"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3425 · function

```
FSoftObjectPath UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath(TScopeLock & ScopeLock,const FSoftObjectPath & ObjectPath,UE::AssetRegistry::Impl::FEventContext * EventContext,UE::AssetRegistry::Impl::FClassInheritanceContext * InheritanceContext)
```

AST · строки 3425–3529

```
3428 Операция — static_assert(std::is_same_v<TScopeLock, FInterfaceWriteScopeLock> || std::is_same_v<TScopeLock, FInterfaceReadScopeLock>, "Only expect scope lock types of either FInterfaceWriteScopeLock or FInterfaceReadScopeLock");
3429 Объявляет — constexpr bool bNeedsScanning = std::is_same_v<TScopeLock, FInterfaceWriteScopeLock>;
3430 Вызывает check(!bNeedsScanning || (EventContext && InheritanceContext))
3432 Объявляет — FSoftObjectPath RedirectedPath = ObjectPath;
3436 Объявляет — UObject* Asset = ObjectPath.ResolveObject();
3437 Если (Asset)
3439   Записывает в RedirectedPath значение FSoftObjectPath::ConstructFromObject(Asset)
3440   Объявляет — UObjectRedirector* Redirector = Cast<UObjectRedirector>(Asset);
3441   Если (!Redirector || !Redirector->DestinationObject)
3443     Возвращает RedirectedPath
3446   Записывает в RedirectedPath значение FSoftObjectPath(Redirector->DestinationObject)
3449 Объявляет — FString SubPathString;
3451 Объявляет — auto RetrieveAssetData = [&]() { const FAssetData* AssetData = State.GetAssetByObjectPath(RedirectedPath); if (!AssetData && RedirectedPath.IsSubobject()) { // If we found no Asset because it is a subobject, then look for its toplevelobject's Asset SubPathString = RedirectedPath.GetSubPathString(); RedirectedPath = FSoftObjectPath::ConstructFromAssetPath(RedirectedPath.GetAssetPath()); AssetData = State.GetAssetByObjectPath(RedirectedPath); } return AssetData; };
3464 Объявляет — const FAssetData* AssetData = RetrieveAssetData();
3466 Если (bNeedsScanning)
3468   Если (!AssetData)
3470     Объявляет — UE::AssetRegistry::Impl::FScanPathContext Context(*EventContext, *InheritanceContext, {}, { RedirectedPath.ToString() }, UE::AssetRegistry::EScanFlags::IgnoreInvalidPathWarning);
3472     Вызывает ScanPathsSynchronous(&ScopeLock, Context)
3474     Записывает в AssetData значение RetrieveAssetData()
3479 Объявляет — TArray<FSoftObjectPath, TInlineAllocator<2>> SeenPaths = { RedirectedPath };
3482 Цикл с условием — while (AssetData && AssetData->IsRedirector())
3484   Объявляет — FString Dest;
3486   Если (!AssetData->GetTagValue(UE::AssetRegistry::Impl::DestinationObjectFName, Dest))
3488     Выходит из ближайшего цикла или switch — break;
3492   Записывает в RedirectedPath значение Dest
3494   Если (SeenPaths.Contains(RedirectedPath))
3497     Выходит из ближайшего цикла или switch — break;
3500   Записывает в AssetData значение State.GetAssetByObjectPath(RedirectedPath)
3501   Если (bNeedsScanning)
3503     Если (!AssetData)
3505       Объявляет — UE::AssetRegistry::Impl::FScanPathContext Context(*EventContext, *InheritanceContext, {}, { RedirectedPath.ToString() });
3506       Вызывает ScanPathsSynchronous(&ScopeLock, Context)
3508       Записывает в AssetData значение State.GetAssetByObjectPath(RedirectedPath)
3512   Вызывает SeenPaths.Add(RedirectedPath)
3515 Если (!SubPathString.IsEmpty())
3517   Если (!RedirectedPath.IsSubobject())
3519     Вызывает RedirectedPath.SetSubPathString(SubPathString)
3521   Иначе
3525     Вызывает RedirectedPath.SetSubPathString(RedirectedPath.GetSubPathString() + TEXT(".") + SubPathString)
3528 Возвращает RedirectedPath
```

<a id="sym-1175322"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath::__anon4346b7b42102

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3452 · function

```
UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath::__anon4346b7b42102()
```

Лямбда AST · строки 3452–3462

```
3451 Захват лямбды — [&]
3453 Объявляет — const FAssetData* AssetData = State.GetAssetByObjectPath(RedirectedPath);
3454 Если (!AssetData && RedirectedPath.IsSubobject())
3457   Записывает в SubPathString значение RedirectedPath.GetSubPathString()
3458   Записывает в RedirectedPath значение FSoftObjectPath::ConstructFromAssetPath(RedirectedPath.GetAssetPath())
3459   Записывает в AssetData значение State.GetAssetByObjectPath(RedirectedPath)
3461 Возвращает AssetData
```

<a id="sym-1175323"></a>

## UAssetRegistryImpl::GetAncestorClassNames

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3532 · function

```
bool UAssetRegistryImpl::GetAncestorClassNames(FTopLevelAssetPath ClassName,TArray<FTopLevelAssetPath> & OutAncestorClassNames) const
```

AST · строки 3532–3540

```
3534 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
3535 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
3536 Объявляет — UE::AssetRegistry::FInterfaceRWScopeLock InterfaceScopeLock(InterfaceLock, SLT_ReadOnly);
3537 Вызывает const_cast<UAssetRegistryImpl*>(this)->GetInheritanceContextWithRequiredLock( InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
3539 Возвращает GuardedData.GetAncestorClassNames(InheritanceContext, ClassName, OutAncestorClassNames)
```

<a id="sym-1175324"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetAncestorClassNames

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3545 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::GetAncestorClassNames(Impl::FClassInheritanceContext & InheritanceContext,FTopLevelAssetPath ClassName,TArray<FTopLevelAssetPath> & OutAncestorClassNames) const
```

AST · строки 3545–3592

```
3549 Объявляет — bool bFoundClass = true;
3551 Вызывает InheritanceContext.ConditionalUpdate()
3552 Объявляет — const TMap<FTopLevelAssetPath, FTopLevelAssetPath>& InheritanceMap = InheritanceContext.Buffer->InheritanceMap;
3555 Если (!InheritanceMap.Contains(ClassName))
3557   Записывает в bFoundClass значение false
3559 Иначе
3562   Объявляет — const FTopLevelAssetPath* CurrentClassName = &ClassName;
3563   Объявляет — const uint32 MaxInheritanceDepth = 65536;
3564   Объявляет — uint32 CurrentInheritanceDepth = 0;
3565   Цикл с условием — while (CurrentInheritanceDepth < MaxInheritanceDepth && CurrentClassName != nullptr)
3567     Записывает в CurrentClassName значение InheritanceMap.Find(*CurrentClassName)
3569     Если (CurrentClassName)
3571       Если (CurrentClassName->IsNull())
3574         Записывает в CurrentClassName значение nullptr
3576       Иначе
3578         Вызывает OutAncestorClassNames.Add(*CurrentClassName)
3581     Операция — CurrentInheritanceDepth++
3584   Если (CurrentInheritanceDepth == MaxInheritanceDepth)
3586     Вызывает UE_LOGF(LogAssetRegistry, Error, "IsChildClass exceeded max inheritance depth. There is probably an infinite loop of parent classes.")
3587     Записывает в bFoundClass значение false
3591 Возвращает bFoundClass
```

<a id="sym-1175325"></a>

## UAssetRegistryImpl::GetDerivedClassNames

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3595 · function

```
void UAssetRegistryImpl::GetDerivedClassNames(const TArray<FTopLevelAssetPath> & ClassNames,const TSet<FTopLevelAssetPath> & ExcludedClassNames,TSet<FTopLevelAssetPath> & OutDerivedClassNames) const
```

AST · строки 3595–3604

```
3598 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
3599 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
3600 Объявляет — UE::AssetRegistry::FInterfaceRWScopeLock InterfaceScopeLock(InterfaceLock, SLT_ReadOnly);
3601 Вызывает const_cast<UAssetRegistryImpl*>(this)->GetInheritanceContextWithRequiredLock( InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
3603 Вызывает GuardedData.GetSubClasses(InheritanceContext, ClassNames, ExcludedClassNames, OutDerivedClassNames)
```

<a id="sym-1175326"></a>

## UAssetRegistryImpl::GetAllCachedPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3606 · function

```
void UAssetRegistryImpl::GetAllCachedPaths(TArray<FString> & OutPathList) const
```

AST · строки 3606–3616

```
3608 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3609 Объявляет — const FPathTree& CachedPathTree = GuardedData.GetCachedPathTree();
3610 Вызывает OutPathList.Reserve(OutPathList.Num() + CachedPathTree.NumPaths())
3611 Вызывает CachedPathTree.EnumerateAllPaths([&OutPathList](FName Path) { OutPathList.Emplace(Path.ToString()); return true; })
```

<a id="sym-1175327"></a>

## UAssetRegistryImpl::GetAllCachedPaths::__anon4346b7b42202

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3612 · function

```
UAssetRegistryImpl::GetAllCachedPaths::__anon4346b7b42202(FName Path)
```

Лямбда AST · строки 3612–3615

```
3611 Захват лямбды — [&OutPathList]
3613 Вызывает OutPathList.Emplace(Path.ToString())
3614 Возвращает true
```

<a id="sym-1175328"></a>

## UAssetRegistryImpl::EnumerateAllCachedPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3618 · function

```
void UAssetRegistryImpl::EnumerateAllCachedPaths(TFunctionRef<bool (FString)> Callback) const
```

AST · строки 3618–3624

```
3620 Вызывает EnumerateAllCachedPaths([&Callback](FName Path) { return Callback(Path.ToString()); })
```

<a id="sym-1175329"></a>

## UAssetRegistryImpl::EnumerateAllCachedPaths::__anon4346b7b42302

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3621 · function

```
UAssetRegistryImpl::EnumerateAllCachedPaths::__anon4346b7b42302(FName Path)
```

Лямбда AST · строки 3621–3623

```
3620 Захват лямбды — [&Callback]
3622 Возвращает Callback(Path.ToString())
```

<a id="sym-1175330"></a>

## UAssetRegistryImpl::EnumerateAllCachedPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3626 · function

```
void UAssetRegistryImpl::EnumerateAllCachedPaths(TFunctionRef<bool (FName)> Callback) const
```

AST · строки 3626–3646

```
3628 Объявляет — TArray<FName> FoundPaths;
3630 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3631 Объявляет — const FPathTree& CachedPathTree = GuardedData.GetCachedPathTree();
3632 Вызывает FoundPaths.Reserve(CachedPathTree.NumPaths())
3633 Вызывает CachedPathTree.EnumerateAllPaths([&FoundPaths](FName Path) { FoundPaths.Add(Path); return true; })
3639 Перебор — for (FName Path : FoundPaths)
3641   Если (!Callback(Path))
3643     Завершает вызов без значения
```

<a id="sym-1175331"></a>

## UAssetRegistryImpl::EnumerateAllCachedPaths::__anon4346b7b42402

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3634 · function

```
UAssetRegistryImpl::EnumerateAllCachedPaths::__anon4346b7b42402(FName Path)
```

Лямбда AST · строки 3634–3637

```
3633 Захват лямбды — [&FoundPaths]
3635 Вызывает FoundPaths.Add(Path)
3636 Возвращает true
```

<a id="sym-1175332"></a>

## UAssetRegistryImpl::GetSubPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3648 · function

```
void UAssetRegistryImpl::GetSubPaths(const FString & InBasePath,TArray<FString> & OutPathList,bool bInRecurse) const
```

AST · строки 3648–3657

```
3650 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3651 Объявляет — const FPathTree& CachedPathTree = GuardedData.GetCachedPathTree();
3652 Вызывает CachedPathTree.EnumerateSubPaths(*InBasePath, [&OutPathList](FName Path) { OutPathList.Emplace(Path.ToString()); return true; }, bInRecurse)
```

<a id="sym-1175333"></a>

## UAssetRegistryImpl::GetSubPaths::__anon4346b7b42502

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3653 · function

```
UAssetRegistryImpl::GetSubPaths::__anon4346b7b42502(FName Path)
```

Лямбда AST · строки 3653–3656

```
3652 Захват лямбды — [&OutPathList]
3654 Вызывает OutPathList.Emplace(Path.ToString())
3655 Возвращает true
```

<a id="sym-1175334"></a>

## UAssetRegistryImpl::GetSubPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3659 · function

```
void UAssetRegistryImpl::GetSubPaths(const FName & InBasePath,TArray<FName> & OutPathList,bool bInRecurse) const
```

AST · строки 3659–3668

```
3661 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3662 Объявляет — const FPathTree& CachedPathTree = GuardedData.GetCachedPathTree();
3663 Вызывает CachedPathTree.EnumerateSubPaths(InBasePath, [&OutPathList](FName Path) { OutPathList.Emplace(Path); return true; }, bInRecurse)
```

<a id="sym-1175335"></a>

## UAssetRegistryImpl::GetSubPaths::__anon4346b7b42602

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3664 · function

```
UAssetRegistryImpl::GetSubPaths::__anon4346b7b42602(FName Path)
```

Лямбда AST · строки 3664–3667

```
3663 Захват лямбды — [&OutPathList]
3665 Вызывает OutPathList.Emplace(Path)
3666 Возвращает true
```

<a id="sym-1175336"></a>

## UAssetRegistryImpl::EnumerateSubPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3670 · function

```
void UAssetRegistryImpl::EnumerateSubPaths(const FString & InBasePath,TFunctionRef<bool (FString)> Callback,bool bInRecurse) const
```

AST · строки 3670–3689

```
3672 Объявляет — TArray<FName, TInlineAllocator<64>> SubPaths;
3674 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3675 Объявляет — const FPathTree& CachedPathTree = GuardedData.GetCachedPathTree();
3676 Вызывает CachedPathTree.EnumerateSubPaths(FName(*InBasePath), [&SubPaths](FName PathName) { SubPaths.Add(PathName); return true; }, bInRecurse)
3682 Перебор — for (FName PathName : SubPaths)
3684   Если (!Callback(PathName.ToString()))
3686     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1175337"></a>

## UAssetRegistryImpl::EnumerateSubPaths::__anon4346b7b42702

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3677 · function

```
UAssetRegistryImpl::EnumerateSubPaths::__anon4346b7b42702(FName PathName)
```

Лямбда AST · строки 3677–3680

```
3676 Захват лямбды — [&SubPaths]
3678 Вызывает SubPaths.Add(PathName)
3679 Возвращает true
```

<a id="sym-1175338"></a>

## UAssetRegistryImpl::EnumerateSubPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3691 · function

```
void UAssetRegistryImpl::EnumerateSubPaths(const FName InBasePath,TFunctionRef<bool (FName)> Callback,bool bInRecurse) const
```

AST · строки 3691–3710

```
3693 Объявляет — TArray<FName, TInlineAllocator<64>> SubPaths;
3695 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
3696 Объявляет — const FPathTree& CachedPathTree = GuardedData.GetCachedPathTree();
3697 Вызывает CachedPathTree.EnumerateSubPaths(InBasePath, [&SubPaths](FName PathName) { SubPaths.Add(PathName); return true; }, bInRecurse)
3703 Перебор — for (FName PathName : SubPaths)
3705   Если (!Callback(PathName))
3707     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1175339"></a>

## UAssetRegistryImpl::EnumerateSubPaths::__anon4346b7b42802

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3698 · function

```
UAssetRegistryImpl::EnumerateSubPaths::__anon4346b7b42802(FName PathName)
```

Лямбда AST · строки 3698–3701

```
3697 Захват лямбды — [&SubPaths]
3699 Вызывает SubPaths.Add(PathName)
3700 Возвращает true
```

<a id="sym-1175340"></a>

## UAssetRegistryImpl::RunAssetsThroughFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3712 · function

```
void UAssetRegistryImpl::RunAssetsThroughFilter(TArray<FAssetData> & AssetDataList,const FARFilter & Filter) const
```

AST · строки 3712–3721

```
3714 Если (Filter.IsEmpty())
3716   Завершает вызов без значения
3718 Объявляет — FARCompiledFilter CompiledFilter;
3719 Вызывает CompileFilter(Filter, CompiledFilter)
3720 Вызывает UE::AssetRegistry::Utils::RunAssetsThroughFilter(AssetDataList, CompiledFilter, UE::AssetRegistry::Utils::EFilterMode::Inclusive)
```

<a id="sym-1175341"></a>

## UAssetRegistryImpl::UseFilterToExcludeAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3723 · function

```
void UAssetRegistryImpl::UseFilterToExcludeAssets(TArray<FAssetData> & AssetDataList,const FARFilter & Filter) const
```

AST · строки 3723–3732

```
3725 Если (Filter.IsEmpty())
3727   Завершает вызов без значения
3729 Объявляет — FARCompiledFilter CompiledFilter;
3730 Вызывает CompileFilter(Filter, CompiledFilter)
3731 Вызывает UseFilterToExcludeAssets(AssetDataList, CompiledFilter)
```

<a id="sym-1175342"></a>

## UAssetRegistryImpl::UseFilterToExcludeAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3734 · function

```
void UAssetRegistryImpl::UseFilterToExcludeAssets(TArray<FAssetData> & AssetDataList,const FARCompiledFilter & CompiledFilter) const
```

Передаёт управление UE::AssetRegistry::Utils::RunAssetsThroughFilter с аргументами AssetDataList, CompiledFilter, UE::AssetRegistry::Utils::EFilterMode::Exclusive. Сам вызов записан как отдельная инструкция.

AST · строки 3734–3737

```
3736 Вызывает UE::AssetRegistry::Utils::RunAssetsThroughFilter(AssetDataList, CompiledFilter, UE::AssetRegistry::Utils::EFilterMode::Exclusive)
```

<a id="sym-1175343"></a>

## UAssetRegistryImpl::IsAssetIncludedByFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3739 · function

```
bool UAssetRegistryImpl::IsAssetIncludedByFilter(const FAssetData & AssetData,const FARCompiledFilter & Filter) const
```

Возвращает результат UE::AssetRegistry::Utils::RunAssetThroughFilter с аргументами AssetData, Filter, UE::AssetRegistry::Utils::EFilterMode::Inclusive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3739–3742

```
3741 Возвращает UE::AssetRegistry::Utils::RunAssetThroughFilter(AssetData, Filter, UE::AssetRegistry::Utils::EFilterMode::Inclusive)
```

<a id="sym-1175344"></a>

## UAssetRegistryImpl::IsAssetExcludedByFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3744 · function

```
bool UAssetRegistryImpl::IsAssetExcludedByFilter(const FAssetData & AssetData,const FARCompiledFilter & Filter) const
```

Возвращает результат UE::AssetRegistry::Utils::RunAssetThroughFilter с аргументами AssetData, Filter, UE::AssetRegistry::Utils::EFilterMode::Exclusive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3744–3747

```
3746 Возвращает UE::AssetRegistry::Utils::RunAssetThroughFilter(AssetData, Filter, UE::AssetRegistry::Utils::EFilterMode::Exclusive)
```

<a id="sym-1175345"></a>

## UE::AssetRegistry::Utils::RunAssetThroughFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3752 · function

```
bool UE::AssetRegistry::Utils::RunAssetThroughFilter(const FAssetData & AssetData,const FARCompiledFilter & Filter,const EFilterMode FilterMode)
```

AST · строки 3752–3762

```
3754 Объявляет — const bool bPassFilterValue = FilterMode == EFilterMode::Inclusive;
3755 Если (Filter.IsEmpty())
3757   Возвращает bPassFilterValue
3760 Объявляет — const bool bFilterResult = RunAssetThroughFilter_Unchecked(AssetData, Filter, bPassFilterValue);
3761 Возвращает bFilterResult == bPassFilterValue
```

<a id="sym-1175346"></a>

## UE::AssetRegistry::Utils::RunAssetThroughFilter_Unchecked

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3764 · function

```
bool UE::AssetRegistry::Utils::RunAssetThroughFilter_Unchecked(const FAssetData & AssetData,const FARCompiledFilter & Filter,const bool bPassFilterValue)
```

AST · строки 3764–3827

```
3767 Если (Filter.PackageNames.Num() > 0)
3769   Объявляет — const bool bPassesPackageNames = Filter.PackageNames.Contains(AssetData.PackageName);
3770   Если (bPassesPackageNames != bPassFilterValue)
3772     Возвращает !bPassFilterValue
3777 Если (Filter.PackagePaths.Num() > 0)
3779   Объявляет — const bool bPassesPackagePaths = Filter.PackagePaths.Contains(AssetData.PackagePath);
3780   Если (bPassesPackagePaths != bPassFilterValue)
3782     Возвращает !bPassFilterValue
3787 Если (Filter.SoftObjectPaths.Num() > 0)
3789   Объявляет — const bool bPassesObjectPaths = Filter.SoftObjectPaths.Contains(AssetData.GetSoftObjectPath());
3790   Если (bPassesObjectPaths != bPassFilterValue)
3792     Возвращает !bPassFilterValue
3797 Если (Filter.ClassPaths.Num() > 0)
3799   Объявляет — const bool bPassesClasses = Filter.ClassPaths.Contains(AssetData.AssetClassPath);
3800   Если (bPassesClasses != bPassFilterValue)
3802     Возвращает !bPassFilterValue
3807 Если (Filter.TagsAndValues.Num() > 0)
3809   Объявляет — bool bPassesTags = false;
3810   Перебор — for (const auto& TagsAndValuePair : Filter.TagsAndValues)
3812     Обновляет bPassesTags операцией |= с TagsAndValuePair.Value.IsSet() ? AssetData.TagsAndValues.ContainsKeyValue(TagsAndValuePair.Key, TagsAndValuePair.Value.GetValue()) : AssetData.TagsAndValues.Contains(TagsAndValuePair.Key)
3815     Если (bPassesTags)
3817       Выходит из ближайшего цикла или switch — break;
3820   Если (bPassesTags != bPassFilterValue)
3822     Возвращает !bPassFilterValue
3826 Возвращает bPassFilterValue
```

<a id="sym-1175347"></a>

## UE::AssetRegistry::Utils::RunAssetsThroughFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3829 · function

```
void UE::AssetRegistry::Utils::RunAssetsThroughFilter(TArray<FAssetData> & AssetDataList,const FARCompiledFilter & CompiledFilter,const EFilterMode FilterMode)
```

AST · строки 3829–3848

```
3831 Если (!IsFilterValid(CompiledFilter))
3833   Завершает вызов без значения
3836 Объявляет — const int32 OriginalArrayCount = AssetDataList.Num();
3837 Объявляет — const bool bPassFilterValue = FilterMode == EFilterMode::Inclusive;
3839 Вызывает AssetDataList.RemoveAll([&CompiledFilter, bPassFilterValue](const FAssetData& AssetData) { const bool bFilterResult = RunAssetThroughFilter_Unchecked(AssetData, CompiledFilter, bPassFilterValue); return bFilterResult != bPassFilterValue; })
3844 Если (OriginalArrayCount > AssetDataList.Num())
3846   Вызывает AssetDataList.Shrink()
```

<a id="sym-1175348"></a>

## UE::AssetRegistry::Utils::RunAssetsThroughFilter::__anon4346b7b42902

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3840 · function

```
UE::AssetRegistry::Utils::RunAssetsThroughFilter::__anon4346b7b42902(const FAssetData& AssetData)
```

Лямбда AST · строки 3840–3843

```
3839 Захват лямбды — [&CompiledFilter, bPassFilterValue]
3841 Объявляет — const bool bFilterResult = RunAssetThroughFilter_Unchecked(AssetData, CompiledFilter, bPassFilterValue);
3842 Возвращает bFilterResult != bPassFilterValue
```

<a id="sym-1175349"></a>

## UAssetRegistryImpl::CompileFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3852 · function

```
void UAssetRegistryImpl::CompileFilter(const FARFilter & InFilter,FARCompiledFilter & OutCompiledFilter) const
```

AST · строки 3852–3868

```
3854 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
3855 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
3856 Объявляет — UE::AssetRegistry::FInterfaceRWScopeLock InterfaceScopeLock(InterfaceLock, SLT_ReadOnly);
3857 Если (InFilter.bRecursiveClasses)
3859   Вызывает const_cast<UAssetRegistryImpl*>(this)->GetInheritanceContextWithRequiredLock( InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
3862 Иначе
3867 Вызывает GuardedData.CompileFilter(InheritanceContext, InFilter, OutCompiledFilter)
```

<a id="sym-1175350"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CompileFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3873 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::CompileFilter(Impl::FClassInheritanceContext & InheritanceContext,const FARFilter & InFilter,FARCompiledFilter & OutCompiledFilter) const
```

AST с фрагментами · строки 3873–3946

```
3876 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetRegistryImpl::CompileFilter)
3878 Вызывает OutCompiledFilter.Clear()
3879 Вызывает OutCompiledFilter.PackageNames.Append(InFilter.PackageNames)
3880 Вызывает OutCompiledFilter.PackagePaths.Reserve(InFilter.PackagePaths.Num())
3881 Перебор — for (FName PackagePath : InFilter.PackagePaths)
3883   Вызывает OutCompiledFilter.PackagePaths.Add(FPathTree::NormalizePackagePath(PackagePath))
3885 Вызывает OutCompiledFilter.SoftObjectPaths.Append(InFilter.SoftObjectPaths)
3887 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3888   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OutCompiledFilter.SoftObjectPaths.Append(UE::SoftObjectPath::Private::ConvertObjectPathNames(InFilter.ObjectPaths));
3890   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3893 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!ensureAlwaysMsgf(InFilter.ClassNames.Num() == 0, TEXT("Asset Registry Filter using ClassNames instead of ClassPaths. First class name: \"%s\""), *InFilter.ClassNames[0].ToString()))
3896 Вызывает OutCompiledFilter.ClassPaths.Reserve(InFilter.ClassNames.Num())
3897 Перебор — for (FName ClassName : InFilter.ClassNames)
3899   Если (!ClassName.IsNone())
3901     Объявляет — FTopLevelAssetPath ClassPathName = UClass::TryConvertShortTypeNameToPathName<UStruct>(ClassName.ToString(), ELogVerbosity::Warning, TEXT("Compiling Asset Registry Filter"));
3902     Если (!ClassPathName.IsNull())
3904       Вызывает OutCompiledFilter.ClassPaths.Add(ClassPathName)
3906     Иначе
3908       Вызывает UE_LOGF(LogAssetRegistry, Error, "Failed to resolve class path for short class name \"%ls\" when compiling asset registry filter", *ClassName.ToString())
3913 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutCompiledFilter.ClassPaths.Append(InFilter.ClassPaths);
3915 Записывает в OutCompiledFilter.TagsAndValues значение InFilter.TagsAndValues
3916 Записывает в OutCompiledFilter.bIncludeOnlyOnDiskAssets значение InFilter.bIncludeOnlyOnDiskAssets
3917 Записывает в OutCompiledFilter.WithoutPackageFlags значение InFilter.WithoutPackageFlags
3918 Записывает в OutCompiledFilter.WithPackageFlags значение InFilter.WithPackageFlags
3920 Если (InFilter.bRecursivePaths)
3922   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetRegistryImpl::CompileFilter::AddPaths)
3925   Перебор — for (const FName& PackagePath : InFilter.PackagePaths)
3927     Вызывает CachedPathTree.GetSubPaths(PackagePath, OutCompiledFilter.PackagePaths)
3931 Если (InFilter.bRecursiveClasses)
3934   Если (InFilter.RecursiveClassPathsExclusionSet.Num() > 0 && InFilter.ClassPaths.Num() == 0)
3936     Объявляет — TArray<FTopLevelAssetPath> ClassNamesObject;
3937     Вызывает ClassNamesObject.Add(UE::AssetRegistry::GetClassPathObject())
3939     Вызывает GetSubClasses(InheritanceContext, ClassNamesObject, InFilter.RecursiveClassPathsExclusionSet, OutCompiledFilter.ClassPaths)
3941   Иначе
3943     Вызывает GetSubClasses(InheritanceContext, InFilter.ClassPaths, InFilter.RecursiveClassPathsExclusionSet, OutCompiledFilter.ClassPaths)
```

<a id="sym-1175351"></a>

## UAssetRegistryImpl::GetAssetAvailability

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3950 · function

```
EAssetAvailability::Type UAssetRegistryImpl::GetAssetAvailability(const FAssetData & AssetData) const
```

Возвращает результат UE::AssetRegistry::Utils::GetAssetAvailability с аргументами AssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3950–3953

```
3952 Возвращает UE::AssetRegistry::Utils::GetAssetAvailability(AssetData)
```

<a id="sym-1175352"></a>

## UE::AssetRegistry::Utils::GetAssetAvailability

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 3958 · function

```
EAssetAvailability::Type UE::AssetRegistry::Utils::GetAssetAvailability(const FAssetData & AssetData)
```

AST · строки 3958–4000

```
3960 Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
3961   Объявляет — IPlatformChunkInstall* ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
3963   Объявляет — EChunkLocation::Type BestLocation = EChunkLocation::DoesNotExist;
3966   Перебор — for (int32 PakchunkId : AssetData.GetChunkIDs())
3968     Объявляет — EChunkLocation::Type ChunkLocation = ChunkInstall->GetPakchunkLocation(PakchunkId);
3971     Если (ChunkLocation == EChunkLocation::BestLocation)
3973       Записывает в BestLocation значение ChunkLocation
3974       Выходит из ближайшего цикла или switch — break;
3977     Если (ChunkLocation > BestLocation)
3979       Записывает в BestLocation значение ChunkLocation
3983   Выбор ветви — switch (BestLocation)
3985     Ветка EChunkLocation::LocalFast
3986       Возвращает EAssetAvailability::LocalFast
3987     Ветка EChunkLocation::LocalSlow
3988       Возвращает EAssetAvailability::LocalSlow
3989     Ветка EChunkLocation::NotAvailable
3990       Возвращает EAssetAvailability::NotAvailable
3991     Ветка EChunkLocation::DoesNotExist
3992       Возвращает EAssetAvailability::DoesNotExist
3993     Ветка default
3994       Вызывает check(0)
3995       Возвращает EAssetAvailability::LocalFast
3997   Ветка препроцессора — #else
3998     Возвращает EAssetAvailability::LocalFast
```

<a id="sym-1175353"></a>

## UAssetRegistryImpl::GetAssetAvailabilityProgress

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4004 · function

```
float UAssetRegistryImpl::GetAssetAvailabilityProgress(const FAssetData & AssetData,EAssetAvailabilityProgressReportingType::Type ReportType) const
```

Возвращает результат UE::AssetRegistry::Utils::GetAssetAvailabilityProgress с аргументами AssetData, ReportType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4004–4007

```
4006 Возвращает UE::AssetRegistry::Utils::GetAssetAvailabilityProgress(AssetData, ReportType)
```

<a id="sym-1175354"></a>

## UE::AssetRegistry::Utils::GetAssetAvailabilityProgress

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4012 · function

```
float UE::AssetRegistry::Utils::GetAssetAvailabilityProgress(const FAssetData & AssetData,EAssetAvailabilityProgressReportingType::Type ReportType)
```

AST · строки 4012–4065

```
4014 Вызывает check(ReportType == EAssetAvailabilityProgressReportingType::PercentageComplete || ReportType == EAssetAvailabilityProgressReportingType::ETA)
4016 Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
4017   Объявляет — IPlatformChunkInstall* ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
4018   Объявляет — EChunkProgressReportingType::Type ChunkReportType = GetChunkAvailabilityProgressType(ReportType);
4020   Объявляет — bool IsPercentageComplete = (ChunkReportType == EChunkProgressReportingType::PercentageComplete) ? true : false;
4022   Объявляет — float BestProgress = UE_MAX_FLT;
4025   Перебор — for (int32 PakchunkID : AssetData.GetChunkIDs())
4027     Объявляет — float Progress = ChunkInstall->GetChunkProgress(PakchunkID, ChunkReportType);
4030     Если (IsPercentageComplete)
4032       Записывает в Progress значение 100.0f - Progress
4035     Если (Progress <= 0.0f)
4037       Записывает в BestProgress значение 0.0f
4038       Выходит из ближайшего цикла или switch — break;
4041     Если (Progress < BestProgress)
4043       Записывает в BestProgress значение Progress
4048   Если (IsPercentageComplete)
4050     Записывает в BestProgress значение 100.0f - BestProgress
4052   Возвращает BestProgress
4054   Ветка препроцессора — #else
4055     Если (ReportType == EAssetAvailabilityProgressReportingType::PercentageComplete)
4057       Возвращает 100.0f
4059     Иначе
4061       Возвращает 0.0f
```

<a id="sym-1175355"></a>

## UAssetRegistryImpl::GetAssetAvailabilityProgressTypeSupported

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4069 · function

```
bool UAssetRegistryImpl::GetAssetAvailabilityProgressTypeSupported(EAssetAvailabilityProgressReportingType::Type ReportType) const
```

Возвращает результат UE::AssetRegistry::Utils::GetAssetAvailabilityProgressTypeSupported с аргументами ReportType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4069–4072

```
4071 Возвращает UE::AssetRegistry::Utils::GetAssetAvailabilityProgressTypeSupported(ReportType)
```

<a id="sym-1175356"></a>

## UE::AssetRegistry::Utils::GetAssetAvailabilityProgressTypeSupported

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4077 · function

```
bool UE::AssetRegistry::Utils::GetAssetAvailabilityProgressTypeSupported(EAssetAvailabilityProgressReportingType::Type ReportType)
```

AST · строки 4077–4085

```
4079 Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
4080   Объявляет — IPlatformChunkInstall* ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
4081   Возвращает ChunkInstall->GetProgressReportingTypeSupported(GetChunkAvailabilityProgressType(ReportType))
4082   Ветка препроцессора — #else
4083     Возвращает true
```

<a id="sym-1175357"></a>

## UAssetRegistryImpl::PrioritizeAssetInstall

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4089 · function

```
void UAssetRegistryImpl::PrioritizeAssetInstall(const FAssetData & AssetData) const
```

Передаёт управление UE::AssetRegistry::Utils::PrioritizeAssetInstall с аргументами AssetData. Сам вызов записан как отдельная инструкция.

AST · строки 4089–4092

```
4091 Вызывает UE::AssetRegistry::Utils::PrioritizeAssetInstall(AssetData)
```

<a id="sym-1175358"></a>

## UE::AssetRegistry::Utils::PrioritizeAssetInstall

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4097 · function

```
void UE::AssetRegistry::Utils::PrioritizeAssetInstall(const FAssetData & AssetData)
```

AST · строки 4097–4110

```
4099 Ветка препроцессора — #if ENABLE_PLATFORM_CHUNK_INSTALL
4100   Объявляет — IPlatformChunkInstall* ChunkInstall = FPlatformMisc::GetPlatformChunkInstall();
4102   Объявляет — const TConstArrayView<int32> ChunkIDs = AssetData.GetChunkIDs();
4103   Если (ChunkIDs.Num() == 0)
4105     Завершает вызов без значения
4108   Вызывает ChunkInstall->PrioritizePakchunk(ChunkIDs[0], EChunkPriority::Immediate)
```

<a id="sym-1175359"></a>

## UAssetRegistryImpl::HasVerseFiles

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4114 · function

```
bool UAssetRegistryImpl::HasVerseFiles(FName PackagePath,bool bRecursive) const
```

AST · строки 4114–4118

```
4116 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
4117 Возвращает GuardedData.GetVerseFilesByPath(PackagePath, /*OutFilePaths=*/nullptr, bRecursive)
```

<a id="sym-1175360"></a>

## UAssetRegistryImpl::GetVerseFilesByPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4120 · function

```
bool UAssetRegistryImpl::GetVerseFilesByPath(FName PackagePath,TArray<FName> & OutFilePaths,bool bRecursive) const
```

AST · строки 4120–4124

```
4122 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
4123 Возвращает GuardedData.GetVerseFilesByPath(PackagePath, &OutFilePaths, bRecursive)
```

<a id="sym-1175361"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetVerseFilesByPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4129 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::GetVerseFilesByPath(FName PackagePath,TArray<FName> * OutFilePaths,bool bRecursive) const
```

AST · строки 4129–4157

```
4131 Объявляет — TSet<FName> PathList;
4132 Вызывает PathList.Reserve(32)
4133 Вызывает PathList.Add(PackagePath)
4134 Если (bRecursive)
4136   Вызывает CachedPathTree.GetSubPaths(PackagePath, PathList, true)
4139 Объявляет — bool bFoundAnything = false;
4140 Перебор — for (const FName& PathName : PathList)
4142   Объявляет — const TArray<FName>* FilePaths = CachedVerseFilesByPath.Find(PathName);
4143   Если (FilePaths)
4145     Записывает в bFoundAnything значение true
4146     Если (OutFilePaths)
4148       Вызывает OutFilePaths->Append(*FilePaths)
4150     Иначе
4152       Выходит из ближайшего цикла или switch — break;
4156 Возвращает bFoundAnything
```

<a id="sym-1175362"></a>

## UAssetRegistryImpl::AddPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4161 · function

```
bool UAssetRegistryImpl::AddPath(const FString & PathToAdd)
```

AST · строки 4161–4172

```
4163 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4164 Объявляет — bool bResult;
4166 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4167 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4168 Записывает в bResult значение GuardedData.AddPath(EventContext, UE::String::RemoveFromEnd(FStringView(PathToAdd), TEXTVIEW("/")))
4170 Вызывает Broadcast(EventContext)
4171 Возвращает bResult
```

<a id="sym-1175363"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4177 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::AddPath(Impl::FEventContext & EventContext,FStringView PathToAdd)
```

AST · строки 4177–4194

```
4179 Объявляет — bool bIsDenied = false;
4181 Если (GlobalGatherer.IsValid())
4183   Объявляет — FString LocalPathToAdd;
4184   Если (FPackageName::TryConvertLongPackageNameToFilename(PathToAdd, LocalPathToAdd))
4186     Записывает в bIsDenied значение GlobalGatherer->IsOnDenyList(LocalPathToAdd)
4189 Если (bIsDenied)
4191   Возвращает false
4193 Возвращает AddAssetPath(EventContext, FName(PathToAdd))
```

<a id="sym-1175364"></a>

## UAssetRegistryImpl::RemovePath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4198 · function

```
bool UAssetRegistryImpl::RemovePath(const FString & PathToRemove)
```

AST · строки 4198–4209

```
4200 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4201 Объявляет — bool bResult;
4203 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4204 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4205 Записывает в bResult значение GuardedData.RemoveAssetPath(EventContext, FName(UE::String::RemoveFromEnd(FStringView(PathToRemove), TEXTVIEW("/"))))
4207 Вызывает Broadcast(EventContext)
4208 Возвращает bResult
```

<a id="sym-1175365"></a>

## UAssetRegistryImpl::PathExists

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4211 · function

```
bool UAssetRegistryImpl::PathExists(const FString & PathToTest) const
```

AST · строки 4211–4214

```
4213 Возвращает PathExists(FName(*PathToTest))
```

<a id="sym-1175366"></a>

## UAssetRegistryImpl::PathExists

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4216 · function

```
bool UAssetRegistryImpl::PathExists(const FName PathToTest) const
```

AST · строки 4216–4220

```
4218 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
4219 Возвращает GuardedData.GetCachedPathTree().PathExists(PathToTest)
```

<a id="sym-1175367"></a>

## UAssetRegistryImpl::ScanPathsSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4222 · function

```
void UAssetRegistryImpl::ScanPathsSynchronous(const TArray<FString> & InPaths,bool bForceRescan,bool bIgnoreDenyListScanFilters)
```

AST · строки 4222–4239

```
4226 Объявляет — UE::AssetRegistry::EScanFlags ScanFlags = UE::AssetRegistry::EScanFlags::WaitForInMemoryObjects;
4228 Если (bForceRescan)
4230   Обновляет ScanFlags операцией |= с UE::AssetRegistry::EScanFlags::ForceRescan
4233 Если (bIgnoreDenyListScanFilters)
4235   Обновляет ScanFlags операцией |= с UE::AssetRegistry::EScanFlags::IgnoreDenyListScanFilters
4238 Вызывает ScanPathsSynchronousInternal(InPaths, TArray<FString>(), ScanFlags)
```

<a id="sym-1175368"></a>

## UAssetRegistryImpl::ScanFilesSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4241 · function

```
void UAssetRegistryImpl::ScanFilesSynchronous(const TArray<FString> & InFilePaths,bool bForceRescan)
```

AST · строки 4241–4252

```
4244 Объявляет — UE::AssetRegistry::EScanFlags ScanFlags = UE::AssetRegistry::EScanFlags::WaitForInMemoryObjects;
4246 Если (bForceRescan)
4248   Обновляет ScanFlags операцией |= с UE::AssetRegistry::EScanFlags::ForceRescan
4251 Вызывает ScanPathsSynchronousInternal(TArray<FString>(), InFilePaths, ScanFlags)
```

<a id="sym-1175369"></a>

## UAssetRegistryImpl::ScanSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4254 · function

```
void UAssetRegistryImpl::ScanSynchronous(const TArray<FString> & InPaths,const TArray<FString> & InFilePaths,UE::AssetRegistry::EScanFlags InScanFlags)
```

Передаёт управление ScanPathsSynchronousInternal с аргументами InPaths, InFilePaths, InScanFlags. Сам вызов записан как отдельная инструкция.

AST · строки 4254–4257

```
4256 Вызывает ScanPathsSynchronousInternal(InPaths, InFilePaths, InScanFlags)
```

<a id="sym-1175370"></a>

## UAssetRegistryImpl::ScanPathsSynchronousInternal

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4259 · function

```
void UAssetRegistryImpl::ScanPathsSynchronousInternal(const TArray<FString> & InDirs,const TArray<FString> & InFiles,UE::AssetRegistry::EScanFlags InScanFlags)
```

AST · строки 4259–4330

```
4262 Вызывает UE_SCOPED_IO_ACTIVITY(*WriteToString<256>("Scan Paths"))
4264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetRegistryImpl::ScanPathsSynchronousInternal)
4265 Вызывает UE_TRACK_REFERENCING_OPNAME_SCOPED(PackageAccessTrackingOps::NAME_ResetContext)
4266 Объявляет — const double SearchStartTime = FPlatformTime::Seconds();
4268 Объявляет — const bool bWaitForInMemoryObjects = !!(InScanFlags & UE::AssetRegistry::EScanFlags::WaitForInMemoryObjects);
4270 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4271 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
4272 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
4273 Объявляет — UE::AssetRegistry::Impl::FScanPathContext Context(EventContext, InheritanceContext, InDirs, InFiles, InScanFlags, nullptr /* OutFindAssets */);
4276 Объявляет — bool bInitialSearchStarted;
4277 Объявляет — bool bInitialSearchCompleted;
4278 Объявляет — bool bAdditionalMountSearchInProgress;
4280 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4281 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4282 Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
4284 Записывает в bInitialSearchStarted значение GuardedData.IsInitialSearchStarted()
4285 Записывает в bInitialSearchCompleted значение GuardedData.IsInitialSearchCompleted()
4286 Записывает в bAdditionalMountSearchInProgress значение GuardedData.IsAdditionalMountSearchInProgress()
4288 Вызывает GuardedData.ConditionalLoadPremadeAssetRegistry(InterfaceScopeLock, EventContext)
4289 Вызывает GuardedData.ScanPathsSynchronous(&InterfaceScopeLock, Context)
4291 Если (Context.LocalPaths.IsEmpty())
4293   Завершает вызов без значения
4296 Ветка препроцессора — #if WITH_EDITOR
4297   Если (bWaitForInMemoryObjects)
4299     Объявляет — UE::AssetRegistry::Impl::FInterruptionContext InterruptionContext;
4300     Вызывает ProcessLoadedAssetsToUpdateCache(EventContext, Context.Status, InterruptionContext)
4303 Вызывает Broadcast(EventContext)
4306 Объявляет — FString PathsString;
4307 Если (Context.LocalPaths.Num() > 1)
4309   Записывает в PathsString значение FString::Printf(TEXT("'%s' and %d other paths"), *Context.LocalPaths[0], Context.LocalPaths.Num() - 1)
4311 Иначе
4313   Записывает в PathsString значение FString::Printf(TEXT("'%s'"), *Context.LocalPaths[0])
4317 Объявляет — double Duration = FPlatformTime::Seconds() - SearchStartTime;
4318 Объявляет — UE::Telemetry::AssetRegistry::FSynchronousScanTelemetry Telemetry;
4319 Записывает в Telemetry.Directories значение MakeArrayView(InDirs)
4320 Записывает в Telemetry.Files значение MakeArrayView(InFiles)
4321 Записывает в Telemetry.Flags значение InScanFlags
4322 Записывает в Telemetry.NumFoundAssets значение Context.NumFoundAssets
4323 Записывает в Telemetry.Duration значение Duration
4324 Записывает в Telemetry.bInitialSearchStarted значение bInitialSearchStarted
4325 Записывает в Telemetry.bInitialSearchCompleted значение bInitialSearchCompleted
4326 Записывает в Telemetry.bAdditionalMountSearchInProgress значение bAdditionalMountSearchInProgress
4327 Вызывает FTelemetryRouter::Get().ProvideTelemetry(Telemetry)
4328 Вызывает UE_LOGF(LogAssetRegistry, Verbose, "ScanPathsSynchronous completed scanning %ls to find %d assets in %0.4f seconds", *PathsString, Context.NumFoundAssets, Duration)
```

<a id="sym-1175371"></a>

## UAssetRegistryImpl::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4332 · function

```
void UAssetRegistryImpl::PrioritizeSearchPath(const FString & PathToPrioritize)
```

AST · строки 4332–4337

```
4334 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4335 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4336 Вызывает GuardedData.PrioritizeSearchPath(PathToPrioritize)
```

<a id="sym-1175372"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4342 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::PrioritizeSearchPath(const FString & PathToPrioritize)
```

AST · строки 4342–4349

```
4344 Если (!GlobalGatherer.IsValid())
4346   Завершает вызов без значения
4348 Вызывает GlobalGatherer->PrioritizeSearchPath(PathToPrioritize)
```

<a id="sym-1175373"></a>

## UAssetRegistryImpl::AssetCreated

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4353 · function

```
void UAssetRegistryImpl::AssetCreated(UObject * NewAsset)
```

AST · строки 4353–4394

```
4355 Если (ensure(NewAsset) && NewAsset->IsAsset())
4360   Объявляет — UPackage* NewPackage = NewAsset->GetOutermost();
4363   Вызывает NewPackage->SetPackageFlags(PKG_NewlyCreated)
4365   Объявляет — const FString NewPackageName = NewPackage->GetName();
4367   Объявляет — bool bShouldSkipAssset;
4368   Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4370   Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4371   Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4373   Вызывает GuardedData.RemoveEmptyPackage(NewPackage->GetFName())
4376   Вызывает GuardedData.AddAssetPath(EventContext, *FPackageName::GetLongPackagePath(NewPackageName))
4377   Записывает в bShouldSkipAssset значение GuardedData.ShouldSkipAsset(NewAsset)
4380   Вызывает Broadcast(EventContext)
4381   Если (!bShouldSkipAssset)
4383     Вызывает checkf(IsInGameThread(), TEXT("AssetCreated is not yet implemented as callable from other threads"))
4385     Объявляет — FAssetData AssetData = FAssetData(NewAsset, FAssetData::ECreationFlags::AllowBlueprintClass, EAssetRegistryTagsCaller::AssetRegistryQuery);
4387     Вызывает AssetAddedEvent.Broadcast(AssetData)
4388     Вызывает OnAssetsAdded().Broadcast({ AssetData })
4391     Вызывает InMemoryAssetCreatedEvent.Broadcast(NewAsset)
```

<a id="sym-1175374"></a>

## UAssetRegistryImpl::AssetDeleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4396 · function

```
void UAssetRegistryImpl::AssetDeleted(UObject * DeletedAsset)
```

AST · строки 4396–4445

```
4398 Вызывает checkf(GIsEditor, TEXT("Updating the AssetRegistry is only available in editor"))
4399 Если (!ensure(DeletedAsset) || !DeletedAsset->IsAsset())
4401   Завершает вызов без значения
4404 Объявляет — UPackage* DeletedObjectPackage = DeletedAsset->GetOutermost();
4405 Объявляет — bool bIsEmptyPackage = DeletedObjectPackage != nullptr && UPackage::IsEmptyPackage(DeletedObjectPackage, DeletedAsset);
4407 Объявляет — bool bShouldSkipAsset;
4409 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4410 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4416 Если (bIsEmptyPackage)
4418   Вызывает GuardedData.AddEmptyPackage(DeletedObjectPackage->GetFName())
4420 Записывает в bShouldSkipAsset значение GuardedData.ShouldSkipAsset(DeletedAsset)
4423 Ветка препроцессора — #if WITH_EDITOR
4425   Если (FAssetData::IsRedirector(DeletedAsset))
4428     Вызывает GRedirectCollector.RemoveAssetPathRedirection(FSoftObjectPath::ConstructFromObject(DeletedAsset))
4432 Если (!bShouldSkipAsset)
4434   Объявляет — FAssetData AssetDataDeleted = FAssetData(DeletedAsset, FAssetData::ECreationFlags::AllowBlueprintClass, EAssetRegistryTagsCaller::AssetRegistryQuery);
4437   Вызывает checkf(IsInGameThread(), TEXT("AssetDeleted is not yet implemented as callable from other threads"))
4439   Вызывает AssetRemovedEvent.Broadcast(AssetDataDeleted)
4440   Вызывает OnAssetsRemoved().Broadcast({AssetDataDeleted})
4443   Вызывает InMemoryAssetDeletedEvent.Broadcast(DeletedAsset)
```

<a id="sym-1175375"></a>

## UAssetRegistryImpl::AssetRenamed

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4447 · function

```
void UAssetRegistryImpl::AssetRenamed(const UObject * RenamedAsset,const FString & OldObjectPath)
```

AST · строки 4447–4499

```
4449 Вызывает checkf(GIsEditor, TEXT("Updating the AssetRegistry is only available in editor"))
4450 Если (ensure(RenamedAsset) && RenamedAsset->IsAsset())
4455   Объявляет — UPackage* NewPackage = RenamedAsset->GetOutermost();
4456   Объявляет — const FString NewPackageName = NewPackage->GetName();
4457   Объявляет — const FString Filename = FPackageName::LongPackageNameToFilename(NewPackageName, FPackageName::GetAssetPackageExtension());
4460   Объявляет — UPackage* OldPackage = nullptr;
4461   Объявляет — FString OldPackageName;
4462   Объявляет — FString OldAssetName;
4463   Если (OldObjectPath.Split(TEXT("."), &OldPackageName, &OldAssetName))
4465     Записывает в OldPackage значение FindPackage(nullptr, *OldPackageName)
4469   Объявляет — bool bOldPackageIsEmpty = OldPackage && UPackage::IsEmptyPackage(OldPackage);
4471   Объявляет — bool bShouldSkipAsset;
4472   Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4474   Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4475   Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4476   Вызывает GuardedData.RemoveEmptyPackage(NewPackage->GetFName())
4478   Если (bOldPackageIsEmpty)
4480     Вызывает GuardedData.AddEmptyPackage(OldPackage->GetFName())
4484   Вызывает GuardedData.AddAssetPath(EventContext, *FPackageName::GetLongPackagePath(NewPackageName))
4485   Записывает в bShouldSkipAsset значение GuardedData.ShouldSkipAsset(RenamedAsset)
4488   Вызывает Broadcast(EventContext)
4489   Если (!bShouldSkipAsset)
4491     Вызывает checkf(IsInGameThread(), TEXT("AssetRenamed is not yet implemented as callable from other threads"))
4492     Вызывает AssetRenamedEvent.Broadcast( FAssetData(RenamedAsset, FAssetData::ECreationFlags::AllowBlueprintClass, EAssetRegistryTagsCaller::AssetRegistryQuery), OldObjectPath )
```

<a id="sym-1175376"></a>

## UAssetRegistryImpl::AssetsSaved

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4501 · function

```
void UAssetRegistryImpl::AssetsSaved(TArray<FAssetData> && Assets)
```

AST · строки 4501–4511

```
4503 Ветка препроцессора — #if WITH_EDITOR
4504   Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4506   Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4507   Вызывает GuardedData.AssetsSaved(EventContext, MoveTemp(Assets))
4509   Вызывает Broadcast(EventContext)
```

<a id="sym-1175377"></a>

## UAssetRegistryImpl::AssetUpdateTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4513 · function

```
void UAssetRegistryImpl::AssetUpdateTags(UObject * Object,EAssetRegistryTagsCaller Caller)
```

AST · строки 4513–4527

```
4515 Ветка препроцессора — #if WITH_EDITOR
4516   Объявляет — FAssetData AssetData(Object, FAssetData::ECreationFlags::None, Caller);
4517   Объявляет — TArray<FAssetData> Assets;
4518   Вызывает Assets.Add(MoveTemp(AssetData))
4520   Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4522   Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4523   Вызывает GuardedData.AssetsSaved(EventContext, MoveTemp(Assets))
4525   Вызывает Broadcast(EventContext)
```

<a id="sym-1175378"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AssetsSaved

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4533 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::AssetsSaved(UE::AssetRegistry::Impl::FEventContext & EventContext,TArray<FAssetData> && Assets)
```

AST · строки 4533–4553

```
4535 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4536 Перебор — for (FAssetData& NewAssetData : Assets)
4538   Объявляет — FCachedAssetKey Key(NewAssetData);
4539   Объявляет — FAssetData* DataFromGather = State.GetMutableAssetByObjectPath(Key);
4541   Вызывает AssetDataObjectPathsUpdatedOnLoad.Add(NewAssetData.GetSoftObjectPath())
4543   Если (!DataFromGather)
4545     Объявляет — FAssetData* ClonedAssetData = new FAssetData(MoveTemp(NewAssetData));
4546     Вызывает AddAssetData(EventContext, ClonedAssetData)
4548   Иначе
4550     Вызывает UpdateAssetData(EventContext, DataFromGather, MoveTemp(NewAssetData), false /* bKeepDeletedTags */)
```

<a id="sym-1175379"></a>

## UAssetRegistryImpl::AssetTagsFinalized

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4558 · function

```
void UAssetRegistryImpl::AssetTagsFinalized(const UObject & FinalizedAsset)
```

AST · строки 4558–4568

```
4560 Ветка препроцессора — #if WITH_EDITOR
4561   Если (!FinalizedAsset.IsAsset())
4563     Завершает вызов без значения
4565   Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4566   Вызывает AddLoadedAssetToProcess(FinalizedAsset)
```

<a id="sym-1175380"></a>

## UAssetRegistryImpl::VerseCreated

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4570 · function

```
bool UAssetRegistryImpl::VerseCreated(const FString & FilePathOnDisk)
```

AST · строки 4570–4597

```
4572 Вызывает checkf(GIsEditor, TEXT("Updating the AssetRegistry is only available in editor"))
4573 Если (!FAssetDataGatherer::IsVerseFile(FilePathOnDisk))
4575   Возвращает false
4578 Объявляет — FString PackageName;
4579 Если (!FPackageName::TryConvertFilenameToLongPackageName(FilePathOnDisk, PackageName, /*OutFailureReason*/nullptr, FPackageName::EConvertFlags::AllowDots))
4581   Возвращает false
4584 Объявляет — FNameBuilder VersePackagePathName;
4585 Вызывает VersePackagePathName.Append(PackageName)
4586 Вызывает VersePackagePathName.Append(FPathViews::GetExtension(FilePathOnDisk, /*bIncludeDot=*/true))
4588 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4590 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4591 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4592 Вызывает GuardedData.AddVerseFile(EventContext, *VersePackagePathName)
4594 Вызывает Broadcast(EventContext)
4596 Возвращает true
```

<a id="sym-1175381"></a>

## UAssetRegistryImpl::VerseDeleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4599 · function

```
bool UAssetRegistryImpl::VerseDeleted(const FString & FilePathOnDisk)
```

AST · строки 4599–4626

```
4601 Вызывает checkf(GIsEditor, TEXT("Updating the AssetRegistry is only available in editor"))
4602 Если (!FAssetDataGatherer::IsVerseFile(FilePathOnDisk))
4604   Возвращает false
4607 Объявляет — FString PackageName;
4608 Если (!FPackageName::TryConvertFilenameToLongPackageName(FilePathOnDisk, PackageName, /*OutFailureReason*/nullptr, FPackageName::EConvertFlags::AllowDots))
4610   Возвращает false
4613 Объявляет — FNameBuilder VersePackagePathName;
4614 Вызывает VersePackagePathName.Append(PackageName)
4615 Вызывает VersePackagePathName.Append(FPathViews::GetExtension(FilePathOnDisk, /*bIncludeDot=*/true))
4617 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4619 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4620 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4621 Вызывает GuardedData.RemoveVerseFile(EventContext, *VersePackagePathName)
4623 Вызывает Broadcast(EventContext)
4625 Возвращает true
```

<a id="sym-1175382"></a>

## UAssetRegistryImpl::PackageDeleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4628 · function

```
void UAssetRegistryImpl::PackageDeleted(UPackage * DeletedPackage)
```

AST · строки 4628–4639

```
4630 Вызывает checkf(GIsEditor, TEXT("Updating the AssetRegistry is only available in editor"))
4631 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4632 Если (ensure(DeletedPackage))
4634   Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4635   Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4636   Вызывает GuardedData.RemovePackageData(EventContext, DeletedPackage->GetFName())
4638 Вызывает Broadcast(EventContext)
```

<a id="sym-1175383"></a>

## UAssetRegistryImpl::IsLoadingAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4641 · function

```
bool UAssetRegistryImpl::IsLoadingAssets() const
```

Возвращает результат GuardedData.IsLoadingAssets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4641–4644

```
4643 Возвращает GuardedData.IsLoadingAssets()
```

<a id="sym-1175384"></a>

## UAssetRegistryImpl::IsGathering

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4646 · function

```
bool UAssetRegistryImpl::IsGathering() const
```

Возвращает результат GuardedData.IsGathering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4646–4649

```
4648 Возвращает GuardedData.IsGathering()
```

<a id="sym-1175385"></a>

## UAssetRegistryImpl::HasSerializedDiscoveryCache

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4651 · function

```
bool UAssetRegistryImpl::HasSerializedDiscoveryCache() const
```

Возвращает результат GuardedData.HasSerializedDiscoveryCache без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4651–4654

```
4653 Возвращает GuardedData.HasSerializedDiscoveryCache()
```

<a id="sym-1175386"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsLoadingAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4659 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsLoadingAssets() const
```

AST · строки 4659–4662

```
4661 Возвращает !IsInitialSearchCompleted()
```

<a id="sym-1175387"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsGathering

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4664 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsGathering() const
```

AST · строки 4664–4667

```
4666 Возвращает !IsInitialSearchCompleted() || IsAdditionalMountSearchInProgress()
```

<a id="sym-1175388"></a>

## UE::AssetRegistry::FAssetRegistryImpl::HasSerializedDiscoveryCache

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4669 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::HasSerializedDiscoveryCache() const
```

Возвращает результат GlobalGatherer->HasSerializedDiscoveryCache без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4669–4672

```
4671 Возвращает GlobalGatherer->HasSerializedDiscoveryCache()
```

<a id="sym-1175389"></a>

## UAssetRegistryImpl::TickOnBackgroundThread

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4675 · function

```
UE::AssetRegistry::Impl::EGatherStatus UAssetRegistryImpl::TickOnBackgroundThread()
```

AST с фрагментами · строки 4675–4746

```
4677 Объявляет — UE::AssetRegistry::Impl::EGatherStatus Status = UE::AssetRegistry::Impl::EGatherStatus::TickActiveGatherActive;
4679 Тело цикла — do
4681   Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4682   Если (GatheredDataProcessingLock.TryLock())
4684     Операция — ON_SCOPE_EXIT { GatheredDataProcessingLock.Unlock(); }
4685     Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4686     Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
4687     Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
4688     Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock, UE::AssetRegistry::Private::PriorityLow);
4689     Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
4691     Объявляет — UE::AssetRegistry::Impl::FInterruptionContext::ShouldExitEarlyCallbackType EarlyExitHelper = [this]()->bool { if (InterfaceLock.HasWaiters() || IsBackgroundProcessingPaused()) { #if WITH_EDITOR ++GuardedData.GetBackgroundTickInterruptionsCount(); #endif return true; } return false; };
4704     Объявляет — UE::AssetRegistry::Impl::FTickContext TickContext(GuardedData, EventContext, InheritanceContext);
4705     Если (UE::AssetRegistry::Impl::MaxSecondsPerTickBackgroundThread > 0.f)
4707       Вызывает TickContext.InterruptionContext.SetLimitedTickTime(FPlatformTime::Seconds(), UE::AssetRegistry::Impl::MaxSecondsPerTickBackgroundThread)
4710     Вызывает TickContext.InterruptionContext.SetEarlyExitCallback(EarlyExitHelper)
4711     Записывает в TickContext.bHandleDeferred значение true
4712     Записывает в Status значение GuardedData.TickGatherer(TickContext)
4714     Если (!EventContext.IsEmpty())
4716       Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
4717       Вызывает DeferredEvents.Append(MoveTemp(EventContext))
4718       Вызывает EventContext.Clear()
4719       Вызывает RequestTick()
4722   Иначе
4726     Возвращает UE::AssetRegistry::Impl::EGatherStatus::UnableToProgress
4729   Если (IsBackgroundProcessingPaused())
4731     Возвращает UE::AssetRegistry::Impl::EGatherStatus::UnableToProgress
4735   Цикл с условием — while(InterfaceLock.HasWaiters())
4737     Если (IsBackgroundProcessingPaused())
4739       Возвращает UE::AssetRegistry::Impl::EGatherStatus::UnableToProgress
4741     Вызывает FPlatformProcess::Yield()
4679 Условие продолжения — (Status == UE::AssetRegistry::Impl::EGatherStatus::TickActiveGatherIdle)
4745 Возвращает Status
```

<a id="sym-1175390"></a>

## UAssetRegistryImpl::TickOnBackgroundThread::__anon4346b7b42a02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4693 · function

```
bool UAssetRegistryImpl::TickOnBackgroundThread::__anon4346b7b42a02()
```

Лямбда AST · строки 4693–4702

```
4692 Захват лямбды — [this]
4694 Если (InterfaceLock.HasWaiters() || IsBackgroundProcessingPaused())
4696   Ветка препроцессора — #if WITH_EDITOR
4697     Операция — ++GuardedData.GetBackgroundTickInterruptionsCount()
4699   Возвращает true
4701 Возвращает false
```

<a id="sym-1175391"></a>

## UAssetRegistryImpl::OnEnumerateAssetsEvent

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4748 · function

```
UAssetRegistryImpl::FEnumerateAssetsEvent & UAssetRegistryImpl::OnEnumerateAssetsEvent()
```

Границы Ctags · строки 4748–4751

```
4750 Возвращает EnumerateAssetsEvent
```

<a id="sym-1175392"></a>

## UAssetRegistryImpl::Tick

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4753 · function

```
void UAssetRegistryImpl::Tick(float DeltaTime)
```

AST с фрагментами · строки 4753–4892

```
4755 Вызывает checkf(IsInGameThread(), TEXT("The tick function executes deferred loads and events and must be on the game thread to do so."))
4756 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Asset Registry Tick")
4758 Объявляет — UE::AssetRegistry::Impl::EGatherStatus Status = UE::AssetRegistry::Impl::EGatherStatus::TickActiveGatherActive;
4759 Объявляет — double TickStartTime = -1;
4760 Если (DeltaTime >= 0)
4762   Записывает в TickStartTime значение FPlatformTime::Seconds()
4765 Объявляет — bool bInterruptedOrShouldProcessDeferredEvents = false;
4766 Объявляет — float LocalMaxSecondsPerFrame = UE::AssetRegistry::Impl::MaxSecondsPerFrame;
4772 Ветка препроцессора — #if !WITH_EDITOR
4774   Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
4775   Вызывает ClearRequestTick()
4779 Тело цикла — do
4781   Записывает в bInterruptedOrShouldProcessDeferredEvents значение false
4783   Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
4785   Объявляет — bool bHasEnteredGatheredDataProcessingLock = false;
4786   Ветка препроцессора — #if WITH_EDITOR
4787     Объявляет — bool bTakeOverGather = GuardedData.IsGameThreadTakeOverGatherEachTick();
4788     Если (!bTakeOverGather)
4794       Записывает в bHasEnteredGatheredDataProcessingLock значение GatheredDataProcessingLock.TryLock()
4796     Ветка препроцессора — #if WITH_EDITOR
4797       Операция — else { // When we want to block on the gather results, we take over TickGatherer from the background thread. // For the GlobalGatherer's side of this race, see TickOnBackgroundThread and the code that calls it in // FAssetDataGatherer::Run. { // First we use an FInterfaceWriteScopeLock with the default High Priority to register ourselves as // waiting on the InterfaceLock. UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock); // The GlobalGatherer will see that we are waiting on entering the lock and will exit the lock as soon // as possible to allow us to take it. After we take the lock, it will race with us to reenter the // GatheredDataProcessingLock and then enter the InterfaceLock, and will block on the InterfaceLock as // long as we are still holding it. // By requesting pause We tell the GlobalGatherer to leave the GatheredDataProcessingLock and not try // to reenter it until we request resume. GuardedData.RequestPauseBackgroundProcessing(); // We drop the InterfaceLock to allow the globalgatherer to continue on if it is waiting on it. } // After dropping the InterfaceLock, we block on the GatheredDataProcessingLock, waiting for the // GlobalGatherer to notice that backgroundprocessing is paused and get out of both of the locks. GatheredDataProcessingLock.Lock(); bHasEnteredGatheredDataProcessingLock = true; // We unpause after we finish ticking }
4823     Если (bHasEnteredGatheredDataProcessingLock)
4825       Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4826       Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
4827       Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
4828       Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
4829       Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
4833       Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
4834       Записывает в EventContext значение MoveTemp(DeferredEvents)
4835       Вызывает DeferredEvents.Clear()
4838       Если (EventContext.IsEmpty())
4841         Объявляет — UE::AssetRegistry::Impl::FTickContext TickContext(GuardedData, EventContext, InheritanceContext);
4842         Записывает в LocalMaxSecondsPerFrame значение GuardedData.MaxSecondsPerFrame
4843         Вызывает TickContext.InterruptionContext.SetLimitedTickTime(TickStartTime, LocalMaxSecondsPerFrame)
4844         Записывает в TickContext.bHandleCompletion значение true
4845         Записывает в TickContext.bHandleDeferred значение true
4846         Записывает в Status значение GuardedData.TickGatherer(TickContext)
4847         Записывает в bInterruptedOrShouldProcessDeferredEvents значение TickContext.InterruptionContext.WasInterrupted()
4849       Иначе
4852         Записывает в bInterruptedOrShouldProcessDeferredEvents значение true
4855       Ветка препроцессора — #if WITH_EDITOR
4856         Если (bTakeOverGather)
4860           Вызывает GuardedData.RequestResumeBackgroundProcessing()
4863       Вызывает GatheredDataProcessingLock.Unlock()
4865     Иначе
4868       Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
4869       Вызывает EventContext.Append(MoveTemp(DeferredEvents))
4870       Вызывает DeferredEvents.Clear()
4872       Вызывает GuardedData.ProcessGameThreadRequestedClasses()
4875     Ветка препроцессора — #if WITH_EDITOR
4876       Если (!bInterruptedOrShouldProcessDeferredEvents)
4878         Объявляет — UE::AssetRegistry::Impl::FInterruptionContext InterruptionContext;
4879         Вызывает InterruptionContext.SetLimitedTickTime(TickStartTime, LocalMaxSecondsPerFrame)
4880         Вызывает ProcessLoadedAssetsToUpdateCache(EventContext, Status, InterruptionContext)
4881         Записывает в bInterruptedOrShouldProcessDeferredEvents значение bInterruptedOrShouldProcessDeferredEvents || InterruptionContext.WasInterrupted()
4887     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Asset Registry Event Broadcast")
4888     Вызывает Broadcast(EventContext, true /* bAllowFileLoadedEvent */)
4779 Условие продолжения — ((bInterruptedOrShouldProcessDeferredEvents || Status == UE::AssetRegistry::Impl::EGatherStatus::WaitingForEvents) && (TickStartTime < 0 || (FPlatformTime::Seconds() - TickStartTime) <= LocalMaxSecondsPerFrame))
```

<a id="sym-1175393"></a>

## UAssetRegistryImpl::RequestTick

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4894 · function

```
void UAssetRegistryImpl::RequestTick()
```

AST · строки 4894–4913

```
4899 Ветка препроцессора — #if !WITH_EDITOR
4900   Если (TickRequestHandle.IsValid())
4903     Завершает вызов без значения
4905   Записывает в TickRequestHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float) { // DeltaTime: non-negative to indicate we have a time limit, as small as possible to do just the minimum. constexpr float DeltaTime = 0.0f; this->Tick(DeltaTime); return false; // Do not continue ticking }))
```

<a id="sym-1175394"></a>

## UAssetRegistryImpl::RequestTick::__anon4346b7b42b02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4906 · function

```
UAssetRegistryImpl::RequestTick::__anon4346b7b42b02(float)
```

Лямбда AST · строки 4906–4911

```
4905 Захват лямбды — [this]
4908 Объявляет — constexpr float DeltaTime = 0.0f;
4909 Вызывает this->Tick(DeltaTime)
4910 Возвращает false
```

<a id="sym-1175395"></a>

## UAssetRegistryImpl::ClearRequestTick

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4915 · function

```
void UAssetRegistryImpl::ClearRequestTick()
```

AST · строки 4915–4928

```
4920 Ветка препроцессора — #if !WITH_EDITOR
4921   Если (!TickRequestHandle.IsValid())
4923     Завершает вызов без значения
4925   Вызывает FTSTicker::RemoveTicker(TickRequestHandle)
4926   Вызывает TickRequestHandle.Reset()
```

<a id="sym-1175396"></a>

## UE::AssetRegistry::FAssetRegistryImpl::WaitForGathererIdleIfSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4933 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::WaitForGathererIdleIfSynchronous()
```

AST · строки 4933–4939

```
4935 Если (GlobalGatherer && GlobalGatherer->IsSynchronous())
4937   Вызывает GlobalGatherer->WaitForIdle()
```

<a id="sym-1175397"></a>

## UE::AssetRegistry::FAssetRegistryImpl::WaitForGathererIdle

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4941 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::WaitForGathererIdle(float TimeoutSeconds)
```

AST · строки 4941–4947

```
4943 Если (GlobalGatherer)
4945   Вызывает GlobalGatherer->WaitForIdle(TimeoutSeconds)
```

<a id="sym-1175398"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ClassRequiresGameThreadProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4949 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::ClassRequiresGameThreadProcessing(const UClass * Class) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4949–4954

```
4953 Возвращает true
```

<a id="sym-1175399"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdateMaxSecondsPerFrame

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4956 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::UpdateMaxSecondsPerFrame()
```

AST · строки 4956–4989

```
4958 Объявляет — float NewMaxSecondsPerFrame = UE::AssetRegistry::Impl::MaxSecondsPerFrame;
4959 Ветка препроцессора — #if WITH_EDITOR
4960   Объявляет — bool bGatherOnGameThreadOnly = false;
4961   Вызывает GConfig->GetBool(TEXT("AssetRegistry"), TEXT("GatherOnGameThreadOnly"), bGatherOnGameThreadOnly, GEngineIni)
4962   Объявляет — bool bLocalGameThreadTakeOverGatherEachTick = false;
4966   Если (bInitialSearchStarted && !IsInitialSearchCompleted())
4968     Объявляет — bool bBlockingInitialLoad;
4969     Вызывает GConfig->GetBool(TEXT("AssetRegistry"), TEXT("BlockingInitialLoad"), bBlockingInitialLoad, GEditorPerProjectIni)
4970     Если (bBlockingInitialLoad)
4972       Записывает в bLocalGameThreadTakeOverGatherEachTick значение true
4973       Записывает в NewMaxSecondsPerFrame значение UE::AssetRegistry::Impl::MaxSecondsPerFrameToUseInBlockingInitialLoad
4974       Если (MaxSecondsPerFrame < NewMaxSecondsPerFrame)
4976         Вызывает UE_LOGF(LogAssetRegistry, Display, "EditorPerProjectUserSettings.ini:[AssetRegistry]:BlockingInitialLoad=true, setting AssetRegistry load to blocking. The editor will not be interactive until the initial scan completes.")
4981   Если (GlobalGatherer)
4983     Вызывает GlobalGatherer->SetGatherOnGameThreadOnly(bGatherOnGameThreadOnly)
4985   Вызывает SetGameThreadTakeOverGatherEachTick(bLocalGameThreadTakeOverGatherEachTick)
4988 Записывает в MaxSecondsPerFrame значение NewMaxSecondsPerFrame
```

<a id="sym-1175400"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TickGatherer

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 4991 · function

```
Impl::EGatherStatus UE::AssetRegistry::FAssetRegistryImpl::TickGatherer(Impl::FTickContext & TickContext)
```

AST с фрагментами · строки 4991–5278

```
4993 Объявляет — using namespace UE::AssetRegistry::Impl;
4995 Если (!GlobalGatherer.IsValid())
4997   Возвращает EGatherStatus::Complete
5001 Вызывает GlobalGatherer->GetAndTrimSearchResults(BackgroundResults, TickContext.ResultContext)
5002 Вызывает TickContext.SetNumGatherFromDiskPendingDirty()
5003 Если (!IsGathering() && !TickContext.ResultContext.bIsSearching && TickContext.GetNumPending() == 0)
5008   Возвращает EGatherStatus::Complete
5011 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR_CONDITIONAL("FAssetRegistryImpl::TickGatherer", IsGathering())
5013 Объявляет — FEventContext& EventContext = TickContext.EventContext;
5014 Объявляет — FInterruptionContext& InOutInterruptionContext = TickContext.InterruptionContext;
5015 Вызывает TickContext.MountPointsForVerifyAfterGather.Reset()
5016 Записывает в TickContext.bHadAssetsToProcess значение BackgroundResults.Assets.Num() > 0 || BackgroundResults.Dependencies.Num() > 0
5017 Записывает в TickContext.bIsInGameThread значение IsInGameThread()
5018 Записывает в TickContext.TimingStartTime значение -1.
5019 Операция — ON_SCOPE_EXIT { TickContext.RecordTimer(); }
5026 Вызывает TickContext.SetNumGatherFromDiskPendingDirty()
5029 Перебор — for (double SearchTime : TickContext.ResultContext.SearchTimes)
5031   Вызывает UE_LOGF(LogAssetRegistry, Verbose, "### Background search completed in %0.4f seconds", SearchTime)
5035 Если (BackgroundResults.Paths.Num())
5037   Вызывает TickContext.LazyStartTimer()
5038   Вызывает PathDataGathered(EventContext, BackgroundResults.Paths, InOutInterruptionContext, TickContext.MountPointsForVerifyAfterGather)
5041 Если (InOutInterruptionContext.ShouldExitEarly())
5043   Возвращает TickContext.UpdateIntermediateStatus()
5046 Вызывает ConditionalRetryGatherAssetsForGameThread(TickContext)
5048 Объявляет — bool bRetryAssetGathering = true;
5049 Объявляет — int32 OriginalDeferredAssetsCount = 0;
5050 Объявляет — int32 NumRetries = 0;
5051 Цикл с условием — while (bRetryAssetGathering)
5053   Записывает в bRetryAssetGathering значение false
5056   Вызывает TickContext.RunAssetSearchDataGathered(BackgroundResults.Assets, DeferredAssets)
5057   Если (InOutInterruptionContext.ShouldExitEarly())
5059     Возвращает TickContext.UpdateIntermediateStatus()
5062   Если (TickContext.bIsInGameThread)
5064     Вызывает TickContext.RunAssetSearchDataGathered(BackgroundResults.AssetsForGameThread, DeferredAssetsForGameThread)
5065     Если (InOutInterruptionContext.ShouldExitEarly())
5067       Возвращает TickContext.UpdateIntermediateStatus()
5071     Вызывает ConditionalClearGameThreadRequestedClasses(TickContext)
5074   Объявляет — TSet<FName>* PackagesNeedingDependencyCalculationPointer = nullptr;
5075   Ветка препроцессора — #if WITH_EDITOR
5076     Записывает в PackagesNeedingDependencyCalculationPointer значение &PackagesNeedingDependencyCalculation
5078   Вызывает TickContext.RunDependencyDataGathered(BackgroundResults.Dependencies, DeferredDependencies, PackagesNeedingDependencyCalculationPointer)
5080   Если (InOutInterruptionContext.ShouldExitEarly())
5082     Возвращает TickContext.UpdateIntermediateStatus()
5085   Если (TickContext.bIsInGameThread)
5087     Ветка препроцессора — #if WITH_EDITOR
5088       Записывает в PackagesNeedingDependencyCalculationPointer значение &PackagesNeedingDependencyCalculationOnGameThread
5090     Вызывает TickContext.RunDependencyDataGathered(BackgroundResults.DependenciesForGameThread, DeferredDependenciesForGameThread, PackagesNeedingDependencyCalculationPointer)
5092     Если (InOutInterruptionContext.ShouldExitEarly())
5094       Возвращает TickContext.UpdateIntermediateStatus()
5100   Если (BackgroundResults.Assets.IsEmpty() && (!TickContext.bIsInGameThread || BackgroundResults.AssetsForGameThread.IsEmpty()) && TickContext.bHandleDeferred)
5104     Если (!DeferredAssets.IsEmpty() || !DeferredDependencies.IsEmpty() || (TickContext.bIsInGameThread && (!DeferredAssetsForGameThread.IsEmpty() || !DeferredDependenciesForGameThread.IsEmpty())))
5107       Если (bProcessedAnyAssetsAfterRetryDeferred)
5109         Записывает в bRetryAssetGathering значение true
5111       Иначе
5113         Если (!bForceCompletionEvenIfClassNotLoaded && bPreloadingComplete && IsEngineStartupModuleLoadingComplete())
5115           Записывает в bForceCompletionEvenIfClassNotLoaded значение true
5116           Записывает в bRetryAssetGathering значение true
5119       Если (bRetryAssetGathering)
5121         Записывает в bProcessedAnyAssetsAfterRetryDeferred значение false
5122         Если (NumRetries == 0)
5124           Записывает в OriginalDeferredAssetsCount значение DeferredAssets.Num() + DeferredAssetsForGameThread.Num() + 10
5127         Если (NumRetries++ >= OriginalDeferredAssetsCount)
5129           Вызывает UE_LOGF(LogAssetRegistry, Error, "Runaway loop detected in handling of deferred assets")
5131           Выходит из ближайшего цикла или switch — break;
5133         Вызывает BackgroundResults.Assets.Append(MoveTemp(DeferredAssets))
5134         Вызывает BackgroundResults.AssetsForGameThread.Append(MoveTemp(DeferredAssetsForGameThread))
5135         Вызывает BackgroundResults.Dependencies.Append(MoveTemp(DeferredDependencies))
5136         Вызывает BackgroundResults.DependenciesForGameThread.Append(MoveTemp(DeferredDependenciesForGameThread))
5143 Если (BackgroundResults.CookedPackageNamesWithoutAssetData.Num())
5145   Вызывает TickContext.LazyStartTimer()
5146   Вызывает CookedPackageNamesWithoutAssetDataGathered(EventContext, BackgroundResults.CookedPackageNamesWithoutAssetData, InOutInterruptionContext)
5147   Если (InOutInterruptionContext.ShouldExitEarly())
5149     Возвращает TickContext.UpdateIntermediateStatus()
5154 Если (BackgroundResults.VerseFiles.Num())
5156   Вызывает TickContext.LazyStartTimer()
5158   Вызывает VerseFilesGathered(EventContext, BackgroundResults.VerseFiles, InOutInterruptionContext)
5159   Если (InOutInterruptionContext.ShouldExitEarly())
5161     Возвращает TickContext.UpdateIntermediateStatus()
5166 Если (BackgroundResults.BlockedFiles.Num())
5168   Вызывает EventContext.BlockedFiles.Append(MoveTemp(BackgroundResults.BlockedFiles))
5169   Вызывает BackgroundResults.BlockedFiles.Reset()
5172 Объявляет — bool bDiskGatherComplete = !TickContext.ResultContext.bIsSearching && TickContext.GetNumGatherFromDiskPending() == 0;
5174 Если (!bDiskGatherComplete)
5178   Возвращает TickContext.UpdateIntermediateStatus()
5184 Если (!IsEngineStartupModuleLoadingComplete() || !bPreloadingComplete)
5194   Возвращает TickContext.UpdateIntermediateStatus()
5197 Ветка препроцессора — #if WITH_EDITOR
5199   Если (PackagesNeedingDependencyCalculation.Num() || PackagesNeedingDependencyCalculationOnGameThread.Num())
5201     Вызывает TickContext.LazyStartTimer()
5206     Вызывает PruneAndCoalescePackagesRequiringDependencyCalculation(PackagesNeedingDependencyCalculation, PackagesNeedingDependencyCalculationOnGameThread, InOutInterruptionContext)
5208     Если (InOutInterruptionContext.ShouldExitEarly())
5210       Возвращает TickContext.UpdateIntermediateStatus()
5213     Вызывает ensure(PackagesNeedingDependencyCalculation.Num() == 0)
5215     Если (PackagesNeedingDependencyCalculationOnGameThread.Num() && !TickContext.bIsInGameThread)
5218       Возвращает TickContext.UpdateIntermediateStatus()
5221     Вызывает LoadCalculatedDependencies(nullptr, TickContext.InheritanceContext, &PackagesNeedingDependencyCalculationOnGameThread, InOutInterruptionContext)
5223     Если (InOutInterruptionContext.ShouldExitEarly())
5225       Возвращает TickContext.UpdateIntermediateStatus()
5229   Если (bGatherNeedsApplyObjectRedirects)
5231     Вызывает ApplyObjectRedirectsToGatheredAssetDatas()
5232     Если (InOutInterruptionContext.ShouldExitEarly())
5234       Возвращает TickContext.UpdateIntermediateStatus()
5242 Если (!TickContext.bIsInGameThread || !TickContext.bHandleCompletion)
5244   Возвращает TickContext.SetIntermediateStatus(EGatherStatus::TickGameThreadActiveGatherIdle)
5247 Если (!IsInitialSearchCompleted())
5249   Если (!EventContext.AssetEvents.IsEmpty())
5255     Возвращает TickContext.SetIntermediateStatus(EGatherStatus::WaitingForEvents)
5258   Вызывает TickContext.RecordTimer()
5259   Вызывает OnInitialSearchCompleted(EventContext)
5261 Иначе
5261   Если (IsAdditionalMountSearchInProgress())
5263     Вызывает TickContext.RecordTimer()
5264     Вызывает OnAdditionalMountSearchCompleted(EventContext)
5268 Вызывает EventContext.ProgressUpdateData.Emplace( HighestPending, // NumTotalAssets HighestPending, // NumAssetsProcessedByAssetRegistry 0, // NumAssetsPendingDataLoad false // bIsDiscoveringAssetFiles )
5275 Записывает в HighestPending значение 0
5276 Записывает в this->GatherStatus значение EGatherStatus::Complete
5277 Возвращает EGatherStatus::Complete
```

<a id="sym-1175401"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ProcessGameThreadRequestedClasses

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5280 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ProcessGameThreadRequestedClasses()
```

AST · строки 5280–5310

```
5282 Если (!bGameThreadRequestedClassesShouldProcess.load(std::memory_order_relaxed))
5284   Завершает вызов без значения
5287 Объявляет — TSet<FTopLevelAssetPath> ClassesToProcess;
5289 Объявляет — FScopeLock GameThreadRequestedClassesScopeLock(&GameThreadRequestedClassesLock);
5290 Записывает в ClassesToProcess значение MoveTemp(GameThreadRequestedClasses)
5291 Вызывает GameThreadRequestedClasses.Empty()
5292 Вызывает bGameThreadRequestedClassesShouldProcess.store(false, std::memory_order_relaxed)
5295 Перебор — for (const FTopLevelAssetPath& AssetClassPath : ClassesToProcess)
5297   Объявляет — UClass* AssetClass = FindObject<UClass>(AssetClassPath, EFindObjectFlags::ExactClass);
5298   Если (!AssetClass)
5300     Переходит к следующей итерации — continue;
5304   Если (AssetClass->GetSparseClassDataStruct())
5306     Вызывает AssetClass->GetSparseClassData(EGetSparseClassDataMethod::ArchetypeIfNull)
5309 Вызывает bGameThreadRequestedClassesShouldRetry.store(true, std::memory_order_release)
```

<a id="sym-1175402"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConditionalRetryGatherAssetsForGameThread

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5312 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ConditionalRetryGatherAssetsForGameThread(Impl::FTickContext & TickContext)
```

AST · строки 5312–5327

```
5314 Если (!TickContext.bIsInGameThread && bGameThreadRequestedClassesShouldRetry.load(std::memory_order_relaxed))
5319   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
5320   Вызывает bGameThreadRequestedClassesShouldRetry.store(false, std::memory_order_release)
5321   Перебор — for (TPair<FName, TUniquePtr<FAssetData>>& GameThreadPair : BackgroundResults.AssetsForGameThread)
5323     Вызывает BackgroundResults.Assets.Add(GameThreadPair.Key, MoveTemp(GameThreadPair.Value))
5325   Вызывает BackgroundResults.AssetsForGameThread.Empty()
```

<a id="sym-1175403"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConditionalClearGameThreadRequestedClasses

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5329 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ConditionalClearGameThreadRequestedClasses(Impl::FTickContext & TickContext)
```

AST · строки 5329–5338

```
5331 Если (BackgroundResults.AssetsForGameThread.IsEmpty() && bGameThreadRequestedClassesShouldProcess.load(std::memory_order_relaxed))
5334   Объявляет — FScopeLock GameThreadRequestedClassesScopeLock(&GameThreadRequestedClassesLock);
5335   Вызывает GameThreadRequestedClasses.Empty()
5336   Вызывает bGameThreadRequestedClassesShouldProcess.store(false, std::memory_order_relaxed)
```

<a id="sym-1175404"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RequestGameThreadProcessClass

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5340 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::RequestGameThreadProcessClass(const FTopLevelAssetPath & RequestedGameThreadClass)
```

AST · строки 5340–5345

```
5342 Объявляет — FScopeLock GameThreadRequestedClassesScopeLock(&GameThreadRequestedClassesLock);
5343 Вызывает GameThreadRequestedClasses.Add(RequestedGameThreadClass)
5344 Вызывает bGameThreadRequestedClassesShouldProcess.store(true, std::memory_order_relaxed)
```

<a id="sym-1175405"></a>

## UE::AssetRegistry::Impl::FTickContext::FTickContext

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5350 · function

```
UE::AssetRegistry::Impl::FTickContext::FTickContext(FAssetRegistryImpl & InGuardedData,Impl::FEventContext & InEventContext,Impl::FClassInheritanceContext & InInheritanceContext)
```

AST · строки 5350–5356

```
5352 Инициализирует — : GuardedData(InGuardedData) , EventContext(InEventContext) , InheritanceContext(InInheritanceContext)
5355 Пустое тело функции.
```

<a id="sym-1175406"></a>

## UE::AssetRegistry::Impl::FTickContext::LazyStartTimer

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5358 · function

```
void UE::AssetRegistry::Impl::FTickContext::LazyStartTimer()
```

AST · строки 5358–5364

```
5360 Если (TimingStartTime <= 0.)
5362   Записывает в TimingStartTime значение FPlatformTime::Seconds()
```

<a id="sym-1175407"></a>

## UE::AssetRegistry::Impl::FTickContext::RecordTimer

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5365 · function

```
void UE::AssetRegistry::Impl::FTickContext::RecordTimer()
```

AST · строки 5365–5372

```
5367 Если (TimingStartTime > 0.)
5369   Обновляет GuardedData.StoreGatherResultsTimeSeconds операцией += с static_cast<float>(FPlatformTime::Seconds() - TimingStartTime)
5370   Записывает в TimingStartTime значение -1.
```

<a id="sym-1175408"></a>

## UE::AssetRegistry::Impl::FTickContext::SetNumGatherFromDiskPendingDirty

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5374 · function

```
void UE::AssetRegistry::Impl::FTickContext::SetNumGatherFromDiskPendingDirty()
```

Выполняет присваивание bNumGatherFromDiskPendingDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5374–5377

```
5376 Записывает в bNumGatherFromDiskPendingDirty значение true
```

<a id="sym-1175409"></a>

## UE::AssetRegistry::Impl::FTickContext::GetNumGatherFromDiskPending

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5379 · function

```
int32 UE::AssetRegistry::Impl::FTickContext::GetNumGatherFromDiskPending()
```

AST · строки 5379–5387

```
5381 Если (bNumGatherFromDiskPendingDirty)
5383   Записывает в bNumGatherFromDiskPendingDirty значение false
5384   Записывает в NumGatherFromDiskPending значение CalculateNumGatherFromDiskPending()
5386 Возвращает NumGatherFromDiskPending
```

<a id="sym-1175410"></a>

## UE::AssetRegistry::Impl::FTickContext::GetNumPending

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5389 · function

```
int32 UE::AssetRegistry::Impl::FTickContext::GetNumPending()
```

AST · строки 5389–5398

```
5391 Объявляет — int32 NumPending = GetNumGatherFromDiskPending();
5392 Ветка препроцессора — #if WITH_EDITOR
5393   Объявляет — int32 NumNeedingCalculation = GuardedData.PackagesNeedingDependencyCalculation.Num() + GuardedData.PackagesNeedingDependencyCalculationOnGameThread.Num();
5395   Обновляет NumPending операцией += с NumNeedingCalculation > 0 ? 1 : 0
5397 Возвращает NumPending
```

<a id="sym-1175411"></a>

## UE::AssetRegistry::Impl::FTickContext::CalculateNumGatherFromDiskPending

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5400 · function

```
int32 UE::AssetRegistry::Impl::FTickContext::CalculateNumGatherFromDiskPending()
```

AST · строки 5400–5420

```
5403 Объявляет — UE::AssetDataGather::FResultContext& C = this->ResultContext;
5405 Объявляет — UE::AssetDataGather::FResults& B = GuardedData.BackgroundResults;
5408 Объявляет — FAssetRegistryImpl& G = GuardedData;
5410 Возвращает C.NumFilesToSearch + C.NumPathsToSearch + B.Paths.Num() + B.Assets.Num() + B.AssetsForGameThread.Num() + B.Dependencies.Num() + B.DependenciesForGameThread.Num() + B.CookedPackageNamesWithoutAssetData.Num() + B.VerseFiles.Num() + B.BlockedFiles.Num() + G.DeferredAssets.Num() + G.DeferredAssetsForGameThread.Num() + G.DeferredDependencies.Num() + G.DeferredDependenciesForGameThread.Num()
```

<a id="sym-1175412"></a>

## UE::AssetRegistry::Impl::FTickContext::SetIntermediateStatus

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5422 · function

```
EGatherStatus UE::AssetRegistry::Impl::FTickContext::SetIntermediateStatus(EGatherStatus Status)
```

AST · строки 5422–5439

```
5425 Объявляет — int32 LocalNumPending = GetNumPending();
5426 Объявляет — int32& HighestPending = GuardedData.HighestPending;
5427 Записывает в HighestPending значение FMath::Max(HighestPending, LocalNumPending)
5428 Если (ResultContext.bIsSearching || bHadAssetsToProcess)
5430   Вызывает EventContext.ProgressUpdateData.Emplace( HighestPending, // NumTotalAssets HighestPending - LocalNumPending, // NumAssetsProcessedByAssetRegistry LocalNumPending / 2, // NumAssetsPendingDataLoad, divided by 2 because assets are double counted due to dependencies ResultContext.bIsDiscoveringFiles // bIsDiscoveringAssetFiles )
5437 Записывает в GuardedData.GatherStatus значение Status
5438 Возвращает Status
```

<a id="sym-1175413"></a>

## UE::AssetRegistry::Impl::FTickContext::UpdateIntermediateStatus

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5441 · function

```
EGatherStatus UE::AssetRegistry::Impl::FTickContext::UpdateIntermediateStatus()
```

AST с фрагментами · строки 5441–5497

```
5443 Объявляет — EGatherStatus Status;
5444 Если (InterruptionContext.WasInterrupted())
5448   Выбор ветви — switch (GuardedData.GatherStatus)
5450     Ветка EGatherStatus::WaitingForEvents
5450       Операция — [[fallthrough]];
5451     Ветка EGatherStatus::UnableToProgress
5452       Записывает в Status значение ResultContext.bAbleToProgress ? EGatherStatus::TickActiveGatherActive : EGatherStatus::TickActiveGatherIdle
5454       Выходит из ближайшего цикла или switch — break;
5455     Ветка default
5456       Записывает в Status значение GuardedData.GatherStatus
5457       Выходит из ближайшего цикла или switch — break;
5460 Иначе
5460   Если (ResultContext.bIsSearching && !ResultContext.bAbleToProgress)
5463     Записывает в Status значение EGatherStatus::UnableToProgress
5465   Иначе
5465     Если (ResultContext.bIsSearching)
5468       Записывает в Status значение EGatherStatus::TickActiveGatherActive
5470     Иначе
5475       Записывает в Status значение EGatherStatus::UnableToProgress
5478 Если (Status == Impl::EGatherStatus::TickActiveGatherIdle)
5482   Объявляет — UE::AssetDataGather::FResults& B = GuardedData.BackgroundResults;
5483   Если (GuardedData.DeferredAssets.Num() == 0 #if WITH_EDITOR && GuardedData.PackagesNeedingDependencyCalculation.Num() == 0 #endif && GuardedData.DeferredDependencies.Num() == 0 && B.Assets.Num() == 0 && B.Dependencies.Num() == 0 && B.CookedPackageNamesWithoutAssetData.Num() == 0 && B.Paths.Num() == 0)
5493     Записывает в Status значение Impl::EGatherStatus::TickGameThreadActiveGatherIdle
5496 Возвращает SetIntermediateStatus(Status)
```

<a id="sym-1175414"></a>

## UE::AssetRegistry::Impl::FTickContext::RunAssetSearchDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5499 · function

```
void UE::AssetRegistry::Impl::FTickContext::RunAssetSearchDataGathered(TMultiMap<FName,TUniquePtr<FAssetData>> & InAssetResults,TMultiMap<FName,TUniquePtr<FAssetData>> & OutDeferredAssetResults)
```

AST · строки 5499–5530

```
5503 Если (InAssetResults.Num())
5505   Вызывает LazyStartTimer()
5507   Объявляет — EDeferFlag DeferFlag;
5508   Если (bIsInGameThread)
5510     Записывает в DeferFlag значение EDeferFlag::CanExecuteGameThread
5512   Иначе
5512     Если (!GuardedData.bForceCompletionEvenIfClassNotLoaded)
5516       Записывает в DeferFlag значение EDeferFlag::RetryLater
5518     Иначе
5518       Если (!GuardedData.bForceCompletionEvenIfNotOnGameThread)
5520         Записывает в DeferFlag значение EDeferFlag::QueueToGameThread
5522       Иначе
5524         Записывает в DeferFlag значение EDeferFlag::BypassNow
5527   Вызывает GuardedData.AssetSearchDataGathered(EventContext, InAssetResults, OutDeferredAssetResults, InterruptionContext, MountPointsForVerifyAfterGather, DeferFlag)
```

<a id="sym-1175415"></a>

## UE::AssetRegistry::Impl::FTickContext::RunDependencyDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5533 · function

```
void UE::AssetRegistry::Impl::FTickContext::RunDependencyDataGathered(TMultiMap<FName,FPackageDependencyData> & DependenciesToProcess,TMultiMap<FName,FPackageDependencyData> & OutDeferredDependencies,TSet<FName> * OutPackagesNeedingDependencyCalculation)
```

AST · строки 5533–5545

```
5538 Если (DependenciesToProcess.Num())
5540   Вызывает LazyStartTimer()
5542   Вызывает GuardedData.DependencyDataGathered(DependenciesToProcess, OutDeferredDependencies, OutPackagesNeedingDependencyCalculation, InterruptionContext, MountPointsForVerifyAfterGather)
```

<a id="sym-1175416"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ApplyObjectRedirectsToGatheredAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5550 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ApplyObjectRedirectsToGatheredAssetDatas()
```

AST с фрагментами · строки 5550–5642

```
5552 Записывает в bGatherNeedsApplyObjectRedirects значение false
5554 Вызывает State.EnumerateAllMutableAssets([](FAssetData& AssetData) { if (!AssetData.TaggedAssetBundles) { return; } TArray<FAssetBundleEntry>& Bundles = AssetData.TaggedAssetBundles->Bundles; int32 NumBundles = Bundles.Num(); int32 FirstChangedBundle = -1; int32 FirstChangedAssetPath = -1; FSoftObjectPath FirstChangedAssetPathValue; for (FirstChangedBundle = 0; FirstChangedBundle < NumBundles; ++FirstChangedBundle) { FAssetBundleEntry& Bundle = Bundles[FirstChangedBundle]; int32 NumAssetPaths = Bundle.AssetPaths.Num(); for (FirstChangedAssetPath = 0; FirstChangedAssetPath < NumAssetPaths; ++FirstChangedAssetPath) { FSoftObjectPath Original(Bundle.AssetPaths[FirstChangedAssetPath]); FSoftObjectPath Redirected = GRedirectCollector.GetAssetPathRedirection(Original); if (Redirected.IsValid()) { FirstChangedAssetPathValue = Redirected; break; } } if (FirstChangedAssetPath < NumAssetPaths) { break; } FirstChangedAssetPath = -1; } if (FirstChangedBundle == NumBundles) { return; } FAssetBundleData NewData; NewData.Bundles.Reserve(NumBundles); int32 BundleIndex; for (BundleIndex = 0; BundleIndex < FirstChangedBundle; ++BundleIndex) { NewData.Bundles.Add(Bundles[BundleIndex]); } for (; BundleIndex < NumBundles; ++BundleIndex) { FAssetBundleEntry& NewBundle = NewData.Bundles.Emplace_GetRef(Bundles[BundleIndex]); TArray<FTopLevelAssetPath>& NewAssetPaths = NewBundle.AssetPaths; int32 NumAssetPaths = NewAssetPaths.Num(); int32 AssetPathIndex = FirstChangedAssetPath != -1 ? FirstChangedAssetPath : 0; for (; AssetPathIndex < NumAssetPaths; ++AssetPathIndex) { FSoftObjectPath Redirected; FSoftObjectPath Original(NewAssetPaths[AssetPathIndex]); if (FirstChangedAssetPath == -1) { Redirected = GRedirectCollector.GetAssetPathRedirection(Original); } else { check(AssetPathIndex == FirstChangedAssetPath); Redirected = FirstChangedAssetPathValue; FirstChangedAssetPathValue = FSoftObjectPath(); FirstChangedAssetPath = -1; } if (Redirected.IsNull()) { continue; } if (!Redirected.GetSubPathUtf8String().IsEmpty()) { UE_LOGF(LogAssetRegistry, Warning, "AssetBundleEntry Name %ls.%ls[%d] was redirected from %ls -> %ls, but the redirected target is not a TopLevelAssetPath, and AssetBundleEntry Names must be TopLevelAssetPaths. Ignoring the redirector.", *AssetData.ToSoftObjectPath().ToString(), *NewBundle.BundleName.ToString(), AssetPathIndex, *Original.ToString(), *Redirected.ToString()); continue; } NewAssetPaths[AssetPathIndex] = Redirected.GetAssetPath(); } PRAGMA_DISABLE_DEPRECATION_WARNINGS NewBundle.BundleAssets.Reset(); Algo::Transform(NewBundle.AssetPaths, NewBundle.BundleAssets, [](FTopLevelAssetPath Path) { return FSoftObjectPath(Path, {}); }); PRAGMA_ENABLE_DEPRECATION_WARNINGS } AssetData.TaggedAssetBundles = MakeShared<FAssetBundleData, ESPMode::ThreadSafe>(MoveTemp(NewData)); })
```

<a id="sym-1175417"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ApplyObjectRedirectsToGatheredAssetDatas::__anon4346b7b42c02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5555 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ApplyObjectRedirectsToGatheredAssetDatas::__anon4346b7b42c02(FAssetData& AssetData)
```

Лямбда AST с фрагментами · строки 5555–5641

```
5554 Захват лямбды — []
5556 Если (!AssetData.TaggedAssetBundles)
5558   Завершает вызов без значения
5561 Объявляет — TArray<FAssetBundleEntry>& Bundles = AssetData.TaggedAssetBundles->Bundles;
5562 Объявляет — int32 NumBundles = Bundles.Num();
5563 Объявляет — int32 FirstChangedBundle = -1;
5564 Объявляет — int32 FirstChangedAssetPath = -1;
5565 Объявляет — FSoftObjectPath FirstChangedAssetPathValue;
5566 Цикл — for (FirstChangedBundle = 0; FirstChangedBundle < NumBundles; ++FirstChangedBundle)
5568   Объявляет — FAssetBundleEntry& Bundle = Bundles[FirstChangedBundle];
5569   Объявляет — int32 NumAssetPaths = Bundle.AssetPaths.Num();
5570   Цикл — for (FirstChangedAssetPath = 0; FirstChangedAssetPath < NumAssetPaths; ++FirstChangedAssetPath)
5572     Объявляет — FSoftObjectPath Original(Bundle.AssetPaths[FirstChangedAssetPath]);
5573     Объявляет — FSoftObjectPath Redirected = GRedirectCollector.GetAssetPathRedirection(Original);
5574     Если (Redirected.IsValid())
5576       Записывает в FirstChangedAssetPathValue значение Redirected
5577       Выходит из ближайшего цикла или switch — break;
5580   Если (FirstChangedAssetPath < NumAssetPaths)
5582     Выходит из ближайшего цикла или switch — break;
5584   Записывает в FirstChangedAssetPath значение -1
5587 Если (FirstChangedBundle == NumBundles)
5589   Завершает вызов без значения
5592 Объявляет — FAssetBundleData NewData;
5593 Вызывает NewData.Bundles.Reserve(NumBundles)
5594 Объявляет — int32 BundleIndex;
5595 Цикл — for (BundleIndex = 0; BundleIndex < FirstChangedBundle; ++BundleIndex)
5597   Вызывает NewData.Bundles.Add(Bundles[BundleIndex])
5599 Цикл — for (; BundleIndex < NumBundles; ++BundleIndex)
5601   Объявляет — FAssetBundleEntry& NewBundle = NewData.Bundles.Emplace_GetRef(Bundles[BundleIndex]);
5602   Объявляет — TArray<FTopLevelAssetPath>& NewAssetPaths = NewBundle.AssetPaths;
5604   Объявляет — int32 NumAssetPaths = NewAssetPaths.Num();
5605   Объявляет — int32 AssetPathIndex = FirstChangedAssetPath != -1 ? FirstChangedAssetPath : 0;
5606   Цикл — for (; AssetPathIndex < NumAssetPaths; ++AssetPathIndex)
5608     Объявляет — FSoftObjectPath Redirected;
5609     Объявляет — FSoftObjectPath Original(NewAssetPaths[AssetPathIndex]);
5610     Если (FirstChangedAssetPath == -1)
5612       Записывает в Redirected значение GRedirectCollector.GetAssetPathRedirection(Original)
5614     Иначе
5616       Вызывает check(AssetPathIndex == FirstChangedAssetPath)
5617       Записывает в Redirected значение FirstChangedAssetPathValue
5618       Записывает в FirstChangedAssetPathValue значение FSoftObjectPath()
5619       Записывает в FirstChangedAssetPath значение -1
5622     Если (Redirected.IsNull())
5624       Переходит к следующей итерации — continue;
5626     Если (!Redirected.GetSubPathUtf8String().IsEmpty())
5628       Вызывает UE_LOGF(LogAssetRegistry, Warning, "AssetBundleEntry Name %ls.%ls[%d] was redirected from %ls -> %ls, but the redirected target is not a TopLevelAssetPath, and AssetBundleEntry Names must be TopLevelAssetPaths. Ignoring the redirector.", *AssetData.ToSoftObjectPath().ToString(), *NewBundle.BundleName.ToString(), AssetPathIndex, *Original.ToString(), *Redirected.ToString())
5631       Переходит к следующей итерации — continue;
5633     Записывает в NewAssetPaths[AssetPathIndex] значение Redirected.GetAssetPath()
5635   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewBundle.BundleAssets.Reset();
5637   Вызывает Algo::Transform(NewBundle.AssetPaths, NewBundle.BundleAssets, [](FTopLevelAssetPath Path) { return FSoftObjectPath(Path, {}); })
5638   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5640 Записывает в AssetData.TaggedAssetBundles значение MakeShared<FAssetBundleData, ESPMode::ThreadSafe>(MoveTemp(NewData))
```

<a id="sym-1175418"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ApplyObjectRedirectsToGatheredAssetDatas::__anon4346b7b42c02::__anon4346b7b42d02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5637 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ApplyObjectRedirectsToGatheredAssetDatas::__anon4346b7b42c02::__anon4346b7b42d02(FTopLevelAssetPath Path)
```

Лямбда AST · строки 5637–5637

```
5637 Захват лямбды — []
5637 Возвращает FSoftObjectPath(Path, {})
```

<a id="sym-1175419"></a>

## UE::AssetRegistry::FAssetRegistryImpl::Shrink

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5645 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::Shrink()
```

AST · строки 5645–5659

```
5647 Вызывает BackgroundResults.Shrink()
5648 Вызывает DeferredAssets.Shrink()
5649 Вызывает DeferredAssetsForGameThread.Shrink()
5650 Вызывает DeferredDependencies.Shrink()
5651 Вызывает DeferredDependenciesForGameThread.Shrink()
5652 Ветка препроцессора — #if WITH_EDITOR
5653   Вызывает PackagesNeedingDependencyCalculation.Shrink()
5654   Вызывает PackagesNeedingDependencyCalculationOnGameThread.Shrink()
5656 Вызывает State.Shrink()
5658 Вызывает GatherDependencyDataScratchPad->Shrink()
```

<a id="sym-1175420"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnInitialSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5661 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::OnInitialSearchCompleted(Impl::FEventContext & EventContext)
```

AST · строки 5661–5682

```
5664 Вызывает SetPerformanceMode(Impl::EPerformanceMode::MostlyStatic)
5666 Вызывает LogSearchDiagnostics(InitialSearchStartTime, /* bInitialScan */ true)
5667 Вызывает CSV_TRACE_REGION_END(TEXT("Scan"), TEXT("AssetRegistry"))
5669 Вызывает GlobalGatherer->UpdateCacheForSaving()
5670 Вызывает GlobalGatherer->OnInitialSearchCompleted()
5671 Вызывает Shrink()
5673 Записывает в EventContext.bFileLoadedEventBroadcast значение true
5674 Записывает в EventContext.bKnownGathersCompleteEventBroadcast значение true
5676 Вызывает bInitialSearchCompleted.store(true, std::memory_order_relaxed)
5677 Вызывает UpdateMaxSecondsPerFrame()
5679 Ветка препроцессора — #if WITH_EDITOR
5680   Вызывает ResolveRedirectionsInCachedBPInheritanceMap()
```

<a id="sym-1175421"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnAdditionalMountSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5684 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::OnAdditionalMountSearchCompleted(Impl::FEventContext & EventContext)
```

AST · строки 5684–5699

```
5687 Вызывает SetPerformanceMode(Impl::EPerformanceMode::MostlyStatic)
5689 Вызывает LogSearchDiagnostics(AdditionalMountSearchStartTime, /* bInitialScan */ false)
5690 Вызывает CSV_TRACE_REGION_END(TEXT("Additional Mount Search"), TEXT("AssetRegistry"))
5692 Вызывает GlobalGatherer->UpdateCacheForSaving()
5693 Вызывает GlobalGatherer->OnAdditionalMountSearchCompleted()
5694 Вызывает Shrink()
5696 Записывает в EventContext.bKnownGathersCompleteEventBroadcast значение true
5698 Вызывает bAdditionalMountSearchInProgress.store(false, std::memory_order_relaxed)
```

<a id="sym-1175422"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LogSearchDiagnostics

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5701 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::LogSearchDiagnostics(double StartTime,bool bInitialScan)
```

AST с фрагментами · строки 5701–5746

```
5703 Объявляет — FAssetGatherDiagnostics Diagnostics = GlobalGatherer->GetDiagnostics();
5704 Объявляет — float Total = Diagnostics.DiscoveryTimeSeconds + Diagnostics.GatherTimeSeconds + StoreGatherResultsTimeSeconds;
5705 Объявляет — UE::Telemetry::AssetRegistry::FGatherTelemetry Telemetry;
5706 Записывает в Telemetry.TotalSearchDurationSeconds значение FPlatformTime::Seconds() - StartTime
5707 Записывает в Telemetry.TotalWorkTimeSeconds значение Total
5708 Записывает в Telemetry.DiscoveryTimeSeconds значение Diagnostics.DiscoveryTimeSeconds
5709 Записывает в Telemetry.GatherTimeSeconds значение Diagnostics.GatherTimeSeconds
5710 Записывает в Telemetry.StoreTimeSeconds значение StoreGatherResultsTimeSeconds
5711 Записывает в Telemetry.NumCachedDirectories значение Diagnostics.NumCachedDirectories
5712 Записывает в Telemetry.NumUncachedDirectories значение Diagnostics.NumUncachedDirectories
5713 Записывает в Telemetry.NumCachedAssetFiles значение Diagnostics.NumCachedAssetFiles
5714 Записывает в Telemetry.NumUncachedAssetFiles значение Diagnostics.NumUncachedAssetFiles
5715 Записывает в Telemetry.bIsInitialScan значение bInitialScan
5716 Вызывает FTelemetryRouter::Get().ProvideTelemetry(Telemetry)
5717 Ветка препроцессора — #if !NO_LOGGING
5718   Объявляет — TStringBuilder<256> Message;
5719   Вызывает Message.Appendf(TEXT("AssetRegistryGather time %.4fs: AssetDataDiscovery %0.4fs, AssetDataGather %0.4fs, StoreResults %0.4fs. Wall time %0.4fs.") TEXT("\n\tNumCachedDirectories %d. NumUncachedDirectories %d. NumCachedFiles %d. NumUncachedFiles %d."), Total, Diagnostics.DiscoveryTimeSeconds, Diagnostics.GatherTimeSeconds, StoreGatherResultsTimeSeconds, Diagnostics.WallTimeSeconds, Diagnostics.NumCachedDirectories, Diagnostics.NumUncachedDirectories, Diagnostics.NumCachedAssetFiles, Diagnostics.NumUncachedAssetFiles)
5724   Ветка препроцессора — #if WITH_EDITOR
5725     Вызывает Message.Appendf(TEXT("\n\tBackgroundTickInterruptions %d."), BackgroundTickInterruptionsCount)
5728   Вызывает UE_LOGF(LogAssetRegistry, Log, "%ls", *Message)
5730   Если (bVerboseLogging)
5732     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "TagMemoryUse:")
5733     Вызывает TagSizeByClass.ValueSort([](int64 A, int64 B) { return A > B; })
5734     Объявляет — constexpr int64 MinSizeToLog = 1000 * 1000;
5735     Перебор — for (const TPair<FTopLevelAssetPath, int64>& Pair : TagSizeByClass)
5737       Если (Pair.Value < MinSizeToLog)
5739         Выходит из ближайшего цикла или switch — break;
5741       Вызывает UE_LOGF(LogAssetRegistry, Verbose, "%ls: %.1f MB", *Pair.Key.ToString(), (float)Pair.Value / (1000.f * 1000.f))
```

<a id="sym-1175423"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LogSearchDiagnostics::__anon4346b7b42e02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5733 · function

```
UE::AssetRegistry::FAssetRegistryImpl::LogSearchDiagnostics::__anon4346b7b42e02(int64 A, int64 B)
```

Лямбда AST · строки 5733–5733

```
5733 Захват лямбды — []
5733 Возвращает A > B
```

<a id="sym-1175424"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TickGatherPackage

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5748 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::TickGatherPackage(UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext,const FString & PackageName,const FString & LocalPath)
```

AST с фрагментами · строки 5748–5859

```
5750 Если (!GlobalGatherer.IsValid())
5752   Завершает вызов без значения
5755 Объявляет — bool bIsInGameThread = IsInGameThread();
5758 Вызывает ScopeLock.Lock.WriteUnlock()
5759 Вызывает GlobalGatherer->WaitOnPath(LocalPath)
5760 Вызывает ScopeLock.Lock.WriteLock()
5761 Вызывает check(GlobalGatherer.IsValid())
5763 Объявляет — double TimingStartTime = -1.;
5764 Объявляет — auto LazyStartTimer = [&TimingStartTime]() { if (TimingStartTime <= 0.) { TimingStartTime = FPlatformTime::Seconds(); } };
5771 Операция — ON_SCOPE_EXIT { if (TimingStartTime > 0.) { StoreGatherResultsTimeSeconds += static_cast<float>(FPlatformTime::Seconds() - TimingStartTime); TimingStartTime = -1.; } }
5780 Объявляет — FName PackageFName(PackageName);
5783 Вызывает GlobalGatherer->GetPackageResults(BackgroundResults)
5787 Объявляет — TArray<TUniquePtr<FAssetData>*> PackageAssets;
5788 Объявляет — TArray<FPackageDependencyData> PackageDependencyDatas;
5789 Вызывает BackgroundResults.Assets.MultiFindPointer(PackageFName, PackageAssets)
5790 Вызывает BackgroundResults.AssetsForGameThread.MultiFindPointer(PackageFName, PackageAssets)
5792 Вызывает BackgroundResults.Dependencies.MultiFind(PackageFName, PackageDependencyDatas)
5793 Вызывает BackgroundResults.Dependencies.Remove(PackageFName)
5794 Вызывает BackgroundResults.DependenciesForGameThread.MultiFind(PackageFName, PackageDependencyDatas)
5795 Вызывает BackgroundResults.DependenciesForGameThread.Remove(PackageFName)
5797 Вызывает DeferredAssets.MultiFindPointer(PackageFName, PackageAssets)
5798 Вызывает DeferredAssetsForGameThread.MultiFindPointer(PackageFName, PackageAssets)
5799 Вызывает DeferredDependencies.MultiFind(PackageFName, PackageDependencyDatas)
5800 Вызывает DeferredDependencies.Remove(PackageFName)
5801 Вызывает DeferredDependenciesForGameThread.MultiFind(PackageFName, PackageDependencyDatas)
5802 Вызывает DeferredDependenciesForGameThread.Remove(PackageFName)
5804 Объявляет — TOptional<TSet<FString>> MountPointsForVerifyAfterGather;
5805 Если (PackageAssets.Num() > 0)
5807   Вызывает LazyStartTimer()
5808   Объявляет — TMultiMap<FName, TUniquePtr<FAssetData>> PackageAssetsMap;
5809   Вызывает PackageAssetsMap.Reserve(PackageAssets.Num())
5810   Перебор — for (TUniquePtr<FAssetData>* PackageAsset : PackageAssets)
5812     Вызывает PackageAssetsMap.Add(PackageFName, MoveTemp(*PackageAsset))
5815   Вызывает BackgroundResults.Assets.Remove(PackageFName)
5816   Вызывает BackgroundResults.AssetsForGameThread.Remove(PackageFName)
5817   Вызывает DeferredAssets.Remove(PackageFName)
5818   Вызывает DeferredAssetsForGameThread.Remove(PackageFName)
5820   Объявляет — TMultiMap<FName, TUniquePtr<FAssetData>> DeferredPackageAssetsMap;
5821   Объявляет — UE::AssetRegistry::Impl::FInterruptionContext InterruptionContext;
5822   Вызывает AssetSearchDataGathered(EventContext, PackageAssetsMap, DeferredPackageAssetsMap, InterruptionContext, MountPointsForVerifyAfterGather, bIsInGameThread ? EDeferFlag::CanExecuteGameThread : EDeferFlag::RetryLater)
5825   Если (DeferredPackageAssetsMap.Num())
5827     Вызывает UE_LOG(LogAssetRegistry, Warning, TEXT("Attempted to add package '%s' to the registry before its UClass was available. \
Could not execute PostLoadAssetRegistryTags. We will try again later. Until then, dependency data will also be unavailable."), *PackageName)
5830     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
5831     Вызывает DeferredAssetsForGameThread.Append(MoveTemp(DeferredPackageAssetsMap))
5835     Перебор — for (FPackageDependencyData& Data : PackageDependencyDatas)
5837       Вызывает BackgroundResults.DependenciesForGameThread.Add(PackageFName, Data)
5839     Вызывает PackageDependencyDatas.Empty()
5842 Если (PackageDependencyDatas.Num() > 0)
5844   Вызывает LazyStartTimer()
5845   Объявляет — TMultiMap<FName, FPackageDependencyData> PackageDependencyDatasMap;
5846   Вызывает PackageDependencyDatasMap.Reserve(PackageDependencyDatas.Num())
5847   Перебор — for (FPackageDependencyData& DependencyData : PackageDependencyDatas)
5849     Вызывает PackageDependencyDatasMap.Add(PackageFName, MoveTemp(DependencyData))
5851   Объявляет — TSet<FName>* OutPackagesNeedingDependencyCalculation = nullptr;
5852   Ветка препроцессора — #if WITH_EDITOR
5853     Записывает в OutPackagesNeedingDependencyCalculation значение &PackagesNeedingDependencyCalculation
5855   Объявляет — UE::AssetRegistry::Impl::FInterruptionContext InterruptionContext;
5856   Вызывает DependencyDataGathered(PackageDependencyDatasMap, DeferredDependenciesForGameThread, OutPackagesNeedingDependencyCalculation, InterruptionContext, MountPointsForVerifyAfterGather)
```

<a id="sym-1175425"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TickGatherPackage::__anon4346b7b42f02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5765 · function

```
UE::AssetRegistry::FAssetRegistryImpl::TickGatherPackage::__anon4346b7b42f02()
```

Лямбда AST · строки 5765–5770

```
5764 Захват лямбды — [&TimingStartTime]
5766 Если (TimingStartTime <= 0.)
5768   Записывает в TimingStartTime значение FPlatformTime::Seconds()
```

<a id="sym-1175426"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5862 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies(TArray<FName> * AssetPackageNamesToCalculate,Impl::FClassInheritanceContext & InheritanceContext,TSet<FName> * InPackagesNeedingDependencyCalculation,Impl::FInterruptionContext & InOutInterruptionContext)
```

AST · строки 5862–5910

```
5866 Объявляет — auto CheckForTimeUp = [&InOutInterruptionContext](bool bHadActivity) { // Only Check TimeUp when we found something to do, otherwise we waste time calling FPlatformTime::Seconds if (!bHadActivity) { return false; } return InOutInterruptionContext.ShouldExitEarly(); };
5876 Вызывает RebuildAssetDependencyGathererMapIfNeeded()
5878 Если (AssetPackageNamesToCalculate)
5880   Перебор — for (FName PackageName : *AssetPackageNamesToCalculate)
5885     Если (InPackagesNeedingDependencyCalculation->Contains(PackageName))
5887       Объявляет — bool bHadActivity;
5888       Вызывает LoadCalculatedDependencies(PackageName, InheritanceContext, bHadActivity)
5889       Если (CheckForTimeUp(bHadActivity))
5891         Завершает вызов без значения
5896 Иначе
5898   Цикл — for (TSet<FName>::TIterator It = InPackagesNeedingDependencyCalculation->CreateIterator(); It; ++It)
5900     Объявляет — bool bHadActivity;
5901     Вызывает LoadCalculatedDependencies(*It, InheritanceContext, bHadActivity)
5902     Вызывает It.RemoveCurrent()
5903     Если (CheckForTimeUp(bHadActivity))
5905       Завершает вызов без значения
5908   Вызывает check(InPackagesNeedingDependencyCalculation->IsEmpty())
```

<a id="sym-1175427"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies::__anon4346b7b43002

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5867 · function

```
UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies::__anon4346b7b43002(bool bHadActivity)
```

Лямбда AST · строки 5867–5874

```
5866 Захват лямбды — [&InOutInterruptionContext]
5869 Если (!bHadActivity)
5871   Возвращает false
5873 Возвращает InOutInterruptionContext.ShouldExitEarly()
```

<a id="sym-1175428"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5912 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies(FName PackageName,Impl::FClassInheritanceContext & InheritanceContext,bool & bOutHadActivity)
```

AST · строки 5912–5973

```
5915 Записывает в bOutHadActivity значение false
5917 Объявляет — auto GetCompiledFilter = [this, &InheritanceContext](const FARFilter& InFilter) -> FARCompiledFilter { FARCompiledFilter CompiledFilter; CompileFilter(InheritanceContext, InFilter, CompiledFilter); return CompiledFilter; };
5924 Объявляет — FReadScopeLock GathererClassScopeLock(RegisteredDependencyGathererClassesLock);
5926 Объявляет — TArray<UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer*, TInlineAllocator<2>> Gatherers;
5927 Объявляет — TArray<FString> DirectoryReferences;
5928 Вызывает State.EnumerateAssetsByPackageName(PackageName, [this, &Gatherers, &GetCompiledFilter, &bOutHadActivity, PackageName, &DirectoryReferences](const FAssetData* AssetData) { Gatherers.Reset(); // Check the class name instead of trying to load the actual class as that is slow // This code could be moved somewhere where it doesn't need to re-query the asset data, but it needs to happen after both dependencies and data are handled RegisteredDependencyGathererClasses.MultiFind(AssetData->AssetClassPath, Gatherers); TArray<IAssetDependencyGatherer::FGathereredDependency> GatheredDependencies; TArray<FString> GathererDirectoryReferences; IAssetDependencyGatherer::FGatherDependenciesContext Context { *AssetData, State, GetCachedPathTree(), GetCompiledFilter, GatheredDependencies, GathererDirectoryReferences}; for (UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer* Gatherer : Gatherers) { bOutHadActivity = true; GatheredDependencies.Reset(); GathererDirectoryReferences.Reset(); Gatherer->GatherDependencies(Context); if (GatheredDependencies.Num()) { FDependsNode* SourceNode = State.CreateOrFindDependsNode(FAssetIdentifier(PackageName)); bool bWasSourceDependencyListSorted = SourceNode->IsDependencyListSorted(EDependencyCategory::Package); SourceNode->SetIsDependencyListSorted(EDependencyCategory::Package, false); for (const IAssetDependencyGatherer::FGathereredDependency& GatheredDepencency : GatheredDependencies) { FDependsNode* TargetNode = State.CreateOrFindDependsNode(FAssetIdentifier(GatheredDepencency.PackageName)); EDependencyProperty DependencyProperties = GatheredDepencency.Property; SourceNode->AddDependency(TargetNode, EDependencyCategory::Package, DependencyProperties); TargetNode->AddReferencer(SourceNode); } SourceNode->SetIsDependencyListSorted(EDependencyCategory::Package, bWasSourceDependencyListSorted); } DirectoryReferences.Append(MoveTemp(GathererDirectoryReferences)); } return true; // Keep iterating the assets in the package })
5972 Вызывает SetDirectoriesWatchedByPackage(PackageName, MoveTemp(DirectoryReferences))
```

<a id="sym-1175429"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies::__anon4346b7b43102

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5918 · function

```
FARCompiledFilter UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies::__anon4346b7b43102(const FARFilter& InFilter)
```

Лямбда AST · строки 5918–5922

```
5917 Захват лямбды — [this, &InheritanceContext]
5919 Объявляет — FARCompiledFilter CompiledFilter;
5920 Вызывает CompileFilter(InheritanceContext, InFilter, CompiledFilter)
5921 Возвращает CompiledFilter
```

<a id="sym-1175430"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies::__anon4346b7b43202

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5930 · function

```
UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies::__anon4346b7b43202(const FAssetData* AssetData)
```

Лямбда AST · строки 5930–5971

```
5929 Захват лямбды — [this, &Gatherers, &GetCompiledFilter, &bOutHadActivity, PackageName, &DirectoryReferences]
5931 Вызывает Gatherers.Reset()
5935 Вызывает RegisteredDependencyGathererClasses.MultiFind(AssetData->AssetClassPath, Gatherers)
5937 Объявляет — TArray<IAssetDependencyGatherer::FGathereredDependency> GatheredDependencies;
5938 Объявляет — TArray<FString> GathererDirectoryReferences;
5940 Объявляет — IAssetDependencyGatherer::FGatherDependenciesContext Context { *AssetData, State, GetCachedPathTree(), GetCompiledFilter, GatheredDependencies, GathererDirectoryReferences};
5942 Перебор — for (UE::AssetDependencyGatherer::Private::FRegisteredAssetDependencyGatherer* Gatherer : Gatherers)
5944   Записывает в bOutHadActivity значение true
5945   Вызывает GatheredDependencies.Reset()
5946   Вызывает GathererDirectoryReferences.Reset()
5948   Вызывает Gatherer->GatherDependencies(Context)
5950   Если (GatheredDependencies.Num())
5952     Объявляет — FDependsNode* SourceNode = State.CreateOrFindDependsNode(FAssetIdentifier(PackageName));
5953     Объявляет — bool bWasSourceDependencyListSorted = SourceNode->IsDependencyListSorted(EDependencyCategory::Package);
5954     Вызывает SourceNode->SetIsDependencyListSorted(EDependencyCategory::Package, false)
5956     Перебор — for (const IAssetDependencyGatherer::FGathereredDependency& GatheredDepencency : GatheredDependencies)
5958       Объявляет — FDependsNode* TargetNode = State.CreateOrFindDependsNode(FAssetIdentifier(GatheredDepencency.PackageName));
5959       Объявляет — EDependencyProperty DependencyProperties = GatheredDepencency.Property;
5960       Вызывает SourceNode->AddDependency(TargetNode, EDependencyCategory::Package, DependencyProperties)
5961       Вызывает TargetNode->AddReferencer(SourceNode)
5964     Вызывает SourceNode->SetIsDependencyListSorted(EDependencyCategory::Package, bWasSourceDependencyListSorted)
5967   Вызывает DirectoryReferences.Append(MoveTemp(GathererDirectoryReferences))
5970 Возвращает true
```

<a id="sym-1175431"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetDirectoriesWatchedByPackage

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 5975 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::SetDirectoriesWatchedByPackage(FName PackageName,TConstArrayView<FString> Directories)
```

AST · строки 5975–6028

```
5977 Объявляет — TArray<FString> DirectoryLocalPaths;
5978 Вызывает DirectoryLocalPaths.Reserve(Directories.Num())
5979 Перебор — for (const FString& DirectoryLocalPathOrLongPackageName : Directories)
5981   Объявляет — FString DirectoryLocalPath;
5982   Если (!FPackageName::TryConvertLongPackageNameToFilename(DirectoryLocalPathOrLongPackageName, DirectoryLocalPath))
5984     Вызывает UE_LOGF(LogAssetRegistry, Warning, "AddDirectoryReferencer called with LongPackageName %ls that cannot be mapped to a local path. Ignoring it.", *DirectoryLocalPathOrLongPackageName)
5988   Записывает в DirectoryLocalPath значение UE::AssetRegistry::CreateStandardFilename(DirectoryLocalPath)
5989   Вызывает DirectoryLocalPaths.Add(MoveTemp(DirectoryLocalPath))
5992 Объявляет — uint32 PackageNameHash = GetTypeHash(PackageName);
5993 Объявляет — TArray<FString>* WatchedDirectories = DirectoriesWatchedByPackage.FindByHash(PackageNameHash, PackageName);
5996 Если (WatchedDirectories)
5998   Перебор — for (const FString& WatchedDirectory : *WatchedDirectories)
6000     Объявляет — TSet<FName>* DirectoryWatchers = PackagesWatchingDirectory.Find(WatchedDirectory);
6001     Если (DirectoryWatchers)
6003       Вызывает DirectoryWatchers->RemoveByHash(PackageNameHash, PackageName)
6008 Если (Directories.IsEmpty())
6010   Если (WatchedDirectories)
6012     Вызывает DirectoriesWatchedByPackage.RemoveByHash(PackageNameHash, PackageName)
6014   Завершает вызов без значения
6017 Если (!WatchedDirectories)
6019   Записывает в WatchedDirectories значение &DirectoriesWatchedByPackage.FindOrAddByHash(PackageNameHash, PackageName)
6021 Записывает в *WatchedDirectories значение MoveTemp(DirectoryLocalPaths)
6023 Перебор — for (const FString& WatchedDirectory : *WatchedDirectories)
6025   Объявляет — TSet<FName>& DirectoryWatchers = PackagesWatchingDirectory.FindOrAdd(WatchedDirectory);
6026   Вызывает DirectoryWatchers.AddByHash(PackageNameHash, PackageName)
```

<a id="sym-1175432"></a>

## UAssetRegistryImpl::Serialize

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6035 · function

```
void UAssetRegistryImpl::Serialize(FArchive & Ar)
```

AST · строки 6035–6049

```
6037 Если (Ar.IsObjectReferenceCollector())
6040   Завершает вызов без значения
6042 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
6044 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
6045 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
6046 Вызывает GuardedData.Serialize(Ar, EventContext)
6048 Вызывает Broadcast(EventContext)
```

<a id="sym-1175433"></a>

## UE::AssetRegistry::FAssetRegistryImpl::Serialize

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6054 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::Serialize(FArchive & Ar,Impl::FEventContext & EventContext)
```

AST · строки 6054–6067

```
6056 Вызывает check(!Ar.IsObjectReferenceCollector())
6057 Если (Ar.IsLoading())
6059   Вызывает State.Load(Ar)
6060   Вызывает CachePathsFromState(EventContext, State)
6061   Вызывает UpdatePersistentMountPoints()
6063 Иначе
6063   Если (Ar.IsSaving())
6065     Вызывает State.Save(Ar, SerializationOptions)
```

<a id="sym-1175434"></a>

## UAssetRegistryImpl::AppendState

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6072 · function

```
void UAssetRegistryImpl::AppendState(const FAssetRegistryState & InState,UE::AssetRegistry::EAppendMode AppendMode)
```

AST · строки 6072–6082

```
6074 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UAssetRegistryImpl::AppendState")
6075 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
6077 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
6078 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
6079 Вызывает GuardedData.AppendState(EventContext, InState, AppendMode, /*bEmitAssetEvents*/true)
6081 Вызывает Broadcast(EventContext)
```

<a id="sym-1175435"></a>

## UAssetRegistryImpl::ActiveMountsIsEnabled

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6084 · function

```
bool UAssetRegistryImpl::ActiveMountsIsEnabled()
```

Возвращает результат ActiveMountsLoader.IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6084–6087

```
6086 Возвращает ActiveMountsLoader.IsEnabled()
```

<a id="sym-1175436"></a>

## UAssetRegistryImpl::ActiveMountsInitialize

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6089 · function

```
void UAssetRegistryImpl::ActiveMountsInitialize()
```

AST · строки 6089–6100

```
6091 Объявляет — using namespace UE::AssetRegistry;
6093 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
6095 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
6096 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
6097 Вызывает ActiveMountsLoader.OnActiveMountsInitialize(*this, ActiveMountEvents, InterfaceScopeLock)
6099 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175437"></a>

## UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6102 · function

```
bool UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathSynchronous(FStringView StateFilePath)
```

AST · строки 6102–6118

```
6104 Если (StateFilePath.IsEmpty())
6106   Вызывает ensureMsgf(false, TEXT("AppendStateForActiveMounts called with an invalid empty StateFilePath."))
6107   Возвращает false
6110 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
6111 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
6112 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
6113 Объявляет — bool bResult = ActiveMountsLoader.TryRegisterAssetProviderAndAppendStateOutsideARLock(*this, EventContext, ActiveMountEvents, StateFilePath);
6115 Вызывает Broadcast(EventContext)
6116 Вызывает ActiveMountEvents.Broadcast()
6117 Возвращает bResult
```

<a id="sym-1175438"></a>

## UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6120 · function

```
void UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathAsync(FStringView StateFilePath,TFunction<void (bool bSucceeded)> OnComplete,UE::Tasks::ETaskPriority TaskPriority)
```

AST · строки 6120–6147

```
6123 Если (StateFilePath.IsEmpty())
6125   Вызывает ensureMsgf(false, TEXT("AppendStateForActiveMounts called with an invalid empty StateFilePath."))
6126   Если (OnComplete)
6128     Вызывает OnComplete(false)
6130   Завершает вызов без значения
6133 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [StateFilePath = FString(StateFilePath), OnComplete = MoveTemp(OnComplete)] { bool bSuccess = false; IAssetRegistry* GlobalAR = IAssetRegistry::Get(); if (GlobalAR) { bSuccess = GlobalAR->ActiveMountsRegisterAndLoadFilePathSynchronous(StateFilePath); } if (OnComplete) { OnComplete(bSuccess); } }, TaskPriority)
```

<a id="sym-1175439"></a>

## UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathAsync::__anon4346b7b43302

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6135 · function

```
UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathAsync::__anon4346b7b43302
```

Лямбда AST · строки 6135–6146

```
6134 Захват лямбды — [StateFilePath = FString(StateFilePath), OnComplete = MoveTemp(OnComplete)]
6136 Объявляет — bool bSuccess = false;
6137 Объявляет — IAssetRegistry* GlobalAR = IAssetRegistry::Get();
6138 Если (GlobalAR)
6140   Записывает в bSuccess значение GlobalAR->ActiveMountsRegisterAndLoadFilePathSynchronous(StateFilePath)
6142 Если (OnComplete)
6144   Вызывает OnComplete(bSuccess)
```

<a id="sym-1175440"></a>

## UAssetRegistryImpl::ActiveMountsLoadAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6149 · function

```
void UAssetRegistryImpl::ActiveMountsLoadAsync(TConstArrayView<FStringView> MountPointLongPackageNames,TFunction<void (bool bCanceled)> OnComplete)
```

AST · строки 6149–6170

```
6152 Объявляет — using namespace UE::AssetRegistry;
6154 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
6155 Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> MountPoints;
6156 Вызывает MountPoints.Reserve(MountPointLongPackageNames.Num())
6157 Перебор — for (FStringView MountPointName : MountPointLongPackageNames)
6159   Объявляет — TRefCountPtr<UE::PackageName::IMountPoint> MountPoint = FPackageName::FindMountPointByRootPackageName(MountPointName);
6161   Если (MountPoint)
6163     Вызывает MountPoints.Add(MoveTemp(MountPoint))
6167 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
6168 Вызывает ActiveMountsLoader.LoadAsync(*this, ActiveMountEvents, MountPoints, MoveTemp(OnComplete))
6169 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175441"></a>

## UAssetRegistryImpl::ActiveMountsReloadAllAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6172 · function

```
void UAssetRegistryImpl::ActiveMountsReloadAllAsync(TFunction<void (bool bCanceled)> OnComplete)
```

AST · строки 6172–6177

```
6174 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
6175 Вызывает ActiveMountsLoader.ReloadAllAsync(*this, ActiveMountEvents, MoveTemp(OnComplete))
6176 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175442"></a>

## UAssetRegistryImpl::ActiveMountsUnloadAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6179 · function

```
void UAssetRegistryImpl::ActiveMountsUnloadAsync(TConstArrayView<FStringView> MountPointLongPackageNames,TFunction<void (bool bCanceled)> OnComplete)
```

AST · строки 6179–6200

```
6182 Объявляет — using namespace UE::AssetRegistry;
6184 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
6185 Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> MountPoints;
6186 Вызывает MountPoints.Reserve(MountPointLongPackageNames.Num())
6187 Перебор — for (FStringView MountPointName : MountPointLongPackageNames)
6189   Объявляет — TRefCountPtr<UE::PackageName::IMountPoint> MountPoint = FPackageName::FindMountPointByRootPackageName(MountPointName);
6191   Если (MountPoint)
6193     Вызывает MountPoints.Add(MoveTemp(MountPoint))
6197 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
6198 Вызывает ActiveMountsLoader.UnloadAsync(*this, ActiveMountEvents, MountPoints, MoveTemp(OnComplete))
6199 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175443"></a>

## UAssetRegistryImpl::ActiveMountsUnloadAllUnmountedAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6202 · function

```
void UAssetRegistryImpl::ActiveMountsUnloadAllUnmountedAsync(TFunction<void (bool bCanceled)> OnComplete)
```

AST · строки 6202–6207

```
6204 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
6205 Вызывает ActiveMountsLoader.UnloadAllUnmountedAsync(*this, ActiveMountEvents, MoveTemp(OnComplete))
6206 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175444"></a>

## UAssetRegistryImpl::ActiveMountsIsLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6209 · function

```
bool UAssetRegistryImpl::ActiveMountsIsLoaded(FStringView MountPointLongPackageName)
```

AST · строки 6209–6225

```
6211 Объявляет — using namespace UE::AssetRegistry;
6213 Объявляет — TRefCountPtr<UE::PackageName::IMountPoint> MountPoint = FPackageName::FindMountPointByRootPackageName(MountPointLongPackageName);
6215 Если (!MountPoint)
6217   Возвращает false
6220 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
6221 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
6222 Объявляет — bool bResult = ActiveMountsLoader.IsLoaded(*this, ActiveMountEvents, MountPoint);
6223 Вызывает ActiveMountEvents.Broadcast()
6224 Возвращает bResult
```

<a id="sym-1175445"></a>

## UAssetRegistryImpl::ActiveMountsIsInProgress

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6227 · function

```
bool UAssetRegistryImpl::ActiveMountsIsInProgress()
```

Возвращает результат ActiveMountsLoader.IsInProgress с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6227–6230

```
6229 Возвращает ActiveMountsLoader.IsInProgress(*this)
```

<a id="sym-1175446"></a>

## UAssetRegistryImpl::ActiveMountsReportWhenIdle

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6232 · function

```
void UAssetRegistryImpl::ActiveMountsReportWhenIdle(TFunction<void ()> OnIdle)
```

AST · строки 6232–6237

```
6234 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
6235 Вызывает ActiveMountsLoader.ReportWhenIdle(*this, ActiveMountEvents, MoveTemp(OnIdle))
6236 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175447"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AppendState

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6242 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::AppendState(Impl::FEventContext & EventContext,const FAssetRegistryState & InState,FAssetRegistryState::EInitializationMode Mode,bool bEmitAssetEvents)
```

AST · строки 6242–6276

```
6245 Объявляет — FAssetRegistryAppendResult LocalAppendResult;
6246 Объявляет — FAssetRegistryAppendResult* AppendResultPtr = bEmitAssetEvents ? &LocalAppendResult : nullptr;
6248 Ветка препроцессора — #if WITH_EDITOR
6249   Объявляет — const FAssetRegistrySerializationOptions& Options = DevelopmentSerializationOptions;
6251   Ветка препроцессора — #else
6252     Объявляет — FAssetRegistrySerializationOptions& Options = SerializationOptions;
6253     Объявляет — const bool bSuppressWarnings = !UE::AssetRegistry::Utils::HasEngineModuleLoaded();
6254     Вызывает Utils::UpdateSerializationOptions(Options, CachedParsedFilterRules, bSuppressWarnings)
6256 Вызывает State.InitializeFromExisting( InState, Options, Mode, AppendResultPtr)
6262 Вызывает CachePathsFromState(EventContext, InState, &Options)
6263 Вызывает CachedPathTree.Shrink()
6265 Если (AppendResultPtr)
6267   Перебор — for (const FAssetData* AssetData : AppendResultPtr->AddedAssets)
6269     Вызывает EventContext.AssetEvents.Emplace(*AssetData, UE::AssetRegistry::Impl::FEventContext::EEvent::Added)
6271   Перебор — for (const FAssetData* AssetData : AppendResultPtr->UpdatedAssets)
6273     Вызывает EventContext.AssetEvents.Emplace(*AssetData, UE::AssetRegistry::Impl::FEventContext::EEvent::Updated)
```

<a id="sym-1175448"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConsumeState

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6278 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ConsumeState(Impl::FEventContext & EventContext,FAssetRegistryState && InState,bool bEmitAssetEvents)
```

AST · строки 6278–6319

```
6281 Объявляет — FAssetRegistryAppendResult LocalAppendResult;
6282 Объявляет — FAssetRegistryAppendResult* AppendResultPtr = bEmitAssetEvents ? &LocalAppendResult : nullptr;
6284 Ветка препроцессора — #if WITH_EDITOR
6285   Объявляет — const FAssetRegistrySerializationOptions& InOptions = DevelopmentSerializationOptions;
6287   Ветка препроцессора — #else
6288     Объявляет — FAssetRegistrySerializationOptions& InOptions = SerializationOptions;
6289     Объявляет — const bool bSuppressWarnings = !UE::AssetRegistry::Utils::HasEngineModuleLoaded();
6290     Вызывает Utils::UpdateSerializationOptions(InOptions, CachedParsedFilterRules, bSuppressWarnings)
6295 Объявляет — FAssetRegistrySerializationOptions ConsumeOptions = InOptions;
6296 Записывает в ConsumeOptions.bFilterAssetDataWithNoTags значение false
6297 Вызывает ConsumeOptions.CookFilterlistTagsByClass.Empty()
6299 Вызывает CachePathsFromState(EventContext, InState, &ConsumeOptions)
6301 Вызывает State.ConsumeExisting( MoveTemp(InState), ConsumeOptions, AppendResultPtr)
6306 Вызывает CachedPathTree.Shrink()
6308 Если (AppendResultPtr)
6310   Перебор — for (const FAssetData* AssetData : AppendResultPtr->AddedAssets)
6312     Вызывает EventContext.AssetEvents.Emplace(*AssetData, UE::AssetRegistry::Impl::FEventContext::EEvent::Added)
6314   Перебор — for (const FAssetData* AssetData : AppendResultPtr->UpdatedAssets)
6316     Вызывает EventContext.AssetEvents.Emplace(*AssetData, UE::AssetRegistry::Impl::FEventContext::EEvent::Updated)
```

<a id="sym-1175449"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CachePathsFromState

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6321 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::CachePathsFromState(Impl::FEventContext & EventContext,const FAssetRegistryState & InState,const FAssetRegistrySerializationOptions * InOptions)
```

AST · строки 6321–6366

```
6324 Вызывает SCOPED_BOOT_TIMING("FAssetRegistryImpl::CachePathsFromState")
6327 Вызывает CollectCodeGeneratorClasses()
6329 Если (!InOptions)
6331   Ветка препроцессора — #if WITH_EDITOR
6332     Записывает в InOptions значение &DevelopmentSerializationOptions
6333     Ветка препроцессора — #else
6334       Записывает в InOptions значение &SerializationOptions
6337 Объявляет — const FAssetRegistrySerializationOptions& Options = *InOptions;
6340 Вызывает InState.EnumerateAllAssets([this, &Options, &EventContext](const FAssetData& AssetData) { if (Options.bFilterAssetDataWithNoTags && AssetData.TagsAndValues.Num() == 0 && !FPackageName::IsLocalizedPackage(WriteToString<256>(AssetData.PackageName))) { // based on current serialization settings this should be skipped. return; } AddAssetPath(EventContext, AssetData.PackagePath); // Populate the class map if adding blueprint if (ClassGeneratorNames.Contains(AssetData.AssetClassPath)) { FAssetRegistryExportPath GeneratedClass = AssetData.GetTagValueRef<FAssetRegistryExportPath>(FBlueprintTags::GeneratedClassPath); FAssetRegistryExportPath ParentClass = AssetData.GetTagValueRef<FAssetRegistryExportPath>(FBlueprintTags::ParentClassPath); if (GeneratedClass && ParentClass) { AddCachedBPClassParent(GeneratedClass.ToTopLevelAssetPath(), ParentClass.ToTopLevelAssetPath()); // Invalidate caching because CachedBPInheritanceMap got modified TempCachedInheritanceBuffer.bDirty = true; } } })
```

<a id="sym-1175450"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CachePathsFromState::__anon4346b7b43402

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6341 · function

```
UE::AssetRegistry::FAssetRegistryImpl::CachePathsFromState::__anon4346b7b43402(const FAssetData& AssetData)
```

Лямбда AST · строки 6341–6365

```
6340 Захват лямбды — [this, &Options, &EventContext]
6342 Если (Options.bFilterAssetDataWithNoTags && AssetData.TagsAndValues.Num() == 0 && !FPackageName::IsLocalizedPackage(WriteToString<256>(AssetData.PackageName)))
6346   Завершает вызов без значения
6349 Вызывает AddAssetPath(EventContext, AssetData.PackagePath)
6352 Если (ClassGeneratorNames.Contains(AssetData.AssetClassPath))
6354   Объявляет — FAssetRegistryExportPath GeneratedClass = AssetData.GetTagValueRef<FAssetRegistryExportPath>(FBlueprintTags::GeneratedClassPath);
6355   Объявляет — FAssetRegistryExportPath ParentClass = AssetData.GetTagValueRef<FAssetRegistryExportPath>(FBlueprintTags::ParentClassPath);
6357   Если (GeneratedClass && ParentClass)
6359     Вызывает AddCachedBPClassParent(GeneratedClass.ToTopLevelAssetPath(), ParentClass.ToTopLevelAssetPath())
6362     Записывает в TempCachedInheritanceBuffer.bDirty значение true
```

<a id="sym-1175451"></a>

## UAssetRegistryImpl::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6370 · function

```
SIZE_T UAssetRegistryImpl::GetAllocatedSize(bool bLogDetailed) const
```

AST с фрагментами · строки 6370–6391

```
6372 Объявляет — SIZE_T StateSize = 0;
6373 Объявляет — SIZE_T StaticSize = 0;
6374 Объявляет — SIZE_T SearchSize = 0;
6376 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
6377 Вызывает GuardedData.GetAllocatedSize(bLogDetailed, StateSize, StaticSize, SearchSize)
6378 Обновляет StaticSize операцией += с sizeof(UAssetRegistryImpl)
6379 Ветка препроцессора — #if WITH_EDITOR
6380   Обновляет StaticSize операцией += с OnDirectoryChangedDelegateHandles.GetAllocatedSize()
6384 Если (bLogDetailed)
6386   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry Static Size: %" SIZE_T_FMT "k"), StaticSize / 1024)
6387   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry Search Size: %" SIZE_T_FMT "k"), SearchSize / 1024)
6390 Возвращает StateSize + StaticSize + SearchSize
```

<a id="sym-1175452"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6396 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::GetAllocatedSize(bool bLogDetailed,SIZE_T & StateSize,SIZE_T & StaticSize,SIZE_T & SearchSize) const
```

AST с фрагментами · строки 6396–6440

```
6398 Записывает в StateSize значение State.GetAllocatedSize(bLogDetailed)
6400 Если (bLogDetailed)
6402   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry CachedEmptyPackages Size: %" SIZE_T_FMT "k"), CachedEmptyPackages.GetAllocatedSize() / 1024)
6403   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry CachedBPInheritanceMap Size: %" SIZE_T_FMT "k"), CachedBPInheritanceMap.GetAllocatedSize() / 1024)
6404   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry ClassGeneratorNames Size: %" SIZE_T_FMT "k"), ClassGeneratorNames.GetAllocatedSize() / 1024)
6405   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry BackgroundResults Size: %" SIZE_T_FMT "k"), BackgroundResults.GetAllocatedSize() / 1024)
6406   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry CachedPathTree Size: %" SIZE_T_FMT "k"), CachedPathTree.GetAllocatedSize() / 1024)
6407   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry CachedParsedFilterRules Size: %" SIZE_T_FMT "k"), CachedParsedFilterRules.GetAllocatedSize() / 1024)
6409 Записывает в StaticSize значение CachedEmptyPackages.GetAllocatedSize() + CachedBPInheritanceMap.GetAllocatedSize() + ClassGeneratorNames.GetAllocatedSize()
6410 Записывает в SearchSize значение BackgroundResults.GetAllocatedSize() + CachedPathTree.GetAllocatedSize() + CachedParsedFilterRules.GetAllocatedSize()
6412 Если (bIsTempCachingEnabled && !bIsTempCachingAlwaysEnabled)
6414   Объявляет — SIZE_T TempCacheMem = TempCachedInheritanceBuffer.GetAllocatedSize();
6415   Обновляет StaticSize операцией += с TempCacheMem
6416   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Asset Registry Temp caching enabled, wasting memory: %lldk", TempCacheMem / 1024)
6419 Если (GlobalGatherer.IsValid())
6421   Обновляет SearchSize операцией += с sizeof(*GlobalGatherer)
6422   Обновляет SearchSize операцией += с GlobalGatherer->GetAllocatedSize()
6424   Если (bLogDetailed)
6426     Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetRegistry GlobalGatherer Size: %" SIZE_T_FMT "k"), GlobalGatherer->GetAllocatedSize() / 1024)
6430 Обновляет StaticSize операцией += с SerializationOptions.CookFilterlistTagsByClass.GetAllocatedSize()
6431 Перебор — for (const TPair<FTopLevelAssetPath, TSet<FName>>& Pair : SerializationOptions.CookFilterlistTagsByClass)
6433   Обновляет StaticSize операцией += с Pair.Value.GetAllocatedSize()
6435 Обновляет StaticSize операцией += с SerializationOptions.AssetBundlesDenyList.GetAllocatedSize()
6436 Перебор — for (const FString& Filter : SerializationOptions.AssetBundlesDenyList)
6438   Обновляет StaticSize операцией += с Filter.GetAllocatedSize()
```

<a id="sym-1175453"></a>

## UAssetRegistryImpl::LoadPackageRegistryData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6444 · function

```
void UAssetRegistryImpl::LoadPackageRegistryData(FArchive & Ar,FLoadPackageRegistryData & InOutData) const
```

AST · строки 6444–6451

```
6446 Объявляет — FPackageReader Reader;
6447 Если (Reader.OpenPackageFile(&Ar))
6449   Вызывает UE::AssetRegistry::Utils::ReadAssetFile(Reader, InOutData)
```

<a id="sym-1175454"></a>

## UAssetRegistryImpl::LoadPackageRegistryData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6453 · function

```
void UAssetRegistryImpl::LoadPackageRegistryData(const FString & PackageFilename,FLoadPackageRegistryData & InOutData) const
```

AST · строки 6453–6460

```
6455 Объявляет — FPackageReader Reader;
6456 Если (Reader.OpenPackageFile(PackageFilename))
6458   Вызывает UE::AssetRegistry::Utils::ReadAssetFile(Reader, InOutData)
```

<a id="sym-1175455"></a>

## UE::AssetRegistry::Utils::ReadAssetFile

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6465 · function

```
bool UE::AssetRegistry::Utils::ReadAssetFile(FPackageReader & PackageReader,IAssetRegistry::FLoadPackageRegistryData & InOutData)
```

AST · строки 6465–6505

```
6467 Объявляет — TArray<FAssetData*> AssetDataList;
6468 Объявляет — TArray<FString> CookedPackageNamesWithoutAssetDataGathered;
6470 Объявляет — const bool bGetDependencies = (InOutData.bGetDependencies);
6471 Объявляет — FPackageDependencyData DependencyData;
6473 Объявляет — bool bReadOk = FAssetDataGatherer::ReadAssetFile(PackageReader, AssetDataList, DependencyData, CookedPackageNamesWithoutAssetDataGathered, InOutData.bGetDependencies ? FPackageReader::EReadOptions::Dependencies : FPackageReader::EReadOptions::None);
6477 Если (bReadOk)
6480   Вызывает InOutData.Data.Reset(AssetDataList.Num())
6481   Перебор — for (FAssetData* AssetData : AssetDataList)
6483     Вызывает InOutData.Data.Emplace(*AssetData)
6486   Вызывает AssetDataList.Reset()
6488   Если (InOutData.bGetDependencies)
6490     Вызывает InOutData.DataDependencies.Reset(DependencyData.PackageDependencies.Num())
6491     Перебор — for (FPackageDependencyData::FPackageDependency& Dependency : DependencyData.PackageDependencies)
6493       Вызывает InOutData.DataDependencies.Emplace(Dependency.PackageName)
6499 Перебор — for (FAssetData* AssetData : AssetDataList)
6501   Операция — delete AssetData
6504 Возвращает bReadOk
```

<a id="sym-1175456"></a>

## UAssetRegistryImpl::InitializeTemporaryAssetRegistryState

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6509 · function

```
void UAssetRegistryImpl::InitializeTemporaryAssetRegistryState(FAssetRegistryState & OutState,const FAssetRegistrySerializationOptions & Options,bool bRefreshExisting,const TSet<FName> & RequiredPackages,const TSet<FName> & RemovePackages) const
```

AST · строки 6509–6538

```
6513 Операция — using FAssetDataMap = UE::AssetRegistry::Private::FAssetDataMap;
6515 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
6516 Объявляет — const FAssetRegistryState& State = GuardedData.GetState();
6517 Если (!RequiredPackages.IsEmpty() || !RemovePackages.IsEmpty())
6519   Если (bRefreshExisting)
6522     Вызывает OutState.InitializeFromExisting(State.CachedAssets, State.CachedDependsNodes, State.CachedPackageData, Options, FAssetRegistryState::EInitializationMode::OnlyUpdateExisting)
6524     Вызывает OutState.PruneAssetData(RequiredPackages, RemovePackages, Options)
6526   Иначе
6528     Объявляет — TSet<int32> UnusedChunksToKeep;
6529     Вызывает OutState.InitializeFromExistingAndPrune(State, RequiredPackages, RemovePackages, UnusedChunksToKeep, Options)
6530     Вызывает OutState.Shrink()
6533 Иначе
6535   Вызывает OutState.InitializeFromExisting(State.CachedAssets, State.CachedDependsNodes, State.CachedPackageData, Options, bRefreshExisting ? FAssetRegistryState::EInitializationMode::OnlyUpdateExisting : FAssetRegistryState::EInitializationMode::Rebuild)
```

<a id="sym-1175457"></a>

## UAssetRegistryImpl::CopyManageDependenciesToState

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6540 · function

```
void UAssetRegistryImpl::CopyManageDependenciesToState(FAssetRegistryState & InOutState) const
```

AST · строки 6540–6572

```
6542 Объявляет — using namespace UE::AssetRegistry;
6544 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
6545 Объявляет — const FAssetRegistryState& State = GuardedData.GetState();
6546 Объявляет — TArray<FAssetDependency> Dependencies;
6547 Перебор — for (const TPair<FAssetIdentifier, FDependsNode*>& Pair : State.CachedDependsNodes)
6549   Объявляет — FDependsNode* ManagerNode = Pair.Value;
6550   Вызывает Dependencies.Reset()
6551   Вызывает ManagerNode->GetDependencies(Dependencies, EDependencyCategory::Manage)
6555   Вызывает Dependencies.RemoveAllSwap([&InOutState](const FAssetDependency& AssetDependency) { if (AssetDependency.AssetId.GetPrimaryAssetId().IsValid()) { return false; } if (InOutState.CachedPackageData.Contains(AssetDependency.AssetId.PackageName)) { return false; } return true; })
6567   Если (!Dependencies.IsEmpty())
6569     Вызывает InOutState.AddDependencies(Pair.Key, Dependencies)
```

<a id="sym-1175458"></a>

## UAssetRegistryImpl::CopyManageDependenciesToState::__anon4346b7b43502

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6556 · function

```
UAssetRegistryImpl::CopyManageDependenciesToState::__anon4346b7b43502(const FAssetDependency& AssetDependency)
```

Лямбда AST · строки 6556–6566

```
6555 Захват лямбды — [&InOutState]
6557 Если (AssetDependency.AssetId.GetPrimaryAssetId().IsValid())
6559   Возвращает false
6561 Если (InOutState.CachedPackageData.Contains(AssetDependency.AssetId.PackageName))
6563   Возвращает false
6565 Возвращает true
```

<a id="sym-1175459"></a>

## UAssetRegistryImpl::DumpState

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6575 · function

```
void UAssetRegistryImpl::DumpState(const TArray<FString> & Arguments,TArray<FString> & OutPages,int32 LinesPerPage) const
```

AST · строки 6575–6579

```
6577 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
6578 Вызывает GuardedData.GetState().Dump(Arguments, OutPages, LinesPerPage)
```

<a id="sym-1175460"></a>

## UAssetRegistryImpl::GetCachedEmptyPackagesCopy

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6582 · function

```
TSet<FName> UAssetRegistryImpl::GetCachedEmptyPackagesCopy() const
```

AST · строки 6582–6586

```
6584 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
6585 Возвращает GuardedData.GetCachedEmptyPackages()
```

<a id="sym-1175461"></a>

## UAssetRegistryImpl::ContainsTag

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6588 · function

```
bool UAssetRegistryImpl::ContainsTag(FName TagName) const
```

AST · строки 6588–6592

```
6590 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
6591 Возвращает GuardedData.GetState().ContainsTag(TagName)
```

<a id="sym-1175462"></a>

## UE::AssetRegistry::Impl::FScanPathContext::FScanPathContext

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6600 · function

```
UE::AssetRegistry::Impl::FScanPathContext::FScanPathContext(FEventContext & InEventContext,FClassInheritanceContext & InInheritanceContext,const TArray<FString> & InDirs,const TArray<FString> & InFiles,UE::AssetRegistry::EScanFlags InScanFlags,TArray<FSoftObjectPath> * FoundAssets)
```

AST с фрагментами · строки 6600–6714

```
6603 Инициализирует — : EventContext(InEventContext) , InheritanceContext(InInheritanceContext) , OutFoundAssets(FoundAssets) , bForceRescan(!!(InScanFlags & UE::AssetRegistry::EScanFlags::ForceRescan)) , bIgnoreDenyListScanFilters(!!(InScanFlags & UE::AssetRegistry::EScanFlags::IgnoreDenyListScanFilters)) , bIgnoreInvalidPathWarning(!!(InScanFlags & UE::AssetRegistry::EScanFlags::IgnoreInvalidPathWarning))
6610 Если (OutFoundAssets)
6612   Вызывает OutFoundAssets->Empty()
6615 Объявляет — bool bLogCallstack = false;
6616 Операция — ON_SCOPE_EXIT { if (bLogCallstack) { FDebug::DumpStackTraceToLog(ELogVerbosity::Warning); } }
6623 Если (bIgnoreDenyListScanFilters && !bForceRescan)
6628   Вызывает UE_LOGF(LogAssetRegistry, Warning, "ScanPathsSynchronous: bIgnoreDenyListScanFilters==true is only valid when bForceRescan==true. Setting bForceRescan=true.")
6629   Записывает в bForceRescan значение true
6630   Записывает в bLogCallstack значение true
6633 Объявляет — FString LocalPath;
6634 Объявляет — FString PackageName;
6635 Объявляет — FString Extension;
6636 Объявляет — FPackageName::EFlexNameType FlexNameType;
6637 Вызывает LocalFiles.Reserve(InFiles.Num())
6638 Вызывает PackageFiles.Reserve(InFiles.Num())
6639 Перебор — for (const FString& InFile : InFiles)
6641   Если (InFile.IsEmpty())
6643     Переходит к следующей итерации — continue;
6645   Иначе
6645     Если (!FPackageName::TryConvertToMountedPath(InFile, &LocalPath, &PackageName, nullptr, nullptr, &Extension, &FlexNameType))
6647       Если (!bIgnoreInvalidPathWarning)
6649         Вызывает UE_LOGF(LogAssetRegistry, Warning, "ScanPathsSynchronous: %ls is not in a mounted path, will not scan.", *InFile)
6650         Записывает в bLogCallstack значение true
6652       Переходит к следующей итерации — continue;
6654   Если (FPackageName::IsTempPackage(PackageName))
6656     Если (!bIgnoreInvalidPathWarning)
6658       Вызывает UE_LOGF(LogAssetRegistry, Warning, "ScanPathsSynchronous: %ls is in the /Temp path, will not scan.", *InFile)
6659       Записывает в bLogCallstack значение true
6661     Переходит к следующей итерации — continue;
6663   Если (Extension.IsEmpty())
6666     Если (!IFileManager::Get().FileExists(*LocalPath))
6670       Объявляет — FPackagePath PackagePath = FPackagePath::FromLocalPath(LocalPath);
6671       Если (FPackageName::InternalDoesPackageExistEx(PackagePath, FPackageName::EPackageLocationFilter::Any, false /* bMatchCaseOnDisk */, &PackagePath) == FPackageName::EPackageLocationFilter::None)
6677         Переходит к следующей итерации — continue;
6679       Записывает в Extension значение PackagePath.GetExtensionString(EPackageSegment::Header)
6682   Вызывает LocalFiles.Add(LocalPath + Extension)
6683   Вызывает PackageFiles.Add(PackageName)
6685 Вызывает LocalDirs.Reserve(InDirs.Num())
6686 Вызывает PackageDirs.Reserve(InDirs.Num())
6687 Перебор — for (const FString& InDir : InDirs)
6689   Если (InDir.IsEmpty())
6691     Переходит к следующей итерации — continue;
6693   Иначе
6693     Если (!FPackageName::TryConvertToMountedPath(InDir, &LocalPath, &PackageName, nullptr, nullptr, &Extension, &FlexNameType))
6695       Если (!bIgnoreInvalidPathWarning)
6697         Вызывает UE_LOGF(LogAssetRegistry, Warning, "ScanPathsSynchronous: %ls is not in a mounted path, will not scan.", *InDir)
6698         Записывает в bLogCallstack значение true
6700       Переходит к следующей итерации — continue;
6702   Если (FPackageName::IsTempPackage(PackageName))
6704     Если (!bIgnoreInvalidPathWarning)
6706       Вызывает UE_LOGF(LogAssetRegistry, Warning, "ScanPathsSynchronous: %ls is in the /Temp path, will not scan.", *InDir)
6707       Записывает в bLogCallstack значение true
6709     Переходит к следующей итерации — continue;
6711   Вызывает LocalDirs.Add(LocalPath + Extension)
6712   Вызывает PackageDirs.Add(PackageName + Extension)
```

<a id="sym-1175463"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6718 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous(FInterfaceWriteScopeLock * ScopeLock,Impl::FScanPathContext & Context)
```

AST с фрагментами · строки 6718–6958

```
6721 Вызывает check(ScopeLock || !bInitializationComplete)
6722 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
6724 Если (!TryConstructGathererIfNeeded())
6726   Завершает вызов без значения
6728 Объявляет — FAssetDataGatherer& Gatherer = *GlobalGatherer;
6730 Вызывает Context.LocalPaths.Reserve(Context.LocalFiles.Num() + Context.LocalDirs.Num())
6731 Вызывает Context.LocalPaths.Append(MoveTemp(Context.LocalDirs))
6732 Вызывает Context.LocalPaths.Append(MoveTemp(Context.LocalFiles))
6733 Если (Context.LocalPaths.IsEmpty())
6735   Завершает вызов без значения
6737 Вызывает Gatherer.AddRequiredMountPoints(Context.LocalPaths)
6739 Объявляет — auto IsInRequestedDir = [&Context](const FAssetData& AssetData) { TStringBuilder<NAME_SIZE> PackageNameStr; AssetData.PackageName.ToString(PackageNameStr); FStringView PackageName(PackageNameStr.ToString(), PackageNameStr.Len()); // First see if the asset is in a requested directory for (const FString& RequestedPackageDir : Context.PackageDirs) { if (FPathViews::IsParentPathOf(RequestedPackageDir, PackageName)) { return true; } } // If not found above, check if the asset was requested specifically return Context.PackageFiles.ContainsByHash(GetTypeHash(PackageName), PackageName); };
6758 Объявляет — TSet<FSoftObjectPath> GatheredAssets;
6759 Объявляет — TSet<FName> GatheredVerseFiles;
6760 Объявляет — FDelegateHandle GatheredResultsHandle;
6761 Если (Context.bForceRescan)
6763   Записывает в GatheredResultsHandle значение Gatherer.GetGatheredResultsEvent().AddLambda( [&GatheredAssets, &GatheredVerseFiles, &IsInRequestedDir, OutFoundAssets = Context.OutFoundAssets](const UE::AssetDataGather::FResults& Results) { auto AddGatheredAssets = [&IsInRequestedDir, OutFoundAssets](TSet<FSoftObjectPath>& InOutGatheredAssets, const TMultiMap<FName, TUniquePtr<FAssetData>>& AssetMap) { for (TMultiMap<FName, TUniquePtr<FAssetData>>::TConstIterator It = AssetMap.CreateConstIterator(); It; ++It) { const FAssetData* AssetData = It.Value().Get(); if (OutFoundAssets) { // The gatherer may have added other assets that were scanned as part of the ongoing background scan, // so remove any assets that were not in the requested paths if (IsInRequestedDir(*AssetData)) { UE_LOGF(LogAssetRegistry, VeryVerbose, "FAssetRegistryImpl::ScanPathsSynchronous: Found Asset: %ls", *AssetData->GetObjectPathString()); OutFoundAssets->Add(AssetData->GetSoftObjectPath()); } } InOutGatheredAssets.Add(AssetData->GetSoftObjectPath()); } }; AddGatheredAssets(GatheredAssets, Results.Assets); AddGatheredAssets(GatheredAssets, Results.AssetsForGameThread); for (FName VerseFile : Results.VerseFiles) { GatheredVerseFiles.Add(VerseFile); } })
6795 Операция — ON_SCOPE_EXIT { if (Context.bForceRescan) { Gatherer.GetGatheredResultsEvent().Remove(GatheredResultsHandle); } }
6805 Если (ScopeLock)
6807   Вызывает ScopeLock->Lock.WriteUnlock()
6809 Вызывает Gatherer.ScanPathsSynchronous(Context.LocalPaths, Context.bForceRescan, Context.bIgnoreDenyListScanFilters)
6810 Если (ScopeLock)
6812   Вызывает ScopeLock->Lock.WriteLock()
6813   Вызывает Context.InheritanceContext.OnLockReentered(*this)
6818 Объявляет — TSet<FSoftObjectPath> ExistingAssets;
6819 Объявляет — TSet<FName> ExistingVerseFiles;
6820 Если (Context.bForceRescan)
6823   Если (!Context.PackageDirs.IsEmpty())
6825     Объявляет — FARFilter Filter;
6826     Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
6827     Записывает в Filter.bRecursivePaths значение true
6828     Перебор — for (const FString& PackageDir : Context.PackageDirs)
6830       Вызывает Filter.PackagePaths.Add(FName(*PackageDir))
6832     Объявляет — FARCompiledFilter CompiledFilter;
6833     Вызывает CompileFilter(Context.InheritanceContext, Filter, CompiledFilter)
6834     Объявляет — TArray<FAssetData> AssetsInPaths;
6835     Вызывает State.EnumerateAssets(CompiledFilter, TSet<FName>() /* PackageNamesToSkip */, [&ExistingAssets](const FAssetData& AssetData) { ExistingAssets.Add(AssetData.ToSoftObjectPath()); return true; }, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets)
6841     Перебор — for (FName PackagePath : CompiledFilter.PackagePaths)
6843       Объявляет — TArray<FName>* VerseFiles = CachedVerseFilesByPath.Find(PackagePath);
6844       Если (VerseFiles)
6846         Вызывает ExistingVerseFiles.Append(*VerseFiles)
6850   Перебор — for (const FString& PackageName : Context.PackageFiles)
6852     Вызывает State.EnumerateAssetsByPackageName(FName(*PackageName), [&ExistingAssets](const FAssetData* AssetData) { ExistingAssets.Add(AssetData->ToSoftObjectPath()); return true; })
6858     Перебор — for (const TCHAR* Extension : FAssetDataGatherer::GetVerseFileExtensions())
6860       Объявляет — FName VerseName(*WriteToString<256>(PackageName, Extension), FNAME_Find);
6861       Если (!VerseName.IsNone() && CachedVerseFiles.Contains(VerseName))
6863         Вызывает ExistingVerseFiles.Add(VerseName)
6869 Объявляет — Impl::FTickContext TickContext(*this, Context.EventContext, Context.InheritanceContext);
6870 Записывает в Context.Status значение TickGatherer(TickContext)
6883 Объявляет — TArray<FName> FoundAssetPackageNames;
6888 Объявляет — TMultiMap<FName, TUniquePtr<FAssetData>> CollectedDeferredAssets;
6889 Цикл — for (auto Iter = DeferredAssets.CreateIterator(); Iter; ++Iter)
6891   Если (IsInRequestedDir(*Iter.Value()))
6893     Вызывает FoundAssetPackageNames.Add(Iter.Key())
6894     Вызывает CollectedDeferredAssets.Add(MoveTemp(*Iter))
6895     Вызывает Iter.RemoveCurrent()
6898 Цикл — for (auto Iter = DeferredAssetsForGameThread.CreateIterator(); Iter; ++Iter)
6900   Если (IsInRequestedDir(*Iter.Value()))
6902     Вызывает FoundAssetPackageNames.Add(Iter.Key())
6903     Вызывает CollectedDeferredAssets.Add(MoveTemp(*Iter))
6904     Вызывает Iter.RemoveCurrent()
6908 Объявляет — int32 OriginalNumDeferredAssetsForGameThread = DeferredAssetsForGameThread.Num();
6909 Объявляет — TOptional<TSet<FString>> MountPointsForVerifyAfterGather;
6913 Объявляет — bool bIsInGameThread = IsInGameThread();
6916 Объявляет — TGuardValue<bool> ScopedForceCompletionEventIfClassNotLoaded(bForceCompletionEvenIfClassNotLoaded, true);
6917 Объявляет — TGuardValue<bool> ScopedForceCompletionEvenIfNotOnGameThread(bForceCompletionEvenIfNotOnGameThread, true);
6919 Вызывает AssetSearchDataGathered(Context.EventContext, CollectedDeferredAssets, DeferredAssetsForGameThread, TickContext.InterruptionContext, MountPointsForVerifyAfterGather, bIsInGameThread ? EDeferFlag::CanExecuteGameThread : EDeferFlag::BypassNow)
6924 Вызывает ensure(CollectedDeferredAssets.Num() == 0)
6927 Вызывает ensure(DeferredAssetsForGameThread.Num() <= OriginalNumDeferredAssetsForGameThread)
6930 Объявляет — Impl::FTickContext AssetTickContext(*this, Context.EventContext, Context.InheritanceContext);
6931 Записывает в Context.Status значение TickGatherer(AssetTickContext)
6933 Вызывает FoundAssetPackageNames.Sort(FNameFastLess())
6934 Вызывает FoundAssetPackageNames.SetNum(Algo::Unique(FoundAssetPackageNames))
6936 Ветка препроцессора — #if WITH_EDITOR
6937   Вызывает LoadCalculatedDependencies(&FoundAssetPackageNames, Context.InheritanceContext, &PackagesNeedingDependencyCalculation, TickContext.InterruptionContext)
6939   Вызывает LoadCalculatedDependencies(&FoundAssetPackageNames, Context.InheritanceContext, &PackagesNeedingDependencyCalculationOnGameThread, TickContext.InterruptionContext)
6943 Объявляет — TSet<FSoftObjectPath> OldAssetsToRemove = ExistingAssets.Difference(GatheredAssets);
6944 Перебор — for (FSoftObjectPath& OldAssetToRemove : OldAssetsToRemove)
6946   Объявляет — FAssetData* AssetDataToRemove = State.GetMutableAssetByObjectPath(OldAssetToRemove);
6947   Если (AssetDataToRemove)
6949     Вызывает RemoveAssetData(Context.EventContext, AssetDataToRemove)
6953 Объявляет — TSet<FName> OldVerseFilesToRemove = ExistingVerseFiles.Difference(GatheredVerseFiles);
6954 Перебор — for (FName OldVerseFileToRemove : OldVerseFilesToRemove)
6956   Вызывает RemoveVerseFile(Context.EventContext, OldVerseFileToRemove)
```

<a id="sym-1175464"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43602

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6740 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43602(const FAssetData& AssetData)
```

Лямбда AST · строки 6740–6756

```
6739 Захват лямбды — [&Context]
6741 Объявляет — TStringBuilder<NAME_SIZE> PackageNameStr;
6742 Вызывает AssetData.PackageName.ToString(PackageNameStr)
6743 Объявляет — FStringView PackageName(PackageNameStr.ToString(), PackageNameStr.Len());
6746 Перебор — for (const FString& RequestedPackageDir : Context.PackageDirs)
6748   Если (FPathViews::IsParentPathOf(RequestedPackageDir, PackageName))
6750     Возвращает true
6755 Возвращает Context.PackageFiles.ContainsByHash(GetTypeHash(PackageName), PackageName)
```

<a id="sym-1175465"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43702

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6765 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43702(const UE::AssetDataGather::FResults& Results)
```

Лямбда AST · строки 6765–6793

```
6764 Захват лямбды — [&GatheredAssets, &GatheredVerseFiles, &IsInRequestedDir, OutFoundAssets = Context.OutFoundAssets]
6766 Объявляет — auto AddGatheredAssets = [&IsInRequestedDir, OutFoundAssets](TSet<FSoftObjectPath>& InOutGatheredAssets, const TMultiMap<FName, TUniquePtr<FAssetData>>& AssetMap) { for (TMultiMap<FName, TUniquePtr<FAssetData>>::TConstIterator It = AssetMap.CreateConstIterator(); It; ++It) { const FAssetData* AssetData = It.Value().Get(); if (OutFoundAssets) { // The gatherer may have added other assets that were scanned as part of the ongoing background scan, // so remove any assets that were not in the requested paths if (IsInRequestedDir(*AssetData)) { UE_LOGF(LogAssetRegistry, VeryVerbose, "FAssetRegistryImpl::ScanPathsSynchronous: Found Asset: %ls", *AssetData->GetObjectPathString()); OutFoundAssets->Add(AssetData->GetSoftObjectPath()); } } InOutGatheredAssets.Add(AssetData->GetSoftObjectPath()); } };
6786 Вызывает AddGatheredAssets(GatheredAssets, Results.Assets)
6787 Вызывает AddGatheredAssets(GatheredAssets, Results.AssetsForGameThread)
6789 Перебор — for (FName VerseFile : Results.VerseFiles)
6791   Вызывает GatheredVerseFiles.Add(VerseFile)
```

<a id="sym-1175466"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43702::__anon4346b7b43802

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6767 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43702::__anon4346b7b43802(TSet<FSoftObjectPath>& InOutGatheredAssets, const TMultiMap<FName, TUniquePtr<FAssetData>>& AssetMap)
```

Лямбда AST · строки 6767–6785

```
6766 Захват лямбды — [&IsInRequestedDir, OutFoundAssets]
6768 Цикл — for (TMultiMap<FName, TUniquePtr<FAssetData>>::TConstIterator It = AssetMap.CreateConstIterator(); It; ++It)
6770   Объявляет — const FAssetData* AssetData = It.Value().Get();
6771   Если (OutFoundAssets)
6775     Если (IsInRequestedDir(*AssetData))
6777       Вызывает UE_LOGF(LogAssetRegistry, VeryVerbose, "FAssetRegistryImpl::ScanPathsSynchronous: Found Asset: %ls", *AssetData->GetObjectPathString())
6779       Вызывает OutFoundAssets->Add(AssetData->GetSoftObjectPath())
6783   Вызывает InOutGatheredAssets.Add(AssetData->GetSoftObjectPath())
```

<a id="sym-1175467"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43902

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6837 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43902(const FAssetData& AssetData)
```

Лямбда AST · строки 6837–6840

```
6836 Захват лямбды — [&ExistingAssets]
6838 Вызывает ExistingAssets.Add(AssetData.ToSoftObjectPath())
6839 Возвращает true
```

<a id="sym-1175468"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43a02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6854 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous::__anon4346b7b43a02(const FAssetData* AssetData)
```

Лямбда AST · строки 6854–6857

```
6853 Захват лямбды — [&ExistingAssets]
6855 Вызывает ExistingAssets.Add(AssetData->ToSoftObjectPath())
6856 Возвращает true
```

<a id="sym-1175469"></a>

## UE::AssetRegistry::Utils::InitializeMountPoints

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6963 · function

```
void UE::AssetRegistry::Utils::InitializeMountPoints(TOptional<TSet<FString>> & MountPoints)
```

AST · строки 6963–6973

```
6965 Если (MountPoints.IsSet())
6967   Завершает вызов без значения
6969 Вызывает MountPoints.Emplace()
6970 Объявляет — TArray<FString> MountPointsArray;
6971 Вызывает FPackageName::QueryRootContentPaths(MountPointsArray, /*bIncludeReadOnlyRoots=*/ true, /*bWithoutLeadingSlashes*/ false, /*WithoutTrailingSlashes=*/ true)
6972 Вызывает MountPoints->Append(MoveTemp(MountPointsArray))
```

<a id="sym-1175470"></a>

## UE::AssetRegistry::Utils::IsPathMounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 6975 · function

```
bool UE::AssetRegistry::Utils::IsPathMounted(const FString & Path,const TSet<FString> & MountPointsNoTrailingSlashes,FString & StringBuffer)
```

AST · строки 6975–6996

```
6977 Объявляет — const int32 SecondSlash = Path.Len() > 1 ? Path.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, 1) : INDEX_NONE;
6978 Если (SecondSlash != INDEX_NONE)
6980   Вызывает StringBuffer.Reset(SecondSlash)
6981   Вызывает StringBuffer.Append(*Path, SecondSlash)
6982   Если (MountPointsNoTrailingSlashes.Contains(StringBuffer))
6984     Возвращает true
6987 Иначе
6989   Если (MountPointsNoTrailingSlashes.Contains(Path))
6991     Возвращает true
6995 Возвращает false
```

<a id="sym-1175471"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ResolveAssetIdCollision

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7002 · function

```
FAssetData * UE::AssetRegistry::FAssetRegistryImpl::ResolveAssetIdCollision(FAssetData & A,FAssetData & B)
```

AST · строки 7002–7027

```
7004 Объявляет — FAssetData* ResolvedAsset = nullptr;
7005 Вызывает AssetCollisionEvent.Broadcast(A, B, ResolvedAsset)
7006 Вызывает check(!ResolvedAsset || ResolvedAsset == &A || ResolvedAsset == &B)
7012 Объявляет — FAssetData* Keep = ResolvedAsset ? ResolvedAsset : (A.PackageName.LexicalLess(B.PackageName) ? &A : &B);
7013 Объявляет — FAssetData* Discard = Keep == &A ? &B : &A;
7015 Объявляет — FString PackageNameB = B.PackageName.ToString();
7016 Объявляет — FString FileNameA;
7017 Объявляет — FString FileNameB;
7018 Вызывает UE_LOGF(LogAssetRegistry, Warning, "Invalid duplicate copies of ExternalActor %ls. Resolve by deleting the package that is invalid. Chosing alphabetically for this process." "\n\tDiscarding: %ls" "\n\tKeeping:    %ls", *Keep->GetObjectPathString(), *Discard->PackageName.ToString(), *Keep->PackageName.ToString())
7026 Возвращает Keep
```

<a id="sym-1175472"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TryPostLoadAssetRegistryTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7029 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::TryPostLoadAssetRegistryTags(FAssetData * AssetData,EDeferFlag DeferFlag,FTopLevelAssetPath & OutRequestedGameThreadClass)
```

AST · строки 7029–7263

```
7032 Вызывает check(AssetData)
7033 Записывает в OutRequestedGameThreadClass значение FTopLevelAssetPath()
7034 Если (!AssetData->TagsAndValues.Num())
7036   Возвращает true
7042 Объявляет — bool bLogMissingClassWarnings = bPreloadingComplete && IsEngineStartupModuleLoadingComplete();
7043 Объявляет — UClass* AssetClass = nullptr;
7044 Объявляет — FTopLevelAssetPath AssetClassPath;
7045 Записывает в AssetClassPath значение AssetData->AssetClassPath
7046 Записывает в AssetClass значение FindObject<UClass>(AssetClassPath, EFindObjectFlags::ExactClass)
7048 Объявляет — int32 CycleCount = 0;
7051 Объявляет — constexpr int32 CycleCountBeforeCycleDetection = 10;
7052 Объявляет — TOptional<TSet<FTopLevelAssetPath>> CycleSet;
7053 Объявляет — TOptional<TArray<FTopLevelAssetPath>> CycleArray;
7054 Цикл с условием — while (!AssetClass)
7056   Если (++CycleCount > CycleCountBeforeCycleDetection)
7058     Если (!CycleSet)
7060       Вызывает CycleSet.Emplace()
7061       Вызывает CycleArray.Emplace()
7063     Объявляет — bool bExists;
7064     Вызывает CycleSet->Add(AssetClassPath, &bExists)
7065     Вызывает CycleArray->Add(AssetClassPath)
7066     Если (bExists)
7068       Объявляет — TStringBuilder<256> CycleText;
7069       Перебор — for (const FTopLevelAssetPath& CyclePath : *CycleArray)
7071         Операция — CycleText << CyclePath.ToString() << TEXT(", ")
7073       Вызывает UE_LOGF(LogAssetRegistry, Warning, "Cycle detected in ParentClasses, ObjectRedirectors, or CoreRedirects, starting from AssetClassPath %ls. Skipping AssetRegistry normalization of assets with that class." "\n\tCycle: { %ls }", *AssetData->AssetClassPath.ToString(), *CycleText)
7079       Возвращает true
7083   Объявляет — const FTopLevelAssetPath* ParentClassPath = CachedBPInheritanceMap.Find(AssetClassPath);
7084   Если (ParentClassPath && !ParentClassPath->IsNull())
7086     Записывает в AssetClassPath значение *ParentClassPath
7087     Записывает в AssetClass значение FindObject<UClass>(AssetClassPath, EFindObjectFlags::ExactClass)
7089   Иначе
7091     Объявляет — FTopLevelAssetPath LastAssetClassPath = AssetClassPath;
7093     Объявляет — FSoftObjectPath RedirectedPath = GRedirectCollector.GetAssetPathRedirection(FSoftObjectPath::ConstructFromAssetPath(AssetClassPath));
7094     Если (RedirectedPath.IsValid())
7096       Записывает в AssetClassPath значение RedirectedPath.GetAssetPath()
7098     Иначе
7100       Объявляет — FCoreRedirectObjectName NewName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(AssetClassPath));
7101       Если (NewName.IsValid())
7103         Записывает в AssetClassPath значение NewName.ToString()
7107     Если (AssetClassPath != LastAssetClassPath && !AssetClassPath.IsNull())
7109       Записывает в AssetClass значение FindObject<UClass>(AssetClassPath, EFindObjectFlags::ExactClass)
7111     Иначе
7113       Выходит из ближайшего цикла или switch — break;
7118 Если (!AssetClass)
7120   Если (!bForceCompletionEvenIfClassNotLoaded)
7123     Возвращает false
7127   Если (bLogMissingClassWarnings)
7129     Объявляет — FString Reason;
7130     Если (AssetClassPath.ToString().StartsWith(TEXT("/Script/")))
7132       Записывает в Reason значение TEXT("The missing class is native--perhaps a CoreRedirector is missing?")
7134     Иначе
7136       Если (State.GetAssetPackageData(AssetClassPath.GetPackageName()) == nullptr)
7138         Записывает в Reason значение TEXT("The class is missing on disk or could not be loaded. Perhaps it has been deleted from perforce and the referencing object is broken?")
7142     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Unable to PostLoadAssetRegistryTags for '%ls' because ancestor class '%ls' cannot be found. %ls", *AssetData->GetObjectPathString(), *AssetClassPath.ToString(), *Reason)
7146   Возвращает true
7150 Цикл с условием — while (!AssetClass->HasAnyClassFlags(CLASS_Native))
7152   Записывает в AssetClass значение AssetClass->GetSuperClass()
7156 Объявляет — UObject* ClassDefaultObject = AssetClass->GetDefaultObject(false);
7157 Если (ClassDefaultObject)
7163   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
7164   Вызывает TSAN_AFTER(ClassDefaultObject)
7166   Если (ClassDefaultObject->HasAnyFlags(RF_NeedInitialization))
7168     Записывает в ClassDefaultObject значение nullptr
7172 Если (!ClassDefaultObject)
7174   Если (!bForceCompletionEvenIfClassNotLoaded)
7177     Возвращает false
7181   Если (bLogMissingClassWarnings)
7183     Вызывает ensureMsgf(false, TEXT("Unable to PostLoadAssetRegistryTags for '%s' because the CDO for ancestor class '%s' could not be found or was not ready."), *AssetData->GetObjectPathString(), *AssetClassPath.ToString())
7188   Возвращает true
7195 Вызывает std::atomic_thread_fence(std::memory_order_acquire)
7196 Вызывает TSAN_AFTER(ClassDefaultObject)
7198 Объявляет — TArray<UObject::FAssetRegistryTag> TagsToModify;
7199 Объявляет — bool bCanCreateObjects = DeferFlag == EDeferFlag::CanExecuteGameThread;
7200 Объявляет — UObject::FPostLoadAssetRegistryTagsContext Context(*AssetData, TagsToModify, bCanCreateObjects);
7201 Вызывает ClassDefaultObject->ThreadedPostLoadAssetRegistryTags(Context)
7203 Если (!Context.PostLoadCouldComplete())
7208   Если (!bForceCompletionEvenIfClassNotLoaded)
7211     Возвращает false
7214   Если (!bCanCreateObjects)
7217     Если (!bForceCompletionEvenIfNotOnGameThread && DeferFlag != EDeferFlag::BypassNow)
7220       Записывает в OutRequestedGameThreadClass значение AssetClass->GetClassPathName()
7221       Возвращает false
7225     Вызывает UE_LOGF(LogAssetRegistry, Display, "Unable to PostLoadAssetRegistryTags for '%ls' because class '%ls' ThreadedPostLoadAssetRegistryTags requires GameThread to load its CDO, but we need it immediately when off the game thread.", *AssetData->GetObjectPathString(), *AssetClass->GetPathName())
7228     Возвращает true
7230   Иначе
7234     Если (bLogMissingClassWarnings)
7236       Вызывает UE_LOGF(LogAssetRegistry, Display, "Unable to PostLoadAssetRegistryTags for '%ls' because class '%ls' ThreadedPostLoadAssetRegistryTags returned !PostLoadCouldComplete.", *AssetData->GetObjectPathString(), *AssetClass->GetPathName())
7241     Возвращает true
7245 Если (TagsToModify.Num())
7247   Объявляет — FAssetDataTagMap TagsAndValues = AssetData->TagsAndValues.CopyMap();
7248   Перебор — for (const UObject::FAssetRegistryTag& Tag : TagsToModify)
7250     Если (!Tag.Value.IsEmpty())
7252       Объявляет — FString& Value = TagsAndValues.FindOrAdd(Tag.Name);
7253       Записывает в Value значение Tag.Value
7255     Иначе
7257       Вызывает TagsAndValues.Remove(Tag.Name)
7260   Записывает в AssetData->TagsAndValues значение FAssetDataTagMapSharedView(MoveTemp(TagsAndValues))
7262 Возвращает true
```

<a id="sym-1175473"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipGatheredAsset

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7266 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipGatheredAsset(FAssetData & AssetData)
```

AST · строки 7266–7376

```
7276 Ветка препроцессора — #if WITH_EDITORONLY_DATA
7277   Если (AssetData.GetOptionalOuterPathName().IsNone())
7280     Возвращает false
7284 Объявляет — FStringView ExternalActorsFolderName(FPackagePath::GetExternalActorsFolderName());
7285 Объявляет — TStringBuilder<256> PackageNameStr;
7286 Вызывает AssetData.PackageName.ToString(PackageNameStr)
7287 Если (UE::String::FindFirst(PackageNameStr, ExternalActorsFolderName) != INDEX_NONE)
7289   Объявляет — TStringBuilder<256> ObjectPathString;
7290   Вызывает AssetData.AppendObjectPath(ObjectPathString)
7291   Объявляет — FStringView ObjectPathPackageName = FPackageName::ObjectPathToPackageName(ObjectPathString);
7292   Объявляет — FStringView PackageNamePackageRoot;
7293   Объявляет — FStringView PackageNameRelPath;
7294   Объявляет — FStringView ObjectPathPackageRoot;
7295   Объявляет — FStringView ObjectPathRelPath;
7303   Записывает в PackageNamePackageRoot значение FPackageName::SplitPackageNameRoot(PackageNameStr, &PackageNameRelPath)
7304   Записывает в ObjectPathPackageRoot значение FPackageName::SplitPackageNameRoot(ObjectPathPackageName, &ObjectPathRelPath)
7306   Если (!PackageNameRelPath.StartsWith(ExternalActorsFolderName) || !PackageNameRelPath.RightChop(ExternalActorsFolderName.Len()).StartsWith(TEXT("/")))
7308     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Invalid ExternalActor: Package %ls is an ExternalActor package but is not in the expected root path for ExternalActors /%.*ls/%.*ls. Ignoring this actor.", *PackageNameStr, PackageNamePackageRoot.Len(), PackageNamePackageRoot.GetData(), ExternalActorsFolderName.Len(), ExternalActorsFolderName.GetData())
7312     Возвращает true
7315   Объявляет — bool bIsEDLActor = false;
7316   Объявляет — bool bIsPluginActor = false;
7317   Объявляет — FStringView PackageNameRelPathAfterExternalActorRoot = PackageNameRelPath.RightChop(ExternalActorsFolderName.Len() + 1);
7318   Объявляет — FStringView ContentBundleDirName(TEXTVIEW("ContentBundle"));
7319   Объявляет — FStringView ExternalDataLayerDirName(TEXTVIEW("EDL"));
7320   Если (PackageNameRelPathAfterExternalActorRoot.StartsWith(ContentBundleDirName))
7322     Вызывает PackageNameRelPathAfterExternalActorRoot.RightChopInline(ContentBundleDirName.Len())
7323     Записывает в bIsPluginActor значение true
7325   Иначе
7325     Если (PackageNameRelPathAfterExternalActorRoot.StartsWith(ExternalDataLayerDirName))
7327       Вызывает PackageNameRelPathAfterExternalActorRoot.RightChopInline(ExternalDataLayerDirName.Len())
7328       Записывает в bIsEDLActor значение true
7329       Записывает в bIsPluginActor значение true
7332   Объявляет — bool bAllowValidation = true;
7333   Если (bIsPluginActor)
7335     Записывает в bAllowValidation значение false
7336     Если (PackageNameRelPathAfterExternalActorRoot.StartsWith(TEXT("/")))
7338       Вызывает PackageNameRelPathAfterExternalActorRoot.RightChopInline(1)
7339       Объявляет — int32 NextSlash;
7340       Вызывает PackageNameRelPathAfterExternalActorRoot.FindChar('/', NextSlash)
7341       Если (NextSlash != INDEX_NONE)
7343         Вызывает PackageNameRelPathAfterExternalActorRoot.RightChopInline(NextSlash + 1)
7345         Если (bIsEDLActor)
7347           Если (PackageNameRelPathAfterExternalActorRoot.StartsWith(ObjectPathPackageRoot))
7349             Вызывает PackageNameRelPathAfterExternalActorRoot.RightChopInline(ObjectPathPackageRoot.Len())
7350             Если (PackageNameRelPathAfterExternalActorRoot.StartsWith(TEXT("/")))
7352               Вызывает PackageNameRelPathAfterExternalActorRoot.RightChopInline(1)
7353               Записывает в bAllowValidation значение true
7357         Иначе
7359           Записывает в bAllowValidation значение true
7365   Если (bAllowValidation && !PackageNameRelPathAfterExternalActorRoot.StartsWith(ObjectPathRelPath))
7367     Объявляет — TStringBuilder<256> ExpectedPath;
7368     Операция — ExpectedPath << "/" << ObjectPathPackageRoot << "/" << ExternalActorsFolderName << "/" << ObjectPathRelPath
7369     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Invalid ExternalActor: Package %ls is an ExternalActor package but its path does not match the expected path %ls created from its objectpath %ls. Ignoring this actor.", *PackageNameStr, *ExpectedPath, *ObjectPathString)
7372     Возвращает true
7375 Возвращает false
```

<a id="sym-1175474"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AssetSearchDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7378 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::AssetSearchDataGathered(Impl::FEventContext & EventContext,TMultiMap<FName,TUniquePtr<FAssetData>> & AssetResults,TMultiMap<FName,TUniquePtr<FAssetData>> & OutDeferredAssetResults,Impl::FInterruptionContext & InOutInterruptionContext,TOptional<TSet<FString>> & MountPointsForVerifyAfterGather,EDeferFlag DeferFlag)
```

AST с фрагментами · строки 7378–7533

```
7385 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AssetSearchDataGathered)
7388 Вызывает CollectCodeGeneratorClasses()
7390 Объявляет — FString PackagePathString;
7391 Объявляет — FString PackageRoot;
7392 Если (AssetResults.Num() > 0 && bVerifyMountPointAfterGather)
7394   Вызывает Utils::InitializeMountPoints(MountPointsForVerifyAfterGather)
7397 Объявляет — TSet<FTopLevelAssetPath> MissingClasses;
7398 Объявляет — bool bInterrupted = false;
7399 Объявляет — int64 IterationCounter = 0;
7402 Цикл — for (TMultiMap<FName, TUniquePtr<FAssetData>>::TIterator Iter(AssetResults); Iter && !bInterrupted; ++Iter)
7404   Операция — ON_SCOPE_EXIT { // ShouldExitEarly calls FPlatformTime::Seconds which isn't super cheap // Since we can spin very quickly in this loop, avoid checking every single iteration if ((++IterationCounter % 10) == 0) { // Check to see if we have run out of time in this tick bInterrupted = InOutInterruptionContext.ShouldExitEarly(); } }
7416   Объявляет — TUniquePtr<FAssetData> BackgroundResult(MoveTemp(Iter.Value()));
7417   Объявляет — FName BackgroundAssetPackageName = Iter.Key();
7418   Вызывает CA_ASSUME(BackgroundResult.Get() != nullptr)
7419   Вызывает Iter.RemoveCurrent()
7423   Если (ShouldSkipGatheredAsset(*BackgroundResult))
7425     Переходит к следующей итерации — continue;
7429   Объявляет — const FName PackagePath = BackgroundResult->PackagePath;
7430   Если (bVerifyMountPointAfterGather)
7432     Вызывает PackagePath.ToString(PackagePathString)
7433     Если (!Utils::IsPathMounted(PackagePathString, *MountPointsForVerifyAfterGather, PackageRoot))
7435       Вызывает UE_LOGF(LogAssetRegistry, Display, "AssetRegistry: An asset has been loaded with an invalid mount point: '%ls', Mount Point: '%ls'. Ignoring the asset.", *BackgroundResult->GetObjectPathString(), *PackagePathString)
7438       Переходит к следующей итерации — continue;
7442   Ветка препроцессора — #if WITH_EDITOR
7443     Объявляет — bool bCouldPostLoad = false;
7444     Объявляет — FTopLevelAssetPath RequestedGameThreadClass;
7449     Объявляет — FGCScopeGuard Guard;
7450     Записывает в bCouldPostLoad значение TryPostLoadAssetRegistryTags(BackgroundResult.Get(), DeferFlag, RequestedGameThreadClass)
7452     Если (!bCouldPostLoad)
7454       Если (RequestedGameThreadClass.IsValid() && DeferFlag == EDeferFlag::QueueToGameThread)
7456         Вызывает BackgroundResults.AssetsForGameThread.Add(BackgroundAssetPackageName, MoveTemp(BackgroundResult))
7457         Вызывает RequestGameThreadProcessClass(RequestedGameThreadClass)
7459       Иначе
7461         Вызывает OutDeferredAssetResults.Add(BackgroundAssetPackageName, MoveTemp(BackgroundResult))
7463       Переходит к следующей итерации — continue;
7466   Записывает в bProcessedAnyAssetsAfterRetryDeferred значение true
7469   Объявляет — FCachedAssetKey Key(*BackgroundResult);
7470   Объявляет — FAssetData* ExistingAssetData = State.GetMutableAssetByObjectPath(Key);
7472   Вызывает check(ExistingAssetData == nullptr || ExistingAssetData != BackgroundResult.Get())
7474   Ветка препроцессора — #if WITH_EDITOR
7475     Если (ExistingAssetData && ExistingAssetData->PackageName != BackgroundResult->PackageName)
7480       Объявляет — FAssetData* PackageToKeep = ResolveAssetIdCollision(*ExistingAssetData, *BackgroundResult);
7481       Если (PackageToKeep == ExistingAssetData)
7483         Переходит к следующей итерации — continue;
7485       Иначе
7487         Вызывает check(PackageToKeep == BackgroundResult.Get())
7488         Вызывает RemoveAssetData(EventContext, ExistingAssetData)
7489         Записывает в ExistingAssetData значение nullptr
7494   Если (ExistingAssetData)
7496     Ветка препроцессора — #if WITH_EDITOR
7497       Если (IsLoadedAndTrackedAsset(BackgroundResult->GetSoftObjectPath()))
7504         Вызывает AddNonOverlappingTags(EventContext, *ExistingAssetData, *BackgroundResult)
7506       Фрагмент с неоднозначным синтаксисом — else
7510     Вызывает UpdateAssetData(EventContext, ExistingAssetData, MoveTemp(*BackgroundResult), false /* bKeepDeletedTags */)
7513   Иначе
7516     Ветка препроцессора — #if !NO_LOGGING
7517       Если (bVerboseLogging)
7519         Объявляет — int64& ClassTagSizes = TagSizeByClass.FindOrAdd(BackgroundResult->AssetClassPath);
7520         Вызывает BackgroundResult->TagsAndValues.ForEach([&ClassTagSizes](const TPair<FName, FAssetTagValueRef>& Pair) { ClassTagSizes += Pair.Value.GetResourceSize(); })
7527     Вызывает AddAssetData(EventContext, BackgroundResult.Release())
7531   Вызывает AddAssetPath(EventContext, PackagePath)
```

<a id="sym-1175475"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AssetSearchDataGathered::__anon4346b7b43b02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7521 · function

```
UE::AssetRegistry::FAssetRegistryImpl::AssetSearchDataGathered::__anon4346b7b43b02(const TPair<FName, FAssetTagValueRef>& Pair)
```

Лямбда AST · строки 7521–7523

```
7520 Захват лямбды — [&ClassTagSizes]
7522 Обновляет ClassTagSizes операцией += с Pair.Value.GetResourceSize()
```

<a id="sym-1175476"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PathDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7535 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::PathDataGathered(Impl::FEventContext & EventContext,TRingBuffer<FString> & PathResults,Impl::FInterruptionContext & InOutInterruptionContext,TOptional<TSet<FString>> & MountPointsForVerifyAfterGather)
```

AST · строки 7535–7570

```
7538 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PathDataGathered)
7540 Объявляет — FString PackageRoot;
7541 Если (PathResults.Num() > 0 && bVerifyMountPointAfterGather)
7543   Вызывает Utils::InitializeMountPoints(MountPointsForVerifyAfterGather)
7546 Вызывает CachedPathTree.EnsureAdditionalCapacity(PathResults.Num())
7548 Цикл с условием — while (PathResults.Num() > 0)
7550   Объявляет — FString Path = PathResults.PopFrontValue();
7553   Если (!bVerifyMountPointAfterGather || Utils::IsPathMounted(Path, *MountPointsForVerifyAfterGather, PackageRoot))
7555     Вызывает AddAssetPath(EventContext, FName(*Path))
7557   Иначе
7559     Вызывает UE_LOGF(LogAssetRegistry, Display, "AssetRegistry: A path has been loaded with an invalid mount point: '%ls', Mount Point: '%ls'. Ignoring the path.", *Path, *PackageRoot)
7565   Если (InOutInterruptionContext.ShouldExitEarly())
7567     Завершает вызов без значения
```

<a id="sym-1175477"></a>

## UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7572 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered(TMultiMap<FName,FPackageDependencyData> & DependsResults,TMultiMap<FName,FPackageDependencyData> & OutDeferredDependencyResults,TSet<FName> * OutPackagesNeedingDependencyCalculation,Impl::FInterruptionContext & InOutInterruptionContext,TOptional<TSet<FString>> & MountPointsForVerifyAfterGather)
```

AST с фрагментами · строки 7572–7906

```
7577 Объявляет — using namespace UE::AssetRegistry;
7578 Объявляет — using namespace UE::AssetRegistry::DependsNode;
7579 Объявляет — using namespace UE::Tasks;
7580 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DependencyDataGathered)
7583 Объявляет — static TArray<FName> ScriptPackagesToSkip = TArray<FName>{ GetScriptPackageNameCoreUObject(), GetScriptPackageNameEngine(), GetScriptPackageNameBlueprintGraph(), GetScriptPackageNameUnrealEd(), };
7591 Объявляет — FString PackageRoot;
7592 Объявляет — FString PackageNameString;
7593 Объявляет — const bool bLocalVerifyMountPointAfterGather = bVerifyMountPointAfterGather;
7594 Если (bLocalVerifyMountPointAfterGather)
7596   Вызывает Utils::InitializeMountPoints(MountPointsForVerifyAfterGather)
7599 Объявляет — TMap<FName, FConstructData>& AssetNameToConstructDataMap = GatherDependencyDataScratchPad->AssetNameToConstructDataMap;
7600 Объявляет — TMap<FName, FName>& CachedDepToRedirect = GatherDependencyDataScratchPad->CachedDepToRedirect;
7601 Объявляет — TSet<FDependsNode*>& ModifiedDependNodes = GatherDependencyDataScratchPad->ModifiedDependNodes;
7602 Вызывает AssetNameToConstructDataMap.Reserve(DependsResults.Num())
7603 Вызывает CachedDepToRedirect.Reserve(DependsResults.Num())
7604 Вызывает ModifiedDependNodes.Reserve(DependsResults.Num())
7605 Операция — ON_SCOPE_EXIT{ GatherDependencyDataScratchPad->Reset(); }
7607 Вызывает State.CachedPackageData.Reserve(DependsResults.Num())
7608 Вызывает State.CachedDependsNodes.Reserve(DependsResults.Num())
7610 Объявляет — bool bInterrupted = false;
7611 Объявляет — int32 IterationCounter = 0;
7612 Объявляет — constexpr int32 MinBatchSize = 1024;
7613 Объявляет — const bool bUseJobs = DependsResults.Num() > MinBatchSize;
7614 Объявляет — const EParallelForFlags ParallelForFlags = bUseJobs ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread;
7617 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DependencyGatheredData_GatherPackages)
7618 Объявляет — const bool bShouldSortReferencers = ShouldSortReferencers();
7619 Цикл — for (TMultiMap<FName, FPackageDependencyData>::TIterator Iter(DependsResults); Iter && !bInterrupted; ++Iter)
7621   Если (DeferredAssets.Contains(Iter.Key()) || DeferredAssetsForGameThread.Contains(Iter.Key()))
7623     Вызывает OutDeferredDependencyResults.Add(MoveTemp(*Iter))
7624     Вызывает Iter.RemoveCurrent()
7625     Переходит к следующей итерации — continue;
7628   Операция — ON_SCOPE_EXIT { // ShouldExitEarly calls FPlatformTime::Seconds which isn't super cheap // Since we can spin very quickly in this loop, avoid checking every single iteration if ((++IterationCounter % MinBatchSize) == 0) { // Check to see if we have run out of time in this tick bInterrupted = InOutInterruptionContext.ShouldExitEarly(); } }
7639   Объявляет — FPackageDependencyData Result = MoveTemp(Iter.Value());
7640   Вызывает Iter.RemoveCurrent()
7642   Вызывает checkf(!GIsEditor || Result.bHasPackageData, TEXT("We rely on PackageData being read for every gathered Asset in the editor."))
7643   Объявляет — FName SourceNodePackageName = Result.PackageName;
7644   Если (Result.bHasPackageData)
7647     Объявляет — FAssetPackageData* PackageData = State.CreateOrGetAssetPackageData(SourceNodePackageName);
7648     Записывает в *PackageData значение Result.PackageData
7654   Объявляет — bool bSourceNodeAlreadyExisted = false;
7655   Объявляет — FConstructData* ConstructData = nullptr;
7656   Если (FConstructData* ExistingConstructData = AssetNameToConstructDataMap.Find(SourceNodePackageName))
7658     Записывает в ConstructData значение ExistingConstructData
7660   Иначе
7662     Если (bLocalVerifyMountPointAfterGather)
7664       Вызывает SourceNodePackageName.ToString(PackageNameString)
7665       Если (!Utils::IsPathMounted(PackageNameString, *MountPointsForVerifyAfterGather, PackageRoot))
7667         Вызывает UE_LOGF(LogAssetRegistry, Display, "AssetRegistry: DependencyData has been loaded with an invalid mount point: '%ls', Mount Point: '%ls'. Ignoring the DependencyData.", *PackageNameString, *PackageRoot)
7670         Переходит к следующей итерации — continue;
7674     Объявляет — FAssetIdentifier SourceNodeIdentifier(SourceNodePackageName);
7675     Объявляет — FDependsNode* SourceNode = State.CreateOrFindDependsNode(SourceNodeIdentifier, &bSourceNodeAlreadyExisted);
7676     Если (!bSourceNodeAlreadyExisted)
7678       Если (FPackageDependencyData* DependencyDependencyData = DependsResults.Find(SourceNodePackageName))
7680         Вызывает SourceNode->Reserve(DependencyDependencyData->DependsNodeReservations)
7683     Иначе
7689       Если (SourceNode->GetPackageName().GetDisplayIndex() != SourceNodePackageName.GetDisplayIndex())
7691         Вызывает State.CachedDependsNodes.Remove(SourceNode->GetIdentifier())
7692         Вызывает SourceNode->SetIdentifier(SourceNodeIdentifier)
7693         Вызывает State.CachedDependsNodes.Add(SourceNode->GetIdentifier(), SourceNode)
7697     Если (Result.bHasDependencyData)
7699       Вызывает SourceNode->Reserve(Result.DependsNodeReservations)
7700       Вызывает SourceNode->SetAllowShrinking(false)
7701       Вызывает SourceNode->SetIsReferencersSorted(bShouldSortReferencers)
7703       Вызывает ModifiedDependNodes.Add(SourceNode)
7705       Записывает в ConstructData значение &AssetNameToConstructDataMap.Add(SourceNodePackageName)
7706       Записывает в ConstructData->SourceNode значение SourceNode
7710   Если (ConstructData)
7712     Вызывает OutPackagesNeedingDependencyCalculation->Add(SourceNodePackageName)
7714     Объявляет — FPackageDependencyMap& PackageDependencies = ConstructData->PackageDependencies;
7715     Вызывает PackageDependencies.Reserve(Result.PackageDependencies.Num())
7716     Перебор — for (const FPackageDependencyData::FPackageDependency& DependencyData : Result.PackageDependencies)
7718       Объявляет — FName DependencyPackageName = DependencyData.PackageName;
7719       Если (EnumHasAnyFlags(DependencyData.Property, EDependencyProperty::Hard) && ScriptPackagesToSkip.Contains(DependencyPackageName))
7722         Переходит к следующей итерации — continue;
7725       Объявляет — FName& RedirectedName = CachedDepToRedirect.FindOrAdd(DependencyPackageName, NAME_None);
7726       Если (RedirectedName.IsNone())
7728         Записывает в RedirectedName значение FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(NAME_None, NAME_None, DependencyPackageName)).PackageName
7731       Записывает в DependencyPackageName значение RedirectedName
7734       Если (SourceNodePackageName == DependencyPackageName)
7736         Переходит к следующей итерации — continue;
7739       Объявляет — bool bDependsNodeAlreadyExisted = false;
7740       Объявляет — FDependsNode* DependsNode = State.CreateOrFindDependsNode(DependencyPackageName, &bDependsNodeAlreadyExisted);
7741       Вызывает ModifiedDependNodes.Add(DependsNode)
7743       Если (!bDependsNodeAlreadyExisted)
7746         Если (FPackageDependencyData* DependencyDependencyData = DependsResults.Find(DependencyPackageName))
7748           Вызывает DependsNode->Reserve(DependencyDependencyData->DependsNodeReservations)
7756       Если (DependsNode->IsScriptPath() && !DependsNode->IsScriptDependenciesInitialized())
7758         Вызывает DependsNode->SetIsScriptDependenciesInitialized(true)
7759         Объявляет — FNameBuilder DependencyPackageNameStr(DependencyPackageName);
7763         Объявляет — FGCScopeGuard Guard;
7764         Объявляет — UPackage* Package = FindPackage(nullptr, *DependencyPackageNameStr);
7766         Если (Package)
7768           Объявляет — FAssetPackageData* ScriptPackageData = State.CreateOrGetAssetPackageData(DependencyPackageName);
7769           Ветка препроцессора — #if WITH_EDITORONLY_DATA
7770             Вызывает ScriptPackageData->SetPackageSavedHash(Package->GetSavedHash())
7775       Объявляет — FDependsNode::FPackageFlagSet& FlagSet = PackageDependencies.FindOrAdd(DependsNode);
7776       Вызывает FlagSet.Add(FDependsNode::PackagePropertiesToByte(DependencyData.Property))
7779     Объявляет — FDependsNode::FDependsNodeList& SearchNameDependencyNodes = ConstructData->SearchableNamesNodes;
7780     Перебор — for (const FPackageDependencyData::FSearchableNamesDependency& NamesDependency : Result.SearchableNameDependencies)
7782       Вызывает SearchNameDependencyNodes.Reserve(SearchNameDependencyNodes.Num() + NamesDependency.ValueNames.Num())
7783       Перебор — for (const FName& ValueName : NamesDependency.ValueNames)
7785         Объявляет — FAssetIdentifier AssetId(NamesDependency.PackageName, NamesDependency.ObjectName, ValueName);
7786         Объявляет — FDependsNode* DependsNode = State.CreateOrFindDependsNode(AssetId);
7788         Объявляет — FSetElementId AddId = ModifiedDependNodes.Add(DependsNode);
7789         Вызывает SearchNameDependencyNodes.Add(DependsNode)
7796 Если (AssetNameToConstructDataMap.IsEmpty())
7798   Завершает вызов без значения
7801 Объявляет — TArray<FConstructData*, TInlineAllocator<1>> ConstructDatas;
7802 Вызывает ConstructDatas.Reserve(AssetNameToConstructDataMap.Num())
7803 Перебор — for (TPair<FName, FConstructData>& Pair : AssetNameToConstructDataMap)
7805   Вызывает ConstructDatas.Add(&Pair.Value)
7809 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DependencyGatheredData_RemoveReferencers)
7812 Перебор — for (FConstructData* ConstructData : ConstructDatas)
7814   Объявляет — FDependsNode* SourceNode = ConstructData->SourceNode;
7815   Объявляет — const FPackageDependencyMap& PackageDependencies = ConstructData->PackageDependencies;
7819   Вызывает SourceNode->IterateOverDependencies([SourceNode, &PackageDependencies] (FDependsNode* InDependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { if (!bDuplicate) { // Only remove nodes that we aren't going to re-add further down if (!PackageDependencies.Contains(InDependency)) { bool bOldAllowShrinking = InDependency->GetAllowShrinking(); InDependency->SetAllowShrinking(false); InDependency->RemoveReferencer(SourceNode); InDependency->SetAllowShrinking(bOldAllowShrinking); } } })
7837 Вызывает ParallelFor(TEXT("DependencyGatheredData_AddDependencies"), ConstructDatas.Num(), MinBatchSize, [ShouldSortDependencyList = ShouldSortDependencies(), &ConstructDatas] (int Index) { FConstructData* ConstructData = ConstructDatas[Index]; FDependsNode* SourceNode = ConstructData->SourceNode; const FPackageDependencyMap& PackageDependencies = ConstructData->PackageDependencies; const FDependsNode::FDependsNodeList& SearchableNameNodes = ConstructData->SearchableNamesNodes; SourceNode->ClearDependencies(); SourceNode->SetIsDependencyListSorted(EDependencyCategory::All, ShouldSortDependencyList); // Add package dependencies for (const TPair<FDependsNode*, FDependsNode::FPackageFlagSet>& Pair : PackageDependencies) { SourceNode->AddPackageDependencySet(Pair.Key, Pair.Value); } // Add searchable name node dependencies for (FDependsNode* DependsNode : SearchableNameNodes) { SourceNode->AddDependency(DependsNode, EDependencyCategory::SearchableName, EDependencyProperty::None); } }, ParallelForFlags)
7864 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DependencyGatheredData_AddReferencers)
7865 Перебор — for (FConstructData* ConstructData : ConstructDatas)
7867   Объявляет — FDependsNode* SourceNode = ConstructData->SourceNode;
7868   Объявляет — const FPackageDependencyMap& PackageDependencies = ConstructData->PackageDependencies;
7869   Объявляет — const FDependsNode::FDependsNodeList& SearchableNameNodes = ConstructData->SearchableNamesNodes;
7872   Перебор — for (const TPair<FDependsNode*, FDependsNode::FPackageFlagSet>& Pair : PackageDependencies)
7874     Объявляет — FDependsNode* DependsNode = Pair.Key;
7877     Вызывает DependsNode->SetIsReferencersSorted(false)
7878     Вызывает DependsNode->AddReferencer(SourceNode)
7882   Перебор — for (FDependsNode* DependsNode : SearchableNameNodes)
7885     Вызывает DependsNode->SetIsReferencersSorted(false)
7886     Вызывает DependsNode->AddReferencer(SourceNode)
7892 Вызывает ParallelFor(TEXT("DependencyGatheredData_SortNodes"), ModifiedDependNodes.GetMaxIndex(), 1, [&ModifiedDependNodes, bShouldSortReferencers = ShouldSortReferencers()] (int Index) { FSetElementId Id = FSetElementId::FromInteger(Index); if (!ModifiedDependNodes.IsValidId(Id)) { return; } FDependsNode* Node = ModifiedDependNodes.Get(Id); // Set AllowShrinking first so SetIsReferencersSorted will reduce our memory use if we have over allocated Node->SetAllowShrinking(true); Node->SetIsReferencersSorted(bShouldSortReferencers); }, ParallelForFlags)
```

<a id="sym-1175478"></a>

## UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered::__anon4346b7b43c02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7821 · function

```
UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered::__anon4346b7b43c02(FDependsNode* InDependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 7821–7833

```
7819 Захват лямбды — [SourceNode, &PackageDependencies]
7822 Если (!bDuplicate)
7825   Если (!PackageDependencies.Contains(InDependency))
7827     Объявляет — bool bOldAllowShrinking = InDependency->GetAllowShrinking();
7828     Вызывает InDependency->SetAllowShrinking(false)
7829     Вызывает InDependency->RemoveReferencer(SourceNode)
7830     Вызывает InDependency->SetAllowShrinking(bOldAllowShrinking)
```

<a id="sym-1175479"></a>

## UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered::__anon4346b7b43d02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7839 · function

```
UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered::__anon4346b7b43d02(int Index)
```

Лямбда AST · строки 7839–7860

```
7838 Захват лямбды — [ShouldSortDependencyList = ShouldSortDependencies(), &ConstructDatas]
7840 Объявляет — FConstructData* ConstructData = ConstructDatas[Index];
7841 Объявляет — FDependsNode* SourceNode = ConstructData->SourceNode;
7842 Объявляет — const FPackageDependencyMap& PackageDependencies = ConstructData->PackageDependencies;
7843 Объявляет — const FDependsNode::FDependsNodeList& SearchableNameNodes = ConstructData->SearchableNamesNodes;
7845 Вызывает SourceNode->ClearDependencies()
7846 Вызывает SourceNode->SetIsDependencyListSorted(EDependencyCategory::All, ShouldSortDependencyList)
7849 Перебор — for (const TPair<FDependsNode*, FDependsNode::FPackageFlagSet>& Pair : PackageDependencies)
7851   Вызывает SourceNode->AddPackageDependencySet(Pair.Key, Pair.Value)
7856 Перебор — for (FDependsNode* DependsNode : SearchableNameNodes)
7858   Вызывает SourceNode->AddDependency(DependsNode, EDependencyCategory::SearchableName, EDependencyProperty::None)
```

<a id="sym-1175480"></a>

## UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered::__anon4346b7b43e02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7894 · function

```
UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered::__anon4346b7b43e02(int Index)
```

Лямбда AST · строки 7894–7905

```
7893 Захват лямбды — [&ModifiedDependNodes, bShouldSortReferencers = ShouldSortReferencers()]
7895 Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
7896 Если (!ModifiedDependNodes.IsValidId(Id))
7898   Завершает вызов без значения
7900 Объявляет — FDependsNode* Node = ModifiedDependNodes.Get(Id);
7903 Вызывает Node->SetAllowShrinking(true)
7904 Вызывает Node->SetIsReferencersSorted(bShouldSortReferencers)
```

<a id="sym-1175481"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CookedPackageNamesWithoutAssetDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7908 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::CookedPackageNamesWithoutAssetDataGathered(Impl::FEventContext & EventContext,TRingBuffer<FString> & CookedPackageNamesWithoutAssetDataResults,Impl::FInterruptionContext & InOutInterruptionContext)
```

AST · строки 7908–7958

```
7911 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookedPackageNamesWithoutAssetDataGathered)
7913 Операция — struct FConfigValue { FConfigValue() { if (GConfig) { GConfig->GetBool(TEXT("AssetRegistry"), TEXT("LoadCookedPackagesWithoutAssetData"), bShouldProcess, GEngineIni); } } bool bShouldProcess = true; }
7925 Объявляет — static FConfigValue ShouldProcessCookedPackages;
7928 Если (ShouldProcessCookedPackages.bShouldProcess)
7930   Цикл с условием — while (CookedPackageNamesWithoutAssetDataResults.Num() > 0)
7934     Вызывает EventContext.RequiredLoads.Add(CookedPackageNamesWithoutAssetDataResults.PopFrontValue())
7938     Вызывает UE_LOGF(LogAssetRegistry, Warning, "CookedPackageNamesWithoutAssetDataGathered : Deprecated in 5.6 due to poor performance, will be removed in a future version, contact Epic if you need this functionality.")
7945   Если (InOutInterruptionContext.IsTimeSlicingEnabled())
7947     Вызывает InOutInterruptionContext.RequestEarlyExit()
7948     Завершает вызов без значения
7951 Иначе
7956   Вызывает CookedPackageNamesWithoutAssetDataResults.Empty()
```

<a id="sym-1175482"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CookedPackageNamesWithoutAssetDataGathered::FConfigValue::FConfigValue

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7915 · function

```
UE::AssetRegistry::FAssetRegistryImpl::CookedPackageNamesWithoutAssetDataGathered::FConfigValue::FConfigValue()
```

AST · строки 7915–7921

```
7917 Если (GConfig)
7919   Вызывает GConfig->GetBool(TEXT("AssetRegistry"), TEXT("LoadCookedPackagesWithoutAssetData"), bShouldProcess, GEngineIni)
```

<a id="sym-1175483"></a>

## UE::AssetRegistry::FAssetRegistryImpl::VerseFilesGathered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7960 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::VerseFilesGathered(Impl::FEventContext & EventContext,TRingBuffer<FName> & VerseResults,Impl::FInterruptionContext & InOutInterruptionContext)
```

AST · строки 7960–7977

```
7963 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(VerseFilesGathered)
7965 Цикл с условием — while (VerseResults.Num() > 0)
7967   Объявляет — FName VerseFilePath = VerseResults.PopFrontValue();
7969   Вызывает AddVerseFile(EventContext, VerseFilePath)
7972   Если (InOutInterruptionContext.ShouldExitEarly())
7974     Завершает вызов без значения
```

<a id="sym-1175484"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddEmptyPackage

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7979 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::AddEmptyPackage(FName PackageName)
```

Передаёт управление CachedEmptyPackages.Add с аргументами PackageName. Сам вызов записан как отдельная инструкция.

AST · строки 7979–7982

```
7981 Вызывает CachedEmptyPackages.Add(PackageName)
```

<a id="sym-1175485"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveEmptyPackage

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7984 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::RemoveEmptyPackage(FName PackageName)
```

AST · строки 7984–7987

```
7986 Возвращает CachedEmptyPackages.Remove(PackageName) > 0
```

<a id="sym-1175486"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddAssetPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7989 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::AddAssetPath(Impl::FEventContext & EventContext,FName PathToAdd)
```

AST · строки 7989–7995

```
7991 Возвращает CachedPathTree.CachePath(PathToAdd, [this, &EventContext](FName AddedPath) { EventContext.PathEvents.Emplace(AddedPath.ToString(), Impl::FEventContext::EEvent::Added); })
```

<a id="sym-1175487"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddAssetPath::__anon4346b7b43f02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7992 · function

```
UE::AssetRegistry::FAssetRegistryImpl::AddAssetPath::__anon4346b7b43f02(FName AddedPath)
```

Лямбда AST · строки 7992–7994

```
7991 Захват лямбды — [this, &EventContext]
7993 Вызывает EventContext.PathEvents.Emplace(AddedPath.ToString(), Impl::FEventContext::EEvent::Added)
```

<a id="sym-1175488"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 7997 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetPath(Impl::FEventContext & EventContext,FName PathToRemove,bool bEvenIfAssetsStillExist)
```

AST · строки 7997–8024

```
7999 Если (!bEvenIfAssetsStillExist)
8002   Объявляет — bool bHasAsset = false;
8003   Вызывает EnumerateAssetsByPathNoTags(PathToRemove, [&bHasAsset](const FAssetData&) { bHasAsset = true; return false; }, true /* bRecursive */, false /* bIncludeOnlyOnDiskAssets */)
8010   Обновляет bHasAsset операцией |= с CachedVerseFilesByPath.Contains(PathToRemove)
8012   Если (bHasAsset)
8015     Возвращает false
8019 Вызывает CachedPathTree.RemovePath(PathToRemove, [this, &EventContext](FName RemovedPath) { EventContext.PathEvents.Emplace(RemovedPath.ToString(), Impl::FEventContext::EEvent::Removed); })
8023 Возвращает true
```

<a id="sym-1175489"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetPath::__anon4346b7b44002

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8004 · function

```
UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetPath::__anon4346b7b44002(const FAssetData&)
```

Лямбда AST · строки 8004–8007

```
8003 Захват лямбды — [&bHasAsset]
8005 Записывает в bHasAsset значение true
8006 Возвращает false
```

<a id="sym-1175490"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetPath::__anon4346b7b44102

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8020 · function

```
UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetPath::__anon4346b7b44102(FName RemovedPath)
```

Лямбда AST · строки 8020–8022

```
8019 Захват лямбды — [this, &EventContext]
8021 Вызывает EventContext.PathEvents.Emplace(RemovedPath.ToString(), Impl::FEventContext::EEvent::Removed)
```

<a id="sym-1175491"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8026 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::AddAssetData(Impl::FEventContext & EventContext,FAssetData * AssetData)
```

AST · строки 8026–8070

```
8028 Ветка препроцессора — #if WITH_EDITOR
8030   Если (AssetData->IsRedirector())
8032     Объявляет — FString RedirectDestinationString;
8033     Вызывает AssetData->GetTagValue(UE::AssetRegistry::Impl::DestinationObjectFName, RedirectDestinationString)
8034     Объявляет — FSoftObjectPath RedirectDestination = RedirectDestinationString;
8035     Если (!RedirectDestination.IsNull())
8037       Вызывает GRedirectCollector.AddAssetPathRedirection(AssetData->GetSoftObjectPath(), RedirectDestination)
8042 Вызывает State.AddAssetData(AssetData)
8044 Если (!ShouldSkipAsset(AssetData->AssetClassPath, AssetData->PackageFlags))
8046   Вызывает EventContext.AssetEvents.Emplace(*AssetData, Impl::FEventContext::EEvent::Added)
8050 Если (ClassGeneratorNames.Contains(AssetData->AssetClassPath))
8052   Объявляет — const FString GeneratedClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
8053   Объявляет — const FString ParentClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
8054   Если (!GeneratedClass.IsEmpty() && !ParentClass.IsEmpty() && GeneratedClass != TEXTVIEW("None") && ParentClass != TEXTVIEW("None"))
8056     Объявляет — const FTopLevelAssetPath SavedGeneratedClassPathName(GeneratedClass);
8057     Объявляет — const FTopLevelAssetPath GeneratedClassPathName(AssetData->PackageName, SavedGeneratedClassPathName.GetAssetName());
8058     Объявляет — const FTopLevelAssetPath ParentClassPathName(ParentClass);
8059     Если (ensureAlwaysMsgf(!GeneratedClassPathName.IsNull() && !ParentClassPathName.IsNull(), TEXT("Short class names used in AddAssetData: GeneratedClass=%s, ParentClass=%s. Short class names in these tags on the Blueprint class should have been converted to path names."), *GeneratedClass, *ParentClass))
8063       Вызывает AddCachedBPClassParent(GeneratedClassPathName, ParentClassPathName)
8066       Записывает в TempCachedInheritanceBuffer.bDirty значение true
```

<a id="sym-1175492"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdateAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8072 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::UpdateAssetData(Impl::FEventContext & EventContext,FAssetData * AssetData,FAssetData && NewAssetData,bool bKeepDeletedTags)
```

AST · строки 8072–8180

```
8076 Если (ClassGeneratorNames.Contains(AssetData->AssetClassPath))
8078   Объявляет — const FString OldGeneratedClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
8079   Объявляет — const FString OldParentClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
8080   Объявляет — const FString NewGeneratedClass = NewAssetData.GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
8081   Объявляет — const FString NewParentClass = NewAssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
8082   Если (OldGeneratedClass != NewGeneratedClass || OldParentClass != NewParentClass)
8084     Если (!OldGeneratedClass.IsEmpty() && OldGeneratedClass != TEXTVIEW("None"))
8086       Объявляет — const FTopLevelAssetPath OldGeneratedClassName(OldGeneratedClass);
8087       Если (ensureAlwaysMsgf(!OldGeneratedClassName.IsNull(), TEXT("Short class name used: OldGeneratedClass=%s. Short class names in tags on the Blueprint class should have been converted to path names."), *OldGeneratedClass))
8091         Вызывает CachedBPInheritanceMap.Remove(OldGeneratedClassName)
8094         Записывает в TempCachedInheritanceBuffer.bDirty значение true
8098     Если (!NewGeneratedClass.IsEmpty() && !NewParentClass.IsEmpty() && NewGeneratedClass != TEXTVIEW("None") && NewParentClass != TEXTVIEW("None"))
8100       Объявляет — const FTopLevelAssetPath NewGeneratedClassName(NewGeneratedClass);
8101       Объявляет — const FTopLevelAssetPath NewParentClassName(NewParentClass);
8102       Если (ensureAlwaysMsgf(!NewGeneratedClassName.IsNull() && !NewParentClassName.IsNull(), TEXT("Short class names used in AddAssetData: GeneratedClass=%s, ParentClass=%s. Short class names in these tags on the Blueprint class should have been converted to path names."), *NewGeneratedClass, *NewParentClass))
8106         Вызывает AddCachedBPClassParent(NewGeneratedClassName, NewParentClassName)
8110       Записывает в TempCachedInheritanceBuffer.bDirty значение true
8115 Если (bKeepDeletedTags)
8117   Объявляет — TOptional<FAssetDataTagMap> UpdatedTags;
8118   Вызывает AssetData->TagsAndValues.ForEach([&NewAssetData, &UpdatedTags](const TPair<FName, FAssetTagValueRef>& TagPair) { if (UpdatedTags) { if (!UpdatedTags->Contains(TagPair.Key)) { UpdatedTags->Add(TagPair.Key, TagPair.Value.GetStorageString()); } } else { if (!NewAssetData.TagsAndValues.Contains(TagPair.Key)) { UpdatedTags.Emplace(NewAssetData.TagsAndValues.CopyMap()); UpdatedTags->Add(TagPair.Key, TagPair.Value.GetStorageString()); } } })
8136   Если (UpdatedTags)
8138     Записывает в NewAssetData.TagsAndValues значение FAssetDataTagMapSharedView(MoveTemp(*UpdatedTags))
8142 Ветка препроцессора — #if WITH_EDITOR
8144   Если (AssetData->IsRedirector() || NewAssetData.IsRedirector())
8146     Объявляет — FSoftObjectPath OldSource = AssetData->GetSoftObjectPath();
8147     Объявляет — FSoftObjectPath NewSource = NewAssetData.GetSoftObjectPath();
8148     Объявляет — FSoftObjectPath OldTarget;
8149     Объявляет — FSoftObjectPath NewTarget;
8150     Если (AssetData->IsRedirector())
8152       Объявляет — FString TargetString;
8153       Вызывает AssetData->GetTagValue(UE::AssetRegistry::Impl::DestinationObjectFName, TargetString)
8154       Записывает в OldTarget значение TargetString
8156     Если (NewAssetData.IsRedirector())
8158       Объявляет — FString TargetString;
8159       Вызывает NewAssetData.GetTagValue(UE::AssetRegistry::Impl::DestinationObjectFName, TargetString)
8160       Записывает в NewTarget значение TargetString
8162     Если (OldSource != NewSource && OldTarget.IsValid())
8164       Вызывает GRedirectCollector.RemoveAssetPathRedirection(OldSource)
8166     Если (NewTarget.IsValid())
8168       Вызывает GRedirectCollector.AddAssetPathRedirection(NewSource, NewTarget)
8173 Объявляет — bool bModified;
8174 Вызывает State.UpdateAssetData(AssetData, MoveTemp(NewAssetData), &bModified)
8176 Если (bModified && !ShouldSkipAsset(AssetData->AssetClassPath, AssetData->PackageFlags))
8178   Вызывает EventContext.AssetEvents.Emplace(*AssetData, Impl::FEventContext::EEvent::Updated)
```

<a id="sym-1175493"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdateAssetData::__anon4346b7b44202

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8119 · function

```
UE::AssetRegistry::FAssetRegistryImpl::UpdateAssetData::__anon4346b7b44202(const TPair<FName, FAssetTagValueRef>& TagPair)
```

Лямбда AST · строки 8119–8135

```
8118 Захват лямбды — [&NewAssetData, &UpdatedTags]
8120 Если (UpdatedTags)
8122   Если (!UpdatedTags->Contains(TagPair.Key))
8124     Вызывает UpdatedTags->Add(TagPair.Key, TagPair.Value.GetStorageString())
8127 Иначе
8129   Если (!NewAssetData.TagsAndValues.Contains(TagPair.Key))
8131     Вызывает UpdatedTags.Emplace(NewAssetData.TagsAndValues.CopyMap())
8132     Вызывает UpdatedTags->Add(TagPair.Key, TagPair.Value.GetStorageString())
```

<a id="sym-1175494"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddNonOverlappingTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8182 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::AddNonOverlappingTags(Impl::FEventContext & EventContext,FAssetData & ExistingAssetData,const FAssetData & NewAssetData)
```

AST · строки 8182–8194

```
8185 Объявляет — TOptional<FAssetDataTagMap> ModifiedTags = Utils::AddNonOverlappingTags(ExistingAssetData, NewAssetData);
8186 Если (ModifiedTags)
8188   Вызывает State.SetTagsOnExistingAsset(&ExistingAssetData, MoveTemp(*ModifiedTags))
8189   Если (!ShouldSkipAsset(ExistingAssetData.AssetClassPath, ExistingAssetData.PackageFlags))
8191     Вызывает EventContext.AssetEvents.Emplace(ExistingAssetData, Impl::FEventContext::EEvent::Updated)
```

<a id="sym-1175495"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8196 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetData(Impl::FEventContext & EventContext,FAssetData * AssetData)
```

AST · строки 8196–8203

```
8198 Если (!ensure(AssetData))
8200   Возвращает false
8202 Возвращает RemoveAssetDatas(EventContext, { &AssetData, 1 })
```

<a id="sym-1175496"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8205 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetDatas(Impl::FEventContext & EventContext,TArrayView<FAssetData * > AssetDatas)
```

AST · строки 8205–8268

```
8207 Ветка препроцессора — #if WITH_EDITOR
8208   Объявляет — TArray<FSoftObjectPath, TInlineAllocator<1>> RedirectSources;
8209   Вызывает RedirectSources.Reserve(AssetDatas.Num())
8212 Перебор — for (FAssetData* AssetData : AssetDatas)
8214   Если (!ShouldSkipAsset(AssetData->AssetClassPath, AssetData->PackageFlags))
8216     Вызывает EventContext.AssetEvents.Emplace(*AssetData, Impl::FEventContext::EEvent::Removed)
8219   Ветка препроцессора — #if WITH_EDITOR
8223     Объявляет — FSoftObjectPath RedirectSource = AssetData->IsRedirector() ? AssetData->GetSoftObjectPath() : FSoftObjectPath();
8224     Вызывает RedirectSources.Add(RedirectSource)
8228   Если (ClassGeneratorNames.Contains(AssetData->AssetClassPath))
8230     Объявляет — const FString OldGeneratedClass = AssetData->GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
8231     Если (!OldGeneratedClass.IsEmpty() && OldGeneratedClass != TEXTVIEW("None"))
8233       Объявляет — const FTopLevelAssetPath OldGeneratedClassPathName(FPackageName::ExportTextPathToObjectPath(OldGeneratedClass));
8234       Если (ensureAlwaysMsgf(!OldGeneratedClassPathName.IsNull(), TEXT("Short class name used: OldGeneratedClass=%s"), *OldGeneratedClass))
8237         Вызывает CachedBPInheritanceMap.Remove(OldGeneratedClassPathName)
8240         Записывает в TempCachedInheritanceBuffer.bDirty значение true
8246 Объявляет — TBitArray<FDefaultBitArrayAllocator> bRemoved;
8247 Объявляет — TBitArray<FDefaultBitArrayAllocator> bRemovedDependencyData;
8248 Вызывает bRemoved.SetNumUninitialized(AssetDatas.Num())
8249 Вызывает bRemovedDependencyData.SetNumUninitialized(AssetDatas.Num())
8250 Вызывает State.RemoveAssetDatas(AssetDatas, true /* bRemoveDependencyData */, bRemoved, bRemovedDependencyData)
8252 Ветка препроцессора — #if WITH_EDITOR
8253   Цикл — for (TBitArray<FDefaultBitArrayAllocator>::FConstIterator It(bRemoved); It; ++It)
8255     Если (It.GetValue())
8258       Объявляет — FSoftObjectPath& RedirectSource = RedirectSources[It.GetIndex()];
8259       Если (RedirectSource.IsValid())
8261         Вызывает GRedirectCollector.RemoveAssetPathRedirection(RedirectSource)
8267 Возвращает bRemoved.Contains(true)
```

<a id="sym-1175497"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemovePackageData

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8270 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::RemovePackageData(Impl::FEventContext & EventContext,const FName PackageName)
```

AST · строки 8270–8315

```
8273 Объявляет — TArray<FAssetData*, TInlineAllocator<1>> PackageAssets;
8274 Вызывает State.EnumerateMutableAssetsByPackageName(PackageName, [&PackageAssets](FAssetData* AssetData) { PackageAssets.Add(AssetData); return true; })
8280 Если (PackageAssets.Num() > 0)
8282   Объявляет — FAssetIdentifier PackageAssetIdentifier(PackageName);
8285   Объявляет — TArray<TPair<FAssetIdentifier, FDependsNode::FPackageFlagSet>> PackageReferencers;
8287   Объявляет — FDependsNode** FoundPtr = State.CachedDependsNodes.Find(PackageAssetIdentifier);
8288   Объявляет — FDependsNode* DependsNode = FoundPtr ? *FoundPtr : nullptr;
8289   Если (DependsNode)
8291     Вызывает DependsNode->GetPackageReferencers(PackageReferencers)
8295   Перебор — for (FAssetData* PackageAsset : PackageAssets)
8297     Вызывает RemoveAssetData(EventContext, PackageAsset)
8301   Если (PackageReferencers.Num())
8303     Объявляет — FDependsNode* NewNode = State.CreateOrFindDependsNode(PackageAssetIdentifier);
8304     Перебор — for (TPair<FAssetIdentifier, FDependsNode::FPackageFlagSet>& Pair : PackageReferencers)
8306       Объявляет — FDependsNode* ReferencerNode = State.CreateOrFindDependsNode(Pair.Key);
8307       Если (ReferencerNode != nullptr)
8309         Вызывает ReferencerNode->AddPackageDependencySet(NewNode, Pair.Value)
8310         Вызывает NewNode->AddReferencer(ReferencerNode)
```

<a id="sym-1175498"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemovePackageData::__anon4346b7b44302

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8275 · function

```
UE::AssetRegistry::FAssetRegistryImpl::RemovePackageData::__anon4346b7b44302(FAssetData* AssetData)
```

Лямбда AST · строки 8275–8278

```
8274 Захват лямбды — [&PackageAssets]
8276 Вызывает PackageAssets.Add(AssetData)
8277 Возвращает true
```

<a id="sym-1175499"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddVerseFile

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8317 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::AddVerseFile(Impl::FEventContext & EventContext,FName VerseFilePathToAdd)
```

AST · строки 8317–8332

```
8319 Объявляет — bool bAlreadyExists = false;
8320 Вызывает CachedVerseFiles.Add(VerseFilePathToAdd, &bAlreadyExists)
8321 Если (!bAlreadyExists)
8323   Объявляет — FName VerseDirectoryPath(FPathViews::GetPath(WriteToString<256>(VerseFilePathToAdd)));
8326   Вызывает AddPath(EventContext, WriteToString<256>(VerseDirectoryPath))
8328   Объявляет — TArray<FName>& FilePathsArray = CachedVerseFilesByPath.FindOrAdd(VerseDirectoryPath);
8329   Вызывает FilePathsArray.Add(VerseFilePathToAdd)
8330   Вызывает EventContext.VerseEvents.Emplace(VerseFilePathToAdd, Impl::FEventContext::EEvent::Added)
```

<a id="sym-1175500"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveVerseFile

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8334 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::RemoveVerseFile(Impl::FEventContext & EventContext,FName VerseFilePathToRemove)
```

AST · строки 8334–8353

```
8336 Если (CachedVerseFiles.Remove(VerseFilePathToRemove))
8338   Объявляет — FName VerseDirectoryPath(FPathViews::GetPath(WriteToString<256>(VerseFilePathToRemove)));
8339   Объявляет — TArray<FName>* FilePathsArray = CachedVerseFilesByPath.Find(VerseDirectoryPath);
8340   Если (ensure(FilePathsArray))
8342     Вызывает FilePathsArray->Remove(VerseFilePathToRemove)
8343     Если (FilePathsArray->IsEmpty())
8345       Вызывает CachedVerseFilesByPath.Remove(VerseDirectoryPath)
8348       Вызывает RemoveAssetPath(EventContext, VerseDirectoryPath)
8351   Вызывает EventContext.VerseEvents.Emplace(VerseFilePathToRemove, Impl::FEventContext::EEvent::Removed)
```

<a id="sym-1175501"></a>

## UAssetRegistryImpl::OnDirectoryChanged

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8359 · function

```
void UAssetRegistryImpl::OnDirectoryChanged(const TArray<FFileChangeData> & FileChanges)
```

AST · строки 8359–8432

```
8361 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetRegistryImpl::OnDirectoryChanged)
8363 Объявляет — double StartTime = FPlatformTime::Seconds();
8367 Объявляет — TArray<FFileChangeData> FileChangesProcessed(FileChanges);
8369 Цикл — for (int32 FileEntryIndex = 0; FileEntryIndex < FileChangesProcessed.Num(); FileEntryIndex++)
8371   Если (FileChangesProcessed[FileEntryIndex].Action == FFileChangeData::FCA_Added)
8374     Объявляет — const FString& FilenameToCompare = FileChangesProcessed[FileEntryIndex].Filename;
8375     Цикл — for (int32 SearchIndex = FileEntryIndex - 1; SearchIndex >= 0; SearchIndex--)
8377       Если (FileChangesProcessed[SearchIndex].Action == FFileChangeData::FCA_Removed && FileChangesProcessed[SearchIndex].Filename == FilenameToCompare)
8381         Записывает в FileChangesProcessed[FileEntryIndex].Action значение FFileChangeData::FCA_Modified
8384         Вызывает FileChangesProcessed.RemoveAt(SearchIndex)
8385         Операция — FileEntryIndex--
8386         Выходит из ближайшего цикла или switch — break;
8394 Объявляет — TStringBuilder<256> MountPointPackageName;
8395 Объявляет — TStringBuilder<256> MountPointFilePath;
8396 Объявляет — TStringBuilder<256> RelativePath;
8397 Цикл — for (int32 FileEntryIndex = FileChangesProcessed.Num() - 1; FileEntryIndex >= 0; FileEntryIndex--)
8399   Объявляет — FFileChangeData& Data = FileChangesProcessed[FileEntryIndex];
8400   Если (Data.Action != FFileChangeData::FCA_RescanRequired && !FPackageName::TryGetMountPointForPath( Data.Filename, MountPointPackageName, MountPointFilePath, RelativePath))
8403     Вызывает FileChangesProcessed.RemoveAt(FileEntryIndex)
8408 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
8409 Объявляет — bool bInitialSearchStarted;
8410 Объявляет — bool bInitialSearchCompleted;
8411 Объявляет — bool bAdditionalMountSearchInProgress;
8413 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
8414 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
8415 Записывает в bInitialSearchStarted значение GuardedData.IsInitialSearchStarted()
8416 Записывает в bInitialSearchCompleted значение GuardedData.IsInitialSearchCompleted()
8417 Записывает в bAdditionalMountSearchInProgress значение GuardedData.IsAdditionalMountSearchInProgress()
8418 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
8419 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
8420 Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
8421 Вызывает GuardedData.OnDirectoryChanged(InterfaceScopeLock, EventContext, InheritanceContext, FileChangesProcessed)
8423 Вызывает Broadcast(EventContext)
8425 Вызывает FTelemetryRouter::Get().ProvideTelemetry<UE::Telemetry::AssetRegistry::FDirectoryWatcherUpdateTelemetry>({ FileChanges, FPlatformTime::Seconds() - StartTime, bInitialSearchStarted, bInitialSearchCompleted, bAdditionalMountSearchInProgress, })
```

<a id="sym-1175502"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryChanged

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8437 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryChanged(FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,TArray<FFileChangeData> & FileChangesProcessed)
```

AST · строки 8437–8613

```
8440 Объявляет — TArray<FString> NewDirs;
8441 Объявляет — TArray<FString> NewFiles;
8442 Объявляет — TArray<FString> ModifiedFiles;
8443 Цикл — for (int32 FileIdx = 0; FileIdx < FileChangesProcessed.Num(); ++FileIdx)
8445   Если (FileChangesProcessed[FileIdx].Action == FFileChangeData::FCA_RescanRequired)
8447     Если (bInitialSearchStarted && !IsInitialSearchCompleted())
8450       Вызывает UE_LOGF(LogAssetRegistry, Log, "FAssetRegistry ignoring rescan request for %ls during startup", *FileChangesProcessed[FileIdx].Filename)
8452     Иначе
8454       Вызывает OnDirectoryRescanRequired(ScopeLock, EventContext, InheritanceContext, FileChangesProcessed[FileIdx].Filename, FileChangesProcessed[FileIdx].TimeStamp)
8458     Переходит к следующей итерации — continue;
8460   Объявляет — FString LongPackageName;
8461   Объявляет — const FString File = FString(FileChangesProcessed[FileIdx].Filename);
8462   Объявляет — const bool bIsPackageFile = FPackageName::IsPackageExtension(*FPaths::GetExtension(File, true));
8463   Объявляет — const bool bIsValidPackageName = FPackageName::TryConvertFilenameToLongPackageName( File, LongPackageName, /*OutFailureReason*/ nullptr, /* Verse files can be of the wildcard pattern `*.*.verse`. */ FAssetDataGatherer::IsVerseFile(File) && !bIsPackageFile ? FPackageName::EConvertFlags::AllowDots : FPackageName::EConvertFlags::None);
8469   Объявляет — const bool bIsValidPackage = bIsPackageFile && bIsValidPackageName;
8471   Если (bIsValidPackage)
8473     Объявляет — FName LongPackageFName(*LongPackageName);
8475     Объявляет — bool bAddedOrCreated = false;
8476     Выбор ветви — switch (FileChangesProcessed[FileIdx].Action)
8478       Ветка FFileChangeData::FCA_Added
8480         Вызывает NewFiles.AddUnique(File)
8481         Записывает в bAddedOrCreated значение true
8482         Вызывает UE_LOGF(LogAssetRegistry, Verbose, "File was added to content directory: %ls", *File)
8483         Выходит из ближайшего цикла или switch — break;
8485       Ветка FFileChangeData::FCA_Modified
8487         Вызывает ModifiedFiles.AddUnique(File)
8488         Записывает в bAddedOrCreated значение true
8489         Вызывает UE_LOGF(LogAssetRegistry, Verbose, "File changed in content directory: %ls", *File)
8490         Выходит из ближайшего цикла или switch — break;
8492       Ветка FFileChangeData::FCA_Removed
8494         Вызывает RemovePackageData(EventContext, LongPackageFName)
8497         Вызывает RemoveEmptyPackage(LongPackageFName)
8498         Вызывает UE_LOGF(LogAssetRegistry, Verbose, "File was removed from content directory: %ls", *File)
8499         Выходит из ближайшего цикла или switch — break;
8501     Если (bAddedOrCreated && CachedEmptyPackages.Contains(LongPackageFName))
8503       Вызывает UE_LOGF(LogAssetRegistry, Warning, "%ls: package was marked as deleted in editor, but has been modified on disk. It will once again be returned from AssetRegistry queries.", *File)
8505       Вызывает RemoveEmptyPackage(LongPackageFName)
8508   Иначе
8508     Если (bIsValidPackageName)
8511       Если (FAssetDataGatherer::IsVerseFile(File))
8513         Выбор ветви — switch (FileChangesProcessed[FileIdx].Action)
8515           Ветка FFileChangeData::FCA_Added
8517             Вызывает NewFiles.AddUnique(File)
8518             Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Verse file was added to content directory: %ls", *File)
8519             Выходит из ближайшего цикла или switch — break;
8521           Ветка FFileChangeData::FCA_Modified
8523             Выходит из ближайшего цикла или switch — break;
8525           Ветка FFileChangeData::FCA_Removed
8526             Вызывает RemoveVerseFile(EventContext, FName(WriteToString<256>(LongPackageName, FPathViews::GetExtension(File, /*bIncludeDot*/ true))))
8527             Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Verse file was removed from content directory: %ls", *File)
8528             Выходит из ближайшего цикла или switch — break;
8531       Иначе
8535         Выбор ветви — switch (FileChangesProcessed[FileIdx].Action)
8537           Ветка FFileChangeData::FCA_Added
8539             Если (FPaths::DirectoryExists(File))
8541               Вызывает NewDirs.Add(File)
8542               Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Directory was added to content directory: %ls", *File)
8544             Выходит из ближайшего цикла или switch — break;
8546           Ветка FFileChangeData::FCA_Removed
8548             Объявляет — FName Path(UE::String::RemoveFromEnd(FStringView(LongPackageName), TEXTVIEW("/")));
8549             Вызывает RemoveAssetPath(EventContext, Path)
8550             Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Directory was removed from content directory: %ls", *File)
8551             Выходит из ближайшего цикла или switch — break;
8553           Ветка default
8554             Выходит из ближайшего цикла или switch — break;
8559   Ветка препроцессора — #if WITH_EDITOR
8560     Если (bIsValidPackageName)
8563       Объявляет — FString ParentDirectory = UE::AssetRegistry::CreateStandardFilename(FPaths::GetPath(File));
8564       Объявляет — TArray<FName, TInlineAllocator<1>> WatcherPackageNames;
8565       Цикл с условием — while (!ParentDirectory.IsEmpty())
8567         Объявляет — TSet<FName>* PackagesWatchingThisDirectory = PackagesWatchingDirectory.Find(ParentDirectory);
8568         Если (PackagesWatchingThisDirectory)
8570           Перебор — for (FName PackageWatchingThisDirectory : *PackagesWatchingThisDirectory)
8572             Вызывает WatcherPackageNames.Add(PackageWatchingThisDirectory)
8575         Объявляет — FString NewParentDirectory = FPaths::GetPath(ParentDirectory);
8576         Если (ParentDirectory == NewParentDirectory)
8578           Выходит из ближайшего цикла или switch — break;
8580         Записывает в ParentDirectory значение MoveTemp(NewParentDirectory)
8582       Вызывает Algo::Sort(WatcherPackageNames, FNameFastLess())
8583       Вызывает WatcherPackageNames.SetNum(Algo::Unique(WatcherPackageNames))
8585       Перебор — for (FName WatcherPackageName : WatcherPackageNames)
8588         Вызывает ModifiedFiles.AddUnique(WatcherPackageName.ToString())
8595 Если (NewFiles.Num() || NewDirs.Num())
8597   Если (GlobalGatherer.IsValid())
8599     Перебор — for (FString& NewDir : NewDirs)
8601       Вызывает GlobalGatherer->OnDirectoryCreated(NewDir)
8603     Вызывает GlobalGatherer->OnFilesCreated(NewFiles)
8604     Если (GlobalGatherer->IsSynchronous())
8606       Объявляет — Impl::FScanPathContext Context(EventContext, InheritanceContext, NewDirs, NewFiles, UE::AssetRegistry::EScanFlags::None, nullptr /* OutFoundAssets */);
8608       Вызывает ScanPathsSynchronous(&ScopeLock, Context)
8612 Вызывает ScanModifiedAssetFiles(ScopeLock, EventContext, InheritanceContext, ModifiedFiles, UE::AssetRegistry::EScanFlags::None)
```

<a id="sym-1175503"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8615 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired(FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,FString & DirPath,int64 BeforeTimeStamp)
```

AST · строки 8615–8758

```
8618 Объявляет — TArray<TPair<FString,FString>> DirPathsAndPackageNames;
8619 Объявляет — FString DirPathAsPackageName;
8620 Объявляет — FString NormalizedDirPath = UE::AssetRegistry::CreateStandardFilename(DirPath);
8621 Если (FPackageName::TryConvertFilenameToLongPackageName(NormalizedDirPath, DirPathAsPackageName))
8623   Вызывает DirPathsAndPackageNames.Emplace(DirPath, MoveTemp(DirPathAsPackageName))
8625 Иначе
8627   Объявляет — TArray<FString> ContentRoots;
8628   Вызывает FPackageName::QueryRootContentPaths(ContentRoots)
8629   Объявляет — TStringBuilder<64> UnusedPackageName;
8630   Объявляет — TStringBuilder<256> MountedFilePath;
8631   Объявляет — TStringBuilder<16> UnusedRelPath;
8632   Перебор — for (FString& MountedLongPackageName : ContentRoots)
8634     Если (FPackageName::TryGetMountPointForPath(MountedLongPackageName, UnusedPackageName, MountedFilePath, UnusedRelPath))
8636       Объявляет — FString NormalizeMountedFilePath = UE::AssetRegistry::CreateStandardFilename(MountedFilePath);
8637       Если (FPaths::IsUnderDirectory(NormalizeMountedFilePath, NormalizedDirPath))
8639         Вызывает DirPathsAndPackageNames.Emplace(MoveTemp(NormalizeMountedFilePath), MoveTemp(MountedLongPackageName))
8644 Если (DirPathsAndPackageNames.IsEmpty())
8646   Завершает вызов без значения
8649 Операция — struct FDirectoryResults { TArray<FString> NewFiles; TArray<FString> ModifiedFiles; TSet<FName> RemovedLongPackageNames; }
8655 Объявляет — int32 NumDirs = DirPathsAndPackageNames.Num();
8656 Объявляет — TArray<FDirectoryResults> Results;
8657 Вызывает Results.SetNum(NumDirs)
8658 Объявляет — FDateTime BeforeDateTime = FDateTime::FromUnixTimestamp(BeforeTimeStamp);
8660 Цикл — for (int32 DirIndex = 0; DirIndex < NumDirs; ++DirIndex)
8662   Объявляет — FString& PackageNamePath = DirPathsAndPackageNames[DirIndex].Value;
8663   Объявляет — FDirectoryResults& Result = Results[DirIndex];
8664   Вызывает EnumerateAssetsByPathNoTags(*PackageNamePath, [&Result](const FAssetData& AssetData) { Result.RemovedLongPackageNames.Add(AssetData.PackageName); return true; }, true /* bRecursive */, true /* bIncludeOnlyOnDiskAssets */)
8671 Вызывает ParallelFor(NumDirs, [this, &DirPathsAndPackageNames, &Results, &BeforeDateTime](int32 DirIndex) { FDirectoryResults& Result = Results[DirIndex]; TPair<FString, FString>& Pair = DirPathsAndPackageNames[DirIndex]; FString& LocalPath = Pair.Key; FString& PackageNamePath = Pair.Value; FPackageName::IteratePackagesInDirectory(LocalPath, [&LocalPath, &PackageNamePath, &BeforeDateTime, &Result] (const TCHAR* Filename, const FFileStatData& StatData) { // Convert Filename to a PackagePath. We know the base dir so its faster to use that than FPackageName // which has to scan all mount dirs FStringView RelPath; FString NormalizedFilename = UE::AssetRegistry::CreateStandardFilename(FStringView(Filename)); if (!FPathViews::TryMakeChildPathRelativeTo(NormalizedFilename, LocalPath, RelPath)) { return true; } const bool bIsPackageFile = FPackageName::IsPackageExtension( *FString(FPathViews::GetExtension(RelPath, true /* bIncludeDot */))); RelPath = FPathViews::GetBaseFilenameWithPath(RelPath); TStringBuilder<256> FilePackagePath; FilePackagePath << PackageNamePath; FPathViews::AppendPath(FilePackagePath, RelPath); for (int32 Index = 0; Index < FilePackagePath.Len(); ++Index) { TCHAR& Char = FilePackagePath.GetData()[Index]; if (Char == '\\') { Char = '/'; } } const bool bIsValidPackageName = FPackageName::IsValidTextForLongPackageName(FilePackagePath); if (!bIsPackageFile || !bIsValidPackageName) { return true; } if (StatData.CreationTime > BeforeDateTime) { Result.NewFiles.Add(NormalizedFilename); } else if (StatData.ModificationTime > BeforeDateTime) { Result.ModifiedFiles.Add(NormalizedFilename); } Result.RemovedLongPackageNames.Remove(FName(FilePackagePath.ToView())); return true; }); })
8724 Объявляет — TArray<FName> FinalRemovedLongPackageNames;
8725 Объявляет — FDirectoryResults& FinalResult = Results[0];
8726 Вызывает FinalRemovedLongPackageNames.Append(FinalResult.RemovedLongPackageNames.Array())
8727 Цикл — for (int32 DirIndex = 1; DirIndex < NumDirs; ++DirIndex)
8729   Объявляет — FDirectoryResults& ResultToMerge = Results[DirIndex];
8730   Вызывает FinalResult.NewFiles.Append(MoveTemp(ResultToMerge.NewFiles))
8731   Вызывает FinalResult.ModifiedFiles.Append(MoveTemp(ResultToMerge.ModifiedFiles))
8732   Вызывает FinalRemovedLongPackageNames.Append(ResultToMerge.RemovedLongPackageNames.Array())
8735 Перебор — for (FName LongPackageName : FinalRemovedLongPackageNames)
8738   Вызывает RemovePackageData(EventContext, LongPackageName)
8741   Вызывает RemoveEmptyPackage(LongPackageName)
8743 Если (FinalResult.NewFiles.Num())
8745   Если (GlobalGatherer.IsValid())
8747     Вызывает GlobalGatherer->OnFilesCreated(FinalResult.NewFiles)
8748     Если (GlobalGatherer->IsSynchronous())
8750       Объявляет — TArray<FString> UnusedNewDirs;
8751       Объявляет — Impl::FScanPathContext Context(EventContext, InheritanceContext, UnusedNewDirs, FinalResult.NewFiles, UE::AssetRegistry::EScanFlags::None, nullptr /* OutFoundAssets */);
8753       Вызывает ScanPathsSynchronous(&ScopeLock, Context)
8757 Вызывает ScanModifiedAssetFiles(ScopeLock, EventContext, InheritanceContext, FinalResult.ModifiedFiles, UE::AssetRegistry::EScanFlags::None)
```

<a id="sym-1175504"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired::__anon4346b7b44402

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8665 · function

```
UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired::__anon4346b7b44402(const FAssetData& AssetData)
```

Лямбда AST · строки 8665–8668

```
8664 Захват лямбды — [&Result]
8666 Вызывает Result.RemovedLongPackageNames.Add(AssetData.PackageName)
8667 Возвращает true
```

<a id="sym-1175505"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired::__anon4346b7b44502

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8672 · function

```
UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired::__anon4346b7b44502(int32 DirIndex)
```

Лямбда AST · строки 8672–8722

```
8671 Захват лямбды — [this, &DirPathsAndPackageNames, &Results, &BeforeDateTime]
8673 Объявляет — FDirectoryResults& Result = Results[DirIndex];
8674 Объявляет — TPair<FString, FString>& Pair = DirPathsAndPackageNames[DirIndex];
8675 Объявляет — FString& LocalPath = Pair.Key;
8676 Объявляет — FString& PackageNamePath = Pair.Value;
8678 Вызывает FPackageName::IteratePackagesInDirectory(LocalPath, [&LocalPath, &PackageNamePath, &BeforeDateTime, &Result] (const TCHAR* Filename, const FFileStatData& StatData) { // Convert Filename to a PackagePath. We know the base dir so its faster to use that than FPackageName // which has to scan all mount dirs FStringView RelPath; FString NormalizedFilename = UE::AssetRegistry::CreateStandardFilename(FStringView(Filename)); if (!FPathViews::TryMakeChildPathRelativeTo(NormalizedFilename, LocalPath, RelPath)) { return true; } const bool bIsPackageFile = FPackageName::IsPackageExtension( *FString(FPathViews::GetExtension(RelPath, true /* bIncludeDot */))); RelPath = FPathViews::GetBaseFilenameWithPath(RelPath); TStringBuilder<256> FilePackagePath; FilePackagePath << PackageNamePath; FPathViews::AppendPath(FilePackagePath, RelPath); for (int32 Index = 0; Index < FilePackagePath.Len(); ++Index) { TCHAR& Char = FilePackagePath.GetData()[Index]; if (Char == '\\') { Char = '/'; } } const bool bIsValidPackageName = FPackageName::IsValidTextForLongPackageName(FilePackagePath); if (!bIsPackageFile || !bIsValidPackageName) { return true; } if (StatData.CreationTime > BeforeDateTime) { Result.NewFiles.Add(NormalizedFilename); } else if (StatData.ModificationTime > BeforeDateTime) { Result.ModifiedFiles.Add(NormalizedFilename); } Result.RemovedLongPackageNames.Remove(FName(FilePackagePath.ToView())); return true; })
```

<a id="sym-1175506"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired::__anon4346b7b44502::__anon4346b7b44602

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8681 · function

```
UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired::__anon4346b7b44502::__anon4346b7b44602(const TCHAR* Filename, const FFileStatData& StatData)
```

Лямбда AST · строки 8681–8721

```
8679 Захват лямбды — [&LocalPath, &PackageNamePath, &BeforeDateTime, &Result]
8684 Объявляет — FStringView RelPath;
8685 Объявляет — FString NormalizedFilename = UE::AssetRegistry::CreateStandardFilename(FStringView(Filename));
8686 Если (!FPathViews::TryMakeChildPathRelativeTo(NormalizedFilename, LocalPath, RelPath))
8688   Возвращает true
8690 Объявляет — const bool bIsPackageFile = FPackageName::IsPackageExtension( *FString(FPathViews::GetExtension(RelPath, true /* bIncludeDot */)));
8692 Записывает в RelPath значение FPathViews::GetBaseFilenameWithPath(RelPath)
8693 Объявляет — TStringBuilder<256> FilePackagePath;
8694 Операция — FilePackagePath << PackageNamePath
8695 Вызывает FPathViews::AppendPath(FilePackagePath, RelPath)
8696 Цикл — for (int32 Index = 0; Index < FilePackagePath.Len(); ++Index)
8698   Объявляет — TCHAR& Char = FilePackagePath.GetData()[Index];
8699   Если (Char == '\\')
8701     Записывает в Char значение '/'
8704 Объявляет — const bool bIsValidPackageName = FPackageName::IsValidTextForLongPackageName(FilePackagePath);
8705 Если (!bIsPackageFile || !bIsValidPackageName)
8707   Возвращает true
8710 Если (StatData.CreationTime > BeforeDateTime)
8712   Вызывает Result.NewFiles.Add(NormalizedFilename)
8714 Иначе
8714   Если (StatData.ModificationTime > BeforeDateTime)
8716     Вызывает Result.ModifiedFiles.Add(NormalizedFilename)
8718 Вызывает Result.RemovedLongPackageNames.Remove(FName(FilePackagePath.ToView()))
8720 Возвращает true
```

<a id="sym-1175507"></a>

## UAssetRegistryImpl::OnAssetLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8762 · function

```
void UAssetRegistryImpl::OnAssetLoaded(UObject * AssetLoaded)
```

AST · строки 8762–8766

```
8764 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
8765 Вызывает AddLoadedAssetToProcess(*AssetLoaded)
```

<a id="sym-1175508"></a>

## UAssetRegistryImpl::AddLoadedAssetToProcess

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8768 · function

```
void UAssetRegistryImpl::AddLoadedAssetToProcess(const UObject & AssetLoaded)
```

Передаёт управление LoadedAssetsToProcess.Enqueue с аргументами &AssetLoaded. Сам вызов записан как отдельная инструкция.

AST · строки 8768–8771

```
8770 Вызывает LoadedAssetsToProcess.Enqueue(&AssetLoaded)
```

<a id="sym-1175509"></a>

## UAssetRegistryImpl::ProcessLoadedAssetsToUpdateCache

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8773 · function

```
void UAssetRegistryImpl::ProcessLoadedAssetsToUpdateCache(UE::AssetRegistry::Impl::FEventContext & EventContext,UE::AssetRegistry::Impl::EGatherStatus Status,UE::AssetRegistry::Impl::FInterruptionContext & InOutInterruptionContext)
```

AST · строки 8773–8841

```
8777 Если (!IsInGameThread())
8780   Завершает вызов без значения
8784 Если (IsTickActive(Status) && InOutInterruptionContext.IsTimeSlicingEnabled())
8786   Завершает вызов без значения
8789 Объявляет — constexpr int32 BatchSize = 16;
8790 Объявляет — TArray<const UObject*> BatchObjects;
8791 Объявляет — TArray<FAssetData, TInlineAllocator<BatchSize>> BatchAssetDatas;
8794 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
8795 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
8796 Вызывает GuardedData.GetProcessLoadedAssetsBatch(LoadedAssetsToProcess, BatchObjects, BatchSize, bUpdateDiskCacheAfterLoad)
8797 Если (BatchObjects.Num() == 0)
8799   Завершает вызов без значения
8803 Вызывает GuardedData.CollectCodeGeneratorClasses()
8806 Цикл с условием — while (BatchObjects.Num() > 0)
8808   Объявляет — bool bTimedOut = false;
8809   Объявляет — int32 CurrentBatchSize = BatchObjects.Num();
8810   Вызывает BatchAssetDatas.Reset(CurrentBatchSize)
8811   Объявляет — int32 Index = 0;
8812   Цикл с условием — while (Index < CurrentBatchSize)
8814     Объявляет — const UObject* LoadedObject = BatchObjects[Index++];
8815     Если (!LoadedObject->IsAsset())
8818       Переходит к следующей итерации — continue;
8820     Вызывает BatchAssetDatas.Add(FAssetData(LoadedObject, FAssetData::ECreationFlags::AllowBlueprintClass, EAssetRegistryTagsCaller::AssetRegistryLoad))
8824     Если (InOutInterruptionContext.ShouldExitEarly())
8826       Записывает в bTimedOut значение true
8827       Выходит из ближайшего цикла или switch — break;
8831   Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
8832   Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
8833   Вызывает GuardedData.PushProcessLoadedAssetsBatch(EventContext, LoadedAssetsToProcess, BatchAssetDatas, TArrayView<const UObject*>(BatchObjects).Slice(Index, CurrentBatchSize-Index))
8835   Если (bTimedOut)
8837     Выходит из ближайшего цикла или switch — break;
8839   Вызывает GuardedData.GetProcessLoadedAssetsBatch(LoadedAssetsToProcess, BatchObjects, BatchSize, bUpdateDiskCacheAfterLoad)
```

<a id="sym-1175510"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetProcessLoadedAssetsBatch

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8846 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::GetProcessLoadedAssetsBatch(TQueue<TWeakObjectPtr<const UObject>,EQueueMode::Mpsc> & LoadedAssetsToProcess,TArray<const UObject * > & OutLoadedAssets,uint32 BatchSize,bool bUpdateDiskCacheAfterLoad)
```

AST · строки 8846–8894

```
8849 Если (!GlobalGatherer.IsValid() || !bUpdateDiskCacheAfterLoad)
8851   Вызывает OutLoadedAssets.Reset()
8852   Завершает вызов без значения
8855 Вызывает OutLoadedAssets.Reset(BatchSize)
8856 Объявляет — TWeakObjectPtr<const UObject> AssetToProcess;
8857 Цикл с условием — while (OutLoadedAssets.Num() < static_cast<int32>(BatchSize) && LoadedAssetsToProcess.Dequeue(AssetToProcess))
8859   Объявляет — const UObject* LoadedAsset = AssetToProcess.Get();
8860   Если (!LoadedAsset)
8863     Переходит к следующей итерации — continue;
8866   Объявляет — FString LocalPath;
8867   Если (UNLIKELY(!FPackageName::TryConvertLongPackageNameToFilename(LoadedAsset->GetPackage()->GetName(), LocalPath)))
8869     Переходит к следующей итерации — continue;
8872   Если (!GlobalGatherer->IsMonitored(LocalPath))
8874     Переходит к следующей итерации — continue;
8879   Объявляет — UPackage* InMemoryPackage = LoadedAsset->GetOutermost();
8880   Если (InMemoryPackage->IsDirty())
8886     Если (!IsRunningCookCommandlet())
8888       Переходит к следующей итерации — continue;
8892   Вызывает OutLoadedAssets.Add(LoadedAsset)
```

<a id="sym-1175511"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PushProcessLoadedAssetsBatch

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8896 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::PushProcessLoadedAssetsBatch(Impl::FEventContext & EventContext,TQueue<TWeakObjectPtr<const UObject>,EQueueMode::Mpsc> & LoadedAssetsToProcess,TArrayView<FAssetData> LoadedAssetDatas,TArrayView<const UObject * > UnprocessedFromBatch)
```

AST · строки 8896–8936

```
8901 Перебор — for (FAssetData& NewAssetData : LoadedAssetDatas)
8903   Если (ShouldSkipGatheredAsset(NewAssetData))
8905     Переходит к следующей итерации — continue;
8907   Объявляет — FCachedAssetKey Key(NewAssetData);
8908   Объявляет — FAssetData* DataFromGather = State.GetMutableAssetByObjectPath(Key);
8910   Вызывает AssetDataObjectPathsUpdatedOnLoad.Add(NewAssetData.GetSoftObjectPath())
8912   Если (!DataFromGather)
8914     Объявляет — FAssetData* ClonedAssetData = new FAssetData(MoveTemp(NewAssetData));
8915     Вызывает AddAssetData(EventContext, ClonedAssetData)
8917   Иначе
8927     Вызывает UpdateAssetData(EventContext, DataFromGather, MoveTemp(NewAssetData), true /* bKeepDeletedTags */)
8932 Перебор — for (const UObject* Obj : UnprocessedFromBatch)
8934   Вызывает LoadedAssetsToProcess.Enqueue(Obj)
```

<a id="sym-1175512"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsLoadedAndTrackedAsset

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8938 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsLoadedAndTrackedAsset(const FSoftObjectPath & InObjectPath) const
```

AST · строки 8938–8953

```
8941 Если (!AssetDataObjectPathsUpdatedOnLoad.Contains(InObjectPath))
8943   Возвращает false
8947 Если (InObjectPath.ResolveObject() == nullptr)
8949   Возвращает false
8952 Возвращает true
```

<a id="sym-1175513"></a>

## UAssetRegistryImpl::ScanModifiedAssetFiles

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8959 · function

```
void UAssetRegistryImpl::ScanModifiedAssetFiles(const TArray<FString> & InFilePaths)
```

Передаёт управление ScanModifiedAssetFiles с аргументами InFilePaths, UE::AssetRegistry::EScanFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 8959–8962

```
8961 Вызывает ScanModifiedAssetFiles(InFilePaths, UE::AssetRegistry::EScanFlags::None)
```

<a id="sym-1175514"></a>

## UAssetRegistryImpl::ScanModifiedAssetFiles

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8964 · function

```
void UAssetRegistryImpl::ScanModifiedAssetFiles(const TArray<FString> & InFilePaths,UE::AssetRegistry::EScanFlags ScanFlags)
```

AST · строки 8964–8986

```
8966 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
8968 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
8969 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
8970 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
8971 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
8972 Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
8973 Вызывает GuardedData.ScanModifiedAssetFiles(InterfaceScopeLock, EventContext, InheritanceContext, InFilePaths, ScanFlags)
8976 Ветка препроцессора — #if WITH_EDITOR
8981   Объявляет — UE::AssetRegistry::Impl::FInterruptionContext InterruptionContext;
8982   Вызывает ProcessLoadedAssetsToUpdateCache(EventContext, UE::AssetRegistry::Impl::EGatherStatus::Complete, InterruptionContext)
8985 Вызывает Broadcast(EventContext)
```

<a id="sym-1175515"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanModifiedAssetFiles

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 8991 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::ScanModifiedAssetFiles(FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,const TArray<FString> & InFilePaths,UE::AssetRegistry::EScanFlags InScanFlags)
```

AST · строки 8991–9058

```
8995 Если (InFilePaths.Num() > 0)
8998   Обновляет InScanFlags операцией |= с UE::AssetRegistry::EScanFlags::ForceRescan
9001   Объявляет — TArray<FSoftObjectPath> FoundAssets;
9002   Объявляет — Impl::FScanPathContext Context(EventContext, InheritanceContext, TArray<FString>(), InFilePaths, InScanFlags, &FoundAssets);
9004   Вызывает ScanPathsSynchronous(&ScopeLock, Context)
9007   Объявляет — TArray<FString> ModifiedPackageNames;
9008   Вызывает ModifiedPackageNames.Reserve(InFilePaths.Num())
9009   Перебор — for (const FString& File : InFilePaths)
9011     Вызывает ModifiedPackageNames.Add(FPackageName::FilenameToLongPackageName(File))
9015   Объявляет — TArray<FSoftObjectPath> ExistingAssetDatas;
9016   Вызывает ExistingAssetDatas.Reserve(InFilePaths.Num())
9017   Перебор — for (const FString& PackageName : ModifiedPackageNames)
9019     Объявляет — TArray<const FAssetData*, TInlineAllocator<1>> PackageAssets;
9020     Вызывает State.EnumerateAssetsByPackageName(*PackageName, [&PackageAssets](const FAssetData* AssetData) { PackageAssets.Add(AssetData); return true; })
9025     Если (PackageAssets.Num() > 0)
9027       Вызывает ExistingAssetDatas.Reserve(ExistingAssetDatas.Num() + PackageAssets.Num())
9028       Перебор — for (const FAssetData* AssetData : PackageAssets)
9030         Вызывает ExistingAssetDatas.Add(AssetData->ToSoftObjectPath())
9036   Перебор — for (FSoftObjectPath& OldAssetPath : ExistingAssetDatas)
9038     Если (!FoundAssets.Contains(OldAssetPath))
9040       Объявляет — FAssetData* OldAssetData = State.GetMutableAssetByObjectPath(OldAssetPath);
9041       Если (OldAssetData)
9043         Вызывает RemoveAssetData(EventContext, OldAssetData)
9049   Перебор — for (const FSoftObjectPath& FoundAsset : FoundAssets)
9051     Объявляет — const FAssetData* AssetData = State.GetAssetByObjectPath(FCachedAssetKey(FoundAsset));
9052     Если (AssetData)
9054       Вызывает EventContext.AssetEvents.Emplace(*AssetData, Impl::FEventContext::EEvent::UpdatedOnDisk)
```

<a id="sym-1175516"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanModifiedAssetFiles::__anon4346b7b44702

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9021 · function

```
UE::AssetRegistry::FAssetRegistryImpl::ScanModifiedAssetFiles::__anon4346b7b44702(const FAssetData* AssetData)
```

Лямбда AST · строки 9021–9024

```
9020 Захват лямбды — [&PackageAssets]
9022 Вызывает PackageAssets.Add(AssetData)
9023 Возвращает true
```

<a id="sym-1175517"></a>

## UAssetRegistryImpl::OnMountPointMounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9062 · function

```
void UAssetRegistryImpl::OnMountPointMounted(const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

AST · строки 9062–9072

```
9064 Если (SuspendMountingCounter.load(std::memory_order_acquire) > 0)
9066   Объявляет — FScopeLock Guard(&MountingCriticalSection);
9067   Вызывает ListOfMountedMountPoints.Emplace(MountPoint)
9068   Завершает вызов без значения
9071 Вызывает OnMultipleMountPointsMounted(TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>>(&MountPoint, 1))
```

<a id="sym-1175518"></a>

## UAssetRegistryImpl::OnMultipleMountPointsMounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9074 · function

```
void UAssetRegistryImpl::OnMultipleMountPointsMounted(TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> MountedMountPoints)
```

AST · строки 9074–9134

```
9076 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AssetRegistry_OnMultipleMountPointsMounted)
9077 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
9079 Ветка препроцессора — #if WITH_EDITOR
9080   Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
9081   Объявляет — IDirectoryWatcher* DirectoryWatcher = nullptr;
9082   Если (UE::AssetRegistry::Impl::IsDirectoryWatcherEnabled())
9084     Записывает в DirectoryWatcher значение DirectoryWatcherModule.Get()
9085     Перебор — for (const TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : MountedMountPoints)
9087       Если (DirectoryWatcher)
9090         Вызывает IPlatformFile::GetPlatformPhysical().CreateDirectoryTree(*WriteToString<512>(MountPoint->GetLocalPathStandard()))
9096 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
9097 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
9099 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
9100 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
9101 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceContext InheritanceContext;
9102 Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer InheritanceBuffer;
9103 Вызывает GetInheritanceContextWithRequiredLock(InterfaceScopeLock, InheritanceContext, InheritanceBuffer)
9104 Вызывает GuardedData.OnMultipleMountPointsMounted(*this, EventContext, ActiveMountEvents, InheritanceContext, InterfaceScopeLock, MountedMountPoints)
9108 Ветка препроцессора — #if WITH_EDITOR
9109   Перебор — for (const TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : MountedMountPoints)
9111     Объявляет — const FString StandardFileSystemPath = UE::AssetRegistry::CreateStandardFilename(MountPoint->GetLocalPathStandard());
9113     Если (DirectoryWatcher && !IsDirAlreadyWatchedByRootWatchers(StandardFileSystemPath))
9115       Объявляет — const FString AssetPathWithTrailingSlash = UE::AssetRegistry::CreateStandardLongPackageNameDirectory(MountPoint->GetLongPackageName());
9116       Если (!OnDirectoryChangedDelegateHandles.Contains(AssetPathWithTrailingSlash))
9118         Объявляет — FDelegateHandle NewHandle;
9119         Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle( StandardFileSystemPath, IDirectoryWatcher::FDirectoryChanged::CreateUObject(this, &UAssetRegistryImpl::OnDirectoryChanged), NewHandle, IDirectoryWatcher::WatchOptions::IncludeDirectoryChanges)
9125         Вызывает OnDirectoryChangedDelegateHandles.Add(AssetPathWithTrailingSlash, NewHandle)
9132 Вызывает Broadcast(EventContext)
9133 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175519"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnMultipleMountPointsMounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9139 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::OnMultipleMountPointsMounted(UAssetRegistryImpl & UARI,Impl::FEventContext & EventContext,Impl::FActiveMountEvents & ActiveMountEvents,Impl::FClassInheritanceContext & InheritanceContext,UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> MountedMountPoints)
```

AST · строки 9139–9180

```
9145 Перебор — for (const TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : MountedMountPoints)
9147   Объявляет — FString FileSystemPath(MountPoint->GetLocalPathStandard());
9148   Объявляет — const FString AssetPathWithTrailingSlash = UE::AssetRegistry::CreateStandardLongPackageNameDirectory(MountPoint->GetLongPackageName());
9151   Вызывает AddPath(EventContext, UE::String::RemoveFromEnd(FStringView(AssetPathWithTrailingSlash), TEXTVIEW("/")))
9153   Если (GlobalGatherer.IsValid() && bSearchAllAssets)
9155     Если (GlobalGatherer->IsSynchronous())
9157       Объявляет — Impl::FScanPathContext Context(EventContext, InheritanceContext, { FileSystemPath }, TArray<FString>());
9158       Вызывает ScanPathsSynchronous(&ScopeLock, Context)
9160     Иначе
9162       Если (!IsGathering())
9164         Вызывает CSV_TRACE_REGION_BEGIN(TEXT("Additional Mount Search"), TEXT("AssetRegistry"))
9165         Записывает в AdditionalMountSearchStartTime значение FPlatformTime::Seconds()
9166         Вызывает bAdditionalMountSearchInProgress.store(true, std::memory_order_relaxed)
9167         Вызывает GlobalGatherer->SetIsAdditionalMountSearchInProgress(true)
9168         Ветка препроцессора — #if WITH_EDITOR
9169           Записывает в bGatherNeedsApplyObjectRedirects значение true
9173       Вызывает GlobalGatherer->AddMountPoint(MountPoint->GetLocalPathStandard(), MountPoint->GetLongPackageName())
9174       Вызывает GlobalGatherer->SetIsOnAllowList(MountPoint->GetLocalPathStandard(), true)
9179 Вызывает UARI.ActiveMountsLoader.OnMountPointsMounted(UARI, ActiveMountEvents, MountedMountPoints)
```

<a id="sym-1175520"></a>

## UAssetRegistryImpl::OnMountPointDismounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9184 · function

```
void UAssetRegistryImpl::OnMountPointDismounted(const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

AST · строки 9184–9194

```
9186 Если (SuspendDismountingCounter.load(std::memory_order_acquire) > 0)
9188   Объявляет — FScopeLock Guard(&MountingCriticalSection);
9189   Вызывает ListOfDismountedMountPoints.Emplace(MountPoint)
9190   Завершает вызов без значения
9193 Вызывает OnMultipleMountPointsDismounted(TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>>(&MountPoint, 1))
```

<a id="sym-1175521"></a>

## UAssetRegistryImpl::OnMultipleMountPointsDismounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9196 · function

```
void UAssetRegistryImpl::OnMultipleMountPointsDismounted(TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> DismountedMountPoints)
```

AST · строки 9196–9236

```
9198 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AssetRegistry_OnMultipleMountPointsDismounted)
9199 Ветка препроцессора — #if WITH_EDITOR
9200   Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
9201   Объявляет — IDirectoryWatcher* DirectoryWatcher = nullptr;
9202   Если (UE::AssetRegistry::Impl::IsDirectoryWatcherEnabled())
9204     Записывает в DirectoryWatcher значение DirectoryWatcherModule.Get()
9208 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
9209 Объявляет — UE::AssetRegistry::Impl::FActiveMountEvents ActiveMountEvents;
9211 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
9212 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
9213 Вызывает GuardedData.OnMultipleMountPointsDismounted(*this, EventContext, ActiveMountEvents, InterfaceScopeLock, DismountedMountPoints)
9217 Ветка препроцессора — #if WITH_EDITOR
9218   Перебор — for (const TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : DismountedMountPoints)
9220     Объявляет — const FString StandardFileSystemPath = UE::AssetRegistry::CreateStandardFilename(MountPoint->GetLocalPathStandard());
9221     Если (DirectoryWatcher && !IsDirAlreadyWatchedByRootWatchers(StandardFileSystemPath))
9224       Объявляет — FString AssetPathWithTrailingSlash = UE::AssetRegistry::CreateStandardLongPackageNameDirectory(MountPoint->GetLongPackageName());
9225       Объявляет — FDelegateHandle DirectoryChangedHandle;
9226       Если (ensure(OnDirectoryChangedDelegateHandles.RemoveAndCopyValue(AssetPathWithTrailingSlash, DirectoryChangedHandle)))
9228         Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(StandardFileSystemPath, DirectoryChangedHandle)
9234 Вызывает Broadcast(EventContext)
9235 Вызывает ActiveMountEvents.Broadcast()
```

<a id="sym-1175522"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnMultipleMountPointsDismounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9241 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::OnMultipleMountPointsDismounted(UAssetRegistryImpl & UARI,Impl::FEventContext & EventContext,Impl::FActiveMountEvents & ActiveMountEvents,UE::AssetRegistry::FInterfaceWriteScopeLock & ProofOfWriteLock,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> DismountedMountPoints)
```

AST · строки 9241–9274

```
9246 Вызывает UARI.ActiveMountsLoader.OnMountPointsDismounted(UARI, ActiveMountEvents, ProofOfWriteLock, DismountedMountPoints)
9251 Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> MountPointsToRemoveAssetsFrom;
9252 Вызывает MountPointsToRemoveAssetsFrom.Reserve(DismountedMountPoints.Num())
9253 Перебор — for (const TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : DismountedMountPoints)
9255   Если (GlobalGatherer.IsValid())
9257     Вызывает GlobalGatherer->RemoveMountPoint(MountPoint->GetLocalPathStandard())
9263   Объявляет — FName AssetPathNoTrailingSlashFName = UE::AssetRegistry::CreateStandardLongPackageFNameNoTrailingSlash( MountPoint->GetLongPackageName());
9265   Если (PersistentMountPoints.Contains(AssetPathNoTrailingSlashFName))
9268     Переходит к следующей итерации — continue;
9271   Вызывает MountPointsToRemoveAssetsFrom.Add(MountPoint)
9273 Вызывает UnloadMountPoints(EventContext, MountPointsToRemoveAssetsFrom)
```

<a id="sym-1175523"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UnloadMountPoints

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9276 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::UnloadMountPoints(Impl::FEventContext & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> MountPoints)
```

AST · строки 9276–9327

```
9280 Объявляет — TSet<FName> AssetPathsToRemoveAssetsFrom;
9281 Объявляет — TArray<FName> MountPointRootNoTrailingSlashFNames;
9283 Объявляет — const bool bRecurse = true;
9284 Вызывает MountPointRootNoTrailingSlashFNames.Reserve(MountPoints.Num())
9285 Перебор — for (const TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : MountPoints)
9287   Объявляет — FName AssetPathNoTrailingSlashFName = UE::AssetRegistry::CreateStandardLongPackageFNameNoTrailingSlash( MountPoint->GetLongPackageName());
9289   Вызывает CachedPathTree.GetSubPaths(AssetPathNoTrailingSlashFName, AssetPathsToRemoveAssetsFrom, bRecurse)
9290   Вызывает AssetPathsToRemoveAssetsFrom.Add(AssetPathNoTrailingSlashFName)
9291   Вызывает MountPointRootNoTrailingSlashFNames.Add(AssetPathNoTrailingSlashFName)
9296 Объявляет — TArray<FAssetData*> AllAssetDataToRemove;
9297 Перебор — for (FName PathName : AssetPathsToRemoveAssetsFrom)
9300   Вызывает State.EnumerateMutableAssetsByPackagePath(PathName, [&AllAssetDataToRemove](FAssetData* AssetData) { AllAssetDataToRemove.Add(AssetData); return true; })
9307   Объявляет — const TArray<FName>* VerseFilesInPath = CachedVerseFilesByPath.Find(PathName);
9308   Если (VerseFilesInPath)
9310     Перебор — for (FName FilePath : *VerseFilesInPath)
9312       Вызывает CachedVerseFiles.Remove(FilePath)
9314     Вызывает CachedVerseFilesByPath.Remove(PathName)
9318 Вызывает RemoveAssetDatas(EventContext, AllAssetDataToRemove)
9322 Перебор — for (FName AssetPathNoTrailingSlashFName : MountPointRootNoTrailingSlashFNames)
9324   Объявляет — const bool bEvenIfAssetsStillExist = true;
9325   Вызывает RemoveAssetPath(EventContext, AssetPathNoTrailingSlashFName, bEvenIfAssetsStillExist)
```

<a id="sym-1175524"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UnloadMountPoints::__anon4346b7b44802

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9301 · function

```
UE::AssetRegistry::FAssetRegistryImpl::UnloadMountPoints::__anon4346b7b44802(FAssetData* AssetData)
```

Лямбда AST · строки 9301–9304

```
9300 Захват лямбды — [&AllAssetDataToRemove]
9302 Вызывает AllAssetDataToRemove.Add(AssetData)
9303 Возвращает true
```

<a id="sym-1175525"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdatePersistentMountPoints

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9329 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::UpdatePersistentMountPoints()
```

AST · строки 9329–9343

```
9331 Вызывает State.EnumerateAllPaths([this](FName Path) { TStringBuilder<256> PathString(InPlace, Path); bool bHadClassesPrefix; FStringView MountPoint = FPathViews::GetMountPointNameFromPath(PathString, &bHadClassesPrefix, false /* bInWithoutSlashes*/); if (!MountPoint.IsEmpty() && !bHadClassesPrefix) { // Format returned by GetMountPointNameFromPath is e.g. /Engine, which is the format we need: // LongPackageName with no trailing slash PersistentMountPoints.Add(FName(MountPoint)); } })
```

<a id="sym-1175526"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdatePersistentMountPoints::__anon4346b7b44902

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9332 · function

```
UE::AssetRegistry::FAssetRegistryImpl::UpdatePersistentMountPoints::__anon4346b7b44902(FName Path)
```

Лямбда AST · строки 9332–9342

```
9331 Захват лямбды — [this]
9333 Объявляет — TStringBuilder<256> PathString(InPlace, Path);
9334 Объявляет — bool bHadClassesPrefix;
9335 Объявляет — FStringView MountPoint = FPathViews::GetMountPointNameFromPath(PathString, &bHadClassesPrefix, false /* bInWithoutSlashes*/);
9336 Если (!MountPoint.IsEmpty() && !bHadClassesPrefix)
9340   Вызывает PersistentMountPoints.Add(FName(MountPoint))
```

<a id="sym-1175527"></a>

## UAssetRegistryImpl::SetTemporaryCachingMode

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9347 · function

```
void UAssetRegistryImpl::SetTemporaryCachingMode(bool bEnable)
```

AST · строки 9347–9353

```
9349 Вызывает checkf(IsInGameThread(), TEXT("Changing Caching mode is only available on the game thread because it affects behavior on all threads"))
9350 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
9351 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
9352 Вызывает GuardedData.SetTemporaryCachingMode(bEnable)
```

<a id="sym-1175528"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetTemporaryCachingMode

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9358 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::SetTemporaryCachingMode(bool bEnable)
```

AST · строки 9358–9371

```
9360 Если (bIsTempCachingAlwaysEnabled || bEnable == bIsTempCachingEnabled)
9362   Завершает вызов без значения
9365 Записывает в bIsTempCachingEnabled значение bEnable
9366 Записывает в TempCachedInheritanceBuffer.bDirty значение true
9367 Если (!bEnable)
9369   Вызывает TempCachedInheritanceBuffer.Clear()
```

<a id="sym-1175529"></a>

## UAssetRegistryImpl::SetTemporaryCachingModeInvalidated

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9375 · function

```
void UAssetRegistryImpl::SetTemporaryCachingModeInvalidated()
```

AST · строки 9375–9381

```
9377 Вызывает checkf(IsInGameThread(), TEXT("Invalidating temporary cache is only available on the game thread because it affects behavior on all threads"))
9378 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
9379 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
9380 Вызывает GuardedData.SetTemporaryCachingModeInvalidated()
```

<a id="sym-1175530"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetTemporaryCachingModeInvalidated

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9386 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::SetTemporaryCachingModeInvalidated()
```

Выполняет присваивание TempCachedInheritanceBuffer.bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9386–9389

```
9388 Записывает в TempCachedInheritanceBuffer.bDirty значение true
```

<a id="sym-1175531"></a>

## UAssetRegistryImpl::GetTemporaryCachingMode

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9393 · function

```
bool UAssetRegistryImpl::GetTemporaryCachingMode() const
```

AST · строки 9393–9397

```
9395 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
9396 Возвращает GuardedData.IsTempCachingEnabled()
```

<a id="sym-1175532"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddCachedBPClassParent

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9402 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::AddCachedBPClassParent(const FTopLevelAssetPath & ClassPath,const FTopLevelAssetPath & NotYetRedirectedParentPath)
```

AST · строки 9402–9424

```
9408 Объявляет — FTopLevelAssetPath ParentPath = NotYetRedirectedParentPath;
9409 Ветка препроцессора — #if WITH_EDITOR
9410   Объявляет — FCoreRedirectObjectName RedirectedParentObjectName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(NotYetRedirectedParentPath.GetAssetName(), NAME_None, NotYetRedirectedParentPath.GetPackageName()));
9412   Если (!RedirectedParentObjectName.OuterName.IsNone())
9414     Вызывает UE_LOGF(LogAssetRegistry, Error, "Class redirect exists from %ls -> %ls, which is invalid because ClassNames must be TopLevelAssetPaths. " "Redirect will be ignored in AssetRegistry queries.", *NotYetRedirectedParentPath.ToString(), *RedirectedParentObjectName.ToString())
9418   Иначе
9420     Записывает в ParentPath значение FTopLevelAssetPath(RedirectedParentObjectName.PackageName, RedirectedParentObjectName.ObjectName)
9423 Вызывает CachedBPInheritanceMap.Add(ClassPath, ParentPath)
```

<a id="sym-1175533"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdateInheritanceBuffer

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9426 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::UpdateInheritanceBuffer(Impl::FClassInheritanceBuffer & OutBuffer) const
```

AST с фрагментами · строки 9426–9497

```
9428 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAssetRegistryImpl::UpdateTemporaryCaches)
9429 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
9430 Вызывает UE_TRACK_REFERENCING_OPNAME_SCOPED(PackageAccessTrackingOps::NAME_ResetContext)
9432 Объявляет — TMap<UClass*, TSet<UClass*>> NativeSubclasses = GetAllDerivedClasses();
9434 Объявляет — uint32 NumNativeClasses = 1;
9435 Перебор — for (const TPair<UClass*, TSet<UClass*>>& Pair : NativeSubclasses)
9437   Обновляет NumNativeClasses операцией += с Pair.Value.Num()
9439 Вызывает OutBuffer.InheritanceMap.Reserve(NumNativeClasses + CachedBPInheritanceMap.Num())
9440 Записывает в OutBuffer.InheritanceMap значение CachedBPInheritanceMap
9441 Вызывает OutBuffer.InheritanceMap.Add(UE::AssetRegistry::GetClassPathObject(), FTopLevelAssetPath())
9443 Перебор — for (TPair<FTopLevelAssetPath, TArray<FTopLevelAssetPath>>& Pair : OutBuffer.ReverseInheritanceMap)
9445   Вызывает Pair.Value.Reset()
9447 Вызывает OutBuffer.ReverseInheritanceMap.Reserve(NativeSubclasses.Num())
9449 Перебор — for (const TPair<UClass*, TSet<UClass*>>& Pair : NativeSubclasses)
9451   Объявляет — FTopLevelAssetPath SuperclassName = Pair.Key->GetClassPathName();
9453   Объявляет — TArray<FTopLevelAssetPath>* OutputSubclasses = &OutBuffer.ReverseInheritanceMap.FindOrAdd(SuperclassName);
9454   Вызывает OutputSubclasses->Reserve(Pair.Value.Num())
9455   Перебор — for (UClass* Subclass : Pair.Value)
9457     Если (!Subclass->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists))
9459       Объявляет — FTopLevelAssetPath SubclassName = Subclass->GetClassPathName();
9460       Вызывает OutputSubclasses->Add(SubclassName)
9461       Вызывает OutBuffer.InheritanceMap.Add(SubclassName, SuperclassName)
9463       Если (Subclass->Interfaces.Num())
9466         Перебор — for (const FImplementedInterface& Interface : Subclass->Interfaces)
9468           Если (UClass* InterfaceClass = Interface.Class)
9470             Объявляет — TArray<FTopLevelAssetPath>& Implementations = OutBuffer.ReverseInheritanceMap.FindOrAdd(InterfaceClass->GetClassPathName());
9471             Вызывает Implementations.Add(SubclassName)
9476         Записывает в OutputSubclasses значение OutBuffer.ReverseInheritanceMap.Find(SuperclassName)
9477         Вызывает check(OutputSubclasses)
9484 Перебор — for (const TPair<FTopLevelAssetPath, FTopLevelAssetPath>& Kvp : CachedBPInheritanceMap)
9486   Объявляет — const FTopLevelAssetPath& ParentClassName = Kvp.Value;
9487   Если (!ParentClassName.IsNull())
9489     Объявляет — TArray<FTopLevelAssetPath>& ChildClasses = OutBuffer.ReverseInheritanceMap.FindOrAdd(ParentClassName);
9490     Вызывает ChildClasses.Add(Kvp.Key)
9495 Записывает в OutBuffer.SavedAllClassesVersionNumber значение GetCurrentAllClassesVersionNumber()
9496 Записывает в OutBuffer.bDirty значение false
```

<a id="sym-1175534"></a>

## UAssetRegistryImpl::GetInheritanceContextWithRequiredLock

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9501 · function

```
void UAssetRegistryImpl::GetInheritanceContextWithRequiredLock(UE::AssetRegistry::FInterfaceRWScopeLock & InOutScopeLock,UE::AssetRegistry::Impl::FClassInheritanceContext & InheritanceContext,UE::AssetRegistry::Impl::FClassInheritanceBuffer & StackBuffer)
```

AST · строки 9501–9530

```
9505 Объявляет — using namespace UE::AssetRegistry;
9507 Объявляет — uint64 CurrentGeneratorClassesVersionNumber = FAssetRegistryImpl::GetCurrentGeneratorClassesVersionNumber();
9508 Объявляет — uint64 CurrentAllClassesVersionNumber = FAssetRegistryImpl::GetCurrentAllClassesVersionNumber();
9509 Объявляет — bool bNeedsWriteLock = false;
9510 Если (GuardedData.GetSavedGeneratorClassesVersionNumber() != CurrentGeneratorClassesVersionNumber)
9513   Записывает в bNeedsWriteLock значение true
9515 Если (GuardedData.IsTempCachingEnabled() && !GuardedData.GetTempCachedInheritanceBuffer().IsUpToDate(CurrentAllClassesVersionNumber))
9520   Записывает в bNeedsWriteLock значение true
9522 Если (bNeedsWriteLock)
9524   Вызывает InOutScopeLock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
9528 Записывает в InheritanceContext.StackBuffer значение &StackBuffer
9529 Вызывает InheritanceContext.SelectBuffer(GuardedData, CurrentGeneratorClassesVersionNumber, CurrentAllClassesVersionNumber)
```

<a id="sym-1175535"></a>

## UAssetRegistryImpl::GetInheritanceContextWithRequiredLock

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9532 · function

```
void UAssetRegistryImpl::GetInheritanceContextWithRequiredLock(UE::AssetRegistry::FInterfaceWriteScopeLock & InOutScopeLock,UE::AssetRegistry::Impl::FClassInheritanceContext & InheritanceContext,UE::AssetRegistry::Impl::FClassInheritanceBuffer & StackBuffer)
```

AST · строки 9532–9542

```
9536 Объявляет — using namespace UE::AssetRegistry;
9538 Объявляет — uint64 CurrentGeneratorClassesVersionNumber = FAssetRegistryImpl::GetCurrentGeneratorClassesVersionNumber();
9539 Объявляет — uint64 CurrentAllClassesVersionNumber = FAssetRegistryImpl::GetCurrentAllClassesVersionNumber();
9540 Записывает в InheritanceContext.StackBuffer значение &StackBuffer
9541 Вызывает InheritanceContext.SelectBuffer(GuardedData, CurrentGeneratorClassesVersionNumber, CurrentAllClassesVersionNumber)
```

<a id="sym-1175536"></a>

## UAssetRegistryImpl::OnGetExtraObjectTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9545 · function

```
void UAssetRegistryImpl::OnGetExtraObjectTags(FAssetRegistryTagsContext Context)
```

AST · строки 9545–9571

```
9547 Если (bAddMetaDataTagsToOnGetExtraObjectTags)
9552   Если (Context.GetObject()->GetPackage()->HasAnyPackageFlags(PKG_Cooked))
9555     Объявляет — const FAssetData AssetData = GetAssetByObjectPath(FSoftObjectPath::ConstructFromObject(Context.GetObject()), /*bIncludeOnlyOnDiskAssets=*/true);
9556     Объявляет — TSet<FName>& MetaDataTags = UObject::GetMetaDataTagsForAssetRegistry();
9557     Перебор — for (const FName MetaDataTag : MetaDataTags)
9559       Объявляет — auto OutTagsContainsTagPredicate = [MetaDataTag](const UObject::FAssetRegistryTag& Tag) { return Tag.Name == MetaDataTag; };
9560       Если (!Context.ContainsTag(MetaDataTag))
9562         Объявляет — FAssetTagValueRef TagValue = AssetData.TagsAndValues.FindTag(MetaDataTag);
9563         Если (TagValue.IsSet())
9565           Вызывает Context.AddTag(UObject::FAssetRegistryTag(MetaDataTag, TagValue.AsString(), UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-1175537"></a>

## UAssetRegistryImpl::OnGetExtraObjectTags::__anon4346b7b44a02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9559 · function

```
UAssetRegistryImpl::OnGetExtraObjectTags::__anon4346b7b44a02(const UObject::FAssetRegistryTag& Tag)
```

Лямбда AST · строки 9559–9559

```
9559 Захват лямбды — [MetaDataTag]
9559 Возвращает Tag.Name == MetaDataTag
```

<a id="sym-1175538"></a>

## UAssetRegistryImpl::IsDirAlreadyWatchedByRootWatchers

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9573 · function

```
bool UAssetRegistryImpl::IsDirAlreadyWatchedByRootWatchers(const FString & Directory) const
```

AST · строки 9573–9578

```
9575 Возвращает DirectoryWatchRoots.ContainsByPredicate([&Directory](const FString& WatchRoot) -> bool { return FPaths::IsUnderDirectory(Directory, WatchRoot); })
```

<a id="sym-1175539"></a>

## UAssetRegistryImpl::IsDirAlreadyWatchedByRootWatchers::__anon4346b7b44b02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9575 · function

```
bool UAssetRegistryImpl::IsDirAlreadyWatchedByRootWatchers::__anon4346b7b44b02(const FString& WatchRoot)
```

Лямбда AST · строки 9575–9577

```
9575 Захват лямбды — [&Directory]
9576 Возвращает FPaths::IsUnderDirectory(Directory, WatchRoot)
```

<a id="sym-1175540"></a>

## UAssetRegistryImpl::SuspendPathsMounting

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9582 · function

```
void UAssetRegistryImpl::SuspendPathsMounting()
```

Передаёт управление SuspendMountingCounter.fetch_add с аргументами 1, std::memory_order_acq_rel. Сам вызов записан как отдельная инструкция.

AST · строки 9582–9585

```
9584 Вызывает SuspendMountingCounter.fetch_add(1, std::memory_order_acq_rel)
```

<a id="sym-1175541"></a>

## UAssetRegistryImpl::ResumePathsMounting

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9587 · function

```
void UAssetRegistryImpl::ResumePathsMounting()
```

AST · строки 9587–9601

```
9589 Если (SuspendMountingCounter.fetch_sub(1, std::memory_order_acq_rel) == 1)
9591   Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> LocalList;
9593   Объявляет — FScopeLock Guard(&MountingCriticalSection);
9594   Записывает в LocalList значение MoveTemp(ListOfMountedMountPoints)
9596   Если (!LocalList.IsEmpty())
9598     Вызывает OnMultipleMountPointsMounted(LocalList)
```

<a id="sym-1175542"></a>

## UAssetRegistryImpl::SuspendPathsDismounting

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9603 · function

```
void UAssetRegistryImpl::SuspendPathsDismounting()
```

Передаёт управление SuspendDismountingCounter.fetch_add с аргументами 1, std::memory_order_acq_rel. Сам вызов записан как отдельная инструкция.

AST · строки 9603–9606

```
9605 Вызывает SuspendDismountingCounter.fetch_add(1, std::memory_order_acq_rel)
```

<a id="sym-1175543"></a>

## UAssetRegistryImpl::ResumePathsDismounting

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9608 · function

```
void UAssetRegistryImpl::ResumePathsDismounting()
```

AST · строки 9608–9622

```
9610 Если (SuspendDismountingCounter.fetch_sub(1, std::memory_order_acq_rel) == 1)
9612   Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> LocalList;
9614   Объявляет — FScopeLock Guard(&MountingCriticalSection);
9615   Записывает в LocalList значение MoveTemp(ListOfDismountedMountPoints)
9617   Если (!LocalList.IsEmpty())
9619     Вызывает OnMultipleMountPointsDismounted(LocalList)
```

<a id="sym-1175544"></a>

## UAssetRegistryImpl::RequestPauseBackgroundProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9624 · function

```
void UAssetRegistryImpl::RequestPauseBackgroundProcessing()
```

AST · строки 9624–9629

```
9626 Ветка препроцессора — #if WITH_EDITOR
9627   Вызывает GuardedData.RequestPauseBackgroundProcessing()
```

<a id="sym-1175545"></a>

## UAssetRegistryImpl::RequestResumeBackgroundProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9631 · function

```
void UAssetRegistryImpl::RequestResumeBackgroundProcessing()
```

AST · строки 9631–9636

```
9633 Ветка препроцессора — #if WITH_EDITOR
9634   Вызывает GuardedData.RequestResumeBackgroundProcessing()
```

<a id="sym-1175546"></a>

## UE::AssetRegistry::Impl::FClassInheritanceBuffer::Clear

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9644 · function

```
void UE::AssetRegistry::Impl::FClassInheritanceBuffer::Clear()
```

AST · строки 9644–9648

```
9646 Вызывает InheritanceMap.Empty()
9647 Вызывает ReverseInheritanceMap.Empty()
```

<a id="sym-1175547"></a>

## UE::AssetRegistry::Impl::FClassInheritanceBuffer::IsUpToDate

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9650 · function

```
bool UE::AssetRegistry::Impl::FClassInheritanceBuffer::IsUpToDate(uint64 CurrentAllClassesVersionNumber) const
```

AST · строки 9650–9653

```
9652 Возвращает !bDirty && SavedAllClassesVersionNumber == CurrentAllClassesVersionNumber
```

<a id="sym-1175548"></a>

## UE::AssetRegistry::Impl::FClassInheritanceBuffer::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9655 · function

```
SIZE_T UE::AssetRegistry::Impl::FClassInheritanceBuffer::GetAllocatedSize() const
```

AST · строки 9655–9658

```
9657 Возвращает InheritanceMap.GetAllocatedSize() + ReverseInheritanceMap.GetAllocatedSize()
```

<a id="sym-1175549"></a>

## UE::AssetRegistry::Impl::FClassInheritanceContext::BindToBuffer

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9660 · function

```
void UE::AssetRegistry::Impl::FClassInheritanceContext::BindToBuffer(FClassInheritanceBuffer & InBuffer,FAssetRegistryImpl & InAssetRegistryImpl,bool bInInheritanceMapUpToDate,bool bInCodeGeneratorClassesUpToDate)
```

AST · строки 9660–9667

```
9663 Записывает в AssetRegistryImpl значение &InAssetRegistryImpl
9664 Записывает в Buffer значение &InBuffer
9665 Записывает в bInheritanceMapUpToDate значение bInInheritanceMapUpToDate
9666 Записывает в bCodeGeneratorClassesUpToDate значение bInCodeGeneratorClassesUpToDate
```

<a id="sym-1175550"></a>

## UE::AssetRegistry::Impl::FClassInheritanceContext::ConditionalUpdate

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9669 · function

```
void UE::AssetRegistry::Impl::FClassInheritanceContext::ConditionalUpdate()
```

AST · строки 9669–9684

```
9671 Вызывает check(Buffer != nullptr)
9672 Если (bInheritanceMapUpToDate)
9674   Завершает вызов без значения
9677 Если (!bCodeGeneratorClassesUpToDate)
9679   Вызывает AssetRegistryImpl->CollectCodeGeneratorClasses()
9680   Записывает в bCodeGeneratorClassesUpToDate значение true
9682 Вызывает AssetRegistryImpl->UpdateInheritanceBuffer(*Buffer)
9683 Записывает в bInheritanceMapUpToDate значение true
```

<a id="sym-1175551"></a>

## UE::AssetRegistry::Impl::FClassInheritanceContext::SelectBuffer

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9686 · function

```
void UE::AssetRegistry::Impl::FClassInheritanceContext::SelectBuffer(FAssetRegistryImpl & GuardedData,uint64 CurrentGeneratorClassesVersionNumber,uint64 CurrentAllClassesVersionNumber)
```

AST · строки 9686–9706

```
9690 Вызывает check(!GuardedData.IsTempCachingAlwaysEnabled() || GuardedData.IsTempCachingEnabled())
9692 Объявляет — bool bLocalCodeGeneratorClassesUpToDate = GuardedData.GetSavedGeneratorClassesVersionNumber() == CurrentGeneratorClassesVersionNumber;
9693 Если (GuardedData.IsTempCachingEnabled())
9696   Объявляет — UE::AssetRegistry::Impl::FClassInheritanceBuffer& TempCachedInheritanceBuffer = GuardedData.GetTempCachedInheritanceBuffer();
9697   Объявляет — bool bLocalInheritanceMapUpToDate = TempCachedInheritanceBuffer.IsUpToDate(CurrentAllClassesVersionNumber);
9698   Вызывает BindToBuffer(TempCachedInheritanceBuffer, GuardedData, bLocalInheritanceMapUpToDate, bLocalCodeGeneratorClassesUpToDate)
9700 Иначе
9703   Вызывает check(StackBuffer)
9704   Вызывает BindToBuffer(*StackBuffer, GuardedData, false /* bInInheritanceMapUpToDate */, bLocalCodeGeneratorClassesUpToDate)
```

<a id="sym-1175552"></a>

## UE::AssetRegistry::Impl::FClassInheritanceContext::OnLockReentered

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9708 · function

```
void UE::AssetRegistry::Impl::FClassInheritanceContext::OnLockReentered(FAssetRegistryImpl & GuardedData)
```

AST · строки 9708–9713

```
9710 Объявляет — uint64 CurrentGeneratorClassesVersionNumber = FAssetRegistryImpl::GetCurrentGeneratorClassesVersionNumber();
9711 Объявляет — uint64 CurrentAllClassesVersionNumber = FAssetRegistryImpl::GetCurrentAllClassesVersionNumber();
9712 Вызывает SelectBuffer(GuardedData, CurrentGeneratorClassesVersionNumber, CurrentAllClassesVersionNumber)
```

<a id="sym-1175553"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9716 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses(Impl::FClassInheritanceContext & InheritanceContext,const TArray<FTopLevelAssetPath> & InClassNames,const TSet<FTopLevelAssetPath> & ExcludedClassNames,TSet<FTopLevelAssetPath> & SubClassNames) const
```

AST · строки 9716–9727

```
9719 Вызывает InheritanceContext.ConditionalUpdate()
9721 Объявляет — TSet<FTopLevelAssetPath> ProcessedClassNames;
9722 Перебор — for (const FTopLevelAssetPath& ClassName : InClassNames)
9725   Вызывает GetSubClasses_Recursive(InheritanceContext, ClassName, SubClassNames, ProcessedClassNames, ExcludedClassNames)
```

<a id="sym-1175554"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses_Recursive

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9729 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses_Recursive(Impl::FClassInheritanceContext & InheritanceContext,FTopLevelAssetPath InClassName,TSet<FTopLevelAssetPath> & SubClassNames,TSet<FTopLevelAssetPath> & ProcessedClassNames,const TSet<FTopLevelAssetPath> & ExcludedClassNames) const
```

AST · строки 9729–9762

```
9732 Если (ExcludedClassNames.Contains(InClassName))
9736 Иначе
9736   Если (ProcessedClassNames.Contains(InClassName))
9740   Иначе
9742     Вызывает SubClassNames.Add(InClassName)
9743     Вызывает ProcessedClassNames.Add(InClassName)
9745     Объявляет — auto AddSubClasses = [this, &InheritanceContext, &SubClassNames, &ProcessedClassNames, &ExcludedClassNames] (FTopLevelAssetPath ParentClassName) { const TArray<FTopLevelAssetPath>* FoundSubClassNames = InheritanceContext.Buffer->ReverseInheritanceMap.Find(ParentClassName); if (FoundSubClassNames) { for (FTopLevelAssetPath ClassName : (*FoundSubClassNames)) { GetSubClasses_Recursive(InheritanceContext, ClassName, SubClassNames, ProcessedClassNames, ExcludedClassNames); } } };
9760     Вызывает AddSubClasses(InClassName)
```

<a id="sym-1175555"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses_Recursive::__anon4346b7b44c02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9747 · function

```
UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses_Recursive::__anon4346b7b44c02(FTopLevelAssetPath ParentClassName)
```

Лямбда AST · строки 9747–9757

```
9745 Захват лямбды — [this, &InheritanceContext, &SubClassNames, &ProcessedClassNames, &ExcludedClassNames]
9748 Объявляет — const TArray<FTopLevelAssetPath>* FoundSubClassNames = InheritanceContext.Buffer->ReverseInheritanceMap.Find(ParentClassName);
9749 Если (FoundSubClassNames)
9751   Перебор — for (FTopLevelAssetPath ClassName : (*FoundSubClassNames))
9753     Вызывает GetSubClasses_Recursive(InheritanceContext, ClassName, SubClassNames, ProcessedClassNames, ExcludedClassNames)
```

<a id="sym-1175556"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RequestPauseBackgroundProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9766 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::RequestPauseBackgroundProcessing()
```

AST · строки 9766–9772

```
9768 Если (GlobalGatherer.IsValid())
9770   Вызывает GlobalGatherer->PauseProcessing()
```

<a id="sym-1175557"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RequestResumeBackgroundProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9774 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::RequestResumeBackgroundProcessing()
```

AST · строки 9774–9780

```
9776 Если (GlobalGatherer.IsValid())
9778   Вызывает GlobalGatherer->ResumeProcessing()
```

<a id="sym-1175558"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsBackgroundProcessingPaused

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9782 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsBackgroundProcessingPaused() const
```

AST · строки 9782–9789

```
9784 Если (GlobalGatherer.IsValid())
9786   Возвращает GlobalGatherer->IsProcessingPauseRequested()
9788 Возвращает true
```

<a id="sym-1175559"></a>

## UE::AssetRegistry::ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9828 · prototype

```
UE::AssetRegistry::ENUM_CLASS_FLAGS(EManageSearchColorBit)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1175560"></a>

## UE::AssetRegistry::PrintAssetRegistryManagementPathsPackageDebugInfo

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9905 · function

```
void UE::AssetRegistry::PrintAssetRegistryManagementPathsPackageDebugInfo(FDependsNode * Node,UE::AssetRegistry::FSetManageReferencesNodeDataMap * NodeData)
```

AST · строки 9905–9939

```
9907 Если (Node)
9909   Вызывает UE_LOGF(LogAssetRegistry, Display, "SetManageReferences is printing out the reference chain that caused '%ls' to be managed", *GAssetRegistryManagementPathsPackageDebugName)
9910   Объявляет — TSet<FDependsNode*> AllVisitedNodes;
9911   Цикл — for (;;)
9913     Объявляет — TUniquePtr<FSetManageReferencesNodeData>* CurrentNodeData = NodeData->Find(Node);
9914     Если (!CurrentNodeData)
9916       Выходит из ближайшего цикла или switch — break;
9918     Объявляет — FDependsNode* ReferencingNode = (*CurrentNodeData)->DebugInstigator[(int32)EManageSearchColor::Chunking];
9919     Если (!ReferencingNode)
9921       Выходит из ближайшего цикла или switch — break;
9924     Вызывает UE_LOGF(LogAssetRegistry, Display, "  %ls", *ReferencingNode->GetIdentifier().ToString())
9925     Если (AllVisitedNodes.Contains(ReferencingNode))
9927       Вызывает UE_LOGF(LogAssetRegistry, Display, "  ... (Circular reference back to %ls)", *ReferencingNode->GetPackageName().ToString())
9928       Выходит из ближайшего цикла или switch — break;
9931     Вызывает AllVisitedNodes.Add(ReferencingNode)
9932     Записывает в Node значение ReferencingNode
9935 Иначе
9937   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Node with AssetRegistryManagementPathsPackageDebugName '%ls' was not found", *GAssetRegistryManagementPathsPackageDebugName)
```

<a id="sym-1175561"></a>

## UAssetRegistryImpl::SetManageReferences

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9944 · function

```
void UAssetRegistryImpl::SetManageReferences(const TMultiMap<FAssetIdentifier,FAssetIdentifier> & ManagerMap,bool bClearExisting,UE::AssetRegistry::EDependencyCategory RecurseType,TSet<FDependsNode * > & ExistingManagedNodes,ShouldSetManagerPredicate ShouldSetManager)
```

AST · строки 9944–9969

```
9948 Если (!ShouldSetManager)
9950   Записывает в ShouldSetManager значение [](const FAssetIdentifier& Manager, const FAssetIdentifier& Source, const FAssetIdentifier& Target, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, EAssetSetManagerFlags::Type Flags) { return EAssetSetManagerResult::SetButDoNotRecurse; }
9957 Объявляет — auto ShouldSetManagerByContext = [&ShouldSetManager](UE::AssetRegistry::FShouldSetManagerContext& ShouldSetContext) { return ShouldSetManager(ShouldSetContext.Manager, ShouldSetContext.Source, ShouldSetContext.Target, ShouldSetContext.EdgeARCategory, ShouldSetContext.EdgeARProperties, ShouldSetContext.EdgeFlags); };
9963 Объявляет — UE::AssetRegistry::FSetManageReferencesContext Context;
9964 Записывает в Context.ManagerMap значение &ManagerMap
9965 Записывает в Context.bClearExisting значение bClearExisting
9966 Записывает в Context.RecurseType значение RecurseType
9967 Записывает в Context.ShouldSetManager значение ShouldSetManagerByContext
9968 Вызывает SetManageReferences(Context)
```

<a id="sym-1175562"></a>

## UAssetRegistryImpl::SetManageReferences::__anon4346b7b44d02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9953 · function

```
UAssetRegistryImpl::SetManageReferences::__anon4346b7b44d02(const FAssetIdentifier& Manager, const FAssetIdentifier& Source, const FAssetIdentifier& Target, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, EAssetSetManagerFlags::Type Flags)
```

Лямбда AST · строки 9953–9955

```
9950 Захват лямбды — []
9954 Возвращает EAssetSetManagerResult::SetButDoNotRecurse
```

<a id="sym-1175563"></a>

## UAssetRegistryImpl::SetManageReferences::__anon4346b7b44e02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9958 · function

```
UAssetRegistryImpl::SetManageReferences::__anon4346b7b44e02(UE::AssetRegistry::FShouldSetManagerContext& ShouldSetContext)
```

Лямбда AST · строки 9958–9961

```
9957 Захват лямбды — [&ShouldSetManager]
9959 Возвращает ShouldSetManager(ShouldSetContext.Manager, ShouldSetContext.Source, ShouldSetContext.Target, ShouldSetContext.EdgeARCategory, ShouldSetContext.EdgeARProperties, ShouldSetContext.EdgeFlags)
```

<a id="sym-1175564"></a>

## UAssetRegistryImpl::SetManageReferences

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9971 · function

```
void UAssetRegistryImpl::SetManageReferences(UE::AssetRegistry::FSetManageReferencesContext & Context)
```

AST · строки 9971–9978

```
9975 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
9976 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
9977 Вызывает GuardedData.SetManageReferences(Context)
```

<a id="sym-1175565"></a>

## UE::AssetRegistry::ConstructAssetManagerAssetFlags

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9983 · function

```
EAssetSetManagerAssetFlags UE::AssetRegistry::ConstructAssetManagerAssetFlags(const FDependsNode & DependsNode)
```

AST · строки 9983–9987

```
9985 Возвращает DependsNode.IsScriptPath() ? EAssetSetManagerAssetFlags::ScriptPackage : EAssetSetManagerAssetFlags::None
```

<a id="sym-1175566"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 9989 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences(FSetManageReferencesContext & Context)
```

AST · строки 9989–10313

```
9991 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetRegistryImpl::SetManageReferences)
9992 Если (!Context.ManagerMap)
9994   Вызывает UE_LOGF(LogAssetRegistry, Error, "SetManageReferences: Context.ManagerMap must not be null.")
9995   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
9996   Завершает вызов без значения
9998 Если (!Context.ShouldSetManager.IsSet())
10000   Вызывает UE_LOGF(LogAssetRegistry, Error, "SetManageReferences: Context.ShouldSetManager must be a bound pointer.")
10001   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Warning)
10002   Завершает вызов без значения
10005 Объявляет — FSetManageReferencesScratch* Scratch = nullptr;
10006 Объявляет — FSetManageReferencesNodeDataMap* NodeData = nullptr;
10010 Объявляет — TArray<FDependsNode*> CurrentRoundModifiedNodes;
10012 Если (!Context.Scratch)
10014   Записывает в Context.Scratch значение MakePimpl<FSetManageReferencesScratch>()
10015   Вызывает Context.Scratch->NodeData.Reserve(State.CachedDependsNodes.Num())
10017 Записывает в Scratch значение Context.Scratch.Get()
10018 Записывает в NodeData значение &Scratch->NodeData
10026 Объявляет — auto FindOrAddNodeData = [NodeData](FDependsNode* Node) -> FSetManageReferencesNodeData& { TUniquePtr<FSetManageReferencesNodeData>& Existing = NodeData->FindOrAdd(Node); if (!Existing) { Existing.Reset(new FSetManageReferencesNodeData()); } return *Existing; };
10036 Если (Context.bClearExisting)
10039   Перебор — for (TPair<FDependsNode*, TUniquePtr<FSetManageReferencesNodeData>>& NodePair : *NodeData)
10041     Записывает в NodePair.Value->ManagedInEarlierRound значение EManageSearchColorBit::None
10046   Объявляет — TSet<FDependsNode*> NodesToRefreshReferencers;
10047   Перебор — for (const TPair<FAssetIdentifier, FDependsNode*>& Pair : State.CachedDependsNodes)
10049     Объявляет — FDependsNode* SourceNode = Pair.Value;
10050     Вызывает SourceNode->IterateOverDependencies([&NodesToRefreshReferencers] (FDependsNode* TargetNode, EDependencyCategory Category, EDependencyProperty Property, bool bUnique) { NodesToRefreshReferencers.Add(TargetNode); }, EDependencyCategory::Manage)
10055     Вызывает SourceNode->ClearDependencies(EDependencyCategory::Manage)
10058   Перебор — for (FDependsNode* NodeToClear : NodesToRefreshReferencers)
10060     Вызывает NodeToClear->SetIsReferencersSorted(false)
10061     Вызывает NodeToClear->RefreshReferencers()
10063     Вызывает CurrentRoundModifiedNodes.Add(NodeToClear)
10064     Объявляет — FSetManageReferencesNodeData& ModifiedData = FindOrAddNodeData(NodeToClear);
10065     Записывает в ModifiedData.bModifiedByRound значение true
10069 Объявляет — TArray<FDependsNode*> CurrentRoundManagers;
10070 Объявляет — TArray<FDependsNode*> CurrentManagerModifiedNodes;
10071 Объявляет — TArray<TPair<FDependsNode*, EManageSearchColorBit>> CurrentManagerVisitQueue;
10076 Вызывает CurrentRoundManagers.Reserve(Context.ManagerMap->Num())
10077 Перебор — for (const TPair<FAssetIdentifier, FAssetIdentifier>& Pair : *Context.ManagerMap)
10079   Объявляет — FDependsNode* ManagedNode = State.FindDependsNode(Pair.Value);
10080   Если (!ManagedNode)
10082     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Cannot set %ls to manage asset %ls because %ls does not exist!", *Pair.Key.ToString(), *Pair.Value.ToString(), *Pair.Value.ToString())
10084     Переходит к следующей итерации — continue;
10086   Объявляет — FDependsNode* ManagerNode = State.CreateOrFindDependsNode(Pair.Key);
10088   Вызывает CurrentRoundManagers.Add(ManagerNode)
10089   Записывает в FindOrAddNodeData(ManagedNode).bDirectManagedInThisRound значение true
10090   Вызывает FindOrAddNodeData(ManagerNode).DirectManagedAssetsThisRound.Add(ManagedNode)
10093 Вызывает Algo::Sort(CurrentRoundManagers)
10094 Вызывает CurrentRoundManagers.SetNum(Algo::Unique(CurrentRoundManagers))
10097 Перебор — for (FDependsNode* ManagerNode : CurrentRoundManagers)
10099   Объявляет — FSetManageReferencesNodeData& ManagerNodeData = FindOrAddNodeData(ManagerNode);
10100   Вызывает check(CurrentManagerModifiedNodes.IsEmpty())
10101   Вызывает check(CurrentManagerVisitQueue.IsEmpty())
10103   Объявляет — auto VisitNode = [ManagerNode, &Context, &CurrentManagerModifiedNodes, &CurrentManagerVisitQueue, &FindOrAddNodeData] (FDependsNode* SourceNode, FDependsNode* TargetNode, EDependencyCategory DependencyType, EDependencyProperty PackageDependencyProperties, EManageSearchColorBit PaintColors) { // Only recurse if we haven't already visited, and this node passes recursion test FSetManageReferencesNodeData& TargetNodeData = FindOrAddNodeData(TargetNode); PaintColors &= ~TargetNodeData.VisitedByCurrentManager; if (PaintColors == EManageSearchColorBit::None) { return; } EManageSearchColorBit ColorsManagedInEarlierRound = TargetNodeData.ManagedInEarlierRound & PaintColors; EManageSearchColorBit ColorsNotManagedInEarlierRound = (~TargetNodeData.ManagedInEarlierRound) & PaintColors; bool bDirectSet = SourceNode == ManagerNode; EAssetSetManagerFlags::Type EdgeFlagsOtherThanManagedInEarlierRound = (EAssetSetManagerFlags::Type)( (bDirectSet ? EAssetSetManagerFlags::IsDirectSet : 0) | (TargetNodeData.bDirectManagedInThisRound && !bDirectSet ? EAssetSetManagerFlags::TargetHasDirectManager : 0)); FShouldSetManagerContext ShouldSetContext { .Manager = ManagerNode->GetIdentifier(), .Source = SourceNode->GetIdentifier(), .Target = TargetNode->GetIdentifier(), .ManagerAssetFlags = ConstructAssetManagerAssetFlags(*ManagerNode), .SourceAssetFlags = ConstructAssetManagerAssetFlags(*SourceNode), .TargetAssetFlags = ConstructAssetManagerAssetFlags(*TargetNode), .EdgeFlags = EdgeFlagsOtherThanManagedInEarlierRound, .EdgeARCategory = DependencyType, .EdgeARProperties = PackageDependencyProperties }; EManageSearchColorBit ColorsToSet = EManageSearchColorBit::None; EManageSearchColorBit ColorsToRecurse = EManageSearchColorBit::None; if (ColorsNotManagedInEarlierRound != EManageSearchColorBit::None) { EAssetSetManagerResult::Type Result = (*Context.ShouldSetManager)(ShouldSetContext); switch (Result) { case EAssetSetManagerResult::DoNotSet: break; case EAssetSetManagerResult::SetButDoNotRecurse: ColorsToSet |= ColorsNotManagedInEarlierRound; break; case EAssetSetManagerResult::SetAndRecurse: ColorsToSet |= ColorsNotManagedInEarlierRound; ColorsToRecurse |= ColorsNotManagedInEarlierRound; break; default: checkNoEntry(); break; } } if (ColorsManagedInEarlierRound != EManageSearchColorBit::None) { ShouldSetContext.EdgeFlags = (EAssetSetManagerFlags::Type) (ShouldSetContext.EdgeFlags | EAssetSetManagerFlags::TargetHasExistingManager); EAssetSetManagerResult::Type Result = (*Context.ShouldSetManager)(ShouldSetContext); switch (Result) { case EAssetSetManagerResult::DoNotSet: break; case EAssetSetManagerResult::SetButDoNotRecurse: ColorsToSet |= ColorsManagedInEarlierRound; break; case EAssetSetManagerResult::SetAndRecurse: ColorsToSet |= ColorsManagedInEarlierRound; ColorsToRecurse |= ColorsManagedInEarlierRound; break; default: checkNoEntry(); break; } } if (ColorsToSet != EManageSearchColorBit::None) { TargetNodeData.VisitedByCurrentManager |= ColorsToSet; TargetNodeData.bModifiedByCurrentManager = true; CurrentManagerModifiedNodes.Add(TargetNode); TargetNodeData.CurrentManagerProperties |= (bDirectSet ? EDependencyProperty::Direct : EDependencyProperty::None) | (EnumHasAnyFlags(ColorsToSet, EManageSearchColorBit::CookRule) ? EDependencyProperty::CookRule : EDependencyProperty::None) // Painting with any color, or marking it as Direct, also marks it as painted with Chunking. // There is not a separate flag to store this in EDependencyProperty; the existence of the // dependency implies it is at least a Chunking dependency. ; for (int32 PaintColor = 0; PaintColor < ManageSearchColorsNum; ++PaintColor) { if (EnumHasAnyFlags(ColorsToSet, (EManageSearchColorBit)(1 << ManageSearchColorsNum)) && !TargetNodeData.DebugInstigator[PaintColor]) { TargetNodeData.DebugInstigator[PaintColor] = SourceNode; } } } if (ColorsToRecurse != EManageSearchColorBit::None) { CurrentManagerVisitQueue.Push({ TargetNode, ColorsToRecurse }); } };
10213   Перебор — for (FDependsNode* ManagedNode : ManagerNodeData.DirectManagedAssetsThisRound)
10215     Вызывает VisitNode(ManagerNode, ManagedNode, EDependencyCategory::Manage, EDependencyProperty::Game | EDependencyProperty::Build, EManageSearchColorBit::All)
10220   Если (Context.RecurseType != EDependencyCategory::None)
10222     Цикл с условием — while (CurrentManagerVisitQueue.Num())
10225       Объявляет — TPair<FDependsNode*, EManageSearchColorBit> VisitPair = CurrentManagerVisitQueue.Pop();
10226       Объявляет — FDependsNode* SourceNode = VisitPair.Key;
10227       Объявляет — EManageSearchColorBit VertexPaintColors = VisitPair.Value;
10229       Вызывает SourceNode->IterateOverDependencies([&VisitNode, SourceNode, VertexPaintColors] (FDependsNode* TargetNode, EDependencyCategory DependencyCategory, EDependencyProperty DependencyProperties, bool bDuplicate) { // Skip dependencies that are EditorOnly and non-build. // Propagate only through UsedInGame or Build dependencies. if (EnumHasAnyFlags(DependencyProperties, EDependencyProperty::Game | EDependencyProperty::Build)) { // ChunkManagement propagates through either UsedGame or Build dependencies, but CookRules // propagate only through Game dependencies. EManageSearchColorBit EdgePaintColors; EdgePaintColors = EnumHasAnyFlags(DependencyProperties, EDependencyProperty::Game) ? EManageSearchColorBit::All : EManageSearchColorBit::Chunking; EManageSearchColorBit TargetPaintColors = VertexPaintColors & EdgePaintColors; VisitNode(SourceNode, TargetNode, DependencyCategory, DependencyProperties, TargetPaintColors); } }, Context.RecurseType)
10249   Вызывает ManagerNode->SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::Manage, false)
10250   Записывает в ManagerNodeData.bModifiedByRound значение true
10251   Вызывает CurrentRoundModifiedNodes.Add(ManagerNode)
10253   Перебор — for (FDependsNode* ModifiedNode : CurrentManagerModifiedNodes)
10255     Объявляет — FSetManageReferencesNodeData& ModifiedData = FindOrAddNodeData(ModifiedNode);
10256     Если (!ModifiedData.bModifiedByCurrentManager)
10259       Переходит к следующей итерации — continue;
10262     Вызывает ModifiedNode->SetIsReferencersSorted(false)
10263     Вызывает ModifiedNode->AddReferencer(ManagerNode)
10264     Вызывает ManagerNode->AddDependency(ModifiedNode, EDependencyCategory::Manage, ModifiedData.CurrentManagerProperties)
10267     Обновляет ModifiedData.ManagedInThisRound операцией |= с ModifiedData.VisitedByCurrentManager
10268     Записывает в ModifiedData.bModifiedByRound значение true
10269     Вызывает CurrentRoundModifiedNodes.Add(ModifiedNode)
10271     Записывает в ModifiedData.bModifiedByCurrentManager значение false
10272     Записывает в ModifiedData.VisitedByCurrentManager значение EManageSearchColorBit::None
10273     Записывает в ModifiedData.CurrentManagerProperties значение EDependencyProperty::None
10275   Вызывает CurrentManagerModifiedNodes.Reset()
10276   Вызывает CurrentManagerVisitQueue.Reset()
10279 Ветка препроцессора — #if WITH_EDITOR
10280   Если (!GAssetRegistryManagementPathsPackageDebugName.IsEmpty())
10282     Объявляет — FDependsNode* PackageDebugInfoNode = State.FindDependsNode(FName(*GAssetRegistryManagementPathsPackageDebugName));
10283     Вызывает PrintAssetRegistryManagementPathsPackageDebugInfo(PackageDebugInfoNode, NodeData)
10287 Объявляет — bool bShouldSortDependencies = ShouldSortDependencies();
10288 Объявляет — bool bShouldSortReferencers = ShouldSortReferencers();
10289 Перебор — for (FDependsNode* ModifiedNode : CurrentRoundModifiedNodes)
10291   Объявляет — FSetManageReferencesNodeData& ModifiedData = FindOrAddNodeData(ModifiedNode);
10292   Если (!ModifiedData.bModifiedByRound)
10295     Переходит к следующей итерации — continue;
10300   Обновляет ModifiedData.ManagedInEarlierRound операцией |= с ModifiedData.ManagedInThisRound
10301   Вызывает ModifiedNode->SetIsDependencyListSorted(EDependencyCategory::Manage, bShouldSortDependencies)
10302   Вызывает ModifiedNode->SetIsReferencersSorted(bShouldSortReferencers)
10304   Записывает в ModifiedData.bModifiedByRound значение false
10305   Записывает в ModifiedData.ManagedInThisRound значение EManageSearchColorBit::None
10306   Записывает в ModifiedData.bDirectManagedInThisRound значение false
10307   Вызывает ModifiedData.DirectManagedAssetsThisRound.Empty()
10308   Перебор — for (FDependsNode*& DebugInstigator : ModifiedData.DebugInstigator)
10310     Записывает в DebugInstigator значение nullptr
```

<a id="sym-1175567"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences::__anon4346b7b44f02

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10027 · function

```
FSetManageReferencesNodeData & UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences::__anon4346b7b44f02(FDependsNode* Node)
```

Лямбда AST · строки 10027–10034

```
10026 Захват лямбды — [NodeData]
10028 Объявляет — TUniquePtr<FSetManageReferencesNodeData>& Existing = NodeData->FindOrAdd(Node);
10029 Если (!Existing)
10031   Вызывает Existing.Reset(new FSetManageReferencesNodeData())
10033 Возвращает *Existing
```

<a id="sym-1175568"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences::__anon4346b7b45002

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10052 · function

```
UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences::__anon4346b7b45002(FDependsNode* TargetNode, EDependencyCategory Category, EDependencyProperty Property, bool bUnique)
```

Лямбда AST · строки 10052–10054

```
10050 Захват лямбды — [&NodesToRefreshReferencers]
10053 Вызывает NodesToRefreshReferencers.Add(TargetNode)
```

<a id="sym-1175569"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences::__anon4346b7b45102

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10107 · function

```
UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences::__anon4346b7b45102(FDependsNode* SourceNode, FDependsNode* TargetNode, EDependencyCategory DependencyType, EDependencyProperty PackageDependencyProperties, EManageSearchColorBit PaintColors)
```

Лямбда AST · строки 10107–10209

```
10103 Захват лямбды — [ManagerNode, &Context, &CurrentManagerModifiedNodes, &CurrentManagerVisitQueue, &FindOrAddNodeData]
10109 Объявляет — FSetManageReferencesNodeData& TargetNodeData = FindOrAddNodeData(TargetNode);
10110 Обновляет PaintColors операцией &= с ~TargetNodeData.VisitedByCurrentManager
10111 Если (PaintColors == EManageSearchColorBit::None)
10113   Завершает вызов без значения
10116 Объявляет — EManageSearchColorBit ColorsManagedInEarlierRound = TargetNodeData.ManagedInEarlierRound & PaintColors;
10117 Объявляет — EManageSearchColorBit ColorsNotManagedInEarlierRound = (~TargetNodeData.ManagedInEarlierRound) & PaintColors;
10119 Объявляет — bool bDirectSet = SourceNode == ManagerNode;
10120 Объявляет — EAssetSetManagerFlags::Type EdgeFlagsOtherThanManagedInEarlierRound = (EAssetSetManagerFlags::Type)( (bDirectSet ? EAssetSetManagerFlags::IsDirectSet : 0) | (TargetNodeData.bDirectManagedInThisRound && !bDirectSet ? EAssetSetManagerFlags::TargetHasDirectManager : 0));
10124 Объявляет — FShouldSetManagerContext ShouldSetContext { .Manager = ManagerNode->GetIdentifier(), .Source = SourceNode->GetIdentifier(), .Target = TargetNode->GetIdentifier(), .ManagerAssetFlags = ConstructAssetManagerAssetFlags(*ManagerNode), .SourceAssetFlags = ConstructAssetManagerAssetFlags(*SourceNode), .TargetAssetFlags = ConstructAssetManagerAssetFlags(*TargetNode), .EdgeFlags = EdgeFlagsOtherThanManagedInEarlierRound, .EdgeARCategory = DependencyType, .EdgeARProperties = PackageDependencyProperties };
10137 Объявляет — EManageSearchColorBit ColorsToSet = EManageSearchColorBit::None;
10138 Объявляет — EManageSearchColorBit ColorsToRecurse = EManageSearchColorBit::None;
10140 Если (ColorsNotManagedInEarlierRound != EManageSearchColorBit::None)
10142   Объявляет — EAssetSetManagerResult::Type Result = (*Context.ShouldSetManager)(ShouldSetContext);
10143   Выбор ветви — switch (Result)
10145     Ветка EAssetSetManagerResult::DoNotSet
10146       Выходит из ближайшего цикла или switch — break;
10147     Ветка EAssetSetManagerResult::SetButDoNotRecurse
10148       Обновляет ColorsToSet операцией |= с ColorsNotManagedInEarlierRound
10149       Выходит из ближайшего цикла или switch — break;
10150     Ветка EAssetSetManagerResult::SetAndRecurse
10151       Обновляет ColorsToSet операцией |= с ColorsNotManagedInEarlierRound
10152       Обновляет ColorsToRecurse операцией |= с ColorsNotManagedInEarlierRound
10153       Выходит из ближайшего цикла или switch — break;
10154     Ветка default
10155       Вызывает checkNoEntry()
10156       Выходит из ближайшего цикла или switch — break;
10159 Если (ColorsManagedInEarlierRound != EManageSearchColorBit::None)
10161   Записывает в ShouldSetContext.EdgeFlags значение (EAssetSetManagerFlags::Type) (ShouldSetContext.EdgeFlags | EAssetSetManagerFlags::TargetHasExistingManager)
10163   Объявляет — EAssetSetManagerResult::Type Result = (*Context.ShouldSetManager)(ShouldSetContext);
10164   Выбор ветви — switch (Result)
10166     Ветка EAssetSetManagerResult::DoNotSet
10167       Выходит из ближайшего цикла или switch — break;
10168     Ветка EAssetSetManagerResult::SetButDoNotRecurse
10169       Обновляет ColorsToSet операцией |= с ColorsManagedInEarlierRound
10170       Выходит из ближайшего цикла или switch — break;
10171     Ветка EAssetSetManagerResult::SetAndRecurse
10172       Обновляет ColorsToSet операцией |= с ColorsManagedInEarlierRound
10173       Обновляет ColorsToRecurse операцией |= с ColorsManagedInEarlierRound
10174       Выходит из ближайшего цикла или switch — break;
10175     Ветка default
10176       Вызывает checkNoEntry()
10177       Выходит из ближайшего цикла или switch — break;
10181 Если (ColorsToSet != EManageSearchColorBit::None)
10183   Обновляет TargetNodeData.VisitedByCurrentManager операцией |= с ColorsToSet
10184   Записывает в TargetNodeData.bModifiedByCurrentManager значение true
10185   Вызывает CurrentManagerModifiedNodes.Add(TargetNode)
10187   Обновляет TargetNodeData.CurrentManagerProperties операцией |= с (bDirectSet ? EDependencyProperty::Direct : EDependencyProperty::None) | (EnumHasAnyFlags(ColorsToSet, EManageSearchColorBit::CookRule) ? EDependencyProperty::CookRule : EDependencyProperty::None)
10195   Цикл — for (int32 PaintColor = 0; PaintColor < ManageSearchColorsNum; ++PaintColor)
10197     Если (EnumHasAnyFlags(ColorsToSet, (EManageSearchColorBit)(1 << ManageSearchColorsNum)) && !TargetNodeData.DebugInstigator[PaintColor])
10200       Записывает в TargetNodeData.DebugInstigator[PaintColor] значение SourceNode
10205 Если (ColorsToRecurse != EManageSearchColorBit::None)
10207   Вызывает CurrentManagerVisitQueue.Push({ TargetNode, ColorsToRecurse })
```

<a id="sym-1175570"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences::__anon4346b7b45202

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10232 · function

```
UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences::__anon4346b7b45202(FDependsNode* TargetNode, EDependencyCategory DependencyCategory, EDependencyProperty DependencyProperties, bool bDuplicate)
```

Лямбда AST · строки 10232–10245

```
10229 Захват лямбды — [&VisitNode, SourceNode, VertexPaintColors]
10235 Если (EnumHasAnyFlags(DependencyProperties, EDependencyProperty::Game | EDependencyProperty::Build))
10239   Объявляет — EManageSearchColorBit EdgePaintColors;
10240   Записывает в EdgePaintColors значение EnumHasAnyFlags(DependencyProperties, EDependencyProperty::Game) ? EManageSearchColorBit::All : EManageSearchColorBit::Chunking
10242   Объявляет — EManageSearchColorBit TargetPaintColors = VertexPaintColors & EdgePaintColors;
10243   Вызывает VisitNode(SourceNode, TargetNode, DependencyCategory, DependencyProperties, TargetPaintColors)
```

<a id="sym-1175571"></a>

## UAssetRegistryImpl::SetPrimaryAssetIdForObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10317 · function

```
bool UAssetRegistryImpl::SetPrimaryAssetIdForObjectPath(const FSoftObjectPath & ObjectPath,FPrimaryAssetId PrimaryAssetId)
```

AST · строки 10317–10328

```
10319 Объявляет — UE::AssetRegistry::Impl::FEventContext EventContext;
10320 Объявляет — bool bResult;
10322 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
10323 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(InterfaceLock);
10324 Записывает в bResult значение GuardedData.SetPrimaryAssetIdForObjectPath(EventContext, ObjectPath, PrimaryAssetId)
10326 Вызывает Broadcast(EventContext)
10327 Возвращает bResult
```

<a id="sym-1175572"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetPrimaryAssetIdForObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10333 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::SetPrimaryAssetIdForObjectPath(Impl::FEventContext & EventContext,const FSoftObjectPath & ObjectPath,FPrimaryAssetId PrimaryAssetId)
```

AST · строки 10333–10351

```
10335 Объявляет — FAssetData* AssetData = State.GetMutableAssetByObjectPath(ObjectPath);
10337 Если (!AssetData)
10339   Возвращает false
10342 Объявляет — FAssetDataTagMap TagsAndValues = AssetData->TagsAndValues.CopyMap();
10343 Вызывает TagsAndValues.Add(FPrimaryAssetId::PrimaryAssetTypeTag, PrimaryAssetId.PrimaryAssetType.ToString())
10344 Вызывает TagsAndValues.Add(FPrimaryAssetId::PrimaryAssetNameTag, PrimaryAssetId.PrimaryAssetName.ToString())
10346 Объявляет — FAssetData NewAssetData(*AssetData);
10347 Записывает в NewAssetData.TagsAndValues значение FAssetDataTagMapSharedView(MoveTemp(TagsAndValues))
10348 Вызывает UpdateAssetData(EventContext, AssetData, MoveTemp(NewAssetData), false /* bKeepDeletedTags */)
10350 Возвращает true
```

<a id="sym-1175573"></a>

## FAssetRegistryDependencyOptions::GetPackageQuery

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10355 · function

```
bool FAssetRegistryDependencyOptions::GetPackageQuery(UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 10355–10373

```
10357 Записывает в Flags значение UE::AssetRegistry::FDependencyQuery()
10359 Объявляет — bool bHasFilter = false;
10360 Если (bIncludeSoftPackageReferences || bIncludeHardPackageReferences)
10362   Если (!bIncludeSoftPackageReferences)
10362     Обновляет Flags.Required операцией |= с UE::AssetRegistry::EDependencyProperty::Hard
10363   Если (!bIncludeHardPackageReferences)
10363     Обновляет Flags.Excluded операцией |= с UE::AssetRegistry::EDependencyProperty::Hard
10364   Записывает в bHasFilter значение true
10366 Если (bIncludeGamePackageReferences || bIncludeEditorOnlyPackageReferences)
10368   Если (!bIncludeGamePackageReferences)
10368     Обновляет Flags.Excluded операцией |= с UE::AssetRegistry::EDependencyProperty::Game
10369   Если (!bIncludeEditorOnlyPackageReferences)
10369     Обновляет Flags.Required операцией |= с UE::AssetRegistry::EDependencyProperty::Game
10370   Записывает в bHasFilter значение true
10372 Возвращает bHasFilter
```

<a id="sym-1175574"></a>

## FAssetRegistryDependencyOptions::GetSearchableNameQuery

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10375 · function

```
bool FAssetRegistryDependencyOptions::GetSearchableNameQuery(UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 10375–10379

```
10377 Записывает в Flags значение UE::AssetRegistry::FDependencyQuery()
10378 Возвращает bIncludeSearchableNames
```

<a id="sym-1175575"></a>

## FAssetRegistryDependencyOptions::GetManageQuery

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10381 · function

```
bool FAssetRegistryDependencyOptions::GetManageQuery(UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 10381–10391

```
10383 Записывает в Flags значение UE::AssetRegistry::FDependencyQuery()
10384 Если (bIncludeSoftManagementReferences || bIncludeHardManagementReferences)
10386   Если (!bIncludeSoftManagementReferences)
10386     Обновляет Flags.Required операцией |= с UE::AssetRegistry::EDependencyProperty::Direct
10387   Если (!bIncludeHardManagementReferences)
10387     Обновляет Flags.Excluded операцией |= с UE::AssetRegistry::EDependencyProperty::Direct
10388   Возвращает true
10390 Возвращает false
```

<a id="sym-1175576"></a>

## FAssetDependency::WriteCompactBinary

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10393 · function

```
void FAssetDependency::WriteCompactBinary(FCbWriter & Writer) const
```

AST · строки 10393–10402

```
10395 Вызывает Writer.BeginArray()
10396 Операция — Writer << AssetId
10397 Операция — static_assert(sizeof(uint8) >= sizeof(Category));
10398 Вызывает Writer.AddInteger((uint8)Category)
10399 Операция — static_assert(sizeof(uint8) >= sizeof(Properties));
10400 Вызывает Writer.AddInteger((uint8)Properties)
10401 Вызывает Writer.EndArray()
```

<a id="sym-1175577"></a>

## LoadFromCompactBinary

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10404 · function

```
bool LoadFromCompactBinary(FCbFieldView Field,FAssetDependency & Dependency)
```

AST · строки 10404–10438

```
10406 Объявляет — FCbArrayView ArrayField = Field.AsArrayView();
10407 Если (ArrayField.Num() < 3)
10409   Записывает в Dependency значение FAssetDependency()
10410   Возвращает false
10412 Объявляет — FCbFieldViewIterator Iter = ArrayField.CreateViewIterator();
10413 Если (!LoadFromCompactBinary(Iter++, Dependency.AssetId))
10415   Записывает в Dependency значение FAssetDependency()
10416   Возвращает false
10418 Объявляет — uint8 Value;
10419 Если (LoadFromCompactBinary(Iter++, Value))
10421   Записывает в Dependency.Category значение (UE::AssetRegistry::EDependencyCategory)Value
10423 Иначе
10425   Записывает в Dependency значение FAssetDependency()
10426   Возвращает false
10428 Если (LoadFromCompactBinary(Iter++, Value))
10430   Записывает в Dependency.Properties значение (UE::AssetRegistry::EDependencyProperty)Value
10432 Иначе
10434   Записывает в Dependency значение FAssetDependency()
10435   Возвращает false
10437 Возвращает true
```

<a id="sym-1175578"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetState

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10443 · function

```
const FAssetRegistryState & UE::AssetRegistry::FAssetRegistryImpl::GetState() const
```

Границы Ctags · строки 10443–10446

```
10445 Возвращает State
```

<a id="sym-1175579"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetCachedPathTree

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10448 · function

```
const FPathTree & UE::AssetRegistry::FAssetRegistryImpl::GetCachedPathTree() const
```

Границы Ctags · строки 10448–10451

```
10450 Возвращает CachedPathTree
```

<a id="sym-1175580"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetCachedEmptyPackages

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10453 · function

```
const TSet<FName> & UE::AssetRegistry::FAssetRegistryImpl::GetCachedEmptyPackages() const
```

Границы Ctags · строки 10453–10456

```
10455 Возвращает CachedEmptyPackages
```

<a id="sym-1175581"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipAsset

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10458 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipAsset(FTopLevelAssetPath AssetClass,uint32 PackageFlags) const
```

AST · строки 10458–10466

```
10460 Ветка препроцессора — #if WITH_ENGINE && WITH_EDITOR
10461   Объявляет — UE::TReadScopeLock ReadLock(SkipClassesLock);
10462   Возвращает Utils::ShouldSkipAsset(AssetClass, PackageFlags, SkipUncookedClasses, SkipCookedClasses)
10463   Ветка препроцессора — #else
10464     Возвращает false
```

<a id="sym-1175582"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipAsset

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10468 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipAsset(const UObject * InAsset) const
```

AST · строки 10468–10476

```
10470 Ветка препроцессора — #if WITH_ENGINE && WITH_EDITOR
10471   Объявляет — UE::TReadScopeLock ReadLock(SkipClassesLock);
10472   Возвращает Utils::ShouldSkipAsset(InAsset, SkipUncookedClasses, SkipCookedClasses)
10473   Ветка препроцессора — #else
10474     Возвращает false
```

<a id="sym-1175583"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PruneAndCoalescePackagesRequiringDependencyCalculation

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10479 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::PruneAndCoalescePackagesRequiringDependencyCalculation(TSet<FName> & BackgroundPackages,TSet<FName> & GameThreadPackages,Impl::FInterruptionContext & InOutInterruptionContext)
```

AST · строки 10479–10534

```
10482 Вызывает RebuildAssetDependencyGathererMapIfNeeded()
10484 Объявляет — FReadScopeLock GathererClassScopeLock(RegisteredDependencyGathererClassesLock);
10488 Объявляет — uint64 IterationCounter = 0;
10489 Объявляет — auto ProcessSet = [&InOutInterruptionContext, &IterationCounter, this](TSet<FName>& SourceSet, TSet<FName>* OptDestinationSet)->void { for (auto Iter = SourceSet.CreateIterator(); Iter; ++Iter) { bool HasAnyRegisteredDependencyGatherers = false; State.EnumerateAssetsByPackageName(*Iter, [this, &HasAnyRegisteredDependencyGatherers](const FAssetData* AssetData) { if (RegisteredDependencyGathererClasses.Contains(AssetData->AssetClassPath)) { HasAnyRegisteredDependencyGatherers = true; return false; // stop iterating } return true; // Keep iterating }); // If we need to process this asset and we have a destination set, move it there if ((OptDestinationSet != nullptr) && HasAnyRegisteredDependencyGatherers) { OptDestinationSet->Add(*Iter); Iter.RemoveCurrent(); } else if (!HasAnyRegisteredDependencyGatherers) { // If we don't have to process this asset, remove it from whichever list it is in Iter.RemoveCurrent(); } if ((++IterationCounter % 50) == 0) { if (InOutInterruptionContext.ShouldExitEarly()) { return; } } } };
10528 Вызывает ProcessSet(GameThreadPackages, nullptr)
10529 Если (InOutInterruptionContext.ShouldExitEarly())
10531   Завершает вызов без значения
10533 Вызывает ProcessSet(BackgroundPackages, &GameThreadPackages)
```

<a id="sym-1175584"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PruneAndCoalescePackagesRequiringDependencyCalculation::__anon4346b7b45302

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10491 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::PruneAndCoalescePackagesRequiringDependencyCalculation::__anon4346b7b45302(TSet<FName>& SourceSet, TSet<FName>* OptDestinationSet)
```

Лямбда AST · строки 10491–10526

```
10489 Захват лямбды — [&InOutInterruptionContext, &IterationCounter, this]
10492 Цикл — for (auto Iter = SourceSet.CreateIterator(); Iter; ++Iter)
10494   Объявляет — bool HasAnyRegisteredDependencyGatherers = false;
10495   Вызывает State.EnumerateAssetsByPackageName(*Iter, [this, &HasAnyRegisteredDependencyGatherers](const FAssetData* AssetData) { if (RegisteredDependencyGathererClasses.Contains(AssetData->AssetClassPath)) { HasAnyRegisteredDependencyGatherers = true; return false; // stop iterating } return true; // Keep iterating })
10507   Если ((OptDestinationSet != nullptr) && HasAnyRegisteredDependencyGatherers)
10509     Вызывает OptDestinationSet->Add(*Iter)
10510     Вызывает Iter.RemoveCurrent()
10512   Иначе
10512     Если (!HasAnyRegisteredDependencyGatherers)
10515       Вызывает Iter.RemoveCurrent()
10518   Если ((++IterationCounter % 50) == 0)
10520     Если (InOutInterruptionContext.ShouldExitEarly())
10522       Завершает вызов без значения
```

<a id="sym-1175585"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PruneAndCoalescePackagesRequiringDependencyCalculation::__anon4346b7b45302::__anon4346b7b45402

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10497 · function

```
UE::AssetRegistry::FAssetRegistryImpl::PruneAndCoalescePackagesRequiringDependencyCalculation::__anon4346b7b45302::__anon4346b7b45402(const FAssetData* AssetData)
```

Лямбда AST · строки 10497–10504

```
10496 Захват лямбды — [this, &HasAnyRegisteredDependencyGatherers]
10498 Если (RegisteredDependencyGathererClasses.Contains(AssetData->AssetClassPath))
10500   Записывает в HasAnyRegisteredDependencyGatherers значение true
10501   Возвращает false
10503 Возвращает true
```

<a id="sym-1175586"></a>

## UE::AssetRegistry::Impl::FEventContext::Clear

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10540 · function

```
void UE::AssetRegistry::Impl::FEventContext::Clear()
```

AST · строки 10540–10551

```
10542 Записывает в bScanStartedEventBroadcast значение false
10543 Записывает в bFileLoadedEventBroadcast значение false
10544 Записывает в bKnownGathersCompleteEventBroadcast значение false
10545 Записывает в bHasSentFileLoadedEventBroadcast значение false
10546 Вызывает ProgressUpdateData.Reset()
10547 Вызывает PathEvents.Empty()
10548 Вызывает AssetEvents.Empty()
10549 Вызывает RequiredLoads.Empty()
10550 Вызывает BlockedFiles.Empty()
```

<a id="sym-1175587"></a>

## UE::AssetRegistry::Impl::FEventContext::IsEmpty

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10553 · function

```
bool UE::AssetRegistry::Impl::FEventContext::IsEmpty() const
```

AST · строки 10553–10563

```
10555 Возвращает !bScanStartedEventBroadcast && !bFileLoadedEventBroadcast && !bKnownGathersCompleteEventBroadcast && !ProgressUpdateData.IsSet() && PathEvents.Num() == 0 && AssetEvents.Num() == 0 && RequiredLoads.Num() == 0 && BlockedFiles.Num() == 0
```

<a id="sym-1175588"></a>

## UE::AssetRegistry::Impl::FEventContext::Append

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10565 · function

```
void UE::AssetRegistry::Impl::FEventContext::Append(FEventContext && Other)
```

AST · строки 10565–10585

```
10567 Если (&Other == this)
10569   Завершает вызов без значения
10571 Обновляет bScanStartedEventBroadcast операцией |= с Other.bScanStartedEventBroadcast
10572 Записывает в Other.bScanStartedEventBroadcast значение false
10573 Обновляет bFileLoadedEventBroadcast операцией |= с Other.bFileLoadedEventBroadcast
10574 Записывает в Other.bFileLoadedEventBroadcast значение false
10575 Обновляет bKnownGathersCompleteEventBroadcast операцией |= с Other.bKnownGathersCompleteEventBroadcast
10576 Записывает в Other.bKnownGathersCompleteEventBroadcast значение false
10577 Если (Other.ProgressUpdateData.IsSet())
10579   Записывает в ProgressUpdateData значение MoveTemp(Other.ProgressUpdateData)
10581 Вызывает PathEvents.Append(MoveTemp(Other.PathEvents))
10582 Вызывает AssetEvents.Append(MoveTemp(Other.AssetEvents))
10583 Вызывает RequiredLoads.Append(MoveTemp(Other.RequiredLoads))
10584 Вызывает BlockedFiles.Append(MoveTemp(Other.BlockedFiles))
```

<a id="sym-1175589"></a>

## UAssetRegistryImpl::ReadLockEnumerateAllTagToAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10591 · function

```
void UAssetRegistryImpl::ReadLockEnumerateAllTagToAssetDatas(TFunctionRef<bool (FName TagName,IAssetRegistry::FEnumerateAssetDatasFunc EnumerateAssets)> Callback) const
```

AST · строки 10591–10595

```
10593 Объявляет — UE::AssetRegistry::FInterfaceReadScopeLock InterfaceScopeLock(InterfaceLock);
10594 Вызывает GuardedData.GetState().EnumerateTagToAssetDatas(Callback)
```

<a id="sym-1175590"></a>

## UAssetRegistryImpl::CanBroadcastEvents

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10597 · function

```
bool UAssetRegistryImpl::CanBroadcastEvents() const
```

AST · строки 10597–10600

```
10599 Возвращает IsInGameThread() && !FUObjectThreadContext::Get().IsRoutingPostLoad
```

<a id="sym-1175591"></a>

## UAssetRegistryImpl::Broadcast

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10602 · function

```
void UAssetRegistryImpl::Broadcast(UE::AssetRegistry::Impl::FEventContext & EventContext,bool bAllowFileLoadedEvent)
```

AST · строки 10602–10890

```
10604 Объявляет — using namespace UE::AssetRegistry::Impl;
10605 Если (!CanBroadcastEvents())
10610   Если (EventContext.IsEmpty())
10612     Завершает вызов без значения
10616   Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
10617   Вызывает check(&EventContext != &DeferredEvents)
10618   Вызывает DeferredEvents.Append(MoveTemp(EventContext))
10619   Вызывает RequestTick()
10620   Вызывает EventContext.Clear()
10621   Завершает вызов без значения
10624 Если (EventContext.bScanStartedEventBroadcast)
10627   Вызывает ScanStartedEvent.Broadcast()
10628   Записывает в EventContext.bScanStartedEventBroadcast значение false
10631 Если (EventContext.PathEvents.Num())
10633   Если (PathsAddedEvent.IsBound() || PathsRemovedEvent.IsBound() || PathAddedEvent.IsBound() || PathRemovedEvent.IsBound())
10637     Объявляет — TArray<FStringView> Params;
10639     Объявляет — bool bCurrentBatchIsAdd = EventContext.PathEvents[0].Get<1>() == FEventContext::EEvent::Added;
10640     Перебор — for (const TPair<FString, FEventContext::EEvent>& PathEvent : EventContext.PathEvents)
10642       Объявляет — const FString& Path = PathEvent.Get<0>();
10643       Объявляет — bool bEventIsAdd = PathEvent.Get<1>() == FEventContext::EEvent::Added;
10644       Если (bEventIsAdd != bCurrentBatchIsAdd)
10646         Вызывает (bCurrentBatchIsAdd ? PathsAddedEvent : PathsRemovedEvent).Broadcast(MakeArrayView(Params))
10647         Вызывает Params.Reset()
10648         Записывает в bCurrentBatchIsAdd значение bEventIsAdd
10650       Вызывает Params.Add(FStringView(Path))
10652     Если (Params.Num() != 0)
10654       Вызывает (bCurrentBatchIsAdd ? PathsAddedEvent : PathsRemovedEvent).Broadcast(MakeArrayView(Params))
10658     Если (PathAddedEvent.IsBound() || PathRemovedEvent.IsBound())
10660       Перебор — for (const TPair<FString, FEventContext::EEvent>& PathEvent : EventContext.PathEvents)
10662         Объявляет — const FString& Path = PathEvent.Get<0>();
10663         Выбор ветви — switch (PathEvent.Get<1>())
10665           Ветка FEventContext::EEvent::Added
10666             Вызывает PathAddedEvent.Broadcast(Path)
10667             Выходит из ближайшего цикла или switch — break;
10668           Ветка FEventContext::EEvent::Removed
10669             Вызывает PathRemovedEvent.Broadcast(Path)
10670             Выходит из ближайшего цикла или switch — break;
10675   Вызывает EventContext.PathEvents.Empty()
10678 Если (EventContext.AssetEvents.Num())
10681   Объявляет — constexpr uint32 EventTypeCount = static_cast<uint32>(FEventContext::EEvent::MAX);
10682   Операция — static_assert(EventTypeCount == 4, "Loop needs to be rewritten to correctly order new event types");
10683   Объявляет — bool bHasListeners = AssetAddedEvent.IsBound() || AssetRemovedEvent.IsBound() || AssetUpdatedEvent.IsBound() || AssetUpdatedOnDiskEvent.IsBound();
10685   Если (!bHasListeners)
10687     Цикл — for (int32 i = 0; i < EventTypeCount; ++i)
10689       Если (BatchedAssetEvents[i].IsBound())
10691         Записывает в bHasListeners значение true
10692         Выходит из ближайшего цикла или switch — break;
10697   Если (bHasListeners)
10699     Объявляет — TArray<FAssetData> EventBatches[EventTypeCount];
10702     Объявляет — uint32 EventBatchCounters[EventTypeCount] = { 0 };
10703     Перебор — for (const TPair<FAssetData, FEventContext::EEvent>& AssetEvent : EventContext.AssetEvents)
10705       Объявляет — FEventContext::EEvent Event = AssetEvent.Get<1>();
10706       Операция — EventBatchCounters[static_cast<int32>(Event)]++
10709     Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(EventBatches); ++i)
10711       Вызывает EventBatches[i].Reserve(EventBatchCounters[i])
10715     Объявляет — FEventContext::EEvent LastEvent = EventContext.AssetEvents[0].Get<1>();
10716     Объявляет — auto FlushBatchedEvents = [&EventBatches, &Events = BatchedAssetEvents]() { for (int32 i = 0; i < UE_ARRAY_COUNT(EventBatches); ++i) { if (EventBatches[i].Num()) { Events[i].Broadcast(EventBatches[i]); EventBatches[i].Reset(); } } };
10728     Перебор — for (const TPair<FAssetData, FEventContext::EEvent>& AssetEvent : EventContext.AssetEvents)
10730       Объявляет — const FAssetData& AssetData = AssetEvent.Get<0>();
10731       Объявляет — FEventContext::EEvent Event = AssetEvent.Get<1>();
10734       Если ((Event == FEventContext::EEvent::Removed) != (LastEvent == FEventContext::EEvent::Removed))
10736         Вызывает FlushBatchedEvents()
10738       Вызывает EventBatches[static_cast<int32>(Event)].Add(AssetData)
10739       Записывает в LastEvent значение Event
10742     Вызывает FlushBatchedEvents()
10745     Перебор — for (const TPair<FAssetData, FEventContext::EEvent>& AssetEvent : EventContext.AssetEvents)
10747       Объявляет — const FAssetData& AssetData = AssetEvent.Get<0>();
10748       Выбор ветви — switch (AssetEvent.Get<1>())
10750         Ветка FEventContext::EEvent::Added
10751           Вызывает AssetAddedEvent.Broadcast(AssetData)
10752           Выходит из ближайшего цикла или switch — break;
10753         Ветка FEventContext::EEvent::Removed
10754           Вызывает AssetRemovedEvent.Broadcast(AssetData)
10755           Выходит из ближайшего цикла или switch — break;
10756         Ветка FEventContext::EEvent::Updated
10757           Вызывает AssetUpdatedEvent.Broadcast(AssetData)
10758           Выходит из ближайшего цикла или switch — break;
10759         Ветка FEventContext::EEvent::UpdatedOnDisk
10760           Вызывает AssetUpdatedOnDiskEvent.Broadcast(AssetData)
10761           Выходит из ближайшего цикла или switch — break;
10762         Ветка default
10763           Вызывает checkNoEntry()
10764           Выходит из ближайшего цикла или switch — break;
10768   Вызывает EventContext.AssetEvents.Empty()
10770 Если (EventContext.VerseEvents.Num())
10772   Если (VerseAddedEvent.IsBound() || VerseRemovedEvent.IsBound())
10774     Перебор — for (const TPair<FName, FEventContext::EEvent>& VerseEvent : EventContext.VerseEvents)
10776       Объявляет — const FName& VerseFilepath = VerseEvent.Get<0>();
10777       Выбор ветви — switch (VerseEvent.Get<1>())
10779         Ветка FEventContext::EEvent::Added
10780           Вызывает VerseAddedEvent.Broadcast(VerseFilepath)
10781           Выходит из ближайшего цикла или switch — break;
10782         Ветка FEventContext::EEvent::Removed
10783           Вызывает VerseRemovedEvent.Broadcast(VerseFilepath)
10784           Выходит из ближайшего цикла или switch — break;
10787         Ветка FEventContext::EEvent::Updated
10788           Операция — [[fallthrough]];
10789         Ветка FEventContext::EEvent::UpdatedOnDisk
10790           Операция — [[fallthrough]];
10791         Ветка default
10792           Выходит из ближайшего цикла или switch — break;
10796   Вызывает EventContext.VerseEvents.Empty()
10798 Если (EventContext.RequiredLoads.Num())
10800   Объявляет — TArray<int32> RequestIds;
10801   Перебор — for (const FString& RequiredLoad : EventContext.RequiredLoads)
10803     Вызывает RequestIds.Add(LoadPackageAsync(*RequiredLoad))
10805   Если (!RequestIds.IsEmpty())
10807     Вызывает FlushAsyncLoading(RequestIds)
10809   Вызывает EventContext.RequiredLoads.Empty()
10811 Если (EventContext.BlockedFiles.Num())
10813   Вызывает FilesBlockedEvent.Broadcast(EventContext.BlockedFiles)
10814   Вызывает EventContext.BlockedFiles.Empty()
10817 Если (EventContext.ProgressUpdateData.IsSet())
10819   Вызывает FileLoadProgressUpdatedEvent.Broadcast(*EventContext.ProgressUpdateData)
10820   Вызывает EventContext.ProgressUpdateData.Reset()
10828 Если (EventContext.bFileLoadedEventBroadcast || EventContext.bKnownGathersCompleteEventBroadcast)
10830   Объявляет — bool bLocalFileLoadedEventBroadcast = EventContext.bFileLoadedEventBroadcast;
10831   Объявляет — bool bLocalKnownGathersCompleteEventBroadcast = EventContext.bKnownGathersCompleteEventBroadcast;
10833   Если (!bAllowFileLoadedEvent)
10836     Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
10839     Вызывает check(&EventContext != &DeferredEvents)
10840     Вызывает DeferredEvents.Append(MoveTemp(EventContext))
10841     Вызывает RequestTick()
10842     Вызывает EventContext.Clear()
10843     Вызывает check(!EventContext.bFileLoadedEventBroadcast && !EventContext.bKnownGathersCompleteEventBroadcast)
10844     Вызывает check(!bLocalFileLoadedEventBroadcast || DeferredEvents.bFileLoadedEventBroadcast)
10845     Вызывает check(!bLocalKnownGathersCompleteEventBroadcast || DeferredEvents.bKnownGathersCompleteEventBroadcast)
10846     Завершает вызов без значения
10849   Объявляет — FEventContext CopiedDeferredEvents;
10851   Объявляет — FScopeLock DeferredEventsLock(&DeferredEventsCriticalSection);
10852   Вызывает check(&EventContext != &DeferredEvents)
10853   Записывает в CopiedDeferredEvents значение MoveTemp(DeferredEvents)
10854   Вызывает DeferredEvents.Clear()
10856   Если (!CopiedDeferredEvents.IsEmpty())
10861     Обновляет bLocalFileLoadedEventBroadcast операцией |= с CopiedDeferredEvents.bFileLoadedEventBroadcast
10862     Записывает в CopiedDeferredEvents.bFileLoadedEventBroadcast значение false
10864     Обновляет bLocalKnownGathersCompleteEventBroadcast операцией |= с CopiedDeferredEvents.bKnownGathersCompleteEventBroadcast
10865     Записывает в CopiedDeferredEvents.bKnownGathersCompleteEventBroadcast значение false
10867     Вызывает Broadcast(CopiedDeferredEvents, false /* bAllowFileLoadedEvent */)
10873   Если (bLocalFileLoadedEventBroadcast)
10875     Объявляет — double BroadcastTimeStart = FPlatformTime::Seconds();
10876     Вызывает UE_LOGF(LogAssetRegistry, Display, "Starting OnFilesLoaded.Broadcast")
10877     Вызывает FileLoadedEvent.Broadcast()
10878     Вызывает ScanEndedEvent.Broadcast()
10879     Вызывает UE_LOGF(LogAssetRegistry, Display, "Completed OnFilesLoaded.Broadcast: %.3fs", FPlatformTime::Seconds() - BroadcastTimeStart)
10881     Записывает в EventContext.bHasSentFileLoadedEventBroadcast значение true
10882     Записывает в EventContext.bFileLoadedEventBroadcast значение false
10884   Если (bLocalKnownGathersCompleteEventBroadcast)
10886     Вызывает KnownGathersCompleteEvent.Broadcast()
10887     Записывает в EventContext.bKnownGathersCompleteEventBroadcast значение false
```

<a id="sym-1175592"></a>

## UAssetRegistryImpl::Broadcast::__anon4346b7b45502

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10717 · function

```
UAssetRegistryImpl::Broadcast::__anon4346b7b45502()
```

Лямбда AST · строки 10717–10726

```
10716 Захват лямбды — [&EventBatches, &Events = BatchedAssetEvents]
10718 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(EventBatches); ++i)
10720   Если (EventBatches[i].Num())
10722     Вызывает Events[i].Broadcast(EventBatches[i])
10723     Вызывает EventBatches[i].Reset()
```

<a id="sym-1175593"></a>

## UAssetRegistryImpl::OnFilesBlocked

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10893 · function

```
UAssetRegistryImpl::FFilesBlockedEvent & UAssetRegistryImpl::OnFilesBlocked()
```

Границы Ctags · строки 10893–10896

```
10895 Возвращает FilesBlockedEvent
```

<a id="sym-1175594"></a>

## UAssetRegistryImpl::OnPathsAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10898 · function

```
UAssetRegistryImpl::FPathsEvent & UAssetRegistryImpl::OnPathsAdded()
```

Границы Ctags · строки 10898–10901

```
10900 Возвращает PathsAddedEvent
```

<a id="sym-1175595"></a>

## UAssetRegistryImpl::OnPathsRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10903 · function

```
UAssetRegistryImpl::FPathsEvent & UAssetRegistryImpl::OnPathsRemoved()
```

Границы Ctags · строки 10903–10906

```
10905 Возвращает PathsRemovedEvent
```

<a id="sym-1175596"></a>

## UAssetRegistryImpl::OnPathAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10908 · function

```
UAssetRegistryImpl::FPathAddedEvent & UAssetRegistryImpl::OnPathAdded()
```

Границы Ctags · строки 10908–10911

```
10910 Возвращает PathAddedEvent
```

<a id="sym-1175597"></a>

## UAssetRegistryImpl::OnPathRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10913 · function

```
UAssetRegistryImpl::FPathRemovedEvent & UAssetRegistryImpl::OnPathRemoved()
```

Границы Ctags · строки 10913–10916

```
10915 Возвращает PathRemovedEvent
```

<a id="sym-1175598"></a>

## UAssetRegistryImpl::OnAssetCollision_Private

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10918 · function

```
IAssetRegistry::FAssetCollisionEvent & UAssetRegistryImpl::OnAssetCollision_Private()
```

Возвращает результат GuardedData.OnAssetCollision_Private без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10918–10921

```
10920 Возвращает GuardedData.OnAssetCollision_Private()
```

<a id="sym-1175599"></a>

## UAssetRegistryImpl::OnAssetAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10923 · function

```
UAssetRegistryImpl::FAssetAddedEvent & UAssetRegistryImpl::OnAssetAdded()
```

Границы Ctags · строки 10923–10926

```
10925 Возвращает AssetAddedEvent
```

<a id="sym-1175600"></a>

## UAssetRegistryImpl::OnAssetRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10928 · function

```
UAssetRegistryImpl::FAssetRemovedEvent & UAssetRegistryImpl::OnAssetRemoved()
```

Границы Ctags · строки 10928–10931

```
10930 Возвращает AssetRemovedEvent
```

<a id="sym-1175601"></a>

## UAssetRegistryImpl::OnAssetRenamed

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10933 · function

```
UAssetRegistryImpl::FAssetRenamedEvent & UAssetRegistryImpl::OnAssetRenamed()
```

Границы Ctags · строки 10933–10936

```
10935 Возвращает AssetRenamedEvent
```

<a id="sym-1175602"></a>

## UAssetRegistryImpl::OnAssetUpdated

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10938 · function

```
UAssetRegistryImpl::FAssetUpdatedEvent & UAssetRegistryImpl::OnAssetUpdated()
```

Границы Ctags · строки 10938–10941

```
10940 Возвращает AssetUpdatedEvent
```

<a id="sym-1175603"></a>

## UAssetRegistryImpl::OnAssetUpdatedOnDisk

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10943 · function

```
UAssetRegistryImpl::FAssetUpdatedEvent & UAssetRegistryImpl::OnAssetUpdatedOnDisk()
```

Границы Ctags · строки 10943–10946

```
10945 Возвращает AssetUpdatedOnDiskEvent
```

<a id="sym-1175604"></a>

## UAssetRegistryImpl::OnAssetsAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10948 · function

```
UAssetRegistryImpl::FAssetsEvent & UAssetRegistryImpl::OnAssetsAdded()
```

Границы Ctags · строки 10948–10951

```
10950 Возвращает BatchedAssetEvents[static_cast<SIZE_T>(UE::AssetRegistry::Impl::FEventContext::EEvent::Added)]
```

<a id="sym-1175605"></a>

## UAssetRegistryImpl::OnAssetsUpdated

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10953 · function

```
UAssetRegistryImpl::FAssetsEvent & UAssetRegistryImpl::OnAssetsUpdated()
```

Границы Ctags · строки 10953–10956

```
10955 Возвращает BatchedAssetEvents[static_cast<SIZE_T>(UE::AssetRegistry::Impl::FEventContext::EEvent::Updated)]
```

<a id="sym-1175606"></a>

## UAssetRegistryImpl::OnAssetsUpdatedOnDisk

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10958 · function

```
UAssetRegistryImpl::FAssetsEvent & UAssetRegistryImpl::OnAssetsUpdatedOnDisk()
```

Границы Ctags · строки 10958–10961

```
10960 Возвращает BatchedAssetEvents[static_cast<SIZE_T>(UE::AssetRegistry::Impl::FEventContext::EEvent::UpdatedOnDisk)]
```

<a id="sym-1175607"></a>

## UAssetRegistryImpl::OnAssetsRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10963 · function

```
UAssetRegistryImpl::FAssetsEvent & UAssetRegistryImpl::OnAssetsRemoved()
```

Границы Ctags · строки 10963–10966

```
10965 Возвращает BatchedAssetEvents[static_cast<SIZE_T>(UE::AssetRegistry::Impl::FEventContext::EEvent::Removed)]
```

<a id="sym-1175608"></a>

## UAssetRegistryImpl::OnInMemoryAssetCreated

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10968 · function

```
UAssetRegistryImpl::FInMemoryAssetCreatedEvent & UAssetRegistryImpl::OnInMemoryAssetCreated()
```

Границы Ctags · строки 10968–10971

```
10970 Возвращает InMemoryAssetCreatedEvent
```

<a id="sym-1175609"></a>

## UAssetRegistryImpl::OnInMemoryAssetDeleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10973 · function

```
UAssetRegistryImpl::FInMemoryAssetDeletedEvent & UAssetRegistryImpl::OnInMemoryAssetDeleted()
```

Границы Ctags · строки 10973–10976

```
10975 Возвращает InMemoryAssetDeletedEvent
```

<a id="sym-1175610"></a>

## UAssetRegistryImpl::OnVerseAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10978 · function

```
UAssetRegistryImpl::FVerseAddedEvent & UAssetRegistryImpl::OnVerseAdded()
```

Границы Ctags · строки 10978–10981

```
10980 Возвращает VerseAddedEvent
```

<a id="sym-1175611"></a>

## UAssetRegistryImpl::OnVerseRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10983 · function

```
UAssetRegistryImpl::FVerseRemovedEvent & UAssetRegistryImpl::OnVerseRemoved()
```

Границы Ctags · строки 10983–10986

```
10985 Возвращает VerseRemovedEvent
```

<a id="sym-1175612"></a>

## UAssetRegistryImpl::OnFilesLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10988 · function

```
UAssetRegistryImpl::FFilesLoadedEvent & UAssetRegistryImpl::OnFilesLoaded()
```

Границы Ctags · строки 10988–10991

```
10990 Возвращает FileLoadedEvent
```

<a id="sym-1175613"></a>

## UAssetRegistryImpl::OnFileLoadProgressUpdated

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10993 · function

```
UAssetRegistryImpl::FFileLoadProgressUpdatedEvent & UAssetRegistryImpl::OnFileLoadProgressUpdated()
```

Границы Ctags · строки 10993–10996

```
10995 Возвращает FileLoadProgressUpdatedEvent
```

<a id="sym-1175614"></a>

## UAssetRegistryImpl::OnScanStarted

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 10998 · function

```
UAssetRegistryImpl::FScanStartedEvent & UAssetRegistryImpl::OnScanStarted()
```

Границы Ctags · строки 10998–11001

```
11000 Возвращает ScanStartedEvent
```

<a id="sym-1175615"></a>

## UAssetRegistryImpl::OnScanEnded

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11003 · function

```
UAssetRegistryImpl::FScanEndedEvent & UAssetRegistryImpl::OnScanEnded()
```

Границы Ctags · строки 11003–11006

```
11005 Возвращает ScanEndedEvent
```

<a id="sym-1175616"></a>

## UAssetRegistryImpl::OnKnownGathersComplete

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11008 · function

```
UAssetRegistryImpl::FKnownGathersCompleteEvent & UAssetRegistryImpl::OnKnownGathersComplete()
```

Границы Ctags · строки 11008–11011

```
11010 Возвращает KnownGathersCompleteEvent
```

<a id="sym-1175617"></a>

## UE::AssetRegistry::GetMostImportantAsset

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11015 · function

```
const FAssetData * UE::AssetRegistry::GetMostImportantAsset(TConstArrayView<const FAssetData * > PackageAssetDatas,EGetMostImportantAssetFlags InFlags)
```

AST · строки 11015–11091

```
11017 Если (PackageAssetDatas.Num() == 1)
11019   Возвращает PackageAssetDatas[0]
11025 Объявляет — int32 TopLevelAssetCount = 0;
11030 Объявляет — auto AssetDataLessThan = [](const FAssetData* LHS, const FAssetData* RHS) { int32 ClassCompare = LHS->AssetClassPath.Compare(RHS->AssetClassPath); if (ClassCompare == 0) { return LHS->AssetName.LexicalLess(RHS->AssetName); } return ClassCompare < 0; };
11040 Объявляет — const FAssetData* LeastTopLevelAsset = nullptr;
11041 Объявляет — const FAssetData* LeastAsset = nullptr;
11042 Перебор — for (const FAssetData* Asset : PackageAssetDatas)
11044   Если (Asset->AssetName.IsNone())
11046     Переходит к следующей итерации — continue;
11048   Если (Asset->IsUAsset())
11050     Возвращает Asset
11053   Если (!EnumHasAnyFlags(InFlags, EGetMostImportantAssetFlags::IgnoreSkipClasses))
11055     Если (FFiltering::ShouldSkipAsset(Asset->AssetClassPath, Asset->PackageFlags))
11057       Переходит к следующей итерации — continue;
11061   Если (Asset->IsTopLevelAsset())
11063     Операция — TopLevelAssetCount++
11064     Если (LeastTopLevelAsset == nullptr || AssetDataLessThan(Asset, LeastTopLevelAsset))
11067       Записывает в LeastTopLevelAsset значение Asset
11070   Если (LeastAsset == nullptr || AssetDataLessThan(Asset, LeastAsset))
11073     Записывает в LeastAsset значение Asset
11077 Если (EnumHasAnyFlags(InFlags, EGetMostImportantAssetFlags::RequireOneTopLevelAsset))
11079   Если (TopLevelAssetCount == 1)
11081     Возвращает LeastTopLevelAsset
11083   Возвращает nullptr
11086 Если (TopLevelAssetCount)
11088   Возвращает LeastTopLevelAsset
11090 Возвращает LeastAsset
```

<a id="sym-1175618"></a>

## UE::AssetRegistry::GetMostImportantAsset::__anon4346b7b45602

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11031 · function

```
UE::AssetRegistry::GetMostImportantAsset::__anon4346b7b45602(const FAssetData* LHS, const FAssetData* RHS)
```

Лямбда AST · строки 11031–11038

```
11030 Захват лямбды — []
11032 Объявляет — int32 ClassCompare = LHS->AssetClassPath.Compare(RHS->AssetClassPath);
11033 Если (ClassCompare == 0)
11035   Возвращает LHS->AssetName.LexicalLess(RHS->AssetName)
11037 Возвращает ClassCompare < 0
```

<a id="sym-1175619"></a>

## UE::AssetRegistry::GetAssetForPackages

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11094 · function

```
void UE::AssetRegistry::GetAssetForPackages(TConstArrayView<FName> PackageNames,TMap<FName,FAssetData> & OutPackageToAssetData)
```

AST · строки 11094–11133

```
11096 Объявляет — FARFilter Filter;
11097 Перебор — for (FName PackageName : PackageNames)
11099   Вызывает Filter.PackageNames.Add(PackageName)
11102 Объявляет — TArray<FAssetData> AssetDataList;
11103 Объявляет — IAssetRegistry* AssetRegistry = IAssetRegistry::Get();
11104 Если (!AssetRegistry)
11106   Завершает вызов без значения
11108 Вызывает AssetRegistry->GetAssets(Filter, AssetDataList)
11110 Если (AssetDataList.Num() == 0)
11112   Завершает вызов без значения
11115 Вызывает Algo::SortBy(AssetDataList, &FAssetData::PackageName, FNameFastLess())
11117 Объявляет — TArray<const FAssetData*, TInlineAllocator<1>> PackageAssetDatas;
11118 Объявляет — FName CurrentPackageName = AssetDataList[0].PackageName;
11119 Перебор — for (const FAssetData& AssetData : AssetDataList)
11121   Если (CurrentPackageName != AssetData.PackageName)
11123     Записывает в OutPackageToAssetData.FindOrAdd(CurrentPackageName) значение *GetMostImportantAsset(PackageAssetDatas)
11124     Вызывает PackageAssetDatas.Reset()
11125     Записывает в CurrentPackageName значение AssetData.PackageName
11128   Вызывает PackageAssetDatas.Push(&AssetData)
11131 Записывает в OutPackageToAssetData.FindOrAdd(CurrentPackageName) значение *GetMostImportantAsset(PackageAssetDatas)
```

<a id="sym-1175620"></a>

## UE::AssetRegistry::ShouldSearchAllAssetsAtStart

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11135 · function

```
bool UE::AssetRegistry::ShouldSearchAllAssetsAtStart()
```

AST с фрагментами · строки 11135–11198

```
11148 Объявляет — bool bSearchAllAssetsAtStart = false;
11149 Если (GIsEditor)
11151   Если (!IsRunningCommandlet() || IsRunningCookCommandlet())
11153     Записывает в bSearchAllAssetsAtStart значение true
11155   Иначе
11157     Объявляет — TArray<FString> CommandletsUsingAR;
11158     Вызывает GConfig->GetArray(TEXT("AssetRegistry"), TEXT("CommandletsUsingAR"), CommandletsUsingAR, GEngineIni)
11159     Объявляет — FString CommandlineCommandlet;
11160     Объявляет — FString CommandletToken("commandlet");
11161     Если (!CommandletsUsingAR.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("-run="), CommandlineCommandlet))
11164       Если (CommandlineCommandlet.EndsWith(CommandletToken))
11166         Вызывает CommandlineCommandlet.LeftChopInline(CommandletToken.Len(), EAllowShrinking::No)
11168       Перебор — for (FString& CommandletUsingAR : CommandletsUsingAR)
11170         Если (CommandletUsingAR.EndsWith(CommandletToken))
11172           Вызывает CommandletUsingAR.LeftChopInline(CommandletToken.Len(), EAllowShrinking::No)
11174         Если (CommandletUsingAR == CommandlineCommandlet)
11176           Записывает в bSearchAllAssetsAtStart значение true
11177           Выходит из ближайшего цикла или switch — break;
11183 Ветка препроцессора — #if WITH_EDITOR
11184   Операция — else { using namespace UE::AssetDataGather::Private
11187   Записывает в bSearchAllAssetsAtStart значение GGatherSettings.GetEditorGameScanMode() != EEditorGameScanMode::None
11188   Фрагмент с неоднозначным синтаксисом — }
11190 Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
11191   Объявляет — bool bCommandlineAllAssetsAtStart;
11192   Если (FParse::Bool(FCommandLine::Get(), TEXT("AssetGatherAll="), bCommandlineAllAssetsAtStart))
11194     Записывает в bSearchAllAssetsAtStart значение bCommandlineAllAssetsAtStart
11197 Возвращает bSearchAllAssetsAtStart
```

<a id="sym-1175621"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::ShouldExitEarly

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11203 · function

```
bool UE::AssetRegistry::Impl::FInterruptionContext::ShouldExitEarly()
```

AST · строки 11203–11214

```
11205 Если (EarlyExitCallback && EarlyExitCallback())
11207   Записывает в OutInterrupted значение true
11209 Иначе
11209   Если (TickStartTime > 0 && ((FPlatformTime::Seconds() - TickStartTime) > MaxRunningTime))
11211     Записывает в OutInterrupted значение true
11213 Возвращает OutInterrupted
```

<a id="sym-1175622"></a>

## UE::AssetRegistry::CreateStandardFilename

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11218 · function

```
FString UE::AssetRegistry::CreateStandardFilename(FStringView InPath)
```

AST · строки 11218–11221

```
11220 Возвращает CreateStandardFilename(FString(InPath))
```

<a id="sym-1175623"></a>

## UE::AssetRegistry::CreateStandardFilename

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11223 · function

```
FString UE::AssetRegistry::CreateStandardFilename(const FString & InPath)
```

AST · строки 11223–11239

```
11225 Объявляет — FString Result = FPaths::CreateStandardFilename(InPath);
11231 Объявляет — bool bKeepLeadingSlashes = InPath.StartsWith(TEXTVIEW("\\\\"));
11232 Вызывает Result.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
11233 Если (bKeepLeadingSlashes)
11235   Записывает в Result[0] значение '\\'
11236   Записывает в Result[1] значение '\\'
11238 Возвращает Result
```

<a id="sym-1175624"></a>

## UE::AssetRegistry::CreateStandardLongPackageNameDirectory

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11241 · function

```
FString UE::AssetRegistry::CreateStandardLongPackageNameDirectory(FStringView LongPackageName)
```

AST · строки 11241–11249

```
11243 Объявляет — FString Result(LongPackageName);
11244 Если (!Result.EndsWith(TEXT("/"), ESearchCase::CaseSensitive))
11246   Записывает в Result значение Result + TEXT("/")
11248 Возвращает Result
```

<a id="sym-1175625"></a>

## UE::AssetRegistry::CreateStandardLongPackageFNameNoTrailingSlash

Source/Runtime/AssetRegistry/Private/AssetRegistry.cpp, строка 11251 · function

```
FName UE::AssetRegistry::CreateStandardLongPackageFNameNoTrailingSlash(FStringView LongPackageName)
```

AST · строки 11251–11260

```
11253 Объявляет — FStringView ResultNoTrailingSlash = LongPackageName;
11254 Если (ResultNoTrailingSlash.EndsWith(TEXT("/"), ESearchCase::CaseSensitive))
11257   Вызывает ResultNoTrailingSlash.LeftChopInline(1)
11259 Возвращает FName(ResultNoTrailingSlash)
```

<a id="sym-1175626"></a>

## UAssetRegistryImpl::UAssetRegistryImpl

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 28 · prototype

```
UAssetRegistryImpl::UAssetRegistryImpl(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175194)

<a id="sym-1175627"></a>

## UAssetRegistryImpl::UAssetRegistryImpl

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 29 · prototype

```
UAssetRegistryImpl::UAssetRegistryImpl(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175206)

<a id="sym-1175628"></a>

## UAssetRegistryImpl::~UAssetRegistryImpl

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 30 · prototype

```
UAssetRegistryImpl::~UAssetRegistryImpl()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175236)

<a id="sym-1175629"></a>

## UAssetRegistryImpl::FinishDestroy

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 31 · prototype

```
void UAssetRegistryImpl::FinishDestroy()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175235)

<a id="sym-1175630"></a>

## UAssetRegistryImpl::Get

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 34 · prototype

```
UAssetRegistryImpl & UAssetRegistryImpl::Get()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175237)

Комментарий исходника

```
Gets the asset registry singleton for asset registry module use
```

<a id="sym-1175631"></a>

## UAssetRegistryImpl::HasAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 37 · prototype

```
bool UAssetRegistryImpl::HasAssets(const FName PackagePath,const bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175252)

Комментарий исходника

```
IAssetRegistry implementation
```

<a id="sym-1175632"></a>

## UAssetRegistryImpl::GetAssetsByPackageName

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 38 · prototype

```
bool UAssetRegistryImpl::GetAssetsByPackageName(FName PackageName,TArray<FAssetData> & OutAssetData,bool bIncludeOnlyOnDiskAssets=false,bool bSkipARFilteredAssets=true) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175255)

<a id="sym-1175633"></a>

## UAssetRegistryImpl::GetAssetsByPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 39 · prototype

```
bool UAssetRegistryImpl::GetAssetsByPath(FName PackagePath,TArray<FAssetData> & OutAssetData,bool bRecursive=false,bool bIncludeOnlyOnDiskAssets=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175256)

<a id="sym-1175634"></a>

## UAssetRegistryImpl::GetAssetsByPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 40 · prototype

```
bool UAssetRegistryImpl::GetAssetsByPaths(TArray<FName> PackagePath,TArray<FAssetData> & OutAssetData,bool bRecursive=false,bool bIncludeOnlyOnDiskAssets=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175257)

<a id="sym-1175635"></a>

## UAssetRegistryImpl::GetAssetsByClass

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 41 · prototype

```
bool UAssetRegistryImpl::GetAssetsByClass(FTopLevelAssetPath ClassPathName,TArray<FAssetData> & OutAssetData,bool bSearchSubClasses=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175261)

<a id="sym-1175636"></a>

## UAssetRegistryImpl::GetAssetsByTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 42 · prototype

```
bool UAssetRegistryImpl::GetAssetsByTags(const TArray<FName> & AssetTags,TArray<FAssetData> & OutAssetData) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175262)

<a id="sym-1175637"></a>

## UAssetRegistryImpl::GetAssetsByTagValues

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 43 · prototype

```
bool UAssetRegistryImpl::GetAssetsByTagValues(const TMultiMap<FName,FString> & AssetTagsAndValues,TArray<FAssetData> & OutAssetData) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175263)

<a id="sym-1175638"></a>

## UAssetRegistryImpl::GetAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 44 · prototype

```
bool UAssetRegistryImpl::GetAssets(const FARFilter & Filter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=true) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175264)

<a id="sym-1175639"></a>

## UAssetRegistryImpl::GetAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 45 · prototype

```
bool UAssetRegistryImpl::GetAssets(const FARCompiledFilter & Filter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=true) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175265)

<a id="sym-1175640"></a>

## UAssetRegistryImpl::GetInMemoryAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 46 · prototype

```
bool UAssetRegistryImpl::GetInMemoryAssets(const FARFilter & Filter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=true) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175268)

<a id="sym-1175641"></a>

## UAssetRegistryImpl::GetInMemoryAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 47 · prototype

```
bool UAssetRegistryImpl::GetInMemoryAssets(const FARCompiledFilter & Filter,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets=true) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175269)

<a id="sym-1175642"></a>

## UAssetRegistryImpl::EnumerateAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 48 · prototype

```
bool UAssetRegistryImpl::EnumerateAssets(const FARFilter & Filter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175271)

<a id="sym-1175643"></a>

## UAssetRegistryImpl::EnumerateAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 50 · prototype

```
bool UAssetRegistryImpl::EnumerateAssets(const FARCompiledFilter & Filter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175272)

<a id="sym-1175644"></a>

## UAssetRegistryImpl::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 53 · prototype

```
FAssetData UAssetRegistryImpl::GetAssetByObjectPath(const FName ObjectPath,bool bIncludeOnlyOnDiskAssets=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175286)

<a id="sym-1175645"></a>

## UAssetRegistryImpl::GetAssetByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 54 · prototype

```
FAssetData UAssetRegistryImpl::GetAssetByObjectPath(const FSoftObjectPath & ObjectPath,bool bIncludeOnlyOnDiskAssets=false,bool bSkipARFilteredAssets=true) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175285)

<a id="sym-1175646"></a>

## UAssetRegistryImpl::TryGetAssetByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 55 · prototype

```
UE::AssetRegistry::EExists UAssetRegistryImpl::TryGetAssetByObjectPath(const FSoftObjectPath & ObjectPath,FAssetData & OutAssetData) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175287)

<a id="sym-1175647"></a>

## UAssetRegistryImpl::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 56 · prototype

```
UE::AssetRegistry::EExists UAssetRegistryImpl::TryGetAssetPackageData(const FName PackageName,FAssetPackageData & OutAssetPackageData,bool bFailIfLockHeld=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175288)

<a id="sym-1175648"></a>

## UAssetRegistryImpl::TryGetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 57 · prototype

```
UE::AssetRegistry::EExists UAssetRegistryImpl::TryGetAssetPackageData(const FName PackageName,FAssetPackageData & OutAssetPackageData,FName & OutCorrectCasePackageName,bool bFailIfLockHeld=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175289)

<a id="sym-1175649"></a>

## UAssetRegistryImpl::GetAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 58 · prototype

```
bool UAssetRegistryImpl::GetAllAssets(TArray<FAssetData> & OutAssetData,bool bIncludeOnlyOnDiskAssets=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175290)

<a id="sym-1175650"></a>

## UAssetRegistryImpl::EnumerateAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 59 · prototype

```
bool UAssetRegistryImpl::EnumerateAllAssets(TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175293)

<a id="sym-1175651"></a>

## UAssetRegistryImpl::GetPackagesByName

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 61 · prototype

```
void UAssetRegistryImpl::GetPackagesByName(FStringView PackageName,TArray<FName> & OutPackageNames) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175300)

<a id="sym-1175652"></a>

## UAssetRegistryImpl::GetFirstPackageByName

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 62 · prototype

```
FName UAssetRegistryImpl::GetFirstPackageByName(FStringView PackageName) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175301)

<a id="sym-1175653"></a>

## UAssetRegistryImpl::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 63 · prototype

```
bool UAssetRegistryImpl::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175302)

<a id="sym-1175654"></a>

## UAssetRegistryImpl::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 64 · prototype

```
bool UAssetRegistryImpl::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175303)

<a id="sym-1175655"></a>

## UAssetRegistryImpl::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 65 · prototype

```
bool UAssetRegistryImpl::GetDependencies(FName PackageName,TArray<FName> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175305)

<a id="sym-1175656"></a>

## UAssetRegistryImpl::ContainsDependency

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 66 · prototype

```
bool UAssetRegistryImpl::ContainsDependency(FName PackageName,FName QueryDependencyName,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175306)

<a id="sym-1175657"></a>

## UAssetRegistryImpl::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 67 · prototype

```
bool UAssetRegistryImpl::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175308)

<a id="sym-1175658"></a>

## UAssetRegistryImpl::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 68 · prototype

```
bool UAssetRegistryImpl::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175309)

<a id="sym-1175659"></a>

## UAssetRegistryImpl::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 69 · prototype

```
bool UAssetRegistryImpl::GetReferencers(FName PackageName,TArray<FName> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175310)

<a id="sym-1175660"></a>

## UAssetRegistryImpl::GetAssetPackageDataCopy

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 70 · prototype

```
TOptional<FAssetPackageData> UAssetRegistryImpl::GetAssetPackageDataCopy(FName PackageName) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175312)

<a id="sym-1175661"></a>

## UAssetRegistryImpl::GetAssetPackageDatasCopy

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 71 · prototype

```
TArray<TOptional<FAssetPackageData>> UAssetRegistryImpl::GetAssetPackageDatasCopy(TArrayView<FName> PackageNames) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175313)

<a id="sym-1175662"></a>

## UAssetRegistryImpl::EnumerateAllPackages

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 72 · prototype

```
void UAssetRegistryImpl::EnumerateAllPackages(TFunctionRef<void (FName PackageName,const FAssetPackageData & PackageData)> Callback,UE::AssetRegistry::EEnumeratePackagesFlags InEnumerateFlags) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175314)

<a id="sym-1175663"></a>

## UAssetRegistryImpl::DoesPackageExistOnDisk

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 73 · prototype

```
bool UAssetRegistryImpl::DoesPackageExistOnDisk(FName PackageName,FString * OutCorrectCasePackageName=nullptr,FString * OutExtension=nullptr) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175316)

<a id="sym-1175664"></a>

## UAssetRegistryImpl::GetRedirectedObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 74 · prototype

```
FSoftObjectPath UAssetRegistryImpl::GetRedirectedObjectPath(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175318)

<a id="sym-1175665"></a>

## UAssetRegistryImpl::GetAncestorClassNames

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 75 · prototype

```
bool UAssetRegistryImpl::GetAncestorClassNames(FTopLevelAssetPath ClassName,TArray<FTopLevelAssetPath> & OutAncestorClassNames) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175323)

<a id="sym-1175666"></a>

## UAssetRegistryImpl::GetDerivedClassNames

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 76 · prototype

```
void UAssetRegistryImpl::GetDerivedClassNames(const TArray<FTopLevelAssetPath> & ClassNames,const TSet<FTopLevelAssetPath> & ExcludedClassNames,TSet<FTopLevelAssetPath> & OutDerivedClassNames) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175325)

<a id="sym-1175667"></a>

## UAssetRegistryImpl::GetAllCachedPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 77 · prototype

```
void UAssetRegistryImpl::GetAllCachedPaths(TArray<FString> & OutPathList) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175326)

<a id="sym-1175668"></a>

## UAssetRegistryImpl::EnumerateAllCachedPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 78 · prototype

```
void UAssetRegistryImpl::EnumerateAllCachedPaths(TFunctionRef<bool (FString)> Callback) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175328)

<a id="sym-1175669"></a>

## UAssetRegistryImpl::EnumerateAllCachedPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 79 · prototype

```
void UAssetRegistryImpl::EnumerateAllCachedPaths(TFunctionRef<bool (FName)> Callback) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175330)

<a id="sym-1175670"></a>

## UAssetRegistryImpl::GetSubPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 80 · prototype

```
void UAssetRegistryImpl::GetSubPaths(const FString & InBasePath,TArray<FString> & OutPathList,bool bInRecurse) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175332)

<a id="sym-1175671"></a>

## UAssetRegistryImpl::GetSubPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 81 · prototype

```
void UAssetRegistryImpl::GetSubPaths(const FName & InBasePath,TArray<FName> & OutPathList,bool bInRecurse) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175334)

<a id="sym-1175672"></a>

## UAssetRegistryImpl::EnumerateSubPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 82 · prototype

```
void UAssetRegistryImpl::EnumerateSubPaths(const FString & InBasePath,TFunctionRef<bool (FString)> Callback,bool bInRecurse) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175336)

<a id="sym-1175673"></a>

## UAssetRegistryImpl::EnumerateSubPaths

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 83 · prototype

```
void UAssetRegistryImpl::EnumerateSubPaths(const FName InBasePath,TFunctionRef<bool (FName)> Callback,bool bInRecurse) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175338)

<a id="sym-1175674"></a>

## UAssetRegistryImpl::RunAssetsThroughFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 84 · prototype

```
void UAssetRegistryImpl::RunAssetsThroughFilter(TArray<FAssetData> & AssetDataList,const FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175340)

<a id="sym-1175675"></a>

## UAssetRegistryImpl::UseFilterToExcludeAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 85 · prototype

```
void UAssetRegistryImpl::UseFilterToExcludeAssets(TArray<FAssetData> & AssetDataList,const FARFilter & Filter) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175341)

<a id="sym-1175676"></a>

## UAssetRegistryImpl::UseFilterToExcludeAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 86 · prototype

```
void UAssetRegistryImpl::UseFilterToExcludeAssets(TArray<FAssetData> & AssetDataList,const FARCompiledFilter & CompiledFilter) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175342)

<a id="sym-1175677"></a>

## UAssetRegistryImpl::IsAssetIncludedByFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 87 · prototype

```
bool UAssetRegistryImpl::IsAssetIncludedByFilter(const FAssetData & AssetData,const FARCompiledFilter & Filter) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175343)

<a id="sym-1175678"></a>

## UAssetRegistryImpl::IsAssetExcludedByFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 88 · prototype

```
bool UAssetRegistryImpl::IsAssetExcludedByFilter(const FAssetData & AssetData,const FARCompiledFilter & Filter) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175344)

<a id="sym-1175679"></a>

## UAssetRegistryImpl::CompileFilter

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 89 · prototype

```
void UAssetRegistryImpl::CompileFilter(const FARFilter & InFilter,FARCompiledFilter & OutCompiledFilter) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175349)

<a id="sym-1175680"></a>

## UAssetRegistryImpl::SetTemporaryCachingMode

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 90 · prototype

```
void UAssetRegistryImpl::SetTemporaryCachingMode(bool bEnable)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175527)

<a id="sym-1175681"></a>

## UAssetRegistryImpl::SetTemporaryCachingModeInvalidated

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 91 · prototype

```
void UAssetRegistryImpl::SetTemporaryCachingModeInvalidated()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175529)

<a id="sym-1175682"></a>

## UAssetRegistryImpl::GetTemporaryCachingMode

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 92 · prototype

```
bool UAssetRegistryImpl::GetTemporaryCachingMode() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175531)

<a id="sym-1175683"></a>

## UAssetRegistryImpl::GetAssetAvailability

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 93 · prototype

```
EAssetAvailability::Type UAssetRegistryImpl::GetAssetAvailability(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175351)

<a id="sym-1175684"></a>

## UAssetRegistryImpl::GetAssetAvailabilityProgress

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 94 · prototype

```
float UAssetRegistryImpl::GetAssetAvailabilityProgress(const FAssetData & AssetData,EAssetAvailabilityProgressReportingType::Type ReportType) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175353)

<a id="sym-1175685"></a>

## UAssetRegistryImpl::GetAssetAvailabilityProgressTypeSupported

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 95 · prototype

```
bool UAssetRegistryImpl::GetAssetAvailabilityProgressTypeSupported(EAssetAvailabilityProgressReportingType::Type ReportType) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175355)

<a id="sym-1175686"></a>

## UAssetRegistryImpl::PrioritizeAssetInstall

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 96 · prototype

```
void UAssetRegistryImpl::PrioritizeAssetInstall(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175357)

<a id="sym-1175687"></a>

## UAssetRegistryImpl::HasVerseFiles

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 97 · prototype

```
bool UAssetRegistryImpl::HasVerseFiles(FName PackagePath,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175359)

<a id="sym-1175688"></a>

## UAssetRegistryImpl::GetVerseFilesByPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 98 · prototype

```
bool UAssetRegistryImpl::GetVerseFilesByPath(FName PackagePath,TArray<FName> & OutFilePaths,bool bRecursive=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175360)

<a id="sym-1175689"></a>

## UAssetRegistryImpl::AddPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 99 · prototype

```
bool UAssetRegistryImpl::AddPath(const FString & PathToAdd)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175362)

<a id="sym-1175690"></a>

## UAssetRegistryImpl::RemovePath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 100 · prototype

```
bool UAssetRegistryImpl::RemovePath(const FString & PathToRemove)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175364)

<a id="sym-1175691"></a>

## UAssetRegistryImpl::PathExists

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 101 · prototype

```
bool UAssetRegistryImpl::PathExists(const FString & PathToTest) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175365)

<a id="sym-1175692"></a>

## UAssetRegistryImpl::PathExists

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 102 · prototype

```
bool UAssetRegistryImpl::PathExists(const FName PathToTest) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175366)

<a id="sym-1175693"></a>

## UAssetRegistryImpl::SearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 103 · prototype

```
void UAssetRegistryImpl::SearchAllAssets(bool bSynchronousSearch)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175243)

<a id="sym-1175694"></a>

## UAssetRegistryImpl::IsSearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 104 · prototype

```
bool UAssetRegistryImpl::IsSearchAllAssets() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175244)

<a id="sym-1175695"></a>

## UAssetRegistryImpl::IsSearchAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 105 · prototype

```
bool UAssetRegistryImpl::IsSearchAsync() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175245)

<a id="sym-1175696"></a>

## UAssetRegistryImpl::WaitForCompletion

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 106 · prototype

```
void UAssetRegistryImpl::WaitForCompletion()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175247)

<a id="sym-1175697"></a>

## UAssetRegistryImpl::WaitForPremadeAssetRegistry

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 107 · prototype

```
void UAssetRegistryImpl::WaitForPremadeAssetRegistry()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175248)

<a id="sym-1175698"></a>

## UAssetRegistryImpl::ClearGathererCache

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 108 · prototype

```
void UAssetRegistryImpl::ClearGathererCache()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175249)

<a id="sym-1175699"></a>

## UAssetRegistryImpl::WaitForPackage

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 109 · prototype

```
void UAssetRegistryImpl::WaitForPackage(const FString & PackageName)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175251)

<a id="sym-1175700"></a>

## UAssetRegistryImpl::ScanSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 110 · prototype

```
void UAssetRegistryImpl::ScanSynchronous(const TArray<FString> & InPaths,const TArray<FString> & InFilePaths,UE::AssetRegistry::EScanFlags InScanFlags=UE::AssetRegistry::EScanFlags::None)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175369)

<a id="sym-1175701"></a>

## UAssetRegistryImpl::ScanPathsSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 111 · prototype

```
void UAssetRegistryImpl::ScanPathsSynchronous(const TArray<FString> & InPaths,bool bForceRescan=false,bool bIgnoreDenyListScanFilters=false)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175367)

<a id="sym-1175702"></a>

## UAssetRegistryImpl::ScanFilesSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 112 · prototype

```
void UAssetRegistryImpl::ScanFilesSynchronous(const TArray<FString> & InFilePaths,bool bForceRescan=false)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175368)

<a id="sym-1175703"></a>

## UAssetRegistryImpl::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 113 · prototype

```
void UAssetRegistryImpl::PrioritizeSearchPath(const FString & PathToPrioritize)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175371)

<a id="sym-1175704"></a>

## UAssetRegistryImpl::ScanModifiedAssetFiles

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 114 · prototype

```
void UAssetRegistryImpl::ScanModifiedAssetFiles(const TArray<FString> & InFilePaths)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175513)

<a id="sym-1175705"></a>

## UAssetRegistryImpl::ScanModifiedAssetFiles

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 115 · prototype

```
void UAssetRegistryImpl::ScanModifiedAssetFiles(const TArray<FString> & InFilePaths,UE::AssetRegistry::EScanFlags ScanFlags)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175514)

<a id="sym-1175706"></a>

## UAssetRegistryImpl::Serialize

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 116 · prototype

```
void UAssetRegistryImpl::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175432)

<a id="sym-1175707"></a>

## UAssetRegistryImpl::AppendState

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 117 · prototype

```
void UAssetRegistryImpl::AppendState(const FAssetRegistryState & InState,UE::AssetRegistry::EAppendMode AppendMode=UE::AssetRegistry::EAppendMode::Append)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175434)

<a id="sym-1175708"></a>

## UAssetRegistryImpl::ActiveMountsIsEnabled

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 119 · prototype

```
bool UAssetRegistryImpl::ActiveMountsIsEnabled()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175435)

<a id="sym-1175709"></a>

## UAssetRegistryImpl::ActiveMountsInitialize

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 120 · prototype

```
void UAssetRegistryImpl::ActiveMountsInitialize()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175436)

<a id="sym-1175710"></a>

## UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 121 · prototype

```
bool UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathSynchronous(FStringView StateFilePath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175437)

<a id="sym-1175711"></a>

## UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 122 · prototype

```
void UAssetRegistryImpl::ActiveMountsRegisterAndLoadFilePathAsync(FStringView StateFilePath,TFunction<void (bool bSucceeded)> OnComplete=TFunction<void (bool bSucceeded)> (),UE::Tasks::ETaskPriority TaskPriority=UE::Tasks::ETaskPriority::Default)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175438)

<a id="sym-1175712"></a>

## UAssetRegistryImpl::ActiveMountsLoadAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 125 · prototype

```
void UAssetRegistryImpl::ActiveMountsLoadAsync(TConstArrayView<FStringView> MountPointLongPackageNames,TFunction<void (bool bCanceled)> OnComplete=TFunction<void (bool bCanceled)> ())
```

[Разбор связанной реализации](symbols-1176.md#sym-1175440)

<a id="sym-1175713"></a>

## UAssetRegistryImpl::ActiveMountsReloadAllAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 127 · prototype

```
void UAssetRegistryImpl::ActiveMountsReloadAllAsync(TFunction<void (bool bCanceled)> OnComplete=TFunction<void (bool bCanceled)> ())
```

[Разбор связанной реализации](symbols-1176.md#sym-1175441)

<a id="sym-1175714"></a>

## UAssetRegistryImpl::ActiveMountsUnloadAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 129 · prototype

```
void UAssetRegistryImpl::ActiveMountsUnloadAsync(TConstArrayView<FStringView> MountPointLongPackageNames,TFunction<void (bool bCanceled)> OnComplete=TFunction<void (bool bCanceled)> ())
```

[Разбор связанной реализации](symbols-1176.md#sym-1175442)

<a id="sym-1175715"></a>

## UAssetRegistryImpl::ActiveMountsUnloadAllUnmountedAsync

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 131 · prototype

```
void UAssetRegistryImpl::ActiveMountsUnloadAllUnmountedAsync(TFunction<void (bool bCanceled)> OnComplete=TFunction<void (bool bCanceled)> ())
```

[Разбор связанной реализации](symbols-1176.md#sym-1175443)

<a id="sym-1175716"></a>

## UAssetRegistryImpl::ActiveMountsIsLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 133 · prototype

```
bool UAssetRegistryImpl::ActiveMountsIsLoaded(FStringView MountPointLongPackageName)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175444)

<a id="sym-1175717"></a>

## UAssetRegistryImpl::ActiveMountsIsInProgress

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 134 · prototype

```
bool UAssetRegistryImpl::ActiveMountsIsInProgress()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175445)

<a id="sym-1175718"></a>

## UAssetRegistryImpl::ActiveMountsReportWhenIdle

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 135 · prototype

```
void UAssetRegistryImpl::ActiveMountsReportWhenIdle(TFunction<void ()> OnIdle)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175446)

<a id="sym-1175719"></a>

## UAssetRegistryImpl::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 136 · prototype

```
SIZE_T UAssetRegistryImpl::GetAllocatedSize(bool bLogDetailed=false) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175451)

<a id="sym-1175720"></a>

## UAssetRegistryImpl::LoadPackageRegistryData

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 137 · prototype

```
void UAssetRegistryImpl::LoadPackageRegistryData(FArchive & Ar,FLoadPackageRegistryData & InOutData) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175453)

<a id="sym-1175721"></a>

## UAssetRegistryImpl::LoadPackageRegistryData

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 138 · prototype

```
void UAssetRegistryImpl::LoadPackageRegistryData(const FString & PackageFilename,FLoadPackageRegistryData & InOutData) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175454)

<a id="sym-1175722"></a>

## UAssetRegistryImpl::InitializeTemporaryAssetRegistryState

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 139 · prototype

```
void UAssetRegistryImpl::InitializeTemporaryAssetRegistryState(FAssetRegistryState & OutState,const FAssetRegistrySerializationOptions & Options,bool bRefreshExisting=false,const TSet<FName> & RequiredPackages=TSet<FName> (),const TSet<FName> & RemovePackages=TSet<FName> ()) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175456)

<a id="sym-1175723"></a>

## UAssetRegistryImpl::DumpState

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 143 · prototype

```
void UAssetRegistryImpl::DumpState(const TArray<FString> & Arguments,TArray<FString> & OutPages,int32 LinesPerPage=1) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175459)

<a id="sym-1175724"></a>

## UAssetRegistryImpl::GetCachedEmptyPackagesCopy

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 145 · prototype

```
TSet<FName> UAssetRegistryImpl::GetCachedEmptyPackagesCopy() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175460)

<a id="sym-1175725"></a>

## UAssetRegistryImpl::ContainsTag

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 146 · prototype

```
bool UAssetRegistryImpl::ContainsTag(FName TagName) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175461)

<a id="sym-1175726"></a>

## UAssetRegistryImpl::InitializeSerializationOptions

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 147 · prototype

```
void UAssetRegistryImpl::InitializeSerializationOptions(FAssetRegistrySerializationOptions & Options,const ITargetPlatform * TargetPlatform=nullptr,UE::AssetRegistry::ESerializationTarget Target=UE::AssetRegistry::ESerializationTarget::ForGame) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175214)

<a id="sym-1175727"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 149 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FFilesBlockedEvent,FFilesBlockedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175728"></a>

## UAssetRegistryImpl::OnFilesBlocked

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 150 · prototype

```
FFilesBlockedEvent & UAssetRegistryImpl::OnFilesBlocked()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175593)

<a id="sym-1175729"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 152 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FPathsEvent,FPathsEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175730"></a>

## UAssetRegistryImpl::OnPathsAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 153 · prototype

```
FPathsEvent & UAssetRegistryImpl::OnPathsAdded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175594)

<a id="sym-1175731"></a>

## UAssetRegistryImpl::OnPathsRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 154 · prototype

```
FPathsEvent & UAssetRegistryImpl::OnPathsRemoved()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175595)

<a id="sym-1175732"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 156 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FPathAddedEvent,FPathAddedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175733"></a>

## UAssetRegistryImpl::OnPathAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 157 · prototype

```
FPathAddedEvent & UAssetRegistryImpl::OnPathAdded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175596)

<a id="sym-1175734"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 159 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FPathRemovedEvent,FPathRemovedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175735"></a>

## UAssetRegistryImpl::OnPathRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 160 · prototype

```
FPathRemovedEvent & UAssetRegistryImpl::OnPathRemoved()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175597)

<a id="sym-1175736"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 162 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FScanStartedEvent,FScanStartedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175737"></a>

## UAssetRegistryImpl::OnScanStarted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 163 · prototype

```
FScanStartedEvent & UAssetRegistryImpl::OnScanStarted()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175614)

<a id="sym-1175738"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 165 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FScanEndedEvent,FScanEndedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175739"></a>

## UAssetRegistryImpl::OnScanEnded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 166 · prototype

```
FScanEndedEvent & UAssetRegistryImpl::OnScanEnded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175615)

<a id="sym-1175740"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 168 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FKnownGathersCompleteEvent,FKnownGathersCompleteEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175741"></a>

## UAssetRegistryImpl::OnKnownGathersComplete

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 169 · prototype

```
FKnownGathersCompleteEvent & UAssetRegistryImpl::OnKnownGathersComplete()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175616)

<a id="sym-1175742"></a>

## UAssetRegistryImpl::AssetCreated

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 171 · prototype

```
void UAssetRegistryImpl::AssetCreated(UObject * NewAsset)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175373)

<a id="sym-1175743"></a>

## UAssetRegistryImpl::AssetDeleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 172 · prototype

```
void UAssetRegistryImpl::AssetDeleted(UObject * DeletedAsset)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175374)

<a id="sym-1175744"></a>

## UAssetRegistryImpl::AssetRenamed

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 173 · prototype

```
void UAssetRegistryImpl::AssetRenamed(const UObject * RenamedAsset,const FString & OldObjectPath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175375)

<a id="sym-1175745"></a>

## UAssetRegistryImpl::AssetsSaved

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 174 · prototype

```
void UAssetRegistryImpl::AssetsSaved(TArray<FAssetData> && SavedAssets)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175376)

<a id="sym-1175746"></a>

## UAssetRegistryImpl::AssetUpdateTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 175 · prototype

```
void UAssetRegistryImpl::AssetUpdateTags(UObject * Object,EAssetRegistryTagsCaller Caller)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175377)

<a id="sym-1175747"></a>

## UAssetRegistryImpl::AssetTagsFinalized

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 176 · prototype

```
void UAssetRegistryImpl::AssetTagsFinalized(const UObject & FinalizedAsset)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175379)

<a id="sym-1175748"></a>

## UAssetRegistryImpl::VerseCreated

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 178 · prototype

```
bool UAssetRegistryImpl::VerseCreated(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175380)

<a id="sym-1175749"></a>

## UAssetRegistryImpl::VerseDeleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 179 · prototype

```
bool UAssetRegistryImpl::VerseDeleted(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175381)

<a id="sym-1175750"></a>

## UAssetRegistryImpl::PackageDeleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 181 · prototype

```
void UAssetRegistryImpl::PackageDeleted(UPackage * DeletedPackage)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175382)

<a id="sym-1175751"></a>

## UAssetRegistryImpl::OnAssetCollision_Private

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 183 · prototype

```
IAssetRegistry::FAssetCollisionEvent & UAssetRegistryImpl::OnAssetCollision_Private()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175598)

<a id="sym-1175752"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 185 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FAssetAddedEvent,FAssetAddedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175753"></a>

## UAssetRegistryImpl::OnAssetAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 186 · prototype

```
FAssetAddedEvent & UAssetRegistryImpl::OnAssetAdded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175599)

<a id="sym-1175754"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 188 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FAssetRemovedEvent,FAssetRemovedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175755"></a>

## UAssetRegistryImpl::OnAssetRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 189 · prototype

```
FAssetRemovedEvent & UAssetRegistryImpl::OnAssetRemoved()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175600)

<a id="sym-1175756"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 191 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FAssetRenamedEvent,FAssetRenamedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175757"></a>

## UAssetRegistryImpl::OnAssetRenamed

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 192 · prototype

```
FAssetRenamedEvent & UAssetRegistryImpl::OnAssetRenamed()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175601)

<a id="sym-1175758"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 194 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FAssetUpdatedEvent,FAssetUpdatedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175759"></a>

## UAssetRegistryImpl::OnAssetUpdated

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 195 · prototype

```
FAssetUpdatedEvent & UAssetRegistryImpl::OnAssetUpdated()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175602)

<a id="sym-1175760"></a>

## UAssetRegistryImpl::OnAssetUpdatedOnDisk

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 196 · prototype

```
FAssetUpdatedEvent & UAssetRegistryImpl::OnAssetUpdatedOnDisk()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175603)

<a id="sym-1175761"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 199 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FAssetsEvent,FAssetsEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Batch events
```

<a id="sym-1175762"></a>

## UAssetRegistryImpl::OnAssetsAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 200 · prototype

```
FAssetsEvent & UAssetRegistryImpl::OnAssetsAdded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175604)

<a id="sym-1175763"></a>

## UAssetRegistryImpl::OnAssetsRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 201 · prototype

```
FAssetsEvent & UAssetRegistryImpl::OnAssetsRemoved()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175607)

<a id="sym-1175764"></a>

## UAssetRegistryImpl::OnAssetsUpdated

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 202 · prototype

```
FAssetsEvent & UAssetRegistryImpl::OnAssetsUpdated()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175605)

<a id="sym-1175765"></a>

## UAssetRegistryImpl::OnAssetsUpdatedOnDisk

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 203 · prototype

```
FAssetsEvent & UAssetRegistryImpl::OnAssetsUpdatedOnDisk()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175606)

<a id="sym-1175766"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 205 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FInMemoryAssetCreatedEvent,FInMemoryAssetCreatedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175767"></a>

## UAssetRegistryImpl::OnInMemoryAssetCreated

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 206 · prototype

```
FInMemoryAssetCreatedEvent & UAssetRegistryImpl::OnInMemoryAssetCreated()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175608)

<a id="sym-1175768"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 208 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FInMemoryAssetDeletedEvent,FInMemoryAssetDeletedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175769"></a>

## UAssetRegistryImpl::OnInMemoryAssetDeleted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 209 · prototype

```
FInMemoryAssetDeletedEvent & UAssetRegistryImpl::OnInMemoryAssetDeleted()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175609)

<a id="sym-1175770"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 211 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FVerseAddedEvent,FVerseAddedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175771"></a>

## UAssetRegistryImpl::OnVerseAdded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 212 · prototype

```
FVerseAddedEvent & UAssetRegistryImpl::OnVerseAdded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175610)

<a id="sym-1175772"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 214 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FVerseRemovedEvent,FVerseRemovedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175773"></a>

## UAssetRegistryImpl::OnVerseRemoved

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 215 · prototype

```
FVerseRemovedEvent & UAssetRegistryImpl::OnVerseRemoved()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175611)

<a id="sym-1175774"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 217 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FFilesLoadedEvent,FFilesLoadedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175775"></a>

## UAssetRegistryImpl::OnFilesLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 218 · prototype

```
FFilesLoadedEvent & UAssetRegistryImpl::OnFilesLoaded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175612)

<a id="sym-1175776"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 220 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FFileLoadProgressUpdatedEvent,FFileLoadProgressUpdatedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175777"></a>

## UAssetRegistryImpl::OnFileLoadProgressUpdated

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 221 · prototype

```
FFileLoadProgressUpdatedEvent & UAssetRegistryImpl::OnFileLoadProgressUpdated()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175613)

<a id="sym-1175778"></a>

## UAssetRegistryImpl::IsLoadingAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 223 · prototype

```
bool UAssetRegistryImpl::IsLoadingAssets() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175383)

<a id="sym-1175779"></a>

## UAssetRegistryImpl::IsGathering

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 224 · prototype

```
bool UAssetRegistryImpl::IsGathering() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175384)

<a id="sym-1175780"></a>

## UAssetRegistryImpl::HasSerializedDiscoveryCache

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 225 · prototype

```
bool UAssetRegistryImpl::HasSerializedDiscoveryCache() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175385)

<a id="sym-1175781"></a>

## UAssetRegistryImpl::ShouldUpdateDiskCacheAfterLoad

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 226 · function

```
bool UAssetRegistryImpl::ShouldUpdateDiskCacheAfterLoad() const
```

AST · строки 226–233

```
228 Ветка препроцессора — #if WITH_EDITORONLY_DATA
229   Возвращает bUpdateDiskCacheAfterLoad
230   Ветка препроцессора — #else
231     Возвращает false
```

<a id="sym-1175782"></a>

## UAssetRegistryImpl::Tick

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 235 · prototype

```
void UAssetRegistryImpl::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175392)

<a id="sym-1175783"></a>

## UAssetRegistryImpl::ReadLockEnumerateAllTagToAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 237 · prototype

```
void UAssetRegistryImpl::ReadLockEnumerateAllTagToAssetDatas(TFunctionRef<bool (FName TagName,IAssetRegistry::FEnumerateAssetDatasFunc EnumerateAssets)> Callback) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175589)

<a id="sym-1175784"></a>

## UAssetRegistryImpl::IsPathBeautificationNeeded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 239 · prototype

```
bool UAssetRegistryImpl::IsPathBeautificationNeeded(const FString & InAssetPath) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175195)

<a id="sym-1175785"></a>

## UAssetRegistryImpl::TickOnBackgroundThread

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 241 · prototype

```
UE::AssetRegistry::Impl::EGatherStatus UAssetRegistryImpl::TickOnBackgroundThread()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175389)

<a id="sym-1175786"></a>

## UAssetRegistryImpl::DECLARE_DERIVED_EVENT

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 243 · prototype

```
UAssetRegistryImpl::DECLARE_DERIVED_EVENT(UAssetRegistryImpl,IAssetRegistry::FEnumerateAssetsEvent,FEnumerateAssetsEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1175787"></a>

## UAssetRegistryImpl::SetManageReferences

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 247 · prototype

```
void UAssetRegistryImpl::SetManageReferences(const TMultiMap<FAssetIdentifier,FAssetIdentifier> & ManagerMap,bool bClearExisting,UE::AssetRegistry::EDependencyCategory RecurseType,TSet<FDependsNode * > & ExistingManagedNode,ShouldSetManagerPredicate ShouldSetManager=nullptr)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175561)

<a id="sym-1175788"></a>

## UAssetRegistryImpl::SetManageReferences

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 250 · prototype

```
void UAssetRegistryImpl::SetManageReferences(UE::AssetRegistry::FSetManageReferencesContext & Context)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175564)

<a id="sym-1175789"></a>

## UAssetRegistryImpl::SetPrimaryAssetIdForObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 251 · prototype

```
bool UAssetRegistryImpl::SetPrimaryAssetIdForObjectPath(const FSoftObjectPath & ObjectPath,FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175571)

<a id="sym-1175790"></a>

## UAssetRegistryImpl::CopyManageDependenciesToState

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 252 · prototype

```
void UAssetRegistryImpl::CopyManageDependenciesToState(FAssetRegistryState & InOutState) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175457)

<a id="sym-1175791"></a>

## UAssetRegistryImpl::OnPreExit

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 255 · prototype

```
void UAssetRegistryImpl::OnPreExit()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175234)

<a id="sym-1175792"></a>

## UAssetRegistryImpl::OnFEngineLoopInitCompleteSearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 257 · prototype

```
void UAssetRegistryImpl::OnFEngineLoopInitCompleteSearchAllAssets()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175232)

<a id="sym-1175793"></a>

## UAssetRegistryImpl::OnAssetDependencyGathererRegistered

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 259 · prototype

```
void UAssetRegistryImpl::OnAssetDependencyGathererRegistered()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175233)

Комментарий исходника

```
Called when new gatherer is registered. Requires subsequent call to RebuildAssetDependencyGathererMapIfNeeded
```

<a id="sym-1175794"></a>

## UAssetRegistryImpl::InitializeEvents

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 261 · prototype

```
void UAssetRegistryImpl::InitializeEvents(UE::AssetRegistry::Impl::FInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175205)

<a id="sym-1175795"></a>

## UAssetRegistryImpl::Broadcast

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 262 · prototype

```
void UAssetRegistryImpl::Broadcast(UE::AssetRegistry::Impl::FEventContext & EventContext,bool bAllowFileLoadedEvent=false)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175591)

<a id="sym-1175796"></a>

## UAssetRegistryImpl::CanBroadcastEvents

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 263 · prototype

```
bool UAssetRegistryImpl::CanBroadcastEvents() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175590)

<a id="sym-1175797"></a>

## UAssetRegistryImpl::OnResolveRedirect

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 265 · prototype

```
bool UAssetRegistryImpl::OnResolveRedirect(const FString & InPackageName,FString & OutPackageName)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175207)

<a id="sym-1175798"></a>

## UAssetRegistryImpl::OnDirectoryChanged

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 269 · prototype

```
void UAssetRegistryImpl::OnDirectoryChanged(const TArray<struct FFileChangeData> & Files)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175501)

Комментарий исходника

```
Called when a file in a content directory changes on disk
```

<a id="sym-1175799"></a>

## UAssetRegistryImpl::OnAssetLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 272 · prototype

```
void UAssetRegistryImpl::OnAssetLoaded(UObject * AssetLoaded)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175507)

Комментарий исходника

```
Called when an asset is loaded, it will possibly update the cache
```

<a id="sym-1175800"></a>

## UAssetRegistryImpl::OnMountPointMounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 279 · prototype

```
void UAssetRegistryImpl::OnMountPointMounted(const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175517)

Комментарий исходника

```
Called by the engine core when a new MountPoint is added dynamically at runtime.  This is wired to
FPackageName's static delegate.
```

<a id="sym-1175801"></a>

## UAssetRegistryImpl::OnMountPointDismounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 285 · prototype

```
void UAssetRegistryImpl::OnMountPointDismounted(const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175520)

Комментарий исходника

```
Called by the engine core when a MountPoint is removed dynamically at runtime.  This is wired to
FPackageName's static delegate.
```

<a id="sym-1175802"></a>

## UAssetRegistryImpl::OnMultipleMountPointsMounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 288 · prototype

```
void UAssetRegistryImpl::OnMultipleMountPointsMounted(TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> MountedMountPoints)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175518)

Комментарий исходника

```
Batched processing version of OnMountPointMounted.
```

<a id="sym-1175803"></a>

## UAssetRegistryImpl::OnMultipleMountPointsDismounted

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 291 · prototype

```
void UAssetRegistryImpl::OnMultipleMountPointsDismounted(TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> DismountedMountPoints)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175521)

Комментарий исходника

```
Batched processing version of the OnMountPointDismounted.
```

<a id="sym-1175804"></a>

## UAssetRegistryImpl::OnPostEngineInit

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 294 · prototype

```
void UAssetRegistryImpl::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175230)

Комментарий исходника

```
Called to refresh the native classes list, called at end of engine initialization.
```

<a id="sym-1175805"></a>

## UAssetRegistryImpl::OnInitialPluginLoadingComplete

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 300 · prototype

```
void UAssetRegistryImpl::OnInitialPluginLoadingComplete()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175211)

Комментарий исходника

```
Called from LaunchEngineLoop via SetEngineStartupModuleLoadingComplete after plugins are loaded, used to scan
classes that were loaded by plugins, and enable some global multithreaded access.
```

<a id="sym-1175806"></a>

## UAssetRegistryImpl::ScanPathsSynchronousInternal

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 303 · prototype

```
void UAssetRegistryImpl::ScanPathsSynchronousInternal(const TArray<FString> & InDirs,const TArray<FString> & InFiles,UE::AssetRegistry::EScanFlags InScanFlags)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175370)

Комментарий исходника

```
Shared helper for Scan*Synchronous function
```

<a id="sym-1175807"></a>

## UAssetRegistryImpl::AddLoadedAssetToProcess

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 307 · prototype

```
void UAssetRegistryImpl::AddLoadedAssetToProcess(const UObject & AssetLoaded)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175508)

<a id="sym-1175808"></a>

## UAssetRegistryImpl::ProcessLoadedAssetsToUpdateCache

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 309 · prototype

```
void UAssetRegistryImpl::ProcessLoadedAssetsToUpdateCache(UE::AssetRegistry::Impl::FEventContext & EventContext,UE::AssetRegistry::Impl::EGatherStatus Status,UE::AssetRegistry::Impl::FInterruptionContext & InOutInterruptionContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175509)

Комментарий исходника

```
Create FAssetData from any loaded UObject assets and store the updated AssetData in the state
```

<a id="sym-1175809"></a>

## UAssetRegistryImpl::GetInheritanceContextWithRequiredLock

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 318 · prototype

```
void UAssetRegistryImpl::GetInheritanceContextWithRequiredLock(UE::AssetRegistry::FInterfaceRWScopeLock & InOutScopeLock,UE::AssetRegistry::Impl::FClassInheritanceContext & InheritanceContext,UE::AssetRegistry::Impl::FClassInheritanceBuffer & StackBuffer)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175534)

Комментарий исходника

```
Remain under the given lock and return an InheritanceContext based on the appropriate choice of the persistent
caching buffer or the function-scope-only passed in StackBuffer. Mark whether the buffer needs to be updated
before being used. If the buffer needs to be updated and its the persistent buffer (which is protected data),
convert the given lock to a write lock if not one already.
```

<a id="sym-1175810"></a>

## UAssetRegistryImpl::GetInheritanceContextWithRequiredLock

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 321 · prototype

```
void UAssetRegistryImpl::GetInheritanceContextWithRequiredLock(UE::AssetRegistry::FInterfaceWriteScopeLock & InOutScopeLock,UE::AssetRegistry::Impl::FClassInheritanceContext & InheritanceContext,UE::AssetRegistry::Impl::FClassInheritanceBuffer & StackBuffer)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175535)

<a id="sym-1175811"></a>

## UAssetRegistryImpl::OnGetExtraObjectTags

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 331 · prototype

```
void UAssetRegistryImpl::OnGetExtraObjectTags(FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175536)

Комментарий исходника

```
Callback for FObject::FAssetRegistryTag::OnGetExtraObjectTags
If bAddMetaDataTagsToOnGetExtraObjectTags is true, this function will add missing FMetaData tags to cooked assets
```

<a id="sym-1175812"></a>

## UAssetRegistryImpl::IsDirAlreadyWatchedByRootWatchers

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 337 · prototype

```
bool UAssetRegistryImpl::IsDirAlreadyWatchedByRootWatchers(const FString & Directory) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175538)

Комментарий исходника

```
Checks whether the given path is already covered by the general directory watches, or whether we need to setup a
new directory watcher. The caller must ensure that the Directory parameter is in FPaths::CreateStandardFilename format.
```

<a id="sym-1175813"></a>

## UAssetRegistryImpl::SuspendPathsMounting

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 341 · prototype

```
void UAssetRegistryImpl::SuspendPathsMounting()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175540)

Комментарий исходника

```
Implementation methods for FSuspendPathsMounting and FSuspendPathsDismounting
```

<a id="sym-1175814"></a>

## UAssetRegistryImpl::ResumePathsMounting

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 342 · prototype

```
void UAssetRegistryImpl::ResumePathsMounting()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175541)

<a id="sym-1175815"></a>

## UAssetRegistryImpl::SuspendPathsDismounting

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 343 · prototype

```
void UAssetRegistryImpl::SuspendPathsDismounting()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175542)

<a id="sym-1175816"></a>

## UAssetRegistryImpl::ResumePathsDismounting

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 344 · prototype

```
void UAssetRegistryImpl::ResumePathsDismounting()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175543)

<a id="sym-1175817"></a>

## UAssetRegistryImpl::RequestPauseBackgroundProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 350 · prototype

```
void UAssetRegistryImpl::RequestPauseBackgroundProcessing()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175544)

Комментарий исходника

```
Request to pause or resume background processing of scan results.
 This can be used to allow a priority thread to perform along sequence of operations
 without having to contend with the background thread for data access
```

<a id="sym-1175818"></a>

## UAssetRegistryImpl::RequestResumeBackgroundProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 351 · prototype

```
void UAssetRegistryImpl::RequestResumeBackgroundProcessing()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175545)

<a id="sym-1175819"></a>

## UAssetRegistryImpl::IsBackgroundProcessingPaused

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 352 · function

```
bool UAssetRegistryImpl::IsBackgroundProcessingPaused() const
```

AST · строки 352–359

```
354 Ветка препроцессора — #if WITH_EDITOR
355   Возвращает GuardedData.IsBackgroundProcessingPaused()
356   Ветка препроцессора — #else
357     Возвращает true
```

<a id="sym-1175820"></a>

## UAssetRegistryImpl::RequestTick

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 362 · prototype

```
void UAssetRegistryImpl::RequestTick()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175393)

Комментарий исходника

```
In engine modes that do not tick regularly, request a tick, to process deferred events.
```

<a id="sym-1175821"></a>

## UAssetRegistryImpl::ClearRequestTick

Source/Runtime/AssetRegistry/Private/AssetRegistry.h, строка 364 · prototype

```
void UAssetRegistryImpl::ClearRequestTick()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175395)

Комментарий исходника

```
In engine modes that do not tick regularly, mark the tick was called and clear the request.
```

<a id="sym-1175822"></a>

## SaveBundleEntries

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 16 · function

```
void SaveBundleEntries(FArchive & Ar,TArray<FAssetBundleEntry * > & Entries)
```

AST · строки 16–42

```
18 Перебор — for (FAssetBundleEntry* EntryPtr : Entries)
20   Объявляет — FAssetBundleEntry& Entry = *EntryPtr;
21   Операция — Ar << Entry.BundleName
23   Объявляет — int32 Num = Entry.AssetPaths.Num();
24   Операция — Ar << Num
26   Объявляет — TArray<FTopLevelAssetPath*> SortedPaths;
27   Вызывает SortedPaths.Reserve(Num)
28   Перебор — for (FTopLevelAssetPath& Path : Entry.AssetPaths)
30     Вызывает SortedPaths.Add(&Path)
32   Вызывает Algo::Sort(SortedPaths, [](FTopLevelAssetPath* A, FTopLevelAssetPath* B) { return A->Compare(*B) < 0; })
33   Перебор — for (FTopLevelAssetPath* Path : SortedPaths)
38     Объявляет — FSoftObjectPath TmpPath(*Path, {});
39     Вызывает TmpPath.SerializePath(Ar)
```

<a id="sym-1175823"></a>

## SaveBundleEntries::__anonc93e53960102

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 32 · function

```
SaveBundleEntries::__anonc93e53960102(FTopLevelAssetPath* A, FTopLevelAssetPath* B)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает A->Compare(*B) < 0
```

<a id="sym-1175824"></a>

## LoadBundleEntries

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 44 · function

```
void LoadBundleEntries(FArchive & Ar,TArray<FAssetBundleEntry> & Entries)
```

AST с фрагментами · строки 44–71

```
46 Перебор — for (FAssetBundleEntry& Entry : Entries)
48   Операция — Ar << Entry.BundleName
50   Объявляет — int32 Num = 0;
51   Операция — Ar << Num
52   Вызывает Entry.AssetPaths.SetNum(Num)
54   Перебор — for (FTopLevelAssetPath& Path : Entry.AssetPaths)
56     Объявляет — FSoftObjectPath TmpPath;
57     Вызывает TmpPath.SerializePath(Ar)
58     Записывает в Path значение TmpPath.GetAssetPath()
61   Ветка препроцессора — #if WITH_EDITORONLY_DATA
62     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Entry.BundleAssets.Reserve(Entry.AssetPaths.Num());
64     Перебор — for (const FTopLevelAssetPath& Path : Entry.AssetPaths)
66       Вызывает Entry.BundleAssets.Add(FSoftObjectPath(Path, {}))
68     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1175825"></a>

## LoadBundleEntriesOldVersion

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 73 · function

```
void LoadBundleEntriesOldVersion(FArchive & Ar,TArray<FAssetBundleEntry> & Entries,FAssetRegistryVersion::Type Version)
```

AST с фрагментами · строки 73–117

```
75 Перебор — for (FAssetBundleEntry& Entry : Entries)
77   Операция — Ar << Entry.BundleName
79   Объявляет — int32 Num = 0;
80   Операция — Ar << Num
81   Вызывает Entry.AssetPaths.SetNum(Num)
83   Если (Version < FAssetRegistryVersion::RemoveAssetPathFNames)
85     Перебор — for (FTopLevelAssetPath& Path : Entry.AssetPaths)
89       Объявляет — FName AssetPathName;
90       Операция — Ar << AssetPathName
91       Объявляет — FString SubPathString;
92       Операция — Ar << SubPathString
94       Записывает в Path значение FTopLevelAssetPath(AssetPathName.ToString())
97   Иначе
99     Перебор — for (FTopLevelAssetPath& Path : Entry.AssetPaths)
101       Объявляет — FSoftObjectPath TmpPath;
102       Вызывает TmpPath.SerializePath(Ar)
103       Записывает в Path значение TmpPath.GetAssetPath()
107   Ветка препроцессора — #if WITH_EDITORONLY_DATA
108     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Entry.BundleAssets.Reserve(Entry.AssetPaths.Num());
110     Перебор — for (const FTopLevelAssetPath& Path : Entry.AssetPaths)
112       Вызывает Entry.BundleAssets.Add(FSoftObjectPath(Path, {}))
114     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1175826"></a>

## SaveBundles

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 119 · function

```
void SaveBundles(FArchive & Ar,const TSharedPtr<FAssetBundleData,ESPMode::ThreadSafe> & Bundles)
```

AST · строки 119–137

```
121 Объявляет — TArray<FAssetBundleEntry*> SortedEntries;
122 Если (Bundles)
124   Объявляет — TArray<FAssetBundleEntry>& Entries = Bundles->Bundles;
125   Вызывает SortedEntries.Reserve(Entries.Num())
126   Перебор — for (FAssetBundleEntry& Entry : Entries)
128     Вызывает SortedEntries.Add(&Entry)
130   Вызывает Algo::Sort(SortedEntries, [](FAssetBundleEntry* A, FAssetBundleEntry* B) { return A->BundleName.LexicalLess(B->BundleName); })
133 Объявляет — int32 Num = SortedEntries.Num();
134 Операция — Ar << Num
136 Вызывает SaveBundleEntries(Ar, SortedEntries)
```

<a id="sym-1175827"></a>

## SaveBundles::__anonc93e53960202

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 130 · function

```
SaveBundles::__anonc93e53960202(FAssetBundleEntry* A, FAssetBundleEntry* B)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Возвращает A->BundleName.LexicalLess(B->BundleName)
```

<a id="sym-1175828"></a>

## LoadBundlesInternal

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 139 · function

```
TSharedPtr<FAssetBundleData,ESPMode::ThreadSafe> LoadBundlesInternal(FArchive & Ar,FAssetRegistryVersion::Type Version)
```

AST · строки 139–161

```
141 Объявляет — int32 Num;
142 Операция — Ar << Num
144 Если (Num > 0)
146   Объявляет — FAssetBundleData Temp;
147   Вызывает Temp.Bundles.SetNum(Num)
148   Если (Version == FAssetRegistryVersion::LatestVersion)
150     Вызывает LoadBundleEntries(Ar, Temp.Bundles)
152   Иначе
154     Вызывает LoadBundleEntriesOldVersion(Ar, Temp.Bundles, Version)
157   Возвращает MakeShared<FAssetBundleData, ESPMode::ThreadSafe>(MoveTemp(Temp))
160 Возвращает TSharedPtr<FAssetBundleData, ESPMode::ThreadSafe>()
```

<a id="sym-1175829"></a>

## LoadBundles

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 163 · function

```
TSharedPtr<FAssetBundleData,ESPMode::ThreadSafe> LoadBundles(FArchive & Ar)
```

Возвращает результат LoadBundlesInternal с аргументами Ar, FAssetRegistryVersion::LatestVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает LoadBundlesInternal(Ar, FAssetRegistryVersion::LatestVersion)
```

<a id="sym-1175830"></a>

## LoadBundlesOldVersion

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 168 · function

```
TSharedPtr<FAssetBundleData,ESPMode::ThreadSafe> LoadBundlesOldVersion(FArchive & Ar,FAssetRegistryVersion::Type Version)
```

Возвращает результат LoadBundlesInternal с аргументами Ar, Version. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает LoadBundlesInternal(Ar, Version)
```

<a id="sym-1175831"></a>

## FAssetRegistryHeader::SerializeHeader

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 173 · function

```
void FAssetRegistryHeader::SerializeHeader(FArchive & Ar)
```

AST · строки 173–184

```
175 Вызывает FAssetRegistryVersion::SerializeVersion(Ar, Version)
176 Если (Version >= FAssetRegistryVersion::AddedHeader)
178   Операция — Ar << bFilterEditorOnlyData
180 Иначе
180   Если (Ar.IsLoading())
182     Записывает в bFilterEditorOnlyData значение false
```

<a id="sym-1175832"></a>

## FAssetRegistryWriterOptions::FAssetRegistryWriterOptions

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 188 · function

```
FAssetRegistryWriterOptions::FAssetRegistryWriterOptions(const FAssetRegistrySerializationOptions & Options)
```

AST · строки 188–190

```
189 Инициализирует — : Tags({Options.CookTagsAsName, Options.CookTagsAsPath})
190 Пустое тело функции.
```

<a id="sym-1175833"></a>

## FAssetRegistryWriter::FAssetRegistryWriter

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 192 · function

```
FAssetRegistryWriter::FAssetRegistryWriter(const FAssetRegistryWriterOptions & Options,FArchive & Out)
```

AST · строки 192–207

```
193 Инициализирует — : FArchiveProxy(MemWriter) , Tags(Options.Tags) , TargetAr(Out)
197 Вызывает check(!IsLoading())
200 Вызывает SetArchiveState(TargetAr.GetArchiveState())
203 Вызывает SetFilterEditorOnly(TargetAr.IsFilterEditorOnly())
206 Вызывает FArchive::SetFilterEditorOnly(TargetAr.IsFilterEditorOnly())
```

<a id="sym-1175834"></a>

## FlattenIndex

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 209 · function

```
TArray<FDisplayNameEntryId> FlattenIndex(const TMap<FDisplayNameEntryId,uint32> & Names)
```

AST · строки 209–218

```
211 Объявляет — TArray<FDisplayNameEntryId> Out;
212 Вызывает Out.SetNumZeroed(Names.Num())
213 Перебор — for (TPair<FDisplayNameEntryId, uint32> Pair : Names)
215   Записывает в Out[Pair.Value] значение Pair.Key
217 Возвращает Out
```

<a id="sym-1175835"></a>

## FAssetRegistryWriter::~FAssetRegistryWriter

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 220 · function

```
FAssetRegistryWriter::~FAssetRegistryWriter()
```

AST · строки 220–236

```
223 Объявляет — int64 BodySize = MemWriter.TotalSize();
224 Вызывает UE::AssetRegistry::AlignPosInArchive(MemWriter)
225 Объявляет — int64 StoreStart = MemWriter.TotalSize();
226 Вызывает SaveStore(Tags.Finalize(), *this)
229 Вызывает SaveNameBatch(FlattenIndex(Names), TargetAr)
232 Вызывает UE::AssetRegistry::AlignPosInArchive(TargetAr)
233 Вызывает TargetAr.Serialize(MemWriter.GetData() + StoreStart, MemWriter.TotalSize() - StoreStart)
235 Вызывает TargetAr.Serialize(MemWriter.GetData(), BodySize)
```

<a id="sym-1175836"></a>

## FAssetRegistryWriter::operator <<

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 238 · function

```
FArchive & FAssetRegistryWriter::operator <<(FName & Value)
```

Границы Ctags · строки 238–253

```
240 Объявляет — FDisplayNameEntryId EntryId(Value);
242 Объявляет — uint32 Index = Names.FindOrAdd(EntryId, Names.Num());
243 Вызывает check((Index & AssetRegistryNumberedNameBit) == 0)
245 Если (Value.GetNumber() != NAME_NO_NUMBER_INTERNAL)
247   Обновляет Index операцией |= с AssetRegistryNumberedNameBit
248   Объявляет — uint32 Number = Value.GetNumber();
249   Возвращает *this << Index << Number
252 Возвращает *this << Index
```

<a id="sym-1175837"></a>

## SaveTags

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 255 · function

```
void SaveTags(FAssetRegistryWriter & Writer,const FAssetDataTagMapSharedView & Map)
```

AST · строки 255–259

```
257 Объявляет — uint64 MapHandle = Writer.Tags.AddTagMap(Map).ToInt();
258 Операция — Writer << MapHandle
```

<a id="sym-1175838"></a>

## FAssetRegistryWriter::SerializeTagsAndBundles

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 261 · function

```
void FAssetRegistryWriter::SerializeTagsAndBundles(const FAssetData & Out)
```

AST · строки 261–265

```
263 Вызывает SaveTags(*this, Out.TagsAndValues)
264 Вызывает SaveBundles(*this, Out.TaggedAssetBundles)
```

<a id="sym-1175839"></a>

## FAssetRegistryReader::FAssetRegistryReader

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 269 · function

```
FAssetRegistryReader::FAssetRegistryReader(FArchive & Inner,TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> InBackingFile,const FixedTagPrivate::FWeakStorePtr & PreviousLoadedStore,int32 NumWorkers,FAssetRegistryHeader Header)
```

AST · строки 269–318

```
273 Инициализирует — : FArchiveProxy(Inner)
275 Вызывает check(IsLoading())
277 Вызывает SetFilterEditorOnly(Header.bFilterEditorOnlyData)
278 Вызывает FArchive::SetFilterEditorOnly(Header.bFilterEditorOnlyData)
281 Если (UNLIKELY(Header.Version < FAssetRegistryVersion::MemoryMappedTagDataStore))
283   Записывает в Names значение LoadNameBatch(Inner, ENameBatchLoadingFlags::RespectOrder)
284   Записывает в Tags значение FixedTagPrivate::LoadStore(*this, Header.Version, nullptr)
286 Иначе
288   Объявляет — TRefCountPtr<const FixedTagPrivate::FStore> PreviousStore = PreviousLoadedStore.Pin();
289   Если (NumWorkers > 0 && !PreviousStore)
291     Объявляет — ENameBatchLoadingFlags LoadingFlags = ENameBatchLoadingFlags::None;
292     Ветка препроцессора — #if ASSET_REGISTRY_LOAD_NAMES_IN_ORDER
293       Обновляет LoadingFlags операцией |= с ENameBatchLoadingFlags::RespectOrder
295     Объявляет — TFunction<TArray<FDisplayNameEntryId> ()> GetFutureNames = LoadNameBatchAsync(*this, NumWorkers, LoadingFlags);
297     Объявляет — FixedTagPrivate::FAsyncStoreLoader StoreLoader;
298     Вызывает StoreLoader.SetStoreBackingFile(InBackingFile)
299     Записывает в Task значение StoreLoader.ReadInitialDataAndKickLoad(*this, NumWorkers, Header.Version)
301     Записывает в Names значение GetFutureNames()
302     Записывает в Tags значение StoreLoader.LoadFinalData(*this, Header.Version)
304   Иначе
306     Записывает в Names значение LoadNameBatch(Inner, ENameBatchLoadingFlags::RespectOrder)
307     Если (PreviousStore)
309       Записывает в Tags значение MoveTemp(PreviousStore)
310       Вызывает FixedTagPrivate::SkipBytesStore(*this, Header.Version)
312     Иначе
314       Записывает в Tags значение FixedTagPrivate::LoadStore(*this, Header.Version, InBackingFile)
```

<a id="sym-1175840"></a>

## FAssetRegistryReader::~FAssetRegistryReader

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 320 · function

```
FAssetRegistryReader::~FAssetRegistryReader()
```

Передаёт управление WaitForTasks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает WaitForTasks()
```

<a id="sym-1175841"></a>

## FAssetRegistryReader::GetTags

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 325 · function

```
const TRefCountPtr<const FixedTagPrivate::FStore> & FAssetRegistryReader::GetTags() const
```

Границы Ctags · строки 325–328

```
327 Возвращает Tags
```

<a id="sym-1175842"></a>

## FAssetRegistryReader::WaitForTasks

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 330 · function

```
void FAssetRegistryReader::WaitForTasks()
```

AST · строки 330–336

```
332 Если (Task.IsValid())
334   Вызывает Task.Wait()
```

<a id="sym-1175843"></a>

## FAssetRegistryReader::operator <<

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 338 · function

```
FArchive & FAssetRegistryReader::operator <<(FName & Out)
```

Границы Ctags · строки 338–363

```
340 Вызывает checkf(Names.Num() > 0, TEXT("Attempted to load FName before name batch loading has finished"))
342 Объявляет — uint32 Index = 0;
343 Объявляет — uint32 Number = NAME_NO_NUMBER_INTERNAL;
345 Операция — *this << Index
347 Если (Index & AssetRegistryNumberedNameBit)
349   Обновляет Index операцией -= с AssetRegistryNumberedNameBit
350   Операция — *this << Number
353 Если (Index >= (uint32) Names.Num())
355   Вызывает SetError()
357 Иначе
359   Записывает в Out значение Names[Index].ToName(Number)
362 Возвращает *this
```

<a id="sym-1175844"></a>

## LoadTags

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 365 · function

```
FAssetDataTagMapSharedView LoadTags(FAssetRegistryReader & Reader)
```

AST · строки 365–370

```
367 Объявляет — uint64 MapHandle;
368 Операция — Reader << MapHandle
369 Возвращает FAssetDataTagMapSharedView(FixedTagPrivate::FPartialMapHandle::FromInt(MapHandle).MakeFullHandle(Reader.Tags->Index))
```

<a id="sym-1175845"></a>

## FAssetRegistryReader::SerializeTagsAndBundles

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 372 · function

```
void FAssetRegistryReader::SerializeTagsAndBundles(FAssetData & Out)
```

AST · строки 372–376

```
374 Записывает в Out.TagsAndValues значение LoadTags(*this)
375 Записывает в Out.TaggedAssetBundles значение LoadBundles(*this)
```

<a id="sym-1175846"></a>

## FAssetRegistryReader::SerializeTagsAndBundlesOldVersion

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 378 · function

```
void FAssetRegistryReader::SerializeTagsAndBundlesOldVersion(FAssetData & Out,FAssetRegistryVersion::Type Version)
```

AST · строки 378–382

```
380 Записывает в Out.TagsAndValues значение LoadTags(*this)
381 Записывает в Out.TaggedAssetBundles значение LoadBundlesOldVersion(*this, Version)
```

<a id="sym-1175847"></a>

## MakeLooseMap

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 395 · function

```
MakeLooseMap(std::initializer_list<TPairInitializer<const char *,FString>> Pairs)
```

AST · строки 395–404

```
397 Объявляет — FAssetDataTagMap Out;
398 Вызывает Out.Reserve(Pairs.size())
399 Перебор — for (TPair<const char*, FString> Pair : Pairs)
401   Вызывает Out.Add(FName(Pair.Key), Pair.Value)
403 Возвращает FAssetDataTagMapSharedView(MoveTemp(Out))
```

<a id="sym-1175848"></a>

## FAssetRegistryTagSerializationTest::RunTest

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.cpp, строка 407 · function

```
bool FAssetRegistryTagSerializationTest::RunTest(const FString & Parameters)
```

AST · строки 407–482

```
409 Объявляет — TArray<FAssetDataTagMapSharedView> LooseMaps;
410 Вызывает LooseMaps.Add(FAssetDataTagMapSharedView())
411 Вызывает LooseMaps.Add(MakeLooseMap({{"Key", "StringValue"}, {"Key_0", "StringValue_0"}}))
413 Вызывает LooseMaps.Add(MakeLooseMap({{"Name", "NameValue"}, {"Name_0", "NameValue_0"}}))
415 Вызывает LooseMaps.Add(MakeLooseMap({{"FullPath", "/S/P.C\'P.O\'"}, {"PkgPath", "P.O"}, {"ObjPath", "O"}}))
418 Вызывает LooseMaps.Add(MakeLooseMap({{"NumPath_0", "/S/P.C\'P.O_0\'"}, {"NumPath_1", "/S/P.C\'P_0.O\'"}, {"NumPath_2", "/S/P.C_0\'P.O\'"}, {"NumPath_3", "/S/P.C\'P_0.O_0\'"}, {"NumPath_4", "/S/P.C_0\'P_0.O\'"}, {"NumPath_5", "/S/P.C_0\'P.O_0\'"}, {"NumPath_6", "/S/P.C_0\'P_0.O_0\'"}}))
425 Вызывает LooseMaps.Add(MakeLooseMap({{"SameSame", "SameSame"}, {"AlsoSame", "SameSame"}}))
427 Вызывает LooseMaps.Add(MakeLooseMap({{"FilterKey1", "FilterValue1"}, {"FilterKey2", "FilterValue2"}}))
429 Вызывает LooseMaps.Add(MakeLooseMap({{"Localized", "NSLOCTEXT(\"\", \"5F8411BA4D1A349F6E2C56BB04A1A810\", \"Content Browser Walkthrough\")"}}))
430 Вызывает LooseMaps.Add(MakeLooseMap({{"Wide", TEXT("Wide\x00DF")}}))
432 Объявляет — TArray<uint8> Data;
434 Ветка препроцессора — #if ALLOW_NAME_BATCH_SAVING
435   Объявляет — FAssetRegistryWriterOptions Options;
436   Записывает в Options.Tags.StoreAsName значение { "Name", "Name_0"}
437   Записывает в Options.Tags.StoreAsPath значение { "FullPath", "PkgPath", "ObjPath", "NumPath_0", "NumPath_1", "NumPath_2", "NumPath_3", "NumPath_4", "NumPath_5", "NumPath_6"}
441   Объявляет — FMemoryWriter DataWriter(Data);
442   Объявляет — FAssetRegistryWriter RegistryWriter(Options, DataWriter);
443   Перебор — for (const FAssetDataTagMapSharedView& LooseMap : LooseMaps)
445     Вызывает SaveTags(RegistryWriter, LooseMap)
450 Объявляет — TArray<FAssetDataTagMapSharedView> FixedMaps;
451 Вызывает FixedMaps.SetNum(LooseMaps.Num())
454 Объявляет — FMemoryReader DataReader(Data);
455 Объявляет — FAssetRegistryHeader Header;
456 Объявляет — FAssetRegistryReader RegistryReader(DataReader, nullptr, FixedTagPrivate::FWeakStorePtr(), 0, Header);
457 Вызывает RegistryReader.WaitForTasks()
459 Перебор — for (FAssetDataTagMapSharedView& FixedMap : FixedMaps)
461   Записывает в FixedMap значение LoadTags(RegistryReader)
465 Вызывает TestTrue("SerializeTagsAndBundles round-trip", FixedMaps == LooseMaps)
469 Объявляет — FMemoryReader DataReader(Data);
470 Объявляет — FAssetRegistryHeader Header;
471 Объявляет — FAssetRegistryReader RegistryReader(DataReader, nullptr, FixedTagPrivate::FWeakStorePtr(), 0, Header);
472 Вызывает RegistryReader.WaitForTasks()
474 Перебор — for (const FAssetDataTagMapSharedView& FixedMap1 : FixedMaps)
476   Объявляет — FAssetDataTagMapSharedView FixedMap2 = LoadTags(RegistryReader);
477   Вызывает TestTrue("Fixed tag map equality", FixedMap1 == FixedMap2)
481 Возвращает true
```

<a id="sym-1175849"></a>

## FAssetRegistryHeader::SerializeHeader

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 20 · prototype

```
void FAssetRegistryHeader::SerializeHeader(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175831)

<a id="sym-1175850"></a>

## FAssetRegistryReader::FAssetRegistryReader

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 29 · prototype

```
FAssetRegistryReader::FAssetRegistryReader(FArchive & Inner,TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> InBackingFile,const FixedTagPrivate::FWeakStorePtr & PreviousLoadedStore,int32 NumWorkers,FAssetRegistryHeader Header)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175839)

Комментарий исходника

```
@param InBackingFile shared pointer to a class that allows mapping the underlying file into memory
@param NumWorkers > 0 for parallel loading
```

<a id="sym-1175851"></a>

## FAssetRegistryReader::~FAssetRegistryReader

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 31 · prototype

```
FAssetRegistryReader::~FAssetRegistryReader()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175840)

<a id="sym-1175852"></a>

## FAssetRegistryReader::GetTags

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 32 · prototype

```
const TRefCountPtr<const FixedTagPrivate::FStore> & FAssetRegistryReader::GetTags() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175841)

<a id="sym-1175853"></a>

## FAssetRegistryReader::operator <<

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 34 · prototype

```
FArchive & FAssetRegistryReader::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175843)

<a id="sym-1175854"></a>

## FAssetRegistryReader::SerializeTagsAndBundles

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 36 · prototype

```
void FAssetRegistryReader::SerializeTagsAndBundles(FAssetData & Out)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175845)

<a id="sym-1175855"></a>

## FAssetRegistryReader::SerializeTagsAndBundlesOldVersion

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 37 · prototype

```
void FAssetRegistryReader::SerializeTagsAndBundlesOldVersion(FAssetData & Out,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175846)

<a id="sym-1175856"></a>

## FAssetRegistryReader::WaitForTasks

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 39 · prototype

```
void FAssetRegistryReader::WaitForTasks()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175842)

<a id="sym-1175857"></a>

## FAssetRegistryWriterOptions::FAssetRegistryWriterOptions

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 59 · prototype

```
FAssetRegistryWriterOptions::FAssetRegistryWriterOptions()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1175858"></a>

## FAssetRegistryWriterOptions::FAssetRegistryWriterOptions

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 60 · prototype

```
FAssetRegistryWriterOptions::FAssetRegistryWriterOptions(const FAssetRegistrySerializationOptions & Options)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175832)

<a id="sym-1175859"></a>

## FAssetRegistryWriter::FAssetRegistryWriter

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 81 · prototype

```
FAssetRegistryWriter::FAssetRegistryWriter(const FAssetRegistryWriterOptions & Options,FArchive & Out)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175833)

<a id="sym-1175860"></a>

## FAssetRegistryWriter::~FAssetRegistryWriter

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 82 · prototype

```
FAssetRegistryWriter::~FAssetRegistryWriter()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175835)

<a id="sym-1175861"></a>

## FAssetRegistryWriter::operator <<

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 84 · prototype

```
FArchive & FAssetRegistryWriter::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175836)

<a id="sym-1175862"></a>

## FAssetRegistryWriter::SerializeTagsAndBundles

Source/Runtime/AssetRegistry/Private/AssetRegistryArchive.h, строка 86 · prototype

```
void FAssetRegistryWriter::SerializeTagsAndBundles(const FAssetData & In)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175838)

<a id="sym-1175863"></a>

## FAssetRegistryConsoleCommands::FAssetRegistryConsoleCommands

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 30 · function

```
FAssetRegistryConsoleCommands::FAssetRegistryConsoleCommands()
```

AST · строки 30–71

```
31 Инициализирует — : GetByNameCommand( TEXT( "AssetRegistry.GetByName" ), *LOCTEXT("CommandText_GetByName", "<PackageName> //Query the asset registry for assets matching the supplied package name").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FAssetRegistryConsoleCommands::GetByName ) ) , GetByPathCommand( TEXT( "AssetRegistry.GetByPath" ), *LOCTEXT("CommandText_GetByPath", "<Path> //Query the asset registry for assets matching the supplied package path").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FAssetRegistryConsoleCommands::GetByPath ) ) , GetByClassCommand( TEXT( "AssetRegistry.GetByClass" ), *LOCTEXT("CommandText_GetByClass", "<ClassName> //Query the asset registry for assets matching the supplied class").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FAssetRegistryConsoleCommands::GetByClass ) ) , GetByTagCommand( TEXT( "AssetRegistry.GetByTag" ), *LOCTEXT("CommandText_GetByTag", "<TagName> <TagValue> //Query the asset registry for assets matching the supplied tag and value").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FAssetRegistryConsoleCommands::GetByTag ) ) , GetDependenciesCommand( TEXT( "AssetRegistry.GetDependencies" ), *LOCTEXT("CommandText_GetDependencies", "<PackageName> //Query the asset registry for dependencies for the specified package").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FAssetRegistryConsoleCommands::GetDependencies ) ) , GetReferencersCommand( TEXT( "AssetRegistry.GetReferencers" ), *LOCTEXT("CommandText_GetReferencers", "<ObjectPath> //Query the asset registry for referencers for the specified package").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FAssetRegistryConsoleCommands::GetReferencers ) ) , FindInvalidUAssetsCommand( TEXT( "AssetRegistry.Debug.FindInvalidUAssets" ), *LOCTEXT("CommandText_FindInvalidUAssets", "Finds a list of all assets which are in UAsset files but do not share the name of the package").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FAssetRegistryConsoleCommands::FindInvalidUAssets ) ) , ScanPathCommand( TEXT("AssetRegistry.ScanPath"), *LOCTEXT("CommandText_ScanPath", "<PathToScan> //Scan the given filename or directoryname for package files and load them into the assetregistry. Extra string parameters: -forcerescan, -ignoreDenyLists, -asfile, -asdir").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAssetRegistryConsoleCommands::ScanPath ) ) , DumpAllocatedSizeCommand( TEXT("AssetRegistry.DumpAllocatedSize"), *LOCTEXT("CommandText_DumpAllocatedSize", "Dump the allocations of the asset registry state to the log").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAssetRegistryConsoleCommands::DumpAllocatedSize ) ) , DumpStateCommand( TEXT("AssetRegistry.DumpState"), *LOCTEXT("CommandText_DumpState", "Dump the state of the asset registry to a file. Pass -log to dump to the log as well. Extra string parameters: All, ObjectPath, PackageName, Path, Class, Tag, Dependencies, DependencyDetails, PackageData, AssetBundles, AssetTags").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAssetRegistryConsoleCommands::DumpState ) )
71 Пустое тело функции.
```

<a id="sym-1175864"></a>

## FAssetRegistryConsoleCommands::GetByName

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 73 · function

```
void FAssetRegistryConsoleCommands::GetByName(const TArray<FString> & Args)
```

AST · строки 73–89

```
75 Если ( Args.Num() < 1 )
77   Вызывает UE_LOGF(LogAssetRegistry, Log, "Usage: AssetRegistry.GetByName PackageName")
78   Завершает вызов без значения
81 Объявляет — TArray<FAssetData> AssetData;
82 Объявляет — const FName AssetPackageName = FName(*Args[0]);
83 Вызывает IAssetRegistry::GetChecked().GetAssetsByPackageName(AssetPackageName, AssetData)
84 Вызывает UE_LOGF(LogAssetRegistry, Log, "GetAssetsByPackageName for %ls:", *AssetPackageName.ToString())
85 Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetData.Num(); ++AssetIdx)
87   Вызывает AssetData[AssetIdx].PrintAssetData()
```

<a id="sym-1175865"></a>

## FAssetRegistryConsoleCommands::GetByPath

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 91 · function

```
void FAssetRegistryConsoleCommands::GetByPath(const TArray<FString> & Args)
```

AST · строки 91–107

```
93 Если ( Args.Num() < 1 )
95   Вызывает UE_LOGF(LogAssetRegistry, Log, "Usage: AssetRegistry.GetByPath Path")
96   Завершает вызов без значения
99 Объявляет — TArray<FAssetData> AssetData;
100 Объявляет — const FName AssetPath = FName(*Args[0]);
101 Вызывает IAssetRegistry::GetChecked().GetAssetsByPath(AssetPath, AssetData)
102 Вызывает UE_LOGF(LogAssetRegistry, Log, "GetAssetsByPath for %ls:", *AssetPath.ToString())
103 Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetData.Num(); ++AssetIdx)
105   Вызывает AssetData[AssetIdx].PrintAssetData()
```

<a id="sym-1175866"></a>

## FAssetRegistryConsoleCommands::GetByClass

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 109 · function

```
void FAssetRegistryConsoleCommands::GetByClass(const TArray<FString> & Args)
```

AST · строки 109–132

```
111 Если ( Args.Num() < 1 )
113   Вызывает UE_LOGF(LogAssetRegistry, Log, "Usage: AssetRegistry.GetByClass ClassPathname")
114   Завершает вызов без значения
117 Объявляет — TArray<FAssetData> AssetData;
118 Объявляет — const FTopLevelAssetPath ClassPathName(Args[0]);
119 Если (!ClassPathName.IsNull())
121   Вызывает IAssetRegistry::GetChecked().GetAssetsByClass(ClassPathName, AssetData)
122   Вызывает UE_LOGF(LogAssetRegistry, Log, "GetAssetsByClass for %ls:", *ClassPathName.ToString())
123   Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetData.Num(); ++AssetIdx)
125     Вызывает AssetData[AssetIdx].PrintAssetData()
128 Иначе
130   Вызывает UE_LOGF(LogAssetRegistry, Error, "not a valid class path name (E.g. /Script/Engine.Actor)")
```

<a id="sym-1175867"></a>

## FAssetRegistryConsoleCommands::GetByTag

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 134 · function

```
void FAssetRegistryConsoleCommands::GetByTag(const TArray<FString> & Args)
```

AST · строки 134–152

```
136 Если ( Args.Num() < 2 )
138   Вызывает UE_LOGF(LogAssetRegistry, Log, "Usage: AssetRegistry.GetByTag TagName TagValue")
139   Завершает вызов без значения
142 Объявляет — TMultiMap<FName, FString> TagsAndValues;
143 Вызывает TagsAndValues.Add(FName(*Args[0]), Args[1])
145 Объявляет — TArray<FAssetData> AssetData;
146 Вызывает IAssetRegistry::GetChecked().GetAssetsByTagValues(TagsAndValues, AssetData)
147 Вызывает UE_LOGF(LogAssetRegistry, Log, "GetAssetsByTagValues for Tag'%ls' and Value'%ls':", *Args[0], *Args[1])
148 Цикл — for (int32 AssetIdx = 0; AssetIdx < AssetData.Num(); ++AssetIdx)
150   Вызывает AssetData[AssetIdx].PrintAssetData()
```

<a id="sym-1175868"></a>

## FAssetRegistryConsoleCommands::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 154 · function

```
void FAssetRegistryConsoleCommands::GetDependencies(const TArray<FString> & Args)
```

AST · строки 154–177

```
156 Если ( Args.Num() < 1 )
158   Вызывает UE_LOGF(LogAssetRegistry, Log, "Usage: AssetRegistry.GetDependencies PackageName")
159   Завершает вызов без значения
162 Объявляет — const FName PackageName = FName(*Args[0]);
163 Объявляет — TArray<FName> Dependencies;
165 Если ( IAssetRegistry::GetChecked().GetDependencies(PackageName, Dependencies) )
167   Вызывает UE_LOGF(LogAssetRegistry, Log, "Dependencies for %ls:", *PackageName.ToString())
168   Цикл — for ( auto DependencyIt = Dependencies.CreateConstIterator(); DependencyIt; ++DependencyIt )
170     Вызывает UE_LOGF(LogAssetRegistry, Log, "   %ls", *(*DependencyIt).ToString())
173 Иначе
175   Вызывает UE_LOGF(LogAssetRegistry, Log, "Could not find dependency data for %ls:", *PackageName.ToString())
```

<a id="sym-1175869"></a>

## FAssetRegistryConsoleCommands::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 179 · function

```
void FAssetRegistryConsoleCommands::GetReferencers(const TArray<FString> & Args)
```

AST · строки 179–202

```
181 Если ( Args.Num() < 1 )
183   Вызывает UE_LOGF(LogAssetRegistry, Log, "Usage: AssetRegistry.GetReferencers ObjectPath")
184   Завершает вызов без значения
187 Объявляет — const FName PackageName = FName(*Args[0]);
188 Объявляет — TArray<FName> Referencers;
190 Если ( IAssetRegistry::GetChecked().GetReferencers(PackageName, Referencers) )
192   Вызывает UE_LOGF(LogAssetRegistry, Log, "Referencers for %ls:", *PackageName.ToString())
193   Цикл — for ( auto ReferencerIt = Referencers.CreateConstIterator(); ReferencerIt; ++ReferencerIt )
195     Вызывает UE_LOGF(LogAssetRegistry, Log, "   %ls", *(*ReferencerIt).ToString())
198 Иначе
200   Вызывает UE_LOGF(LogAssetRegistry, Log, "Could not find referencer data for %ls:", *PackageName.ToString())
```

<a id="sym-1175870"></a>

## FAssetRegistryConsoleCommands::FindInvalidUAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 204 · function

```
void FAssetRegistryConsoleCommands::FindInvalidUAssets(const TArray<FString> & Args)
```

AST · строки 204–227

```
206 Объявляет — TArray<FAssetData> AllAssets;
207 Вызывает IAssetRegistry::GetChecked().GetAllAssets(AllAssets)
209 Вызывает UE_LOGF(LogAssetRegistry, Log, "Invalid UAssets:")
211 Цикл — for (int32 AssetIdx = 0; AssetIdx < AllAssets.Num(); ++AssetIdx)
213   Объявляет — const FAssetData& AssetData = AllAssets[AssetIdx];
216   Объявляет — FPackagePath PackagePath;
217   Если (FPackageName::InternalDoesPackageExistEx(AssetData.PackageName.ToString(), FPackageName::EPackageLocationFilter::Any, false /*bMatchCaseOnDisk*/, &PackagePath) != FPackageName::EPackageLocationFilter::None)
220     Если (PackagePath.GetHeaderExtension() == EPackageExtension::Asset && !AssetData.IsUAsset())
223       Вызывает UE_LOGF(LogAssetRegistry, Log, "%ls", *AssetData.GetObjectPathString())
```

<a id="sym-1175871"></a>

## FAssetRegistryConsoleCommands::ScanPath

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 229 · function

```
void FAssetRegistryConsoleCommands::ScanPath(const TArray<FString> & Args)
```

AST · строки 229–289

```
231 Объявляет — bool bForceRescan = false;
232 Объявляет — bool bIgnoreDenyList = false;
233 Объявляет — bool bAsFile = false;
234 Объявляет — bool bAsDir = false;
236 Объявляет — FString InPath;
237 Перебор — for (const FString& Arg : Args)
239   Если (Arg.StartsWith(TEXT("-")))
241     Записывает в bForceRescan значение bForceRescan || Arg.Equals(TEXT("-forcerescan"), ESearchCase::IgnoreCase)
242     Записывает в bIgnoreDenyList значение bIgnoreDenyList || Arg.Equals(TEXT("-ignoreDenyLists"), ESearchCase::IgnoreCase)
243     Записывает в bAsDir значение bAsDir || Arg.Equals(TEXT("-asdir"), ESearchCase::IgnoreCase)
244     Записывает в bAsFile значение bAsFile || Arg.Equals(TEXT("-asfile"), ESearchCase::IgnoreCase)
246   Иначе
248     Записывает в InPath значение Arg
251 Если (InPath.IsEmpty())
253   Вызывает UE_LOGF(LogAssetRegistry, Log, "Usage: AssetRegistry.ScanPath [-forcerescan] [-ignoreDenyLists] [-asfile] [-asdir] FileOrDirectoryPath")
254   Завершает вызов без значения
257 Если (!bAsDir && !bAsFile)
259   Записывает в bAsDir значение true
260   Если (FPackageName::IsValidLongPackageName(InPath))
262     Объявляет — FString LocalPath;
263     Если (FPackageName::TryConvertLongPackageNameToFilename(InPath, LocalPath))
266       Объявляет — FPackagePath PackagePath = FPackagePath::FromLocalPath(LocalPath);
267       Если (FPackageName::InternalDoesPackageExistEx(PackagePath, FPackageName::EPackageLocationFilter::Any, false /* bMatchCaseOnDisk */, &PackagePath) != FPackageName::EPackageLocationFilter::None)
270         Записывает в bAsFile значение true
271         Записывает в bAsDir значение false
275   Иначе
275     Если (IFileManager::Get().FileExists(*InPath))
277       Записывает в bAsFile значение true
278       Записывает в bAsDir значение false
281 Если (bAsDir)
283   Вызывает IAssetRegistry::GetChecked().ScanPathsSynchronous({ InPath }, bForceRescan, bIgnoreDenyList)
285 Иначе
287   Вызывает IAssetRegistry::GetChecked().ScanFilesSynchronous({ InPath }, bForceRescan)
```

<a id="sym-1175872"></a>

## FAssetRegistryConsoleCommands::DumpAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 291 · function

```
void FAssetRegistryConsoleCommands::DumpAllocatedSize(const TArray<FString> & Args)
```

AST · строки 291–296

```
293 Объявляет — SIZE_T Size = IAssetRegistry::GetChecked().GetAllocatedSize(true);
295 Вызывает UE_LOGF(LogAssetRegistry, Log, "Total %2.f mb", double(Size) / 1024.0 / 1024.0)
```

<a id="sym-1175873"></a>

## FAssetRegistryConsoleCommands::DumpState

Source/Runtime/AssetRegistry/Private/AssetRegistryConsoleCommands.h, строка 298 · function

```
void FAssetRegistryConsoleCommands::DumpState(const TArray<FString> & Args)
```

AST · строки 298–331

```
300 Объявляет — const bool bLog = Args.Contains(TEXT("log"));
301 Объявляет — const bool bDashLog = Args.Contains(TEXT("-log"));
302 Если (Args.Num() == 0 + int32(bLog) + int32(bDashLog))
304   Вызывает UE_LOGF(LogAssetRegistry, Error, "No arguments for asset registry dump.")
305   Завершает вызов без значения
308 Объявляет — const bool bDoLog = bLog || bDashLog || (!ALLOW_DEBUG_FILES);
310 Ветка препроцессора — #if ASSET_REGISTRY_STATE_DUMPING_ENABLED
311   Объявляет — FString Path = FPaths::ProfilingDir() / FString::Printf(TEXT("AssetRegistryState_%s.txt"), *FDateTime::Now().ToString());
312   Объявляет — TUniquePtr<FArchive> Ar{ IFileManager::Get().CreateDebugFileWriter(*Path) };
314   Объявляет — TArray<FString> Pages;
315   Вызывает IAssetRegistry::GetChecked().DumpState(Args, Pages, 1000)
316   Перебор — for (const FString& Page : Pages)
318     Если ( bDoLog )
320       Вызывает UE_LOGF(LogAssetRegistry, Log, "%ls", *Page)
322     Ветка препроцессора — #if ALLOW_DEBUG_FILES
323       Вызывает Ar->Logf(TEXT("%s"), *Page)
327   Вызывает UE_LOGF(LogAssetRegistry, Display, "Dumped asset registry state to %ls.", *Path)
328   Ветка препроцессора — #else
329     Вызывает UE_LOGF(LogAssetRegistry, Error, "Asset registry dumping is disabled by compilation flags.")
```

<a id="sym-1175874"></a>

## UE::AssetRegistry::SortAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 24 · function

```
void UE::AssetRegistry::SortAssets(TArray<FAssetData> & Assets,TLessThan && Predicate,EAssetRegistrySortOrder SortOrder)
```

AST · строки 24–37

```
26 Выбор ветви — switch (SortOrder)
28   Ветка EAssetRegistrySortOrder::Ascending
28     Вызывает Assets.Sort(Predicate)
28     Выходит из ближайшего цикла или switch — break;
29   Ветка EAssetRegistrySortOrder::Descending
30     Вызывает Assets.Sort([&Predicate](const FAssetData& Left, const FAssetData& Right) { return Predicate(Right, Left); })
34     Выходит из ближайшего цикла или switch — break;
35   Ветка default
35     Вызывает checkNoEntry()
35     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1175875"></a>

## UE::AssetRegistry::SortAssets::__anon786c4b470102

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 31 · function

```
UE::AssetRegistry::SortAssets::__anon786c4b470102(const FAssetData& Left, const FAssetData& Right)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [&Predicate]
32 Возвращает Predicate(Right, Left)
```

<a id="sym-1175876"></a>

## UAssetRegistryHelpers::GetAssetRegistry

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 40 · function

```
TScriptInterface<IAssetRegistry> UAssetRegistryHelpers::GetAssetRegistry()
```

AST · строки 40–43

```
42 Возвращает &UAssetRegistryImpl::Get()
```

<a id="sym-1175877"></a>

## UAssetRegistryHelpers::CreateAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 45 · function

```
FAssetData UAssetRegistryHelpers::CreateAssetData(const UObject * InAsset,bool bAllowBlueprintClass)
```

AST · строки 45–55

```
47 Если (InAsset && InAsset->IsAsset())
49   Возвращает FAssetData(InAsset, bAllowBlueprintClass)
51 Иначе
53   Возвращает FAssetData()
```

<a id="sym-1175878"></a>

## UAssetRegistryHelpers::IsValid

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 57 · function

```
bool UAssetRegistryHelpers::IsValid(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает InAssetData.IsValid()
```

<a id="sym-1175879"></a>

## UAssetRegistryHelpers::IsUAsset

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 62 · function

```
bool UAssetRegistryHelpers::IsUAsset(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.IsUAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает InAssetData.IsUAsset()
```

<a id="sym-1175880"></a>

## UAssetRegistryHelpers::GetFullName

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 67 · function

```
FString UAssetRegistryHelpers::GetFullName(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.GetFullName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает InAssetData.GetFullName()
```

<a id="sym-1175881"></a>

## UAssetRegistryHelpers::IsRedirector

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 72 · function

```
bool UAssetRegistryHelpers::IsRedirector(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.IsRedirector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает InAssetData.IsRedirector()
```

<a id="sym-1175882"></a>

## UAssetRegistryHelpers::ToSoftObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 77 · function

```
FSoftObjectPath UAssetRegistryHelpers::ToSoftObjectPath(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает InAssetData.ToSoftObjectPath()
```

<a id="sym-1175883"></a>

## UAssetRegistryHelpers::GetClass

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 82 · function

```
UClass * UAssetRegistryHelpers::GetClass(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.GetClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает InAssetData.GetClass()
```

<a id="sym-1175884"></a>

## UAssetRegistryHelpers::GetAsset

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 87 · function

```
UObject * UAssetRegistryHelpers::GetAsset(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.GetAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает InAssetData.GetAsset()
```

<a id="sym-1175885"></a>

## UAssetRegistryHelpers::IsAssetLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 92 · function

```
bool UAssetRegistryHelpers::IsAssetLoaded(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.IsAssetLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает InAssetData.IsAssetLoaded()
```

<a id="sym-1175886"></a>

## UAssetRegistryHelpers::IsAssetCooked

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 98 · function

```
bool UAssetRegistryHelpers::IsAssetCooked(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.HasAnyPackageFlags с аргументами PKG_Cooked. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает InAssetData.HasAnyPackageFlags(PKG_Cooked)
```

<a id="sym-1175887"></a>

## UAssetRegistryHelpers::AssetHasEditorOnlyData

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 103 · function

```
bool UAssetRegistryHelpers::AssetHasEditorOnlyData(const FAssetData & InAssetData)
```

AST · строки 103–106

```
105 Возвращает !InAssetData.HasAnyPackageFlags(PKG_FilterEditorOnly)
```

<a id="sym-1175888"></a>

## UAssetRegistryHelpers::GetExportTextName

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 109 · function

```
FString UAssetRegistryHelpers::GetExportTextName(const FAssetData & InAssetData)
```

Возвращает результат InAssetData.GetExportTextName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает InAssetData.GetExportTextName()
```

<a id="sym-1175889"></a>

## UAssetRegistryHelpers::GetTagValue

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 114 · function

```
bool UAssetRegistryHelpers::GetTagValue(const FAssetData & InAssetData,const FName & InTagName,FString & OutTagValue)
```

Возвращает результат InAssetData.GetTagValue с аргументами InTagName, OutTagValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает InAssetData.GetTagValue(InTagName, OutTagValue)
```

<a id="sym-1175890"></a>

## UAssetRegistryHelpers::SetFilterTagsAndValues

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 119 · function

```
FARFilter UAssetRegistryHelpers::SetFilterTagsAndValues(const FARFilter & InFilter,const TArray<FTagAndValue> & InTagsAndValues)
```

AST · строки 119–128

```
121 Объявляет — FARFilter FilterCopy = InFilter;
122 Перебор — for (const FTagAndValue& TagAndValue : InTagsAndValues)
124   Вызывает FilterCopy.TagsAndValues.Add(TagAndValue.Tag, TagAndValue.Value)
127 Возвращает FilterCopy
```

<a id="sym-1175891"></a>

## UAssetRegistryHelpers::FindAssetNativeClass

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 130 · function

```
UClass * UAssetRegistryHelpers::FindAssetNativeClass(const FAssetData & AssetData)
```

AST · строки 130–154

```
132 Объявляет — UClass* AssetClass = AssetData.GetClass();
133 Если (AssetClass == nullptr)
135   Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
137   Объявляет — TArray<FTopLevelAssetPath> AncestorClasses;
138   Вызывает AssetRegistry.GetAncestorClassNames(AssetData.AssetClassPath, AncestorClasses)
139   Перебор — for (const FTopLevelAssetPath& AncestorClassPath : AncestorClasses)
141     Записывает в AssetClass значение FindObject<UClass>(AncestorClassPath)
142     Если (AssetClass)
144       Выходит из ближайшего цикла или switch — break;
148 Цикл с условием — while (AssetClass && !AssetClass->HasAnyClassFlags(CLASS_Native))
150   Записывает в AssetClass значение AssetClass->GetSuperClass()
153 Возвращает AssetClass
```

<a id="sym-1175892"></a>

## UAssetRegistryHelpers::SortByPredicate

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 156 · function

```
void UAssetRegistryHelpers::SortByPredicate(TArray<FAssetData> & Assets,FSortingPredicate SortingPredicate,EAssetRegistrySortOrder SortOrder)
```

AST · строки 156–171

```
162 Если (SortingPredicate.IsBound())
164   Вызывает UE::AssetRegistry::SortAssets( Assets, [&SortingPredicate](const FAssetData& Left, const FAssetData& Right) { return SortingPredicate.Execute(Left, Right); }, SortOrder)
```

<a id="sym-1175893"></a>

## UAssetRegistryHelpers::SortByPredicate::__anon786c4b470202

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 167 · function

```
UAssetRegistryHelpers::SortByPredicate::__anon786c4b470202(const FAssetData& Left, const FAssetData& Right)
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [&SortingPredicate]
168 Возвращает SortingPredicate.Execute(Left, Right)
```

<a id="sym-1175894"></a>

## UAssetRegistryHelpers::SortByAssetName

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 173 · function

```
void UAssetRegistryHelpers::SortByAssetName(TArray<FAssetData> & Assets,EAssetRegistrySortOrder SortOrder)
```

AST · строки 173–187

```
175 Вызывает UE::AssetRegistry::SortAssets(Assets, [](const FAssetData& Left, const FAssetData& Right) { // Summary: String compare needed instead of FName::LexicalLess. // Reason: FName::LexicalLess says e.g. FName("Scene_10") < FName("Scene_01") (while: FString::operator< says "Scene_01" < "Scene_10"). // Explanation: // - "Scene_10" has ComparisionIndex of "Scene" and Number = 11, // - "Scene_01" has ComparisionIndex of "Scene_01" and number 0 // - Thus, (FName("Scene_10").LexicalLess(FName("Scene_01")) internally ends up checking "Scene" < "Scene_01" , which is true. // - For reference, "Scene_1" has ComparisionIndex of "Scene" and number 2, which, when sorting, we'd "expect" Scene_01 to have, too. return Left.AssetName.ToString() < Right.AssetName.ToString(); }, SortOrder)
```

<a id="sym-1175895"></a>

## UAssetRegistryHelpers::SortByAssetName::__anon786c4b470302

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 177 · function

```
UAssetRegistryHelpers::SortByAssetName::__anon786c4b470302(const FAssetData& Left, const FAssetData& Right)
```

Лямбда AST · строки 177–186

```
176 Захват лямбды — []
185 Возвращает Left.AssetName.ToString() < Right.AssetName.ToString()
```

<a id="sym-1175896"></a>

## UAssetRegistryHelpers::FindReferencersOfAssetOfClass

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 189 · function

```
void UAssetRegistryHelpers::FindReferencersOfAssetOfClass(UObject * AssetInstance,TConstArrayView<UClass * > InMatchClasses,TArray<FAssetData> & OutAssetDatas)
```

AST · строки 189–196

```
195 Вызывает FindReferencersOfAssetOfClass(AssetInstance->GetOutermost()->GetFName(), InMatchClasses, OutAssetDatas)
```

<a id="sym-1175897"></a>

## UAssetRegistryHelpers::FindReferencersOfAssetOfClass

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 198 · function

```
void UAssetRegistryHelpers::FindReferencersOfAssetOfClass(const FAssetIdentifier & InAssetIdentifier,TConstArrayView<UClass * > InMatchClasses,TArray<FAssetData> & OutAssetDatas)
```

AST · строки 198–230

```
205 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
207 Объявляет — TArray<FAssetIdentifier> Referencers;
208 Вызывает AssetRegistry.GetReferencers(InAssetIdentifier, Referencers)
210 Перебор — for (auto AssetIdentifier : Referencers)
212   Объявляет — TArray<FAssetData> Assets;
213   Вызывает AssetRegistry.GetAssetsByPackageName(AssetIdentifier.PackageName, Assets)
215   Перебор — for (auto AssetData : Assets)
217     Если (InMatchClasses.Num() > 0)
219       Если (Algo::AnyOf(InMatchClasses, [&AssetData](UClass* MatchClass){ return AssetData.IsInstanceOf(MatchClass); }))
221         Вызывает OutAssetDatas.AddUnique(AssetData)
224     Иначе
226       Вызывает OutAssetDatas.AddUnique(AssetData)
```

<a id="sym-1175898"></a>

## UAssetRegistryHelpers::FindReferencersOfAssetOfClass::__anon786c4b470402

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 219 · function

```
UAssetRegistryHelpers::FindReferencersOfAssetOfClass::__anon786c4b470402(UClass* MatchClass)
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [&AssetData]
219 Возвращает AssetData.IsInstanceOf(MatchClass)
```

<a id="sym-1175899"></a>

## UAssetRegistryHelpers::GetBlueprintAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 232 · function

```
void UAssetRegistryHelpers::GetBlueprintAssets(const FARFilter & InFilter,TArray<FAssetData> & OutAssetData)
```

AST · строки 232–274

```
234 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
236 Объявляет — FARFilter Filter(InFilter);
237 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
238 Вызывает UE_CLOGF(!InFilter.ClassNames.IsEmpty(), LogCore, Error, "ARFilter.ClassNames is not supported by UAssetRegistryHelpers::GetBlueprintAssets and will be ignored.")
240 Вызывает Filter.ClassNames.Empty()
241 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
244 Объявляет — TArray<FTopLevelAssetPath> BlueprintParentClassPathRoots = MoveTemp(Filter.ClassPaths);
245 Объявляет — TSet<FTopLevelAssetPath> BlueprintParentClassPaths;
246 Если (Filter.bRecursiveClasses)
248   Вызывает AssetRegistry.GetDerivedClassNames( BlueprintParentClassPathRoots, TSet<FTopLevelAssetPath>(), BlueprintParentClassPaths )
254 Иначе
256   Вызывает BlueprintParentClassPaths.Append(BlueprintParentClassPathRoots)
260 Вызывает Filter.ClassPaths.Reset(1)
261 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(FName("/Script/Engine"), FName("BlueprintCore")))
262 Записывает в Filter.bRecursiveClasses значение true
264 Объявляет — auto FilterLambda = [&OutAssetData, &BlueprintParentClassPaths](const FAssetData& AssetData) { // Verify blueprint class if (BlueprintParentClassPaths.IsEmpty() || IsAssetDataBlueprintOfClassSet(AssetData, BlueprintParentClassPaths)) { OutAssetData.Add(AssetData); } return true; };
273 Вызывает AssetRegistry.EnumerateAssets(Filter, FilterLambda, UE::AssetRegistry::EEnumerateAssetsFlags::None)
```

<a id="sym-1175900"></a>

## UAssetRegistryHelpers::GetBlueprintAssets::__anon786c4b470502

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 265 · function

```
UAssetRegistryHelpers::GetBlueprintAssets::__anon786c4b470502(const FAssetData& AssetData)
```

Лямбда AST · строки 265–272

```
264 Захват лямбды — [&OutAssetData, &BlueprintParentClassPaths]
267 Если (BlueprintParentClassPaths.IsEmpty() || IsAssetDataBlueprintOfClassSet(AssetData, BlueprintParentClassPaths))
269   Вызывает OutAssetData.Add(AssetData)
271 Возвращает true
```

<a id="sym-1175901"></a>

## UAssetRegistryHelpers::GetDerivedClassAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 276 · function

```
void UAssetRegistryHelpers::GetDerivedClassAssetData(const TArray<FTopLevelAssetPath> & InBaseClasses,TArray<FAssetData> & OutDerivedClassAssetData)
```

AST · строки 276–338

```
278 Объявляет — IAssetRegistry& AR = IAssetRegistry::GetChecked();
279 Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
283 Вызывает AR.GetDerivedClassNames(InBaseClasses, TSet<FTopLevelAssetPath>(), DerivedClassNames)
287 Вызывает OutDerivedClassAssetData.Reserve(DerivedClassNames.Num())
288 Перебор — for (const FTopLevelAssetPath& Path : DerivedClassNames)
290   Объявляет — const FName PackageName = Path.GetPackageName();
293   Если (PackageName.ToString().StartsWith(TEXT("/Script/")))
295     Переходит к следующей итерации — continue;
299   Объявляет — FString AssetName = Path.GetAssetName().ToString();
300   Если (AssetName.StartsWith(TEXT("SKEL_")))
302     Переходит к следующей итерации — continue;
307   Если (AssetName.EndsWith(TEXT("_C")))
309     Вызывает AssetName.RemoveFromEnd(TEXT("_C"))
312   Объявляет — const bool bIncludeOnlyOnDiskAssets = false;
313   Объявляет — const bool bSkipARFilteredAssets = false;
314   Объявляет — FAssetData AssetData = AR.GetAssetByObjectPath( FSoftObjectPath{FTopLevelAssetPath{PackageName, FName(*AssetName)}, FString()}, bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets);
318   Если (AssetData.PackageName.IsNone())
323     Обновляет AssetName операцией += с TEXT("_C")
324     Записывает в AssetData значение AR.GetAssetByObjectPath( FSoftObjectPath{FTopLevelAssetPath{PackageName, FName(*AssetName)}, FString()}, bIncludeOnlyOnDiskAssets, bSkipARFilteredAssets)
333   Если (!AssetData.PackageName.IsNone())
335     Вызывает OutDerivedClassAssetData.Emplace(MoveTemp(AssetData))
```

<a id="sym-1175902"></a>

## UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 340 · function

```
bool UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet(const FAssetData & AssetData,const TSet<FTopLevelAssetPath> & ClassNameSet)
```

AST · строки 340–366

```
342 Объявляет — const FString ParentClassFromData = AssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
343 Если (!ParentClassFromData.IsEmpty())
345   Объявляет — const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath(ParentClassFromData));
346   Объявляет — const FName ClassName = ClassObjectPath.GetAssetName();
348   Объявляет — TArray<FTopLevelAssetPath> ValidNames;
349   Вызывает ValidNames.Add(ClassObjectPath)
351   Объявляет — FTopLevelAssetPath RedirectedName = FTopLevelAssetPath(FLinkerLoad::FindNewPathNameForClass(ClassObjectPath.ToString(), false));
352   Если (!RedirectedName.IsNull())
354     Вызывает ValidNames.Add(RedirectedName)
356   Перебор — for (const FTopLevelAssetPath& ValidName : ValidNames)
358     Если (ClassNameSet.Contains(ValidName))
361       Возвращает true
365 Возвращает false
```

<a id="sym-1175903"></a>

## UAssetRegistryHelpers::FTemporaryCachingModeScope::FTemporaryCachingModeScope

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 368 · function

```
UAssetRegistryHelpers::FTemporaryCachingModeScope::FTemporaryCachingModeScope(bool InTempCachingMode)
```

Границы Ctags · строки 368–372

```
370 Записывает в PreviousCachingMode значение UAssetRegistryHelpers::GetAssetRegistry()->GetTemporaryCachingMode()
371 Вызывает UAssetRegistryHelpers::GetAssetRegistry()->SetTemporaryCachingMode(InTempCachingMode)
```

<a id="sym-1175904"></a>

## UAssetRegistryHelpers::FTemporaryCachingModeScope::~FTemporaryCachingModeScope

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 374 · function

```
UAssetRegistryHelpers::FTemporaryCachingModeScope::~FTemporaryCachingModeScope()
```

Границы Ctags · строки 374–377

```
376 Вызывает UAssetRegistryHelpers::GetAssetRegistry()->SetTemporaryCachingMode(PreviousCachingMode)
```

<a id="sym-1175905"></a>

## UAssetRegistryHelpers::FixupRedirectedAssetPath

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 379 · function

```
void UAssetRegistryHelpers::FixupRedirectedAssetPath(FSoftObjectPath & InOutSoftObjectPath)
```

AST · строки 379–401

```
381 Если (InOutSoftObjectPath.IsNull())
383   Завершает вызов без значения
386 Объявляет — FSoftObjectPath FoundRedirection;
387 Вызывает InOutSoftObjectPath.FixupCoreRedirects()
389 Ветка препроцессора — #if WITH_EDITOR
390   Записывает в FoundRedirection значение GRedirectCollector.GetAssetPathRedirection(InOutSoftObjectPath)
391   Если (FoundRedirection.IsValid())
393     Записывает в InOutSoftObjectPath значение FoundRedirection
394     Завершает вызов без значения
398 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
399 Записывает в FoundRedirection значение AssetRegistry.GetRedirectedObjectPath(InOutSoftObjectPath.GetWithoutSubPath())
400 Записывает в InOutSoftObjectPath значение FSoftObjectPath(FoundRedirection.GetAssetPath(), InOutSoftObjectPath.GetSubPathUtf8String())
```

<a id="sym-1175906"></a>

## UAssetRegistryHelpers::FixupRedirectedAssetPath

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 403 · function

```
void UAssetRegistryHelpers::FixupRedirectedAssetPath(FName & InOutAssetPath)
```

AST · строки 403–413

```
405 Если (InOutAssetPath.IsNone())
407   Завершает вызов без значения
410 Объявляет — FSoftObjectPath SoftObjectPath(InOutAssetPath.ToString());
411 Вызывает FixupRedirectedAssetPath(SoftObjectPath)
412 Записывает в InOutAssetPath значение FName(*SoftObjectPath.ToString())
```

<a id="sym-1175907"></a>

## UAssetRegistryHelpers::GetAssetsWithOuterForPaths

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 416 · function

```
TArray<FAssetData> UAssetRegistryHelpers::GetAssetsWithOuterForPaths(TConstArrayView<FName> InPackagePaths,FName InOuterPath,bool bInRecursivePaths,bool bInIncludeOnlyOnDiskAssets,bool bInExactOuter)
```

AST · строки 416–435

```
418 Объявляет — EAssetsWithOuterForPathsFlags Flags = EAssetsWithOuterForPathsFlags::ScanPaths;
419 Если (bInRecursivePaths)
421   Обновляет Flags операцией |= с EAssetsWithOuterForPathsFlags::RecursivePaths
424 Если (bInIncludeOnlyOnDiskAssets)
426   Обновляет Flags операцией |= с EAssetsWithOuterForPathsFlags::IncludeOnlyOnDiskAsset
429 Если (bInExactOuter)
431   Обновляет Flags операцией |= с EAssetsWithOuterForPathsFlags::ExactOuter
434 Возвращает GetAssetsWithOuterForPaths(InPackagePaths, InOuterPath, Flags)
```

<a id="sym-1175908"></a>

## UAssetRegistryHelpers::GetAssetsWithOuterForPaths

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 438 · function

```
TArray<FAssetData> UAssetRegistryHelpers::GetAssetsWithOuterForPaths(TConstArrayView<FName> InPackagePaths,FName InOuterPath,EAssetsWithOuterForPathsFlags InFlags)
```

AST · строки 438–482

```
440 Объявляет — FARFilter Filter;
441 Записывает в Filter.PackagePaths значение InPackagePaths
442 Записывает в Filter.bRecursivePaths значение EnumHasAnyFlags(InFlags, EAssetsWithOuterForPathsFlags::RecursivePaths)
443 Записывает в Filter.bIncludeOnlyOnDiskAssets значение EnumHasAnyFlags(InFlags, EAssetsWithOuterForPathsFlags::IncludeOnlyOnDiskAsset)
445 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
447 Если (EnumHasAnyFlags(InFlags, EAssetsWithOuterForPathsFlags::ScanPaths))
449   Объявляет — TArray<FString> PathsToScan;
450   Вызывает PathsToScan.Reserve(Filter.PackagePaths.Num())
451   Вызывает Algo::Transform(Filter.PackagePaths, PathsToScan, [](FName InPackagePath) { return InPackagePath.ToString(); })
453   Вызывает AssetRegistry.ScanSynchronous(PathsToScan, TArray<FString>())
456 Объявляет — TArray<FAssetData> Assets;
457 Вызывает AssetRegistry.GetAssets(Filter, Assets)
459 Объявляет — FNameBuilder PartialOuterRoot;
460 Если (!EnumHasAnyFlags(InFlags, EAssetsWithOuterForPathsFlags::ExactOuter))
462   Вызывает InOuterPath.AppendString(PartialOuterRoot)
464 Вызывает Assets.SetNum( Algo::RemoveIf(Assets, [InOuterPath, &PartialOuterRoot](const FAssetData& InAssetData) { if (InAssetData.GetOptionalOuterPathName() == InOuterPath) { return false; } if (PartialOuterRoot.Len() > 0 && FNameBuilder(InAssetData.GetOptionalOuterPathName()).ToView().StartsWith(PartialOuterRoot.ToView(), ESearchCase::IgnoreCase)) { return false; } return true; }))
479 Вызывает Assets.Sort()
481 Возвращает Assets
```

<a id="sym-1175909"></a>

## UAssetRegistryHelpers::GetAssetsWithOuterForPaths::__anon786c4b470602

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 451 · function

```
UAssetRegistryHelpers::GetAssetsWithOuterForPaths::__anon786c4b470602(FName InPackagePath)
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — []
451 Возвращает InPackagePath.ToString()
```

<a id="sym-1175910"></a>

## UAssetRegistryHelpers::GetAssetsWithOuterForPaths::__anon786c4b470702

Source/Runtime/AssetRegistry/Private/AssetRegistryHelpers.cpp, строка 466 · function

```
UAssetRegistryHelpers::GetAssetsWithOuterForPaths::__anon786c4b470702(const FAssetData& InAssetData)
```

Лямбда AST · строки 466–478

```
465 Захват лямбды — [InOuterPath, &PartialOuterRoot]
467 Если (InAssetData.GetOptionalOuterPathName() == InOuterPath)
469   Возвращает false
472 Если (PartialOuterRoot.Len() > 0 && FNameBuilder(InAssetData.GetOptionalOuterPathName()).ToView().StartsWith(PartialOuterRoot.ToView(), ESearchCase::IgnoreCase))
474   Возвращает false
477 Возвращает true
```

<a id="sym-1175911"></a>

## UE::AssetRegistry::Impl::FClassInheritanceBuffer::IsUpToDate

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 66 · prototype

```
bool UE::AssetRegistry::Impl::FClassInheritanceBuffer::IsUpToDate(uint64 CurrentAllClassesVersionNumber) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175547)

Комментарий исходника

```
Report whether the dirty flag and other checks indicate this buffer does not need to be updated.
```

<a id="sym-1175912"></a>

## UE::AssetRegistry::Impl::FClassInheritanceBuffer::Clear

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 68 · prototype

```
void UE::AssetRegistry::Impl::FClassInheritanceBuffer::Clear()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175546)

Комментарий исходника

```
Delete data and free allocations.
```

<a id="sym-1175913"></a>

## UE::AssetRegistry::Impl::FClassInheritanceBuffer::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 70 · prototype

```
SIZE_T UE::AssetRegistry::Impl::FClassInheritanceBuffer::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175548)

Комментарий исходника

```
Report size of dynamic allocations.
```

<a id="sym-1175914"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::FInterruptionContext

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 100 · prototype

```
UE::AssetRegistry::Impl::FInterruptionContext::FInterruptionContext()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1175915"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::FInterruptionContext

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 101 · function

```
UE::AssetRegistry::Impl::FInterruptionContext::FInterruptionContext(double InTickStartTime,double InMaxRunningTime)
```

AST · строки 101–105

```
102 Инициализирует — : TickStartTime(InTickStartTime) , MaxRunningTime(InMaxRunningTime)
104 Пустое тело функции.
```

<a id="sym-1175916"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::FInterruptionContext

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 107 · function

```
UE::AssetRegistry::Impl::FInterruptionContext::FInterruptionContext(double InTickStartTime,double InMaxRunningTime,ShouldExitEarlyCallbackType & Callback)
```

AST · строки 107–110

```
108 Инициализирует — : TickStartTime(InTickStartTime) , MaxRunningTime(InMaxRunningTime) , EarlyExitCallback(Callback)
110 Пустое тело функции.
```

<a id="sym-1175917"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::SetEarlyExitCallback

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 112 · function

```
void UE::AssetRegistry::Impl::FInterruptionContext::SetEarlyExitCallback(const ShouldExitEarlyCallbackType & InCallback)
```

Выполняет присваивание EarlyExitCallback из InCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в EarlyExitCallback значение InCallback
```

<a id="sym-1175918"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::SetUnlimitedTickTime

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 116 · function

```
void UE::AssetRegistry::Impl::FInterruptionContext::SetUnlimitedTickTime()
```

AST · строки 116–120

```
118 Записывает в TickStartTime значение -1.
119 Записывает в MaxRunningTime значение -1.
```

<a id="sym-1175919"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::SetLimitedTickTime

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 121 · function

```
void UE::AssetRegistry::Impl::FInterruptionContext::SetLimitedTickTime(double InTickStartTime,double InMaxRunningTime)
```

AST · строки 121–125

```
123 Записывает в TickStartTime значение InTickStartTime
124 Записывает в MaxRunningTime значение InMaxRunningTime
```

<a id="sym-1175920"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::GetTickStartTime

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 126 · function

```
double UE::AssetRegistry::Impl::FInterruptionContext::GetTickStartTime() const
```

AST · строки 126–126

```
126 Возвращает TickStartTime
```

<a id="sym-1175921"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::IsTimeSlicingEnabled

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 127 · function

```
bool UE::AssetRegistry::Impl::FInterruptionContext::IsTimeSlicingEnabled() const
```

Результат определяет оператор > для левого операнда TickStartTime и правого операнда 0.

AST · строки 127–127

```
127 Возвращает TickStartTime > 0
```

<a id="sym-1175922"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::WasInterrupted

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 128 · function

```
bool UE::AssetRegistry::Impl::FInterruptionContext::WasInterrupted() const
```

AST · строки 128–128

```
128 Возвращает OutInterrupted
```

<a id="sym-1175923"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::ShouldExitEarly

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 129 · prototype

```
bool UE::AssetRegistry::Impl::FInterruptionContext::ShouldExitEarly()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175621)

<a id="sym-1175924"></a>

## UE::AssetRegistry::Impl::FInterruptionContext::RequestEarlyExit

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 130 · function

```
void UE::AssetRegistry::Impl::FInterruptionContext::RequestEarlyExit()
```

Выполняет присваивание OutInterrupted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в OutInterrupted значение true
```

<a id="sym-1175925"></a>

## UE::AssetRegistry::Impl::FFilterTagRules::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 159 · function

```
SIZE_T UE::AssetRegistry::Impl::FFilterTagRules::GetAllocatedSize() const
```

Возвращает результат Rules.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает Rules.GetAllocatedSize()
```

<a id="sym-1175926"></a>

## IsTickActive

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 186 · function

```
bool IsTickActive(UE::AssetRegistry::Impl::EGatherStatus Status)
```

AST · строки 186–191

```
188 Возвращает (Status == UE::AssetRegistry::Impl::EGatherStatus::TickGameThreadActiveGatherIdle) || (Status == UE::AssetRegistry::Impl::EGatherStatus::TickActiveGatherActive) || (Status == UE::AssetRegistry::Impl::EGatherStatus::TickActiveGatherIdle)
```

<a id="sym-1175927"></a>

## UE::AssetRegistry::FAssetRegistryImpl::FAssetRegistryImpl

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 208 · prototype

```
UE::AssetRegistry::FAssetRegistryImpl::FAssetRegistryImpl()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175196)

Комментарий исходника

```
Constructor initializes as little as possible; meaningful operations are first done during Initialize.
```

<a id="sym-1175928"></a>

## UE::AssetRegistry::FAssetRegistryImpl::Initialize

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 210 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::Initialize(UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock,Impl::FInitializeContext & Context)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175200)

Комментарий исходника

```
Construct the AssetRegistryImpl, including initial scans if applicable.
```

<a id="sym-1175929"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnAssetCollision_Private

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 213 · prototype

```
IAssetRegistry::FAssetCollisionEvent & UE::AssetRegistry::FAssetRegistryImpl::OnAssetCollision_Private()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175201)

Комментарий исходника

```
Event for when duplicated assets are found and needs to be resolved
```

<a id="sym-1175930"></a>

## UE::AssetRegistry::FAssetRegistryImpl::HasAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 218 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::HasAssets(const FName PackagePath,const bool bRecursive) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175253)

<a id="sym-1175931"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 224 · prototype

```
FSoftObjectPath UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath(FInterfaceReadScopeLock & ScopeLock,const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175319)

Комментарий исходника

```
Returns the redirected object path for the provided soft object path. 
This function will not attempt to scan the redirected path to ensure it has been registered with the Asset Registry. 
If it's unclear if the object path is known to the Asset Registry already, call GetAndScanRedirectedObjectPath instead.
```

<a id="sym-1175932"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetAndScanRedirectedObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 229 · prototype

```
FSoftObjectPath UE::AssetRegistry::FAssetRegistryImpl::GetAndScanRedirectedObjectPath(FInterfaceWriteScopeLock & ScopeLock,const FSoftObjectPath & ObjectPath,UE::AssetRegistry::Impl::FEventContext * EventContext,UE::AssetRegistry::Impl::FClassInheritanceContext * InheritanceContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175320)

Комментарий исходника

```
Returns the redirected object path for the provided soft object path.
This function will scan the redirected path to ensure it has been registered with the Asset Registry.
```

<a id="sym-1175933"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetAncestorClassNames

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 231 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::GetAncestorClassNames(Impl::FClassInheritanceContext & InheritanceContext,FTopLevelAssetPath ClassName,TArray<FTopLevelAssetPath> & OutAncestorClassNames) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175324)

<a id="sym-1175934"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CompileFilter

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 233 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::CompileFilter(Impl::FClassInheritanceContext & InheritanceContext,const FARFilter & InFilter,FARCompiledFilter & OutCompiledFilter) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175350)

<a id="sym-1175935"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetTemporaryCachingMode

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 235 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::SetTemporaryCachingMode(bool bEnable)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175528)

<a id="sym-1175936"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetTemporaryCachingModeInvalidated

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 236 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::SetTemporaryCachingModeInvalidated()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175530)

<a id="sym-1175937"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 237 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::AddPath(Impl::FEventContext & EventContext,FStringView PathToAdd)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175363)

<a id="sym-1175938"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 238 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::SearchAllAssets(Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,bool bSynchronousSearch)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175246)

<a id="sym-1175939"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetVerseFilesByPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 240 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::GetVerseFilesByPath(FName PackagePath,TArray<FName> * OutFilePaths,bool bRecursive) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175361)

<a id="sym-1175940"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 241 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ScanPathsSynchronous(FInterfaceWriteScopeLock * ScopeLock,Impl::FScanPathContext & Context)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175463)

<a id="sym-1175941"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 242 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::PrioritizeSearchPath(const FString & PathToPrioritize)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175372)

<a id="sym-1175942"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ScanModifiedAssetFiles

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 243 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ScanModifiedAssetFiles(FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,const TArray<FString> & InFilePaths,UE::AssetRegistry::EScanFlags ScanFlags)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175515)

<a id="sym-1175943"></a>

## UE::AssetRegistry::FAssetRegistryImpl::Serialize

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 245 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::Serialize(FArchive & Ar,Impl::FEventContext & EventContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175433)

<a id="sym-1175944"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AppendState

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 246 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AppendState(Impl::FEventContext & EventContext,const FAssetRegistryState & InState,FAssetRegistryState::EInitializationMode Mode=FAssetRegistryState::EInitializationMode::Append,bool bEmitAssetEvents=false)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175447)

<a id="sym-1175945"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConsumeState

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 249 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ConsumeState(Impl::FEventContext & EventContext,FAssetRegistryState && InState,bool bEmitAssetEvents=false)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175448)

Комментарий исходника

```
Similar to AppendState, but it moves rather than copies. @see FAssetRegistryState::ConsumeExisting.
```

<a id="sym-1175946"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 250 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::GetAllocatedSize(bool bLogDetailed,SIZE_T & StateSize,SIZE_T & StaticSize,SIZE_T & SearchSize) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175452)

<a id="sym-1175947"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsLoadingAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 251 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsLoadingAssets() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175386)

<a id="sym-1175948"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsGathering

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 252 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsGathering() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175387)

<a id="sym-1175949"></a>

## UE::AssetRegistry::FAssetRegistryImpl::HasSerializedDiscoveryCache

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 253 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::HasSerializedDiscoveryCache() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175388)

<a id="sym-1175950"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 254 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::SetManageReferences(FSetManageReferencesContext & Context)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175566)

<a id="sym-1175951"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetPrimaryAssetIdForObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 255 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::SetPrimaryAssetIdForObjectPath(Impl::FEventContext & EventContext,const FSoftObjectPath & ObjectPath,FPrimaryAssetId PrimaryAssetId)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175572)

<a id="sym-1175952"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ResolveRedirect

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 256 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::ResolveRedirect(const FString & InPackageName,FString & OutPackageName) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175208)

<a id="sym-1175953"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryChanged

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 258 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryChanged(FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,TArray<FFileChangeData> & FileChangesProcessed)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175502)

<a id="sym-1175954"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 260 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::OnDirectoryRescanRequired(FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,FString & DirPath,int64 BeforeTimeStamp)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175503)

<a id="sym-1175955"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnMultipleMountPointsMounted

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 263 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::OnMultipleMountPointsMounted(UAssetRegistryImpl & UARI,Impl::FEventContext & EventContext,Impl::FActiveMountEvents & ActiveMountEvents,Impl::FClassInheritanceContext & InheritanceContext,UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> MountedMountPoints)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175519)

<a id="sym-1175956"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnMultipleMountPointsDismounted

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 268 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::OnMultipleMountPointsDismounted(UAssetRegistryImpl & UARI,Impl::FEventContext & EventContext,Impl::FActiveMountEvents & ActiveMountEvents,UE::AssetRegistry::FInterfaceWriteScopeLock & ProofOfWriteLock,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> DismountedMountPoints)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175522)

<a id="sym-1175957"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnPluginLoadingComplete

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 279 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::OnPluginLoadingComplete(bool bPhaseSuccessful)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175212)

Комментарий исходника

```
Update cached values about classes, and enable some global multithreaded access,
when all startup plugins finish loading.
```

<a id="sym-1175958"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RefreshNativeClasses

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 281 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::RefreshNativeClasses()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175231)

Комментарий исходника

```
Update cached values about native classes after they have possibly changed.
```

<a id="sym-1175959"></a>

## UE::AssetRegistry::FAssetRegistryImpl::EnumerateDiskAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 284 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::EnumerateDiskAssets(const FARCompiledFilter & InFilter,TSet<FName> & PackagesToSkip,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175284)

Комментарий исходника

```
Enumerate assets in the State, filtering by filter and package not in PackagesToSkip
```

<a id="sym-1175960"></a>

## UE::AssetRegistry::FAssetRegistryImpl::EnumerateAllDiskAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 287 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::EnumerateAllDiskAssets(TSet<FName> & PackageNamesToSkip,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175299)

Комментарий исходника

```
Enumerate all assets in the State. PackageNamesToSkip are filtered. EEnumerateAssetsFlags provide additional filtering.
```

<a id="sym-1175961"></a>

## UE::AssetRegistry::FAssetRegistryImpl::WaitForGathererIdleIfSynchronous

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 290 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::WaitForGathererIdleIfSynchronous()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175396)

Комментарий исходника

```
Waits for the gatherer to be idle if it is operating synchronously.
```

<a id="sym-1175962"></a>

## UE::AssetRegistry::FAssetRegistryImpl::WaitForGathererIdle

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 292 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::WaitForGathererIdle(float TimeoutSeconds)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175397)

Комментарий исходника

```
Waits for the gatherer to be idle.
```

<a id="sym-1175963"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TickGatherer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 294 · prototype

```
Impl::EGatherStatus UE::AssetRegistry::FAssetRegistryImpl::TickGatherer(Impl::FTickContext & TickContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175400)

Комментарий исходника

```
Consume any results from the gatherer and return its status
```

<a id="sym-1175964"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ProcessGameThreadRequestedClasses

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 299 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ProcessGameThreadRequestedClasses()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175401)

Комментарий исходника

```
During gamethread tick, if we find that the background thread is active in TickGatherer, process any classes
that the background requested from the gamethread tick.
```

<a id="sym-1175965"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConditionalRetryGatherAssetsForGameThread

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 304 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ConditionalRetryGatherAssetsForGameThread(Impl::FTickContext & TickContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175402)

Комментарий исходника

```
If TickContext is on a background thread and the game thread has executed ProcessGameThreadRequestedClasses,
retry all assets in AssetsForGameThread by moving them to the any-thread Assets queue.
```

<a id="sym-1175966"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConditionalClearGameThreadRequestedClasses

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 306 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ConditionalClearGameThreadRequestedClasses(Impl::FTickContext & TickContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175403)

Комментарий исходника

```
Clear GameThreadRequestedClasses if AssetsForGameThread is empty.
```

<a id="sym-1175967"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RequestGameThreadProcessClass

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 308 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::RequestGameThreadProcessClass(const FTopLevelAssetPath & RequestedGameThreadClass)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175404)

Комментарий исходника

```
Add a class to GameThreadRequestedClasses and set the sentry flag to request processing.
```

<a id="sym-1175968"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsGameThreadTakeOverGatherEachTick

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 314 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsGameThreadTakeOverGatherEachTick() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176098)

Комментарий исходника

```
At some times during editor startup, depending on config settings, we might want to block
on the gather, and not tick the rest of the editor. When we want that to happen, we set
this flag. This function can be read outside of the lock (we need to do that during Tick).
```

<a id="sym-1175969"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetGameThreadTakeOverGatherEachTick

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 315 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::SetGameThreadTakeOverGatherEachTick(bool bValue)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176099)

<a id="sym-1175970"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LogSearchDiagnostics

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 320 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::LogSearchDiagnostics(double StartTime,bool bInitialScan)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175422)

Комментарий исходника

```
Send a log message with the search statistics. 
 StartTime is used to report wall clock search time in the case of background scan
```

<a id="sym-1175971"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TickGatherPackage

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 322 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::TickGatherPackage(UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock,Impl::FEventContext & EventContext,const FString & PackageName,const FString & LocalPath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175424)

Комментарий исходника

```
Look for and load a single AssetData result from the gatherer.
```

<a id="sym-1175972"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ClearGathererCache

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 323 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ClearGathererCache()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175250)

<a id="sym-1175973"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AssetsSaved

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 325 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AssetsSaved(UE::AssetRegistry::Impl::FEventContext & EventContext,TArray<FAssetData> && Assets)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175378)

<a id="sym-1175974"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetProcessLoadedAssetsBatch

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 326 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::GetProcessLoadedAssetsBatch(TQueue<TWeakObjectPtr<const UObject>,EQueueMode::Mpsc> & LoadedAssetsToProcess,TArray<const UObject * > & OutLoadedAssets,uint32 BatchSize,bool bUpdateDiskCacheAfterLoad)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175510)

<a id="sym-1175975"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PushProcessLoadedAssetsBatch

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 328 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::PushProcessLoadedAssetsBatch(Impl::FEventContext & EventContext,TQueue<TWeakObjectPtr<const UObject>,EQueueMode::Mpsc> & LoadedAssetsToProcess,TArrayView<FAssetData> LoadedAssetDatas,TArrayView<const UObject * > UnprocessedFromBatch)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175511)

<a id="sym-1175976"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsLoadedAndTrackedAsset

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 331 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsLoadedAndTrackedAsset(const FSoftObjectPath & InObjectPath) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175512)

<a id="sym-1175977"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 333 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies(TArray<FName> * AssetPackageNamessToCalculate,Impl::FClassInheritanceContext & InheritanceContext,TSet<FName> * InPackagesNeedingDependencyCalculation,Impl::FInterruptionContext & InOutInterruptionContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175426)

Комментарий исходника

```
Call LoadCalculatedDependencies on each Package updated after the last LoadCalculatedDependencies.
```

<a id="sym-1175978"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PruneAndCoalescePackagesRequiringDependencyCalculation

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 341 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::PruneAndCoalescePackagesRequiringDependencyCalculation(TSet<FName> & BackgroundPackages,TSet<FName> & GameThreadPackages,Impl::FInterruptionContext & InOutInterruptionContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175583)

Комментарий исходника

```
For each package in BackgroundPackages, if there is a registered gatherer for its asset class, this function will 
 move the package to GameThreadPackages otherwise it will be removed from the set. Any entries in GameThreadPackages that
 do not have a corresponding registered gatherer will likewise be removed. The end condition for this function is that 
 BackgroundPackages is empty and GameThreadPackages contains only those packages which require LoadCalculatedDependencies to
 be called on them
```

<a id="sym-1175979"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 348 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::LoadCalculatedDependencies(FName PackageName,Impl::FClassInheritanceContext & InheritanceContext,bool & bOutHadActivity)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175428)

Комментарий исходника

```
Look for a CalculatedDependencies function registered for the asset(s) in the given package
 and call that function to add calculated dependencies. Calculated dependencies are added only after
 all normal dependencies gathered from the AssetRegistry data stored in the package have been loaded.
```

<a id="sym-1175980"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddDirectoryReferencer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 351 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AddDirectoryReferencer(FName PackageName,const FString & DirectoryLocalPathOrLongPackageName)
```

Комментарий исходника

```
Add a watch on a directory that to modify data for a package whenever packages in the directory are modified.
```

<a id="sym-1175981"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetDirectoriesWatchedByPackage

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 353 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::SetDirectoriesWatchedByPackage(FName PackageName,TConstArrayView<FString> Directories)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175431)

Комментарий исходника

```
Set the directories watched by PackageName. Removes previous list, call with empty array to clear.
```

<a id="sym-1175982"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnAssetDependencyGathererRegistered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 356 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::OnAssetDependencyGathererRegistered()
```

Выполняет присваивание bRegisteredDependencyGathererClassesDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–356

```
356 Записывает в bRegisteredDependencyGathererClassesDirty значение true
```

<a id="sym-1175983"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ApplyObjectRedirectsToGatheredAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 358 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ApplyObjectRedirectsToGatheredAssetDatas()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175416)

<a id="sym-1175984"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddEmptyPackage

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 362 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AddEmptyPackage(FName PackageName)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175484)

Комментарий исходника

```
Adds an asset to the empty package list which contains packages that have no assets left in them
```

<a id="sym-1175985"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveEmptyPackage

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 364 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::RemoveEmptyPackage(FName PackageName)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175485)

Комментарий исходника

```
Removes an asset from the empty package list because it is no longer empty
```

<a id="sym-1175986"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddAssetPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 366 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::AddAssetPath(Impl::FEventContext & EventContext,FName PathToAdd)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175486)

Комментарий исходника

```
Adds a path to the cached paths tree. Returns true if the path was added and did not already exist
```

<a id="sym-1175987"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 368 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetPath(Impl::FEventContext & EventContext,FName PathToRemove,bool bEvenIfAssetsStillExist=false)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175488)

Комментарий исходника

```
Removes a path to the cached paths tree. Returns true if successful.
```

<a id="sym-1175988"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemovePackageData

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 370 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::RemovePackageData(Impl::FEventContext & EventContext,const FName PackageName)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175497)

Комментарий исходника

```
Removes the asset data associated with this package from the look-up maps
```

<a id="sym-1175989"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddVerseFile

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 372 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AddVerseFile(Impl::FEventContext & EventContext,FName VerseFilePathToAdd)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175499)

Комментарий исходника

```
Adds the Verse file to the look up maps
```

<a id="sym-1175990"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveVerseFile

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 374 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::RemoveVerseFile(Impl::FEventContext & EventContext,FName VerseFilePathToRemove)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175500)

Комментарий исходника

```
Removes the Verse file from the look-up maps
```

<a id="sym-1175991"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 377 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses(Impl::FClassInheritanceContext & InheritanceContext,const TArray<FTopLevelAssetPath> & InClassNames,const TSet<FTopLevelAssetPath> & ExcludedClassNames,TSet<FTopLevelAssetPath> & SubClassNames) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175553)

Комментарий исходника

```
Returns the names of all subclasses of the class whose name is ClassName
```

<a id="sym-1175992"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsInitialSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 380 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsInitialSearchCompleted() const
```

Возвращает результат bInitialSearchCompleted.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает bInitialSearchCompleted.load(std::memory_order_relaxed)
```

<a id="sym-1175993"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsTempCachingEnabled

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 381 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsTempCachingEnabled() const
```

AST · строки 381–381

```
381 Возвращает bIsTempCachingEnabled
```

<a id="sym-1175994"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsTempCachingAlwaysEnabled

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 382 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsTempCachingAlwaysEnabled() const
```

AST · строки 382–382

```
382 Возвращает bIsTempCachingAlwaysEnabled
```

<a id="sym-1175995"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsInitialSearchStarted

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 383 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsInitialSearchStarted() const
```

AST · строки 383–383

```
383 Возвращает bInitialSearchStarted
```

<a id="sym-1175996"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsAdditionalMountSearchInProgress

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 384 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsAdditionalMountSearchInProgress() const
```

Возвращает результат bAdditionalMountSearchInProgress.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает bAdditionalMountSearchInProgress.load(std::memory_order_relaxed)
```

<a id="sym-1175997"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsSearchAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 385 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsSearchAllAssets() const
```

AST · строки 385–385

```
385 Возвращает bSearchAllAssets
```

<a id="sym-1175998"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetTempCachedInheritanceBuffer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 386 · function

```
Impl::FClassInheritanceBuffer & UE::AssetRegistry::FAssetRegistryImpl::GetTempCachedInheritanceBuffer()
```

Границы Ctags · строки 386–386

```
386 Возвращает TempCachedInheritanceBuffer
```

<a id="sym-1175999"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetSavedGeneratorClassesVersionNumber

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 387 · function

```
uint64 UE::AssetRegistry::FAssetRegistryImpl::GetSavedGeneratorClassesVersionNumber() const
```

AST · строки 387–387

```
387 Возвращает SavedGeneratorClassesVersionNumber
```

<a id="sym-1176000"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetSavedAllClassesVersionNumber

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 388 · function

```
uint64 UE::AssetRegistry::FAssetRegistryImpl::GetSavedAllClassesVersionNumber() const
```

AST · строки 388–388

```
388 Возвращает SavedAllClassesVersionNumber
```

