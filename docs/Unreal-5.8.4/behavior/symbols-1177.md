# Записи 1176001–1177000

[По модулям](README.md) · [Предыдущий том](symbols-1176.md) · [Следующий том](symbols-1178.md)

<a id="sym-1176001"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetCurrentGeneratorClassesVersionNumber

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 389 · prototype

```
uint64 UE::AssetRegistry::FAssetRegistryImpl::GetCurrentGeneratorClassesVersionNumber()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175226)

<a id="sym-1176002"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetCurrentAllClassesVersionNumber

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 390 · prototype

```
uint64 UE::AssetRegistry::FAssetRegistryImpl::GetCurrentAllClassesVersionNumber()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175227)

<a id="sym-1176003"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CopySerializationOptions

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 393 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::CopySerializationOptions(FAssetRegistrySerializationOptions & OutOptions,ESerializationTarget Target) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175215)

Комментарий исходника

```
Get a copy of the cached serialization options that were parsed from ini
```

<a id="sym-1176004"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetPerformanceMode

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 396 · function

```
Impl::EPerformanceMode UE::AssetRegistry::FAssetRegistryImpl::GetPerformanceMode() const
```

AST · строки 396–396

```
396 Возвращает PerformanceMode
```

<a id="sym-1176005"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetPerformanceMode

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 397 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::SetPerformanceMode(Impl::EPerformanceMode NewMode)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175240)

<a id="sym-1176006"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSortDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 398 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSortDependencies() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175241)

<a id="sym-1176007"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSortReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 399 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSortReferencers() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175242)

<a id="sym-1176008"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetState

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 401 · prototype

```
const FAssetRegistryState & UE::AssetRegistry::FAssetRegistryImpl::GetState() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175578)

<a id="sym-1176009"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetCachedPathTree

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 402 · prototype

```
const FPathTree & UE::AssetRegistry::FAssetRegistryImpl::GetCachedPathTree() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175579)

<a id="sym-1176010"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetCachedEmptyPackages

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 403 · prototype

```
const TSet<FName> & UE::AssetRegistry::FAssetRegistryImpl::GetCachedEmptyPackages() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175580)

<a id="sym-1176011"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipAsset

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 406 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipAsset(FTopLevelAssetPath AssetClass,uint32 PackageFlags) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175581)

Комментарий исходника

```
Same as UE::AssetRegistry::Filtering::ShouldSkipAsset, but can be read from any thread under readlock
```

<a id="sym-1176012"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipAsset

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 407 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipAsset(const UObject * InAsset) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175582)

<a id="sym-1176013"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CollectCodeGeneratorClasses

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 410 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::CollectCodeGeneratorClasses()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175228)

Комментарий исходника

```
Finds all class names of classes capable of generating new UClasses
```

<a id="sym-1176014"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConditionalLoadPremadeAssetRegistry

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 417 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ConditionalLoadPremadeAssetRegistry(UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock,UE::AssetRegistry::Impl::FEventContext & EventContext)
```

Комментарий исходника

```
Block until the Premade AssetRegistry finishes loading, if there is one still loading.
For performance reasons, this must be called within the WriteScopeLock, and the caller 
must handle the possibility that it leaves and reenters the lock.
```

<a id="sym-1176015"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UnloadMountPoints

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 421 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::UnloadMountPoints(Impl::FEventContext & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> MountPoints)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175523)

Комментарий исходника

```
Unload specified MountPoints, helper for OnMultipleMountPointsDismounted and others.
```

<a id="sym-1176016"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RequestPauseBackgroundProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 429 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::RequestPauseBackgroundProcessing()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175556)

Комментарий исходника

```
Request to pause or resume background processing of scan results.
 This can be used to allow a priority thread to perform along sequence of operations
 without having to contend with the background thread for data access
```

<a id="sym-1176017"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RequestResumeBackgroundProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 430 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::RequestResumeBackgroundProcessing()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175557)

<a id="sym-1176018"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsBackgroundProcessingPaused

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 431 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsBackgroundProcessingPaused() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175558)

<a id="sym-1176019"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetBackgroundTickInterruptionsCount

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 432 · prototype

```
uint32 & UE::AssetRegistry::FAssetRegistryImpl::GetBackgroundTickInterruptionsCount()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176097)

<a id="sym-1176020"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 442 · prototype

```
FSoftObjectPath UE::AssetRegistry::FAssetRegistryImpl::GetRedirectedObjectPath(TScopeLock & ScopeLock,const FSoftObjectPath & ObjectPath,UE::AssetRegistry::Impl::FEventContext * EventContext,UE::AssetRegistry::Impl::FClassInheritanceContext * InheritanceContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175321)

Комментарий исходника

```
Helper method for public implementations which vary based on lock type
```

<a id="sym-1176021"></a>

## UE::AssetRegistry::FAssetRegistryImpl::EnumerateAssetsByPathNoTags

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 448 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::EnumerateAssetsByPathNoTags(FName PackagePath,TFunctionRef<bool (const FAssetData &)> Callback,bool bRecursive,bool bIncludeOnlyOnDiskAssets) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175258)

Комментарий исходника

```
Enumerate all AssetData in memory and in the State that match the given path.
The returned AssetData for objects present in memory have no AssetRegistryTags calculated
```

<a id="sym-1176022"></a>

## UE::AssetRegistry::FAssetRegistryImpl::InitRedirectors

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 451 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::InitRedirectors(Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext,bool & bOutRedirectorsNeedSubscribe)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175209)

Комментарий исходника

```
Create redirectors read by this->GetRedirectedObjectPath, based on plugin settings
```

<a id="sym-1176023"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ReadScriptPackages

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 454 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ReadScriptPackages()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175213)

Комментарий исходника

```
If collecting dependencies, create an FAssetPackageData for every script package, to make sure dependencies can find a data for them.
```

<a id="sym-1176024"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TryConstructGathererIfNeeded

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 458 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::TryConstructGathererIfNeeded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175238)

Комментарий исходника

```
Try to construct the gatherer if it does not already exist. If that is not possible (e.g., because we are shutting down)
return false. If it was successfully created or already existed, return true.
```

<a id="sym-1176025"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SearchAllAssetsInitialAsync

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 460 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::SearchAllAssetsInitialAsync(Impl::FEventContext & EventContext,Impl::FClassInheritanceContext & InheritanceContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175239)

Комментарий исходника

```
Called to set up timing variables and launch the on-constructor SearchAllAssets async call
```

<a id="sym-1176026"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AssetSearchDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 466 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AssetSearchDataGathered(Impl::FEventContext & EventContext,TMultiMap<FName,TUniquePtr<FAssetData>> & AssetResults,TMultiMap<FName,TUniquePtr<FAssetData>> & OutDeferredResults,Impl::FInterruptionContext & InOutInterruptionContext,TOptional<TSet<FString>> & MountPointsForVerifyAfterGather,EDeferFlag DeferFlag)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175474)

Комментарий исходника

```
Called every tick to when data is retrieved by the background asset search.
If TickStartTime is < 0, the entire list of gathered assets will be cached. Also used in sychronous searches
The DeferredResults array receives assets that were not ready for processing due to required UClass's not being loaded.
```

<a id="sym-1176027"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipGatheredAsset

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 473 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::ShouldSkipGatheredAsset(FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175473)

Комментарий исходника

```
Validate assets gathered from disk before adding them to the AssetRegistry.
```

<a id="sym-1176028"></a>

## UE::AssetRegistry::FAssetRegistryImpl::PathDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 479 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::PathDataGathered(Impl::FEventContext & EventContext,TRingBuffer<FString> & PathResults,Impl::FInterruptionContext & InOutInterruptionContext,TOptional<TSet<FString>> & MountPointsForVerifyAfterGather)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175476)

Комментарий исходника

```
Called every tick when data is retrieved by the background path search.
If TickStartTime is < 0, the entire list of gathered assets will be cached. Also used in sychronous searches
```

<a id="sym-1176029"></a>

## UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 484 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::DependencyDataGathered(TMultiMap<FName,FPackageDependencyData> & DependsResults,TMultiMap<FName,FPackageDependencyData> & OutDeferredDependencyResults,TSet<FName> * OutPackagesNeedingDependencyCalculation,Impl::FInterruptionContext & InOutInterruptionContext,TOptional<TSet<FString>> & MountPointsForVerifyAfterGather)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175477)

Комментарий исходника

```
Called every tick when data is retrieved by the background dependency search
```

<a id="sym-1176030"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CookedPackageNamesWithoutAssetDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 490 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::CookedPackageNamesWithoutAssetDataGathered(Impl::FEventContext & EventContext,TRingBuffer<FString> & CookedPackageNamesWithoutAssetDataResults,Impl::FInterruptionContext & InOutInterruptionContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175481)

Комментарий исходника

```
Called every tick when data is retrieved by the background search for cooked packages that do not contain asset data
```

<a id="sym-1176031"></a>

## UE::AssetRegistry::FAssetRegistryImpl::VerseFilesGathered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 494 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::VerseFilesGathered(Impl::FEventContext & EventContext,TRingBuffer<FName> & VerseResults,Impl::FInterruptionContext & InOutInterruptionContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175483)

Комментарий исходника

```
Called every tick when data is retrieved by the background dependency search
```

<a id="sym-1176032"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 497 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AddAssetData(Impl::FEventContext & EventContext,FAssetData * AssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175491)

Комментарий исходника

```
Adds the asset data to the lookup maps
```

<a id="sym-1176033"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdateAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 500 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::UpdateAssetData(Impl::FEventContext & EventContext,FAssetData * AssetData,FAssetData && NewAssetData,bool bKeepDeletedTags)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175492)

Комментарий исходника

```
Updates an existing asset data with the new value and updates lookup maps
```

<a id="sym-1176034"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddNonOverlappingTags

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 503 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AddNonOverlappingTags(Impl::FEventContext & EventContext,FAssetData & ExistingAssetData,const FAssetData & NewAssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175494)

Комментарий исходника

```
Updates the tags on an existing asset data by adding the tags from NewAssetData that do not already exist.
```

<a id="sym-1176035"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 507 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetData(Impl::FEventContext & EventContext,FAssetData * AssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175495)

Комментарий исходника

```
Removes the asset data from the lookup maps. Returns true if it was removed, false if it already did not exist.
```

<a id="sym-1176036"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 510 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::RemoveAssetDatas(Impl::FEventContext & EventContext,TArrayView<FAssetData * > AssetDatas)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175496)

Комментарий исходника

```
Removes a set of asset data from the lookup maps. Returns true if any were removed, false if all already did not exist.
```

<a id="sym-1176037"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ResolveAssetIdCollision

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 514 · prototype

```
FAssetData * UE::AssetRegistry::FAssetRegistryImpl::ResolveAssetIdCollision(FAssetData & A,FAssetData & B)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175471)

Комментарий исходника

```
Called when two assets have the same ID but different packages. Logs it and returns which one to keep.
```

<a id="sym-1176038"></a>

## UE::AssetRegistry::FAssetRegistryImpl::TryPostLoadAssetRegistryTags

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 522 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::TryPostLoadAssetRegistryTags(FAssetData * AssetData,EDeferFlag DeferFlag,FTopLevelAssetPath & OutRequestedGameThreadClass)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175472)

Комментарий исходника

```
Calls PostLoadAssetRegistryTags on the CDO of the asset class this data represents.
@param AssetData Existing asset data
@param OutRequestedGameThreadClass If the postload fails because a class needs processing on the gamethread, this
       variable receives the classname. Otherwise it is empty.
@return Returns false if required UClass data is not yet available and we are not forced to complete.
```

<a id="sym-1176039"></a>

## UE::AssetRegistry::FAssetRegistryImpl::RebuildAssetDependencyGathererMapIfNeeded

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 526 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::RebuildAssetDependencyGathererMapIfNeeded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175202)

Комментарий исходника

```
If new gatherers were registered, this call will refresh the mapping
```

<a id="sym-1176040"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ResolveRedirectionsInCachedBPInheritanceMap

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 529 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ResolveRedirectionsInCachedBPInheritanceMap()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175204)

Комментарий исходника

```
When the scan is completed, resolve the redirections in CachedBPInheritanceMap.
```

<a id="sym-1176041"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses_Recursive

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 532 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::GetSubClasses_Recursive(Impl::FClassInheritanceContext & InheritanceContext,FTopLevelAssetPath InClassName,TSet<FTopLevelAssetPath> & SubClassNames,TSet<FTopLevelAssetPath> & ProcessedClassNames,const TSet<FTopLevelAssetPath> & ExcludedClassNames) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175554)

<a id="sym-1176042"></a>

## UE::AssetRegistry::FAssetRegistryImpl::CachePathsFromState

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 536 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::CachePathsFromState(Impl::FEventContext & EventContext,const FAssetRegistryState & InState,const FAssetRegistrySerializationOptions * Options=nullptr)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175449)

Комментарий исходника

```
Internal helper which processes a given state and adds its contents to the current registry
```

<a id="sym-1176043"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AddCachedBPClassParent

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 540 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::AddCachedBPClassParent(const FTopLevelAssetPath & ClassPath,const FTopLevelAssetPath & NotYetRedirectedParentPath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175532)

Комментарий исходника

```
Adds ClassPath-> ParentPath to CachedBPInheritanceMap. Applies CoreRedirects to NotYetRedirectedParentPath.
```

<a id="sym-1176044"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdateInheritanceBuffer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 543 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::UpdateInheritanceBuffer(Impl::FClassInheritanceBuffer & OutBuffer) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175533)

Комментарий исходника

```
Updates OutBuffer from loaded classes and registered-in-CachedBPInheritanceMap blueprint classes
```

<a id="sym-1176045"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 546 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::ConsumeOrDeferPreloadedPremade(UAssetRegistryImpl & UARI,Impl::FEventContext & EventContext,Impl::FActiveMountEvents & ActiveMountEvents,FInterfaceWriteScopeLock & ProofOfWriteLock)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175182)

Комментарий исходника

```
Conditionally loads the Premade AssetRegistry from disk, or queues it for asynchronous loading if not yet loaded.
```

<a id="sym-1176046"></a>

## UE::AssetRegistry::FAssetRegistryImpl::LoadPremadeAssetRegistry

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 549 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::LoadPremadeAssetRegistry(UAssetRegistryImpl & UARI,Impl::FEventContext & Context,Impl::FActiveMountEvents & ActiveMountEvents,FInterfaceWriteScopeLock & ProofOfWriteLock,Premade::ELoadResult LoadResult,Impl::FAssetProviderInitData && StateInitData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175197)

Комментарий исходника

```
Moves a premade asset registry state into this AR
```

<a id="sym-1176047"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdatePersistentMountPoints

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 553 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::UpdatePersistentMountPoints()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175525)

Комментарий исходника

```
Add MountPoints of all AssetDatas currently registered in this->State to the list of PersistentMountPoints.
```

<a id="sym-1176048"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnInitialSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 554 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::OnInitialSearchCompleted(Impl::FEventContext & EventContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175420)

<a id="sym-1176049"></a>

## UE::AssetRegistry::FAssetRegistryImpl::OnAdditionalMountSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 555 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::OnAdditionalMountSearchCompleted(Impl::FEventContext & EventContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175421)

<a id="sym-1176050"></a>

## UE::AssetRegistry::FAssetRegistryImpl::ClassRequiresGameThreadProcessing

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 561 · prototype

```
bool UE::AssetRegistry::FAssetRegistryImpl::ClassRequiresGameThreadProcessing(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175398)

<a id="sym-1176051"></a>

## UE::AssetRegistry::FAssetRegistryImpl::AccessGlobalGatherer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 568 · function

```
TUniquePtr<FAssetDataGatherer> & UE::AssetRegistry::FAssetRegistryImpl::AccessGlobalGatherer()
```

Границы Ctags · строки 568–568

```
568 Возвращает GlobalGatherer
```

<a id="sym-1176052"></a>

## UE::AssetRegistry::FAssetRegistryImpl::UpdateMaxSecondsPerFrame

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 570 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::UpdateMaxSecondsPerFrame()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175399)

<a id="sym-1176053"></a>

## UE::AssetRegistry::FAssetRegistryImpl::Shrink

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 573 · prototype

```
void UE::AssetRegistry::FAssetRegistryImpl::Shrink()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175419)

Комментарий исходника

```
Free slack memory accumulated by the asset registry.
```

<a id="sym-1176054"></a>

## UE::AssetRegistry::FAssetRegistryImpl::FAssetRegistryPackageRedirect::FAssetRegistryPackageRedirect

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 693 · function

```
UE::AssetRegistry::FAssetRegistryImpl::FAssetRegistryPackageRedirect::FAssetRegistryPackageRedirect(const FString & InSourcePackageName,const FString & InDestPackageName)
```

AST · строки 693–696

```
694 Инициализирует — : SourcePackageName(InSourcePackageName), DestPackageName(InDestPackageName)
695 Пустое тело функции.
```

<a id="sym-1176055"></a>

## UE::AssetRegistry::Impl::FEventContext::Clear

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 782 · prototype

```
void UE::AssetRegistry::Impl::FEventContext::Clear()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175586)

Комментарий исходника

```
Remove all stored events
```

<a id="sym-1176056"></a>

## UE::AssetRegistry::Impl::FEventContext::IsEmpty

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 784 · prototype

```
bool UE::AssetRegistry::Impl::FEventContext::IsEmpty() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175587)

Комментарий исходника

```
Report whether this context has any stored events
```

<a id="sym-1176057"></a>

## UE::AssetRegistry::Impl::FEventContext::Append

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 786 · prototype

```
void UE::AssetRegistry::Impl::FEventContext::Append(FEventContext && Other)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175588)

Комментарий исходника

```
Add all events from other onto this context's collection of events
```

<a id="sym-1176058"></a>

## UE::AssetRegistry::Impl::FClassInheritanceContext::BindToBuffer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 809 · prototype

```
void UE::AssetRegistry::Impl::FClassInheritanceContext::BindToBuffer(FClassInheritanceBuffer & InBuffer,FAssetRegistryImpl & InAssetRegistryImpl,bool bInInheritanceMapUpToDate,bool bInCodeGeneratorClassesUpToDate)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175549)

Комментарий исходника

```
Set the context to use the data from the given buffer
```

<a id="sym-1176059"></a>

## UE::AssetRegistry::Impl::FClassInheritanceContext::ConditionalUpdate

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 812 · prototype

```
void UE::AssetRegistry::Impl::FClassInheritanceContext::ConditionalUpdate()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175550)

Комментарий исходника

```
Update the backing buffer if it is out of date
```

<a id="sym-1176060"></a>

## UE::AssetRegistry::Impl::FClassInheritanceContext::SelectBuffer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 814 · prototype

```
void UE::AssetRegistry::Impl::FClassInheritanceContext::SelectBuffer(FAssetRegistryImpl & GuardedData,uint64 CurrentGeneratorClassesVersionNumber,uint64 CurrentAllClassesVersionNumber)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175551)

Комментарий исходника

```
Selects and binds a FClassInheritanceBuffer buffer to be used by this context.
```

<a id="sym-1176061"></a>

## UE::AssetRegistry::Impl::FClassInheritanceContext::OnLockReentered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 816 · prototype

```
void UE::AssetRegistry::Impl::FClassInheritanceContext::OnLockReentered(FAssetRegistryImpl & GuardedData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175552)

Комментарий исходника

```
Updates the context after the InterfaceLock has been unlocked and locked while the context is in use.
```

<a id="sym-1176062"></a>

## UE::AssetRegistry::Impl::FScanPathContext::FScanPathContext

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 822 · prototype

```
UE::AssetRegistry::Impl::FScanPathContext::FScanPathContext(FEventContext & InEventContext,FClassInheritanceContext & InInheritanceContext,const TArray<FString> & InDirs,const TArray<FString> & InFiles,UE::AssetRegistry::EScanFlags InScanFlags=UE::AssetRegistry::EScanFlags::None,TArray<FSoftObjectPath> * FoundAssets=nullptr)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175462)

<a id="sym-1176063"></a>

## UE::AssetRegistry::Impl::FTickContext::FTickContext

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 846 · prototype

```
UE::AssetRegistry::Impl::FTickContext::FTickContext(FAssetRegistryImpl & InGuardedData,Impl::FEventContext & InEventContext,Impl::FClassInheritanceContext & InInheritanceContext)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175405)

<a id="sym-1176064"></a>

## UE::AssetRegistry::Impl::FTickContext::LazyStartTimer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 850 · prototype

```
void UE::AssetRegistry::Impl::FTickContext::LazyStartTimer()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175406)

Комментарий исходника

```
Start the timer to measure time spent in the current call to TickGatherer, if not already started.
```

<a id="sym-1176065"></a>

## UE::AssetRegistry::Impl::FTickContext::RecordTimer

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 855 · prototype

```
void UE::AssetRegistry::Impl::FTickContext::RecordTimer()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175407)

Комментарий исходника

```
Record the time that was spent in the current call to TickGatherer onto the metric for it on GuardedData, if
LazyStartTimer has been called and RecordTimer has not already been called.
```

<a id="sym-1176066"></a>

## UE::AssetRegistry::Impl::FTickContext::GetNumPending

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 862 · prototype

```
int32 UE::AssetRegistry::Impl::FTickContext::GetNumPending()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175410)

Комментарий исходника

```
Return progress-bar metric for how many elements remain in the various lists of work to do. A portion of this
calculation is cached (the GetNumGatherFromDiskPending) and it will not get the most up to date data until
SetNumGatherFromDiskPendingDirty is called.
```

<a id="sym-1176067"></a>

## UE::AssetRegistry::Impl::FTickContext::GetNumGatherFromDiskPending

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 868 · prototype

```
int32 UE::AssetRegistry::Impl::FTickContext::GetNumGatherFromDiskPending()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175409)

Комментарий исходника

```
Return the portion of GetNumPending that is handled during gathering from disk; does not include the
calculations that we do once the gather from disk is done. This function is cached, it does not redo the
calculation until SetNumPendingDirty is called.
```

<a id="sym-1176068"></a>

## UE::AssetRegistry::Impl::FTickContext::SetNumGatherFromDiskPendingDirty

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 870 · prototype

```
void UE::AssetRegistry::Impl::FTickContext::SetNumGatherFromDiskPendingDirty()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175408)

Комментарий исходника

```
Invalidate the cache in GetNumGatherFromDiskPending
```

<a id="sym-1176069"></a>

## UE::AssetRegistry::Impl::FTickContext::CalculateNumGatherFromDiskPending

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 872 · prototype

```
int32 UE::AssetRegistry::Impl::FTickContext::CalculateNumGatherFromDiskPending()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175411)

Комментарий исходника

```
Run the expression to calculate the value used in GetNumGatherFromDiskPending.
```

<a id="sym-1176070"></a>

## UE::AssetRegistry::Impl::FTickContext::SetIntermediateStatus

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 878 · prototype

```
EGatherStatus UE::AssetRegistry::Impl::FTickContext::SetIntermediateStatus(EGatherStatus Status)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175412)

Комментарий исходника

```
Store the result of TickGatherer in the AssetRegistry's status variable and send the progress event.
Returns the input Status so it can be used in a return line.
```

<a id="sym-1176071"></a>

## UE::AssetRegistry::Impl::FTickContext::UpdateIntermediateStatus

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 883 · prototype

```
EGatherStatus UE::AssetRegistry::Impl::FTickContext::UpdateIntermediateStatus()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175413)

Комментарий исходника

```
Calculate the result of TickGatherer from the current gather data on the TickContext and call
SetIntermediateStatus. Returns the input Status so it can be used in a return line.
```

<a id="sym-1176072"></a>

## UE::AssetRegistry::Impl::FTickContext::RunAssetSearchDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 886 · prototype

```
void UE::AssetRegistry::Impl::FTickContext::RunAssetSearchDataGathered(TMultiMap<FName,TUniquePtr<FAssetData>> & InAssetResults,TMultiMap<FName,TUniquePtr<FAssetData>> & OutDeferredAssetResults)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175414)

<a id="sym-1176073"></a>

## UE::AssetRegistry::Impl::FTickContext::RunDependencyDataGathered

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 888 · prototype

```
void UE::AssetRegistry::Impl::FTickContext::RunDependencyDataGathered(TMultiMap<FName,FPackageDependencyData> & DependenciesToProcess,TMultiMap<FName,FPackageDependencyData> & OutDeferredDependencies,TSet<FName> * OutPackagesNeedingDependencyCalculation)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175415)

<a id="sym-1176074"></a>

## UE::AssetRegistry::Utils::IsFilterValid

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 923 · prototype

```
bool UE::AssetRegistry::Utils::IsFilterValid(const FARCompiledFilter & Filter)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176269)

Комментарий исходника

```
Report whether the external-code-created filter is in a state that is safe to use in filtering
```

<a id="sym-1176075"></a>

## UE::AssetRegistry::Utils::RunAssetThroughFilter

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 925 · prototype

```
bool UE::AssetRegistry::Utils::RunAssetThroughFilter(const FAssetData & AssetData,const FARCompiledFilter & Filter,const EFilterMode FilterMode)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175345)

Комментарий исходника

```
Report whether the given AssetData passes/fails the given filter
```

<a id="sym-1176076"></a>

## UE::AssetRegistry::Utils::RunAssetThroughFilter_Unchecked

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 927 · prototype

```
bool UE::AssetRegistry::Utils::RunAssetThroughFilter_Unchecked(const FAssetData & AssetData,const FARCompiledFilter & Filter,const bool bPassFilterValue)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175346)

Комментарий исходника

```
Helper for RunAssetThroughFilter and RunAssetsThroughFilter that skips validity check
```

<a id="sym-1176077"></a>

## UE::AssetRegistry::Utils::RunAssetsThroughFilter

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 933 · prototype

```
void UE::AssetRegistry::Utils::RunAssetsThroughFilter(TArray<FAssetData> & AssetDataList,const FARCompiledFilter & Filter,const EFilterMode FilterMode)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175347)

Комментарий исходника

```
Given an array of asset data, trim the items that fail the filter based on the inclusion/exclusion mode used.
 - In inclusive mode it will remove all assets that fail the filter, and in exclusive mode it will remove all assets that pass the filter.
 - If the filter is empty, then the array will be untouched.
```

<a id="sym-1176078"></a>

## UE::AssetRegistry::Utils::InitializeSerializationOptionsFromIni

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 939 · prototype

```
void UE::AssetRegistry::Utils::InitializeSerializationOptionsFromIni(FAssetRegistrySerializationOptions & Options,Impl::FFilterTagRules * OutRules,const ITargetPlatform * TargetPlatform=nullptr,ESerializationTarget Target=ESerializationTarget::ForGame,bool bSuppressWarnings=false)
```

Комментарий исходника

```
This will always read the ini, public version may return cache.
if OutRules is nullptr, no tags will be filtered.
```

<a id="sym-1176079"></a>

## UE::AssetRegistry::Utils::HasEngineModuleLoaded

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 950 · prototype

```
bool UE::AssetRegistry::Utils::HasEngineModuleLoaded()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175222)

Комментарий исходника

```
Returns the status of Engine module existance.
Used to suppress emitting warnings about missing Engine classes.
```

<a id="sym-1176080"></a>

## UE::AssetRegistry::Utils::UpdateSerializationOptions

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 957 · prototype

```
void UE::AssetRegistry::Utils::UpdateSerializationOptions(FAssetRegistrySerializationOptions & InOutOptions,Impl::FFilterTagRules & InOutFilterRules,bool bSuppressWarnings)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175218)

Комментарий исходника

```
Updates FAssetRegistrySerializationOptions filters with the information based on runtime classes.
Options are parsed based on class name and need to be resolved using the class hierarchy,
and since the class hierarchy can change during startup we may need to reexecute the resolve.
```

<a id="sym-1176081"></a>

## UE::AssetRegistry::Utils::ParseFilterTags

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 966 · prototype

```
TMap<FName,Impl::FParsedFilterTagRules> UE::AssetRegistry::Utils::ParseFilterTags(const TArray<FString> & FilterListItems,bool bIsFilteringDevelopmentAR,bool bUseAllowListInsteadOfDenyList)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175220)

Комментарий исходника

```
Parses the list of CookedTagsBlacklist or CookedTagsWhitelist gathered from the INI.
Returns a mapping from a tag to a list of rules. May contain unresolved rules.
```

<a id="sym-1176082"></a>

## UE::AssetRegistry::Utils::ResolveFilterTags

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 972 · prototype

```
TMap<FTopLevelAssetPath,TSet<FName>> UE::AssetRegistry::Utils::ResolveFilterTags(Impl::FFilterTagRules & InOutRules,bool bSuppressWarnings)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175225)

Комментарий исходника

```
Resolves and expands the list of rules to list of all derived loaded classes that satisfy those rules.
Then transposes rules to a map with a class as a key and a list of tags as value.
```

<a id="sym-1176083"></a>

## UE::AssetRegistry::Utils::GetAssetAvailability

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 975 · prototype

```
EAssetAvailability::Type UE::AssetRegistry::Utils::GetAssetAvailability(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175352)

Комментарий исходника

```
Gets the current availability of an asset, primarily for streaming install purposes.
```

<a id="sym-1176084"></a>

## UE::AssetRegistry::Utils::GetAssetAvailabilityProgress

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 977 · prototype

```
float UE::AssetRegistry::Utils::GetAssetAvailabilityProgress(const FAssetData & AssetData,EAssetAvailabilityProgressReportingType::Type ReportType)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175354)

Комментарий исходника

```
Gets an ETA or percentage complete for an asset that is still in the process of being installed.
```

<a id="sym-1176085"></a>

## UE::AssetRegistry::Utils::GetAssetAvailabilityProgressTypeSupported

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 979 · prototype

```
bool UE::AssetRegistry::Utils::GetAssetAvailabilityProgressTypeSupported(EAssetAvailabilityProgressReportingType::Type ReportType)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175356)

Комментарий исходника

```
Returns if a given report type is supported on the current platform
```

<a id="sym-1176086"></a>

## UE::AssetRegistry::Utils::PrioritizeAssetInstall

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 981 · prototype

```
void UE::AssetRegistry::Utils::PrioritizeAssetInstall(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175358)

Комментарий исходника

```
Hint the streaming installers to prioritize a specific asset for install.
```

<a id="sym-1176087"></a>

## UE::AssetRegistry::Utils::ReadAssetFile

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 989 · prototype

```
bool UE::AssetRegistry::Utils::ReadAssetFile(FPackageReader & PackageReader,IAssetRegistry::FLoadPackageRegistryData & InOutData)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175455)

Комментарий исходника

```
Reads Asset file from a previously initialized package reader

@param PackageReader	Previously initialized package reader that maps to the data to be read
@param AssetDataList	List of the read asset data
```

<a id="sym-1176088"></a>

## UE::AssetRegistry::Utils::InitializeMountPoints

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 992 · prototype

```
void UE::AssetRegistry::Utils::InitializeMountPoints(TOptional<TSet<FString>> & InOutMountPoints)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175469)

Комментарий исходника

```
If InOutMountPoints is not already set, sets it and reads mount points into it from FPackageName.
```

<a id="sym-1176089"></a>

## UE::AssetRegistry::Utils::IsPathMounted

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1001 · prototype

```
bool UE::AssetRegistry::Utils::IsPathMounted(const FString & Path,const TSet<FString> & MountPointsNoTrailingSlashes,FString & StringBuffer)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175470)

Комментарий исходника

```
Returns true if path belongs to one of the mount points provided

@param	Path				Path to check if mounted, example "/MyPlugin/SomeAsset"
@param	MountPointsNoTrailingSlashes		Mount points without the trailing slash. Example: "/MyPlugin"
@param	StringBuffer		String buffer to avoid re-allocation performance hit when searching TSet
```

<a id="sym-1176090"></a>

## UE::AssetRegistry::Utils::EnumerateAllMemoryAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1008 · prototype

```
void UE::AssetRegistry::Utils::EnumerateAllMemoryAssets(TSet<FName> & OutPackageNamesWithAssets,bool & bOutStopIteration,TFunctionRef<bool (FAssetData &&)> Callback)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175298)

Комментарий исходника

```
Iterate all UObjects where this->IsAsset and !ShouldSkipAsset, create an FAssetData for them and call the callback.
Stores packagenames of all assets found in OutPackageNamesWithAssets for later filtering of on-disk assets.
Stops iteration and sets bOutStopIteration=true iff the callback returns false.
```

<a id="sym-1176091"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1014 · prototype

```
void UE::AssetRegistry::Utils::EnumerateMemoryAssetsHelper(const FARCompiledFilter & InFilter,TSet<FName> & OutPackageNamesWithAssets,bool & bOutStopIteration,TFunctionRef<bool (const UObject * Object,FAssetData && PartialAssetData)> Callback,bool bSkipARFilteredAssets)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175277)

Комментарий исходника

```
Helper for EnumerateMemoryAssets* functions. Calls the given callback on all memory assets that pass the portion of the
given filter that does not require tags, and passes in an FAssetData constructed from the UObject but missing tags.
Fills in OutPackageNamesWithAssets with names of all packages tested.
```

<a id="sym-1176092"></a>

## UE::AssetRegistry::Utils::EnumerateMemoryAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1021 · prototype

```
void UE::AssetRegistry::Utils::EnumerateMemoryAssets(const FARCompiledFilter & InFilter,TSet<FName> & OutPackageNamesWithAssets,bool & bOutStopIteration,UE::AssetRegistry::Private::FInterfaceRWLock & InterfaceLock,const FAssetRegistryState & GuardedDataState,TFunctionRef<bool (FAssetData &&)> Callback,bool bSkipARFilteredAssets)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175282)

Комментарий исходника

```
Call the given callback on all UObjects in memory that pass the given filter.
Fills in OutPackageNamesWithAssets with names of all packages tested.
```

<a id="sym-1176093"></a>

## UE::AssetRegistry::CreateStandardFilename

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1030 · prototype

```
FString UE::AssetRegistry::CreateStandardFilename(FStringView InPath)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175622)

Комментарий исходника

```
Normalization functions for paths. We require that normalized paths are case-insensitively string-identical for the same input
path specification. e.g. all slashes must be replaced with forward-slashes. Special case: a leading \\ is left unreplaced,
so //share will be seen as different than \\share.
```

<a id="sym-1176094"></a>

## UE::AssetRegistry::CreateStandardFilename

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1031 · prototype

```
FString UE::AssetRegistry::CreateStandardFilename(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175623)

<a id="sym-1176095"></a>

## UE::AssetRegistry::CreateStandardLongPackageNameDirectory

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1033 · prototype

```
FString UE::AssetRegistry::CreateStandardLongPackageNameDirectory(FStringView LongPackageName)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175624)

Комментарий исходника

```
Normalization for LongPackageNames that identify a directory. Ensures it ends with a trailing forward-slash.
```

<a id="sym-1176096"></a>

## UE::AssetRegistry::CreateStandardLongPackageFNameNoTrailingSlash

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1035 · prototype

```
FName UE::AssetRegistry::CreateStandardLongPackageFNameNoTrailingSlash(FStringView LongPackageName)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175625)

Комментарий исходника

```
Normalization for LongPackageNames that should not end in a trailing slash.
```

<a id="sym-1176097"></a>

## UE::AssetRegistry::FAssetRegistryImpl::GetBackgroundTickInterruptionsCount

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1049 · function

```
uint32 & UE::AssetRegistry::FAssetRegistryImpl::GetBackgroundTickInterruptionsCount()
```

Границы Ctags · строки 1049–1052

```
1051 Возвращает BackgroundTickInterruptionsCount
```

<a id="sym-1176098"></a>

## UE::AssetRegistry::FAssetRegistryImpl::IsGameThreadTakeOverGatherEachTick

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1054 · function

```
bool UE::AssetRegistry::FAssetRegistryImpl::IsGameThreadTakeOverGatherEachTick() const
```

Возвращает результат bGameThreadTakeOverGatherEachTick.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает bGameThreadTakeOverGatherEachTick.load(std::memory_order_relaxed)
```

<a id="sym-1176099"></a>

## UE::AssetRegistry::FAssetRegistryImpl::SetGameThreadTakeOverGatherEachTick

Source/Runtime/AssetRegistry/Private/AssetRegistryImpl.h, строка 1059 · function

```
void UE::AssetRegistry::FAssetRegistryImpl::SetGameThreadTakeOverGatherEachTick(bool bValue)
```

Передаёт управление bGameThreadTakeOverGatherEachTick.store с аргументами bValue, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 1059–1062

```
1061 Вызывает bGameThreadTakeOverGatherEachTick.store(bValue, std::memory_order_relaxed)
```

<a id="sym-1176100"></a>

## IMPLEMENT_MODULE

Source/Runtime/AssetRegistry/Private/AssetRegistryModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FAssetRegistryModule,AssetRegistry)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1176101"></a>

## FAssetRegistryModule::StartupModule

Source/Runtime/AssetRegistry/Private/AssetRegistryModule.cpp, строка 11 · function

```
void FAssetRegistryModule::StartupModule()
```

AST · строки 11–16

```
14 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
15 Вызывает GetDefault<UAssetRegistryImpl>()
```

<a id="sym-1176102"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AssetRegistry/Private/AssetRegistryPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAssetRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1176103"></a>

## FAssetRegistryState::operator =

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 48 · function

```
FAssetRegistryState & FAssetRegistryState::operator =(FAssetRegistryState && Rhs)
```

Границы Ctags · строки 48–74

```
50 Вызывает Reset()
52 Записывает в CachedAssets значение MoveTemp(Rhs.CachedAssets)
53 Ветка препроцессора — #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
54   Записывает в IndirectAssetDataArrays значение MoveTemp(Rhs.IndirectAssetDataArrays)
56 Записывает в CachedAssetsByPackageName значение MoveTemp(Rhs.CachedAssetsByPackageName)
57 Записывает в CachedAssetsByPath значение MoveTemp(Rhs.CachedAssetsByPath)
58 Записывает в CachedAssetsByClass значение MoveTemp(Rhs.CachedAssetsByClass)
59 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
60   Записывает в CachedAssetsByTag значение MoveTemp(Rhs.CachedAssetsByTag)
61   Ветка препроцессора — #else
62     Записывает в CachedClassesByTag значение MoveTemp(Rhs.CachedClassesByTag)
64 Записывает в CachedDependsNodes значение MoveTemp(Rhs.CachedDependsNodes)
65 Записывает в CachedPackageData значение MoveTemp(Rhs.CachedPackageData)
66 Записывает в PreallocatedAssetDataBuffers значение MoveTemp(Rhs.PreallocatedAssetDataBuffers)
67 Записывает в PreallocatedDependsNodeDataBuffers значение MoveTemp(Rhs.PreallocatedDependsNodeDataBuffers)
68 Записывает в PreallocatedPackageDataBuffers значение MoveTemp(Rhs.PreallocatedPackageDataBuffers)
69 Вызывает Swap(NumAssets, Rhs.NumAssets)
70 Вызывает Swap(NumDependsNodes, Rhs.NumDependsNodes)
71 Вызывает Swap(NumPackageData, Rhs.NumPackageData)
73 Возвращает *this
```

<a id="sym-1176104"></a>

## FAssetRegistryState::~FAssetRegistryState

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 76 · function

```
FAssetRegistryState::~FAssetRegistryState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает Reset()
```

<a id="sym-1176105"></a>

## FAssetRegistryState::Reset

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 81 · function

```
void FAssetRegistryState::Reset()
```

AST · строки 81–176

```
84 Если (PreallocatedAssetDataBuffers.Num())
86   Перебор — for (FAssetData* Buffer : PreallocatedAssetDataBuffers)
88     Операция — delete[] Buffer
90   Вызывает PreallocatedAssetDataBuffers.Reset()
92   Записывает в NumAssets значение 0
94 Иначе
97   Перебор — for (FAssetData* AssetData : CachedAssets)
99     Операция — delete AssetData
100     Операция — NumAssets--
108 Вызывает UE_CLOGF(NumAssets != 0, LogAssetRegistry, Display, "AssetRegistryState::Reset: NumAssets does not match the number of CachedAssets entries. Leaking some allocations.")
111 Если (PreallocatedDependsNodeDataBuffers.Num())
113   Перебор — for (FDependsNode* Buffer : PreallocatedDependsNodeDataBuffers)
115     Операция — delete[] Buffer
117   Вызывает PreallocatedDependsNodeDataBuffers.Reset()
118   Записывает в NumDependsNodes значение 0
120 Иначе
123   Цикл — for (TMap<FAssetIdentifier, FDependsNode*>::TConstIterator DependsIt(CachedDependsNodes); DependsIt; ++DependsIt)
125     Если (DependsIt.Value())
127       Операция — delete DependsIt.Value()
128       Операция — NumDependsNodes--
134 Вызывает ensure(NumDependsNodes == 0)
136 Если (PreallocatedPackageDataBuffers.Num())
138   Перебор — for (FAssetPackageData* Buffer : PreallocatedPackageDataBuffers)
140     Операция — delete[] Buffer
142   Вызывает PreallocatedPackageDataBuffers.Reset()
143   Записывает в NumPackageData значение 0
145 Иначе
148   Цикл — for (TMap<FName, FAssetPackageData*>::TConstIterator PackageDataIt(CachedPackageData); PackageDataIt; ++PackageDataIt)
150     Если (PackageDataIt.Value())
152       Операция — delete PackageDataIt.Value()
153       Операция — NumPackageData--
159 Вызывает ensure(NumPackageData == 0)
162 Вызывает CachedAssetsByPackageName.Empty()
163 Вызывает CachedAssetsByPath.Empty()
164 Вызывает CachedAssetsByClass.Empty()
165 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
166   Вызывает CachedAssetsByTag.Empty()
167   Ветка препроцессора — #else
168     Вызывает CachedClassesByTag.Empty()
170 Вызывает CachedDependsNodes.Empty()
171 Вызывает CachedPackageData.Empty()
172 Ветка препроцессора — #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
173   Вызывает IndirectAssetDataArrays.Empty()
175 Вызывает CachedAssets.Empty()
```

<a id="sym-1176106"></a>

## FAssetRegistryState::FilterTags

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 178 · function

```
void FAssetRegistryState::FilterTags(const FAssetDataTagMapSharedView & InTagsAndValues,FAssetDataTagMap & OutTagsAndValues,const TSet<FName> * ClassSpecificFilterList,const FAssetRegistrySerializationOptions & Options)
```

AST · строки 178–222

```
181 Объявляет — const TSet<FName>* AllClassesFilterList = Options.CookFilterlistTagsByClass.Find(UE::AssetRegistry::WildcardPathName);
183 Объявляет — TStringBuilder<64> TagNameStr;
186 Перебор — for (const auto& TagPair : InTagsAndValues)
188   Объявляет — bool bKeep = false;
192   Вызывает TagNameStr.Reset()
193   Операция — TagNameStr << TagPair.Key
194   Если (FStringView(TagNameStr).StartsWith(UE::AssetRegistry::CookTagPrefix, ESearchCase::IgnoreCase))
196     Записывает в bKeep значение Options.bKeepDevelopmentAssetRegistryTags
198   Иначе
200     Объявляет — const bool bInAllClassesList = AllClassesFilterList && (AllClassesFilterList->Contains(TagPair.Key) || AllClassesFilterList->Contains(UE::AssetRegistry::WildcardFName));
203     Объявляет — const bool bInClassSpecificList = ClassSpecificFilterList && (ClassSpecificFilterList->Contains(TagPair.Key) || ClassSpecificFilterList->Contains(UE::AssetRegistry::WildcardFName));
206     Если (Options.bUseAssetRegistryTagsAllowListInsteadOfDenyList)
209       Записывает в bKeep значение bInAllClassesList || bInClassSpecificList
211     Иначе
214       Записывает в bKeep значение !bInAllClassesList && !bInClassSpecificList
217   Если (bKeep)
219     Вызывает OutTagsAndValues.Add(TagPair.Key, TagPair.Value.ToLoose())
```

<a id="sym-1176107"></a>

## FAssetRegistryState::FilterBundles

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 224 · function

```
TSharedPtr<FAssetBundleData> FAssetRegistryState::FilterBundles(const TSharedPtr<FAssetBundleData> & InAssetBundles,const FAssetRegistrySerializationOptions & Options)
```

AST · строки 224–259

```
226 Если (InAssetBundles)
228   Объявляет — TArray<FAssetBundleEntry> Bundles;
229   Вызывает Bundles.Reserve(InAssetBundles->Bundles.Num())
230   Объявляет — bool bIsDifferent = false;
231   Цикл — for (auto It = InAssetBundles->Bundles.CreateConstIterator(); It; ++It)
233     Объявляет — TStringBuilder<NAME_SIZE> Name;
234     Вызывает It->BundleName.AppendString(Name)
235     Объявляет — bool bPassesFilters = true;
236     Перебор — for (const FString& Filter : Options.AssetBundlesDenyList)
238       Если (FWildcardString::IsMatchSubstring(*Filter, Name.GetData(), Name.GetData() + Name.Len(), ESearchCase::IgnoreCase))
240         Записывает в bPassesFilters значение false
241         Записывает в bIsDifferent значение true
242         Выходит из ближайшего цикла или switch — break;
245     Если (bPassesFilters)
247       Вызывает Bundles.Add(*It)
250   Если (bIsDifferent)
252     Вызывает Bundles.Shrink()
253     Объявляет — TSharedPtr<FAssetBundleData> RetData = MakeShared<FAssetBundleData>();
254     Записывает в RetData->Bundles значение MoveTemp(Bundles)
255     Возвращает RetData
258 Возвращает InAssetBundles
```

<a id="sym-1176108"></a>

## FAssetRegistryState::InitializeFromExistingAndPrune

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 261 · function

```
void FAssetRegistryState::InitializeFromExistingAndPrune(const FAssetRegistryState & ExistingState,const TSet<FName> & RequiredPackages,const TSet<FName> & RemovePackages,const TSet<int32> ChunksToKeep,const FAssetRegistrySerializationOptions & Options)
```

AST · строки 261–497

```
265 Объявляет — const bool bIsFilteredByChunkId = ChunksToKeep.Num() != 0;
266 Объявляет — const bool bIsFilteredByRequiredPackages = RequiredPackages.Num() != 0;
267 Объявляет — const bool bIsFilteredByRemovedPackages = RemovePackages.Num() != 0;
269 Объявляет — TMpscQueue<FName> RequiredDependNodePackagesQueue;
270 Объявляет — TMpscQueue<FAssetData*> NewAssetDatas;
273 Вызывает ExistingState.EnumerateAllMutableAssets( [&RequiredPackages, &RemovePackages, &ChunksToKeep, &Options, bIsFilteredByChunkId, bIsFilteredByRequiredPackages, bIsFilteredByRemovedPackages, &RequiredDependNodePackagesQueue, &NewAssetDatas, this] (FAssetData& AssetData) { bool bRemoveAssetData = false; bool bRemoveDependencyData = true; if (bIsFilteredByChunkId && !AssetData.GetChunkIDs().ContainsByPredicate([&ChunksToKeep](int32 ChunkId) { return ChunksToKeep.Contains(ChunkId); })) { bRemoveAssetData = true; } else if (bIsFilteredByRequiredPackages && !RequiredPackages.Contains(AssetData.PackageName)) { bRemoveAssetData = true; } else if (bIsFilteredByRemovedPackages && RemovePackages.Contains(AssetData.PackageName)) { bRemoveAssetData = true; } else if (Options.bFilterAssetDataWithNoTags && AssetData.TagsAndValues.Num() == 0 && !FPackageName::IsLocalizedPackage(WriteToString<256>(AssetData.PackageName))) { bRemoveAssetData = true; bRemoveDependencyData = Options.bFilterDependenciesWithNoTags; } if (bRemoveAssetData) { if (!bRemoveDependencyData) { RequiredDependNodePackagesQueue.Enqueue(AssetData.PackageName); } return; } FAssetDataTagMap NewTagsAndValues; FAssetRegistryState::FilterTags(AssetData.TagsAndValues, NewTagsAndValues, Options.CookFilterlistTagsByClass.Find(AssetData.AssetClassPath), Options); FAssetData* NewAssetData = nullptr; if (AssetData.IsTopLevelAsset()) { NewAssetData = new FAssetData(AssetData.PackageName, AssetData.PackagePath, AssetData.AssetName, AssetData.AssetClassPath, NewTagsAndValues, AssetData.GetChunkIDs(), AssetData.PackageFlags); } else { NewAssetData = new FAssetData(AssetData.PackageName.ToString(), AssetData.GetObjectPathString(), AssetData.AssetClassPath, NewTagsAndValues, AssetData.GetChunkIDs(), AssetData.PackageFlags); } NewAssetData->TaggedAssetBundles = FAssetRegistryState::FilterBundles(AssetData.TaggedAssetBundles, Options); // Add asset to new state NewAssetDatas.Enqueue(NewAssetData); }, UE::AssetRegistry::EEnumerateAssetsFlags::Parallel | UE::AssetRegistry::EEnumerateAssetsFlags::AllowAll)
336 Объявляет — TSet<FName> RequiredDependNodePackages;
337 Объявляет — FName DependNodePackageName;
338 Цикл с условием — while (RequiredDependNodePackagesQueue.Dequeue(DependNodePackageName))
340   Вызывает RequiredDependNodePackages.Add(DependNodePackageName)
343 Объявляет — FAssetData* NewAssetDataToAdd;
344 Цикл с условием — while (NewAssetDatas.Dequeue(NewAssetDataToAdd))
346   Вызывает AddAssetData(NewAssetDataToAdd)
351 Объявляет — TArray<bool> ShouldAddAssetPackageData;
352 Объявляет — int32 CachedPackageDataMaxIndex = ExistingState.CachedPackageData.GetMaxIndex();
353 Вызывает ShouldAddAssetPackageData.SetNumUninitialized(CachedPackageDataMaxIndex)
354 Вызывает ParallelFor(CachedPackageDataMaxIndex, [&ExistingState, &ShouldAddAssetPackageData, this](int32 Index) { FSetElementId Id = FSetElementId::FromInteger(Index); bool bShouldAdd = false; if (ExistingState.CachedPackageData.IsValidId(Id)) { const TPair<FName, FAssetPackageData*>& Pair = ExistingState.CachedPackageData.Get(Id); if (Pair.Value) { // Only add if also in asset data map, or script package if (CachedAssetsByPackageName.Find(Pair.Key) || FPackageName::IsScriptPackage(WriteToString<256>(Pair.Key))) { bShouldAdd = true; } } } ShouldAddAssetPackageData[Index] = bShouldAdd; })
374 Цикл — for (int32 Index = 0; Index < CachedPackageDataMaxIndex; ++Index)
376   Если (ShouldAddAssetPackageData[Index])
378     Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
379     Вызывает check(ExistingState.CachedPackageData.IsValidId(Id))
380     Объявляет — const TPair<FName, FAssetPackageData*>& Pair = ExistingState.CachedPackageData.Get(Id);
381     Объявляет — FAssetPackageData* NewData = CreateOrGetAssetPackageData(Pair.Key);
382     Записывает в *NewData значение *Pair.Value
388 Объявляет — TMap<FDependsNode*, FDependsNode*> RedirectCache;
389 Объявляет — TMap<FDependsNode*, FDependsNode*> OldNodeToNewNode;
390 Вызывает OldNodeToNewNode.Reserve(ExistingState.CachedDependsNodes.Num())
391 Перебор — for (const TPair<FAssetIdentifier, FDependsNode*>& Pair : ExistingState.CachedDependsNodes)
393   Объявляет — FDependsNode* Node = Pair.Value;
394   Объявляет — const FAssetIdentifier& Id = Node->GetIdentifier();
395   Объявляет — bool bRemoveDependsNode = false;
397   Если (Options.bFilterSearchableNames && Id.IsValue())
399     Записывает в bRemoveDependsNode значение true
401   Иначе
401     Если (Id.IsPackage() && !CachedAssetsByPackageName.Contains(Id.PackageName) && !RequiredDependNodePackages.Contains(Id.PackageName) && !Node->IsScriptPath())
406       Записывает в bRemoveDependsNode значение true
409   Если (!bRemoveDependsNode)
411     Объявляет — FDependsNode*& ExistingNewNode = OldNodeToNewNode.FindOrAdd(Node);
412     Если (!ExistingNewNode)
414       Записывает в ExistingNewNode значение CreateOrFindDependsNode(Node->GetIdentifier())
417   Иначе
421     Вызывает ExistingState.ResolveRedirector(Node, ExistingState.CachedAssets, RedirectCache)
425 Объявляет — TMpscQueue<TPair<FDependsNode*, FDependsNode*>> ReferencerPairs;
427 Объявляет — int32 OldNodeToNewNodeMaxId = OldNodeToNewNode.GetMaxIndex();
428 Вызывает ParallelFor(OldNodeToNewNodeMaxId, [&OldNodeToNewNode, &ReferencerPairs, &RedirectCache](int32 Index) { FSetElementId Id = FSetElementId::FromInteger(Index); if (OldNodeToNewNode.IsValidId(Id)) { const TPair<FDependsNode*, FDependsNode*>& Pair = OldNodeToNewNode.Get(Id); FDependsNode* OldNode = Pair.Key; FDependsNode* NewNode = Pair.Value; NewNode->Reserve(OldNode); NewNode->SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, false); NewNode->SetIsReferencersSorted(false); OldNode->IterateOverDependencies([&, OldNode, NewNode](FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InFlags, bool bDuplicate) { // Only add link if it's part of the filtered asset set FDependsNode** NewDependency = OldNodeToNewNode.Find(InDependency); if (!NewDependency) { // Check for a redirected target; redirectors might be pruned but their targets might not be. FDependsNode** RedirectedInDependency = RedirectCache.Find(InDependency); if (RedirectedInDependency && *RedirectedInDependency != InDependency) { NewDependency = OldNodeToNewNode.Find(*RedirectedInDependency); } } if (NewDependency) { NewNode->AddDependency(*NewDependency, InCategory, InFlags); ReferencerPairs.Enqueue(NewNode, *NewDependency); } }); NewNode->SetIsScriptDependenciesInitialized(OldNode->IsScriptDependenciesInitialized()); NewNode->SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, true); } })
468 Объявляет — TPair<FDependsNode*, FDependsNode*> ReferencerPair;
469 Цикл с условием — while (ReferencerPairs.Dequeue(ReferencerPair))
471   Вызывает ReferencerPair.Value->AddReferencer(ReferencerPair.Key)
475 Цикл — for (TMap<FDependsNode*, FDependsNode*>::TIterator Iter(OldNodeToNewNode); Iter; ++Iter)
477   Объявляет — FDependsNode* DependsNode = Iter->Value;
478   Если (DependsNode->GetConnectionCount() == 0)
480     Вызывает RemoveDependsNode(DependsNode->GetIdentifier())
481     Вызывает Iter.RemoveCurrent()
484 Записывает в OldNodeToNewNodeMaxId значение OldNodeToNewNode.GetMaxIndex()
487 Вызывает ParallelFor(OldNodeToNewNodeMaxId, [&OldNodeToNewNode](int32 Index) { FSetElementId Id = FSetElementId::FromInteger(Index); if (OldNodeToNewNode.IsValidId(Id)) { const TPair<FDependsNode*, FDependsNode*>& Pair = OldNodeToNewNode.Get(Id); FDependsNode* NewNode = Pair.Value; NewNode->SetIsReferencersSorted(true); } })
```

<a id="sym-1176109"></a>

## FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50102

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 278 · function

```
FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50102(FAssetData& AssetData)
```

Лямбда AST · строки 278–334

```
274 Захват лямбды — [&RequiredPackages, &RemovePackages, &ChunksToKeep, &Options, bIsFilteredByChunkId, bIsFilteredByRequiredPackages, bIsFilteredByRemovedPackages, &RequiredDependNodePackagesQueue, &NewAssetDatas, this]
279 Объявляет — bool bRemoveAssetData = false;
280 Объявляет — bool bRemoveDependencyData = true;
282 Если (bIsFilteredByChunkId && !AssetData.GetChunkIDs().ContainsByPredicate([&ChunksToKeep](int32 ChunkId) { return ChunksToKeep.Contains(ChunkId); }))
288   Записывает в bRemoveAssetData значение true
290 Иначе
290   Если (bIsFilteredByRequiredPackages && !RequiredPackages.Contains(AssetData.PackageName))
292     Записывает в bRemoveAssetData значение true
294   Иначе
294     Если (bIsFilteredByRemovedPackages && RemovePackages.Contains(AssetData.PackageName))
296       Записывает в bRemoveAssetData значение true
298     Иначе
298       Если (Options.bFilterAssetDataWithNoTags && AssetData.TagsAndValues.Num() == 0 && !FPackageName::IsLocalizedPackage(WriteToString<256>(AssetData.PackageName)))
301         Записывает в bRemoveAssetData значение true
302         Записывает в bRemoveDependencyData значение Options.bFilterDependenciesWithNoTags
305 Если (bRemoveAssetData)
307   Если (!bRemoveDependencyData)
309     Вызывает RequiredDependNodePackagesQueue.Enqueue(AssetData.PackageName)
311   Завершает вызов без значения
314 Объявляет — FAssetDataTagMap NewTagsAndValues;
315 Вызывает FAssetRegistryState::FilterTags(AssetData.TagsAndValues, NewTagsAndValues, Options.CookFilterlistTagsByClass.Find(AssetData.AssetClassPath), Options)
318 Объявляет — FAssetData* NewAssetData = nullptr;
319 Если (AssetData.IsTopLevelAsset())
321   Записывает в NewAssetData значение new FAssetData(AssetData.PackageName, AssetData.PackagePath, AssetData.AssetName, AssetData.AssetClassPath, NewTagsAndValues, AssetData.GetChunkIDs(), AssetData.PackageFlags)
324 Иначе
326   Записывает в NewAssetData значение new FAssetData(AssetData.PackageName.ToString(), AssetData.GetObjectPathString(), AssetData.AssetClassPath, NewTagsAndValues, AssetData.GetChunkIDs(), AssetData.PackageFlags)
330 Записывает в NewAssetData->TaggedAssetBundles значение FAssetRegistryState::FilterBundles(AssetData.TaggedAssetBundles, Options)
333 Вызывает NewAssetDatas.Enqueue(NewAssetData)
```

<a id="sym-1176110"></a>

## FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50102::__anond736cbd50202

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 284 · function

```
FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50102::__anond736cbd50202(int32 ChunkId)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — [&ChunksToKeep]
285 Возвращает ChunksToKeep.Contains(ChunkId)
```

<a id="sym-1176111"></a>

## FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50302

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 356 · function

```
FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50302(int32 Index)
```

Лямбда AST · строки 356–373

```
355 Захват лямбды — [&ExistingState, &ShouldAddAssetPackageData, this]
357 Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
358 Объявляет — bool bShouldAdd = false;
359 Если (ExistingState.CachedPackageData.IsValidId(Id))
361   Объявляет — const TPair<FName, FAssetPackageData*>& Pair = ExistingState.CachedPackageData.Get(Id);
362   Если (Pair.Value)
365     Если (CachedAssetsByPackageName.Find(Pair.Key) || FPackageName::IsScriptPackage(WriteToString<256>(Pair.Key)))
368       Записывает в bShouldAdd значение true
372 Записывает в ShouldAddAssetPackageData[Index] значение bShouldAdd
```

<a id="sym-1176112"></a>

## FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50402

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 429 · function

```
FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50402(int32 Index)
```

Лямбда AST · строки 429–465

```
428 Захват лямбды — [&OldNodeToNewNode, &ReferencerPairs, &RedirectCache]
430 Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
431 Если (OldNodeToNewNode.IsValidId(Id))
433   Объявляет — const TPair<FDependsNode*, FDependsNode*>& Pair = OldNodeToNewNode.Get(Id);
434   Объявляет — FDependsNode* OldNode = Pair.Key;
435   Объявляет — FDependsNode* NewNode = Pair.Value;
436   Вызывает NewNode->Reserve(OldNode)
437   Вызывает NewNode->SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, false)
438   Вызывает NewNode->SetIsReferencersSorted(false)
440   Вызывает OldNode->IterateOverDependencies([&, OldNode, NewNode](FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InFlags, bool bDuplicate) { // Only add link if it's part of the filtered asset set FDependsNode** NewDependency = OldNodeToNewNode.Find(InDependency); if (!NewDependency) { // Check for a redirected target; redirectors might be pruned but their targets might not be. FDependsNode** RedirectedInDependency = RedirectCache.Find(InDependency); if (RedirectedInDependency && *RedirectedInDependency != InDependency) { NewDependency = OldNodeToNewNode.Find(*RedirectedInDependency); } } if (NewDependency) { NewNode->AddDependency(*NewDependency, InCategory, InFlags); ReferencerPairs.Enqueue(NewNode, *NewDependency); } })
462   Вызывает NewNode->SetIsScriptDependenciesInitialized(OldNode->IsScriptDependenciesInitialized())
463   Вызывает NewNode->SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, true)
```

<a id="sym-1176113"></a>

## FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50402::__anond736cbd50502

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 444 · function

```
FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50402::__anond736cbd50502(FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InFlags, bool bDuplicate)
```

Лямбда AST · строки 444–461

```
440 Захват лямбды — [&, OldNode, NewNode]
446 Объявляет — FDependsNode** NewDependency = OldNodeToNewNode.Find(InDependency);
447 Если (!NewDependency)
450   Объявляет — FDependsNode** RedirectedInDependency = RedirectCache.Find(InDependency);
451   Если (RedirectedInDependency && *RedirectedInDependency != InDependency)
453     Записывает в NewDependency значение OldNodeToNewNode.Find(*RedirectedInDependency)
456 Если (NewDependency)
458   Вызывает NewNode->AddDependency(*NewDependency, InCategory, InFlags)
459   Вызывает ReferencerPairs.Enqueue(NewNode, *NewDependency)
```

<a id="sym-1176114"></a>

## FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50602

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 488 · function

```
FAssetRegistryState::InitializeFromExistingAndPrune::__anond736cbd50602(int32 Index)
```

Лямбда AST · строки 488–496

```
487 Захват лямбды — [&OldNodeToNewNode]
489 Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
490 Если (OldNodeToNewNode.IsValidId(Id))
492   Объявляет — const TPair<FDependsNode*, FDependsNode*>& Pair = OldNodeToNewNode.Get(Id);
493   Объявляет — FDependsNode* NewNode = Pair.Value;
494   Вызывает NewNode->SetIsReferencersSorted(true)
```

<a id="sym-1176115"></a>

## FAssetRegistryState::InitializeFromExisting

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 499 · function

```
void FAssetRegistryState::InitializeFromExisting(const FAssetDataMap & AssetDataMap,const TMap<FAssetIdentifier,FDependsNode * > & DependsNodeMap,const TMap<FName,FAssetPackageData * > & AssetPackageDataMap,const FAssetRegistrySerializationOptions & Options,EInitializationMode InInitializationMode,FAssetRegistryAppendResult * OutAppendResult)
```

AST · строки 499–754

```
506 Объявляет — TArray<FAssetData*> ExistingAssetForNewAsset;
507 Объявляет — int32 AssetDataMapMaxIndex = AssetDataMap.GetMaxIndex();
508 Если (InInitializationMode == EInitializationMode::Rebuild)
510   Вызывает Reset()
512 Иначе
514   Вызывает ExistingAssetForNewAsset.SetNum(AssetDataMapMaxIndex)
515   Цикл — for (int32 Index = 0; Index < AssetDataMapMaxIndex; ++Index)
517     Объявляет — FAssetData* ExistingAsset = nullptr;
518     Объявляет — FSetElementId SetId = FSetElementId::FromInteger(Index);
519     Если (AssetDataMap.IsValidId(SetId))
521       Объявляет — FAssetData* AssetData = AssetDataMap.Get(SetId);
522       Если (FAssetData* const* Ptr = CachedAssets.Find(FCachedAssetKey(AssetData)))
524         Записывает в ExistingAsset значение *Ptr
527     Записывает в ExistingAssetForNewAsset[Index] значение ExistingAsset
532 Объявляет — TArray<TPair<FAssetData*, FixedTagPrivate::FPartialMapHandle>> AssetsToUpdate;
533 Объявляет — FixedTagPrivate::FStoreBuilder Builder(FAssetRegistryWriterOptions(Options).Tags);
542 Объявляет — const int32 QueueFlushLength = 100;
543 Объявляет — std::atomic<int32> AssetsToAddNum(0);
544 Объявляет — FCriticalSection FlushQueueLock;
546 Объявляет — TMpscQueue<TPair<FAssetData*, FAssetData*>> AssetsToAdd;
548 Объявляет — auto FlushQueue = [&AssetsToAdd, this, OutAppendResult, &Builder, &AssetsToUpdate]() { TPair<FAssetData*, FAssetData*> NewAndExisting; while (AssetsToAdd.Dequeue(NewAndExisting)) { FAssetData* NewData = NewAndExisting.Key; FAssetData* ExistingData = NewAndExisting.Value; if (ExistingData) { bool bIsModified = false; UpdateAssetData(ExistingData, MoveTemp(*NewData), &bIsModified); if (OutAppendResult && bIsModified) { OutAppendResult->UpdatedAssets.Add(ExistingData); } delete NewData; } else { AddAssetData(NewData); if (OutAppendResult) { OutAppendResult->AddedAssets.Add(NewData); } AssetsToUpdate.Add(TPair<FAssetData*, FixedTagPrivate::FPartialMapHandle>(NewData, Builder.AddTagMap(NewData->TagsAndValues))); } } };
578 Объявляет — auto ConditionalAddDuplicatedAssetToQueue = [InInitializationMode, &Options, &AssetsToAdd, &AssetDataMap, &ExistingAssetForNewAsset, &AssetsToAddNum, QueueFlushLength, &FlushQueue, &FlushQueueLock] (int32 Index) { FSetElementId SetId = FSetElementId::FromInteger(Index); if (!AssetDataMap.IsValidId(SetId)) { return; } const FAssetData* AssetDataPtr = AssetDataMap.Get(SetId); if (AssetDataPtr == nullptr) { return; } const FAssetData& AssetData = *AssetDataPtr; FAssetData* ExistingData = nullptr; if (InInitializationMode != EInitializationMode::Rebuild) // minor optimization to avoid lookup in rebuild mode { ExistingData = ExistingAssetForNewAsset[Index]; } if (InInitializationMode == EInitializationMode::OnlyUpdateExisting && ExistingData == nullptr) { return; } if (InInitializationMode == EInitializationMode::OnlyUpdateNew && ExistingData != nullptr) { return; } if (Options.bFilterAssetDataWithNoTags && AssetData.TagsAndValues.Num() == 0 && !FPackageName::IsLocalizedPackage(WriteToString<256>(AssetData.PackageName))) { // based on current serialization settings this should be skipped. return; } // Filter asset registry tags now FAssetDataTagMap LocalTagsAndValues; FAssetRegistryState::FilterTags(AssetData.TagsAndValues, LocalTagsAndValues, Options.CookFilterlistTagsByClass.Find(AssetData.AssetClassPath), Options); // Filter AssetBundles separately, LocalAssetBundles will point to the same TaggedAssetBundles if it is not different TSharedPtr<FAssetBundleData> LocalAssetBundles = FAssetRegistryState::FilterBundles(AssetData.TaggedAssetBundles, Options); FAssetData* NewData = new FAssetData(AssetData); NewData->TagsAndValues = FAssetDataTagMapSharedView(MoveTemp(LocalTagsAndValues)); NewData->TaggedAssetBundles = MoveTemp(LocalAssetBundles); AssetsToAdd.Enqueue(NewData, ExistingData); int32 OldNum = AssetsToAddNum.fetch_add(1, std::memory_order_relaxed); if (OldNum == QueueFlushLength) { AssetsToAddNum.store(0, std::memory_order_relaxed); // Only the winner of the race that happens to add the element that sets num to QueueFlushLength will // enter this OldNum == QueueFlushLength block, but as the other threads continue adding, it is // possible that another thread will encounter it the next time around after we reset to 0, so to // avoid simultaneous access from all winners of the races, we need to also enter a critical section. if (FlushQueueLock.TryLock()) { FlushQueue(); FlushQueueLock.Unlock(); } } };
645 Вызывает ParallelFor(AssetDataMapMaxIndex, [&ConditionalAddDuplicatedAssetToQueue](int32 Index) { ConditionalAddDuplicatedAssetToQueue(Index); })
650 Вызывает FlushQueue()
652 Объявляет — TRefCountPtr<const FixedTagPrivate::FStore> FixedStore = FixedTagPrivate::InitializeFromBuilder(Builder);
653 Перебор — for (TPair<FAssetData*, FixedTagPrivate::FPartialMapHandle>& AssetToHandle : AssetsToUpdate)
655   Объявляет — FixedTagPrivate::FMapHandle FixedMapHandle = AssetToHandle.Value.MakeFullHandle(FixedStore->Index);
656   Записывает в AssetToHandle.Key->TagsAndValues значение FAssetDataTagMapSharedView(FixedMapHandle)
659 Объявляет — TSet<FAssetIdentifier> ScriptPackages;
660 Если (InInitializationMode != EInitializationMode::OnlyUpdateExisting)
662   Перебор — for (const TPair<FName, FAssetPackageData*>& Pair : AssetPackageDataMap)
664     Объявляет — bool bIsScriptPackage = FPackageName::IsScriptPackage(WriteToString<256>(Pair.Key));
665     Если (InInitializationMode == EInitializationMode::OnlyUpdateNew && CachedPackageData.Find(Pair.Key))
667       Переходит к следующей итерации — continue;
669     Если (Pair.Value)
672       Объявляет — FAssetPackageData* NewData = nullptr;
673       Если (bIsScriptPackage)
675         Вызывает ScriptPackages.Add(Pair.Key)
676         Записывает в NewData значение CreateOrGetAssetPackageData(Pair.Key)
678       Иначе
678         Если (CachedAssetsByPackageName.Find(Pair.Key))
680           Записывает в NewData значение CreateOrGetAssetPackageData(Pair.Key)
683       Если (NewData)
687         Объявляет — FPackageName::EPackageLocationFilter OriginalLocation = NewData->GetPackageLocation();
688         Записывает в *NewData значение *Pair.Value
689         Вызывает NewData->SetPackageLocation(FPackageName::EPackageLocationFilter(uint8(NewData->GetPackageLocation()) | uint8(OriginalLocation)))
694   Объявляет — TMap<FAssetIdentifier, FDependsNode*> FilteredDependsNodeMap;
695   Объявляет — const TMap<FAssetIdentifier, FDependsNode*>* DependsNodesToAdd = &DependsNodeMap;
696   Если (InInitializationMode == EInitializationMode::OnlyUpdateNew)
701     Вызывает FilteredDependsNodeMap.Reserve(DependsNodeMap.Num())
702     Записывает в DependsNodesToAdd значение &FilteredDependsNodeMap
703     Перебор — for (const TPair<FAssetIdentifier, FDependsNode*>& Pair : DependsNodeMap)
705       Объявляет — bool bTargetNodeAlreadyExists = false;
706       Объявляет — FDependsNode* SourceNode = Pair.Value;
707       Объявляет — FDependsNode* TargetNode = CreateOrFindDependsNode(Pair.Key, &bTargetNodeAlreadyExists);
708       Если (!bTargetNodeAlreadyExists)
710         Вызывает FilteredDependsNodeMap.Add(Pair.Key, SourceNode)
712       Вызывает TargetNode->Reserve(SourceNode)
715   Иначе
719     Перебор — for (const TPair<FAssetIdentifier, FDependsNode*>& Pair : DependsNodeMap)
721       Объявляет — FDependsNode* SourceNode = Pair.Value;
722       Объявляет — FDependsNode* TargetNode = CreateOrFindDependsNode(Pair.Key);
723       Вызывает TargetNode->Reserve(SourceNode)
727   Перебор — for (const TPair<FAssetIdentifier, FDependsNode*>& Pair : *DependsNodesToAdd)
729     Объявляет — FDependsNode* SourceNode = Pair.Value;
730     Объявляет — FDependsNode* TargetNode = CreateOrFindDependsNode(Pair.Key);
731     Вызывает SourceNode->IterateOverDependencies([this, &DependsNodeMap, &ScriptPackages, TargetNode] (FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InFlags, bool bDuplicate) { const FAssetIdentifier& Identifier = InDependency->GetIdentifier(); if (DependsNodeMap.Find(Identifier) || ScriptPackages.Contains(Identifier)) { // Only add if this node is in the incoming map FDependsNode* TargetDependency = CreateOrFindDependsNode(Identifier); TargetNode->SetIsDependencyListSorted(InCategory, false); TargetNode->AddDependency(TargetDependency, InCategory, InFlags); TargetDependency->SetIsReferencersSorted(false); TargetDependency->AddReferencer(TargetNode); } })
747     Вызывает TargetNode->SetIsScriptDependenciesInitialized(SourceNode->IsScriptDependenciesInitialized())
751   Вызывает SetDependencyNodeSorting(true, true)
753 Вызывает Shrink()
```

<a id="sym-1176116"></a>

## FAssetRegistryState::InitializeFromExisting::__anond736cbd50702

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 549 · function

```
FAssetRegistryState::InitializeFromExisting::__anond736cbd50702()
```

Лямбда AST · строки 549–576

```
548 Захват лямбды — [&AssetsToAdd, this, OutAppendResult, &Builder, &AssetsToUpdate]
550 Объявляет — TPair<FAssetData*, FAssetData*> NewAndExisting;
551 Цикл с условием — while (AssetsToAdd.Dequeue(NewAndExisting))
553   Объявляет — FAssetData* NewData = NewAndExisting.Key;
554   Объявляет — FAssetData* ExistingData = NewAndExisting.Value;
555   Если (ExistingData)
557     Объявляет — bool bIsModified = false;
558     Вызывает UpdateAssetData(ExistingData, MoveTemp(*NewData), &bIsModified)
559     Если (OutAppendResult && bIsModified)
561       Вызывает OutAppendResult->UpdatedAssets.Add(ExistingData)
563     Операция — delete NewData
565   Иначе
567     Вызывает AddAssetData(NewData)
568     Если (OutAppendResult)
570       Вызывает OutAppendResult->AddedAssets.Add(NewData)
572     Вызывает AssetsToUpdate.Add(TPair<FAssetData*, FixedTagPrivate::FPartialMapHandle>(NewData, Builder.AddTagMap(NewData->TagsAndValues)))
```

<a id="sym-1176117"></a>

## FAssetRegistryState::InitializeFromExisting::__anond736cbd50802

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 582 · function

```
FAssetRegistryState::InitializeFromExisting::__anond736cbd50802(int32 Index)
```

Лямбда AST · строки 582–643

```
579 Захват лямбды — [InInitializationMode, &Options, &AssetsToAdd, &AssetDataMap, &ExistingAssetForNewAsset, &AssetsToAddNum, QueueFlushLength, &FlushQueue, &FlushQueueLock]
583 Объявляет — FSetElementId SetId = FSetElementId::FromInteger(Index);
584 Если (!AssetDataMap.IsValidId(SetId))
586   Завершает вызов без значения
588 Объявляет — const FAssetData* AssetDataPtr = AssetDataMap.Get(SetId);
590 Если (AssetDataPtr == nullptr)
592   Завершает вызов без значения
594 Объявляет — const FAssetData& AssetData = *AssetDataPtr;
596 Объявляет — FAssetData* ExistingData = nullptr;
597 Если (InInitializationMode != EInitializationMode::Rebuild)
599   Записывает в ExistingData значение ExistingAssetForNewAsset[Index]
601 Если (InInitializationMode == EInitializationMode::OnlyUpdateExisting && ExistingData == nullptr)
603   Завершает вызов без значения
605 Если (InInitializationMode == EInitializationMode::OnlyUpdateNew && ExistingData != nullptr)
607   Завершает вызов без значения
610 Если (Options.bFilterAssetDataWithNoTags && AssetData.TagsAndValues.Num() == 0 && !FPackageName::IsLocalizedPackage(WriteToString<256>(AssetData.PackageName)))
614   Завершает вызов без значения
618 Объявляет — FAssetDataTagMap LocalTagsAndValues;
619 Вызывает FAssetRegistryState::FilterTags(AssetData.TagsAndValues, LocalTagsAndValues, Options.CookFilterlistTagsByClass.Find(AssetData.AssetClassPath), Options)
623 Объявляет — TSharedPtr<FAssetBundleData> LocalAssetBundles = FAssetRegistryState::FilterBundles(AssetData.TaggedAssetBundles, Options);
625 Объявляет — FAssetData* NewData = new FAssetData(AssetData);
626 Записывает в NewData->TagsAndValues значение FAssetDataTagMapSharedView(MoveTemp(LocalTagsAndValues))
627 Записывает в NewData->TaggedAssetBundles значение MoveTemp(LocalAssetBundles)
628 Вызывает AssetsToAdd.Enqueue(NewData, ExistingData)
629 Объявляет — int32 OldNum = AssetsToAddNum.fetch_add(1, std::memory_order_relaxed);
630 Если (OldNum == QueueFlushLength)
632   Вызывает AssetsToAddNum.store(0, std::memory_order_relaxed)
637   Если (FlushQueueLock.TryLock())
639     Вызывает FlushQueue()
640     Вызывает FlushQueueLock.Unlock()
```

<a id="sym-1176118"></a>

## FAssetRegistryState::InitializeFromExisting::__anond736cbd50902

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 647 · function

```
FAssetRegistryState::InitializeFromExisting::__anond736cbd50902(int32 Index)
```

Лямбда AST · строки 647–649

```
646 Захват лямбды — [&ConditionalAddDuplicatedAssetToQueue]
648 Вызывает ConditionalAddDuplicatedAssetToQueue(Index)
```

<a id="sym-1176119"></a>

## FAssetRegistryState::InitializeFromExisting::__anond736cbd50a02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 735 · function

```
FAssetRegistryState::InitializeFromExisting::__anond736cbd50a02(FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InFlags, bool bDuplicate)
```

Лямбда AST · строки 735–746

```
731 Захват лямбды — [this, &DependsNodeMap, &ScriptPackages, TargetNode]
736 Объявляет — const FAssetIdentifier& Identifier = InDependency->GetIdentifier();
737 Если (DependsNodeMap.Find(Identifier) || ScriptPackages.Contains(Identifier))
740   Объявляет — FDependsNode* TargetDependency = CreateOrFindDependsNode(Identifier);
741   Вызывает TargetNode->SetIsDependencyListSorted(InCategory, false)
742   Вызывает TargetNode->AddDependency(TargetDependency, InCategory, InFlags)
743   Вызывает TargetDependency->SetIsReferencersSorted(false)
744   Вызывает TargetDependency->AddReferencer(TargetNode)
```

<a id="sym-1176120"></a>

## FAssetRegistryState::ConsumeExisting

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 756 · function

```
void FAssetRegistryState::ConsumeExisting(FAssetRegistryState && Consume,const FAssetRegistrySerializationOptions & Options,FAssetRegistryAppendResult * OutAppendResult)
```

AST · строки 756–957

```
761 Объявляет — TArray<FAssetData*> AssetsToDeallocate;
762 Перебор — for (FAssetData* AssetData : Consume.CachedAssets)
764   Если (CachedAssets.Find(FCachedAssetKey(AssetData)))
766     Вызывает AssetsToDeallocate.Add(AssetData)
767     Переходит к следующей итерации — continue;
770   Вызывает AddAssetData(AssetData)
771   Если (OutAppendResult)
773     Вызывает OutAppendResult->AddedAssets.Add(AssetData)
778 Объявляет — TArray<FAssetPackageData*> PackageDatasToDeallocate;
779 Перебор — for (const TPair<FName, FAssetPackageData*>& Pair : Consume.CachedPackageData)
781   Если (!Pair.Value)
783     Переходит к следующей итерации — continue;
785   Объявляет — FAssetPackageData*& ExistingData = CachedPackageData.FindOrAdd(Pair.Key);
786   Если (ExistingData)
788     Вызывает PackageDatasToDeallocate.Add(Pair.Value)
789     Переходит к следующей итерации — continue;
791   Записывает в ExistingData значение Pair.Value
792   Операция — NumPackageData++
798 Объявляет — TArray<FDependsNode*> NodesToDeallocate;
799 Объявляет — TMap<FDependsNode*, FDependsNode*> OldNodeToNewNode;
800 Вызывает OldNodeToNewNode.Reserve(Consume.CachedDependsNodes.Num())
801 Перебор — for (const TPair<FAssetIdentifier, FDependsNode*>& Pair : Consume.CachedDependsNodes)
803   Объявляет — FDependsNode* ConsumedNode = Pair.Value;
804   Объявляет — FDependsNode*& ExistingNode = CachedDependsNodes.FindOrAdd(Pair.Key);
805   Если (ExistingNode == nullptr)
807     Записывает в ExistingNode значение ConsumedNode
808     Операция — NumDependsNodes++
810   Иначе
812     Вызывает NodesToDeallocate.Add(ConsumedNode)
814   Вызывает OldNodeToNewNode.Add(ConsumedNode, ExistingNode)
821 Перебор — for (const TPair<FDependsNode*, FDependsNode*>& Pair : OldNodeToNewNode)
823   Объявляет — FDependsNode* OldSourceNode = Pair.Key;
824   Объявляет — FDependsNode* NewSourceNode = Pair.Value;
826   Если (NewSourceNode == OldSourceNode)
830     Вызывает OldSourceNode->IterateOverDependencies([OldSourceNode, &OldNodeToNewNode] (FDependsNode* OldTargetNode, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, bool bDuplicate) { if (!bDuplicate) { FDependsNode** NewTargetNode = OldNodeToNewNode.Find(OldTargetNode); if (NewTargetNode && *NewTargetNode != OldTargetNode) { (*NewTargetNode)->AddReferencer(OldSourceNode); } } })
845     Вызывает OldSourceNode->IterateOverReferencers([OldSourceNode, &OldNodeToNewNode] (FDependsNode* OldReferencer) { FDependsNode** NewReferencerPtr = OldNodeToNewNode.Find(OldReferencer); FDependsNode* NewReferencer = NewReferencerPtr ? *NewReferencerPtr : nullptr; if (NewReferencer && NewReferencer != OldReferencer) { // We have a remapped referencer and we need to add a dependency from the remapped version of that referencer // to OldSourceNode. We have to look up what kind of dependency to add from that old referencer. OldReferencer->IterateOverDependencies([OldSourceNode, NewReferencer]( FDependsNode* OldTargetOfOldRefencer, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, bool bDuplicate) { if (OldTargetOfOldRefencer == OldSourceNode) { NewReferencer->AddDependency(OldSourceNode, Category, Properties); } }); } })
870     Вызывает OldSourceNode->RemapLinks(OldNodeToNewNode)
875     Вызывает OldSourceNode->SetAllowShrinking(true)
876     Вызывает OldSourceNode->SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, true)
877     Вызывает OldSourceNode->SetIsReferencersSorted(true)
882 Перебор — for (FAssetData* Buffer : Consume.PreallocatedAssetDataBuffers)
884   Вызывает this->PreallocatedAssetDataBuffers.Add(Buffer)
886 Перебор — for (FDependsNode* Buffer : Consume.PreallocatedDependsNodeDataBuffers)
888   Вызывает this->PreallocatedDependsNodeDataBuffers.Add(Buffer)
890 Перебор — for (FAssetPackageData* Buffer : Consume.PreallocatedPackageDataBuffers)
892   Вызывает this->PreallocatedPackageDataBuffers.Add(Buffer)
896 Если (Consume.PreallocatedAssetDataBuffers.Num())
898   Вызывает Consume.PreallocatedAssetDataBuffers.Empty()
900 Иначе
902   Перебор — for (FAssetData* AssetData : AssetsToDeallocate)
904     Операция — delete AssetData
907 Записывает в Consume.NumAssets значение 0
909 Если (Consume.PreallocatedDependsNodeDataBuffers.Num())
911   Вызывает Consume.PreallocatedDependsNodeDataBuffers.Empty()
913   Перебор — for (FDependsNode* DependsNode : NodesToDeallocate)
915     Вызывает DependsNode->Empty()
918 Иначе
920   Перебор — for (FDependsNode* DependsNode : NodesToDeallocate)
922     Операция — delete DependsNode
925 Записывает в Consume.NumDependsNodes значение 0
927 Если (Consume.PreallocatedPackageDataBuffers.Num())
929   Вызывает Consume.PreallocatedPackageDataBuffers.Empty()
931 Иначе
933   Перебор — for (FAssetPackageData* AssetPackageData : PackageDatasToDeallocate)
935     Операция — delete AssetPackageData
938 Записывает в Consume.NumPackageData значение 0
941 Вызывает Consume.CachedAssetsByPackageName.Empty()
942 Вызывает Consume.CachedAssetsByPath.Empty()
943 Вызывает Consume.CachedAssetsByClass.Empty()
944 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
945   Вызывает Consume.CachedAssetsByTag.Empty()
946   Ветка препроцессора — #else
947     Вызывает Consume.CachedClassesByTag.Empty()
949 Вызывает Consume.CachedDependsNodes.Empty()
950 Вызывает Consume.CachedPackageData.Empty()
951 Ветка препроцессора — #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
952   Вызывает Consume.IndirectAssetDataArrays.Empty()
954 Вызывает Consume.CachedAssets.Empty()
956 Вызывает this->Shrink()
```

<a id="sym-1176121"></a>

## FAssetRegistryState::ConsumeExisting::__anond736cbd50b02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 835 · function

```
FAssetRegistryState::ConsumeExisting::__anond736cbd50b02(FDependsNode* OldTargetNode, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 835–844

```
830 Захват лямбды — [OldSourceNode, &OldNodeToNewNode]
836 Если (!bDuplicate)
838   Объявляет — FDependsNode** NewTargetNode = OldNodeToNewNode.Find(OldTargetNode);
839   Если (NewTargetNode && *NewTargetNode != OldTargetNode)
841     Вызывает (*NewTargetNode)->AddReferencer(OldSourceNode)
```

<a id="sym-1176122"></a>

## FAssetRegistryState::ConsumeExisting::__anond736cbd50c02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 847 · function

```
FAssetRegistryState::ConsumeExisting::__anond736cbd50c02(FDependsNode* OldReferencer)
```

Лямбда AST · строки 847–866

```
845 Захват лямбды — [OldSourceNode, &OldNodeToNewNode]
848 Объявляет — FDependsNode** NewReferencerPtr = OldNodeToNewNode.Find(OldReferencer);
849 Объявляет — FDependsNode* NewReferencer = NewReferencerPtr ? *NewReferencerPtr : nullptr;
850 Если (NewReferencer && NewReferencer != OldReferencer)
854   Вызывает OldReferencer->IterateOverDependencies([OldSourceNode, NewReferencer]( FDependsNode* OldTargetOfOldRefencer, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, bool bDuplicate) { if (OldTargetOfOldRefencer == OldSourceNode) { NewReferencer->AddDependency(OldSourceNode, Category, Properties); } })
```

<a id="sym-1176123"></a>

## FAssetRegistryState::ConsumeExisting::__anond736cbd50c02::__anond736cbd50d02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 859 · function

```
FAssetRegistryState::ConsumeExisting::__anond736cbd50c02::__anond736cbd50d02( FDependsNode* OldTargetOfOldRefencer, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 859–864

```
854 Захват лямбды — [OldSourceNode, NewReferencer]
860 Если (OldTargetOfOldRefencer == OldSourceNode)
862   Вызывает NewReferencer->AddDependency(OldSourceNode, Category, Properties)
```

<a id="sym-1176124"></a>

## FAssetRegistryState::PruneAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 959 · function

```
void FAssetRegistryState::PruneAssetData(const TSet<FName> & RequiredPackages,const TSet<FName> & RemovePackages,const FAssetRegistrySerializationOptions & Options)
```

AST · строки 959–963

```
962 Вызывает PruneAssetData(RequiredPackages, RemovePackages, TSet<int32>(), Options)
```

<a id="sym-1176125"></a>

## FAssetRegistryState::PruneAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 965 · function

```
void FAssetRegistryState::PruneAssetData(const TSet<FName> & RequiredPackages,const TSet<FName> & RemovePackages,const TSet<int32> ChunksToKeep,const FAssetRegistrySerializationOptions & Options)
```

AST · строки 965–974

```
968 Объявляет — FAssetRegistryPruneOptions PruneOptions;
969 Записывает в PruneOptions.RequiredPackages значение RequiredPackages
970 Записывает в PruneOptions.RemovePackages значение RemovePackages
971 Записывает в PruneOptions.ChunksToKeep значение ChunksToKeep
972 Записывает в PruneOptions.Options значение Options
973 Вызывает Prune(PruneOptions)
```

<a id="sym-1176126"></a>

## FAssetRegistryState::Prune

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 976 · function

```
void FAssetRegistryState::Prune(const FAssetRegistryPruneOptions & PruneOptions)
```

AST · строки 976–1277

```
978 Объявляет — const TSet<FName>& RequiredPackages = PruneOptions.RequiredPackages;
979 Объявляет — const TSet<FName>& RemovePackages = PruneOptions.RemovePackages;
980 Объявляет — const TSet<int32>& ChunksToKeep = PruneOptions.ChunksToKeep;
981 Объявляет — const FAssetRegistrySerializationOptions& Options = PruneOptions.Options;
983 Объявляет — const bool bIsFilteredByChunkId = ChunksToKeep.Num() != 0;
984 Объявляет — const bool bIsFilteredByRequiredPackages = RequiredPackages.Num() != 0;
985 Объявляет — const bool bIsFilteredByRemovedPackages = RemovePackages.Num() != 0;
987 Объявляет — TArray<FAssetData*> AllAssetData = CachedAssets.Array();
988 Объявляет — int32 NumAssetDatas = AllAssetData.Num();
989 Объявляет — int32 NumRemovedAssetDatas = 0;
991 Объявляет — TArray<int8> KeepAssetDataIndex;
992 Объявляет — TArray<FDependsNode*> AllDependsNodes;
997 Объявляет — TMap<FDependsNode*, FDependsNode*> RemapNodes;
999 Вызывает CachedDependsNodes.GenerateValueArray(AllDependsNodes)
1000 Вызывает KeepAssetDataIndex.SetNum(AllAssetData.Num())
1001 Вызывает RemapNodes.Reserve(AllDependsNodes.Num())
1002 Перебор — for (FDependsNode* DependsNode : AllDependsNodes)
1004   Вызывает RemapNodes.Add(DependsNode, nullptr)
1007 Вызывает ParallelFor(AllAssetData.Num(), [&AllAssetData, &KeepAssetDataIndex, &RemapNodes, &NumRemovedAssetDatas, this, &RequiredPackages, &RemovePackages, &ChunksToKeep, &Options, &PruneOptions, bIsFilteredByChunkId, bIsFilteredByRequiredPackages, bIsFilteredByRemovedPackages ] (int32 AssetDataIndex) { FAssetData* AssetData = AllAssetData[AssetDataIndex]; // Remove assets, and remove FDependsNode for removed assets. // Exception: if !bFilterDependenciesWithNoTags, then keep the FDependsNode of Assets that were removed // only due to having no tags. bool bKeepAssetData = true; bool bKeepDependsNode = true; if (bIsFilteredByChunkId && !AssetData->GetChunkIDs().ContainsByPredicate([&ChunksToKeep](int32 ChunkId) { return ChunksToKeep.Contains(ChunkId); })) { bKeepAssetData = false; bKeepDependsNode = false; } else if (bIsFilteredByRequiredPackages && !RequiredPackages.Contains(AssetData->PackageName)) { bKeepAssetData = false; bKeepDependsNode = false; } else if (bIsFilteredByRemovedPackages && RemovePackages.Contains(AssetData->PackageName)) { bKeepAssetData = false; bKeepDependsNode = false; } else if (Options.bFilterAssetDataWithNoTags && AssetData->TagsAndValues.Num() == 0 && !FPackageName::IsLocalizedPackage(WriteToString<256>(AssetData->PackageName)) && // TODO: Add a package flag for PKG_CookGenerator and check that here as well. !(AssetData->PackageFlags & PKG_CookGenerated)) { bKeepAssetData = false; bKeepDependsNode = !Options.bFilterDependenciesWithNoTags; } KeepAssetDataIndex[AssetDataIndex] = bKeepAssetData; NumRemovedAssetDatas += bKeepAssetData ? 0 : 1; if (bKeepDependsNode) { FDependsNode** DependsNodePtr = CachedDependsNodes.Find(AssetData->PackageName); // We are keeping this node, so set its remap node to itself. // Multiple assets can share the same dependsnode; keep the depends node if any of them say to keep it. // We write atomically to prevent a technical datarace from multiple writes to the same variable; it's not // an actual datarace because we always write the same value if we write anything at all. // AtomicStore_Relaxed only supports integer types, so we have to cast our pointer and value to an integertype. if (DependsNodePtr) { FDependsNode* DependsNode = *DependsNodePtr; FDependsNode*& TargetDependsNode = RemapNodes.FindChecked(DependsNode); FPlatformAtomics::AtomicStore_Relaxed((PTRINT*)&TargetDependsNode, (PTRINT)DependsNode); } FPrimaryAssetId PrimaryAssetId = AssetData->GetPrimaryAssetId(); if (PrimaryAssetId.IsValid()) { DependsNodePtr = CachedDependsNodes.Find(PrimaryAssetId); if (DependsNodePtr) { FDependsNode* DependsNode = *DependsNodePtr; FDependsNode*& TargetDependsNode = RemapNodes.FindChecked(DependsNode); FPlatformAtomics::AtomicStore_Relaxed((PTRINT*)&TargetDependsNode, (PTRINT)DependsNode); } } } })
1083 Объявляет — int32 MaxId = RemapNodes.GetMaxIndex();
1084 Вызывает ParallelFor(MaxId, [&RemapNodes, &Options, &PruneOptions](int32 Index) { FSetElementId SetId = FSetElementId::FromInteger(Index); if (!RemapNodes.IsValidId(SetId)) { return; } TPair<FDependsNode*, FDependsNode*>& RemapPair = RemapNodes.Get(SetId); FDependsNode* DependsNode = RemapPair.Key; FDependsNode*& RemapNode = RemapPair.Value; bool bKeepDependsNode = DependsNode == RemapNode; // kept DependsNodes map to themselves. const FAssetIdentifier& Id = DependsNode->GetIdentifier(); // bKeepDependsNode is initially the value false if the dependsnode does not correspond to an AssetData // (SearchableName, or it does not exist in AssetDatas) somehow. If it does correspond to an AssetData, // it is true if we decided to keep the package's DependsNode based on whether we kept the AssetData and on
			// some flags, in the loop above.
			// Override this initial value with some further type-specific rules for keeping or discarding DependsNode.

			if (Id.IsValue())
			{
				// SearchableName; KeepDependsNode is always initially false, set it instead to remove the
				// SearchableName depends node if and only if we're removing all SearchableName depends nodes. bKeepDependsNode = !Options.bFilterSearchableNames; } else if (Id.PrimaryAssetType.IsValid()) { const FPrimaryAssetId PrimaryAssetId = Id.GetPrimaryAssetId(); if (!PrimaryAssetId.IsValid()) { UE_LOGF(LogAssetRegistry, Warning, "FAssetRegistryState::Prune: Unknown type of DependsNode: %ls", *Id.ToString()); bKeepDependsNode = false; } else { // PrimaryAsset. bKeepDependsNode is false if it does not have an AssetData, or if we decided to // discard that AssetData above. Override this to additionally keep the asset if we are not // bRemoveDependenciesWithoutPackages or if it is in // RemoveDependenciesWithoutPackagesKeepPrimaryAssetTypes. bKeepDependsNode |= !PruneOptions.bRemoveDependenciesWithoutPackages || PruneOptions.RemoveDependenciesWithoutPackagesKeepPrimaryAssetTypes.Contains( PrimaryAssetId.PrimaryAssetType); } } else if (Id.IsPackage()) { // Package. bKeepDependsNode is false if the package does not have an AssetData, or if we decided to // discard above. Override for script packages, which do not have AssetDatas and which we always keep. bKeepDependsNode |= FPackageName::IsScriptPackage(WriteToString<256>(Id.PackageName)); } else if (!Id.PackageName.IsNone() && !Id.ObjectName.IsNone()) { // A DependsNode to an object within a package. Invalid, ignore it. bKeepDependsNode = false; } else { // Invalid depends node with all fields == NAME_None; remove it bKeepDependsNode = false; } RemapNode = bKeepDependsNode ? DependsNode : nullptr; })
1152 Объявляет — TMap<FDependsNode*, FDependsNode*> RedirectCache;
1153 Перебор — for (TPair<FDependsNode*, FDependsNode*>& RemapPair : RemapNodes)
1155   Если (!RemapPair.Value)
1157     Объявляет — FDependsNode* DependsNode = RemapPair.Key;
1158     Объявляет — FDependsNode* TargetNode = ResolveRedirector(DependsNode, CachedAssets, RedirectCache);
1159     Если (TargetNode != DependsNode)
1161       Объявляет — bool bKeepTargetNode = (RemapNodes.FindChecked(TargetNode) == TargetNode);
1162       Если (bKeepTargetNode)
1164         Записывает в RemapPair.Value значение TargetNode
1171 Объявляет — TArray<FAssetData*> RemovedAssetDatas;
1172 Вызывает RemovedAssetDatas.Reserve(NumRemovedAssetDatas)
1173 Цикл — for (int32 AssetDataIndex = 0; AssetDataIndex < NumAssetDatas; ++AssetDataIndex)
1175   Если (!KeepAssetDataIndex[AssetDataIndex])
1177     Вызывает RemovedAssetDatas.Add(AllAssetData[AssetDataIndex])
1180 Объявляет — TBitArray<> UnusedRemoveAssetData;
1181 Объявляет — TBitArray<> UnusedRemovedDependencyData;
1182 Вызывает RemoveAssetDatas(RemovedAssetDatas, false /* bRemoveDependencyData*/, UnusedRemoveAssetData, UnusedRemovedDependencyData)
1184 Объявляет — TMpscQueue<TPair<FDependsNode*, FDependsNode*>> ReferencersToAdd;
1185 Объявляет — TMpscQueue<FDependsNode*> PotentialOrphans;
1187 Вызывает ParallelFor(MaxId, [&RemapNodes, &ReferencersToAdd, &PotentialOrphans, &Options, &PruneOptions](int32 Index) { FSetElementId SetId = FSetElementId::FromInteger(Index); if (!RemapNodes.IsValidId(SetId)) { return; } TPair<FDependsNode*, FDependsNode*>& RemapPair = RemapNodes.Get(SetId); bool bKeepDependsNode = RemapPair.Key == RemapPair.Value; // kept DependsNodes map to themselves. if (bKeepDependsNode) { FDependsNode* DependsNode = RemapPair.Key; DependsNode->RemapDependencies( [DependsNode, &RemapNodes, &ReferencersToAdd, &PotentialOrphans] (FDependsNode* ExistingDependsNode) { FDependsNode* Remapped = RemapNodes.FindChecked(ExistingDependsNode); // Remapped == Existing: it's a keeper.
						// Remapped == nullptr: pruned and either not redirected or target is also pruned; remove it.
						if (Remapped != ExistingDependsNode && Remapped != nullptr)
						{
							// Remapped == some other node: Apply the remap.
							// 
							// Since we are adding Remapped to DependsNode->Dependencies, we also need to add
							// DependsNode to Remapped->Referencers; we have to do that after leaving the
							// ParallelFor to avoid data race on Remapped->Referencers.
							// 
							// We don't worry about removing the Referencer from ExistingDependsNode, because we // are deleting that node and do not plan to read its Referencers anymore. ReferencersToAdd.Enqueue(TPair<FDependsNode*, FDependsNode*>{ Remapped, DependsNode }); } return Remapped; }); DependsNode->RemapReferencers([&RemapNodes](FDependsNode* ExistingDependsNode) { // Drop references from deleted nodes, no need to handle remapping them. FDependsNode* Remapped = RemapNodes.FindChecked(ExistingDependsNode); if (Remapped == ExistingDependsNode) { return ExistingDependsNode; } return (FDependsNode*)nullptr; }); // Mark for remove any currently orphaned depends nodes. Wait until after ReferencersToAdd is // processed to decide whether they are orphaned, since ReferencersToAdd may add links to them. if (DependsNode->GetConnectionCount() == 0) { PotentialOrphans.Enqueue(DependsNode); } } })
1240 Объявляет — TPair<FDependsNode*, FDependsNode*> ReferencerPair;
1241 Цикл с условием — while (ReferencersToAdd.Dequeue(ReferencerPair))
1243   Вызывает ReferencerPair.Key->AddReferencer(ReferencerPair.Value)
1245 Объявляет — FDependsNode* Orphan;
1246 Цикл с условием — while (PotentialOrphans.Dequeue(Orphan))
1248   Если (Orphan->GetConnectionCount() == 0)
1250     Записывает в RemapNodes.FindChecked(Orphan) значение nullptr
1256 Перебор — for (TPair<FDependsNode*, FDependsNode*>& RemapPair : RemapNodes)
1258   Объявляет — bool bKeepDependsNode = RemapPair.Key == RemapPair.Value;
1259   Если (!bKeepDependsNode)
1261     Объявляет — FDependsNode* DependsNode = RemapPair.Key;
1262     Вызывает CachedDependsNodes.Remove(DependsNode->GetIdentifier())
1263     Операция — NumDependsNodes--
1266     Если (PreallocatedDependsNodeDataBuffers.Num() == 0)
1268       Операция — delete DependsNode
1270     Иначе
1272       Вызывает DependsNode->ClearDependencies()
1273       Вызывает DependsNode->ClearReferencers()
```

<a id="sym-1176127"></a>

## FAssetRegistryState::Prune::__anond736cbd50e02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1013 · function

```
FAssetRegistryState::Prune::__anond736cbd50e02(int32 AssetDataIndex)
```

Лямбда AST · строки 1013–1080

```
1008 Захват лямбды — [&AllAssetData, &KeepAssetDataIndex, &RemapNodes, &NumRemovedAssetDatas, this, &RequiredPackages, &RemovePackages, &ChunksToKeep, &Options, &PruneOptions, bIsFilteredByChunkId, bIsFilteredByRequiredPackages, bIsFilteredByRemovedPackages ]
1014 Объявляет — FAssetData* AssetData = AllAssetData[AssetDataIndex];
1018 Объявляет — bool bKeepAssetData = true;
1019 Объявляет — bool bKeepDependsNode = true;
1021 Если (bIsFilteredByChunkId && !AssetData->GetChunkIDs().ContainsByPredicate([&ChunksToKeep](int32 ChunkId) { return ChunksToKeep.Contains(ChunkId); }))
1027   Записывает в bKeepAssetData значение false
1028   Записывает в bKeepDependsNode значение false
1030 Иначе
1030   Если (bIsFilteredByRequiredPackages && !RequiredPackages.Contains(AssetData->PackageName))
1032     Записывает в bKeepAssetData значение false
1033     Записывает в bKeepDependsNode значение false
1035   Иначе
1035     Если (bIsFilteredByRemovedPackages && RemovePackages.Contains(AssetData->PackageName))
1037       Записывает в bKeepAssetData значение false
1038       Записывает в bKeepDependsNode значение false
1040     Иначе
1040       Если (Options.bFilterAssetDataWithNoTags && AssetData->TagsAndValues.Num() == 0 && !FPackageName::IsLocalizedPackage(WriteToString<256>(AssetData->PackageName)) && // TODO: Add a package flag for PKG_CookGenerator and check that here as well. !(AssetData->PackageFlags & PKG_CookGenerated))
1045         Записывает в bKeepAssetData значение false
1046         Записывает в bKeepDependsNode значение !Options.bFilterDependenciesWithNoTags
1049 Записывает в KeepAssetDataIndex[AssetDataIndex] значение bKeepAssetData
1050 Обновляет NumRemovedAssetDatas операцией += с bKeepAssetData ? 0 : 1
1052 Если (bKeepDependsNode)
1054   Объявляет — FDependsNode** DependsNodePtr = CachedDependsNodes.Find(AssetData->PackageName);
1060   Если (DependsNodePtr)
1062     Объявляет — FDependsNode* DependsNode = *DependsNodePtr;
1063     Объявляет — FDependsNode*& TargetDependsNode = RemapNodes.FindChecked(DependsNode);
1064     Вызывает FPlatformAtomics::AtomicStore_Relaxed((PTRINT*)&TargetDependsNode, (PTRINT)DependsNode)
1067   Объявляет — FPrimaryAssetId PrimaryAssetId = AssetData->GetPrimaryAssetId();
1068   Если (PrimaryAssetId.IsValid())
1070     Записывает в DependsNodePtr значение CachedDependsNodes.Find(PrimaryAssetId)
1071     Если (DependsNodePtr)
1073       Объявляет — FDependsNode* DependsNode = *DependsNodePtr;
1074       Объявляет — FDependsNode*& TargetDependsNode = RemapNodes.FindChecked(DependsNode);
1075       Вызывает FPlatformAtomics::AtomicStore_Relaxed((PTRINT*)&TargetDependsNode, (PTRINT)DependsNode)
```

<a id="sym-1176128"></a>

## FAssetRegistryState::Prune::__anond736cbd50e02::__anond736cbd50f02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1023 · function

```
FAssetRegistryState::Prune::__anond736cbd50e02::__anond736cbd50f02(int32 ChunkId)
```

Лямбда AST · строки 1023–1025

```
1022 Захват лямбды — [&ChunksToKeep]
1024 Возвращает ChunksToKeep.Contains(ChunkId)
```

<a id="sym-1176129"></a>

## FAssetRegistryState::Prune::__anond736cbd51002

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1085 · function

```
FAssetRegistryState::Prune::__anond736cbd51002(int32 Index)
```

Лямбда AST · строки 1085–1147

```
1084 Захват лямбды — [&RemapNodes, &Options, &PruneOptions]
1086 Объявляет — FSetElementId SetId = FSetElementId::FromInteger(Index);
1087 Если (!RemapNodes.IsValidId(SetId))
1089   Завершает вызов без значения
1091 Объявляет — TPair<FDependsNode*, FDependsNode*>& RemapPair = RemapNodes.Get(SetId);
1093 Объявляет — FDependsNode* DependsNode = RemapPair.Key;
1094 Объявляет — FDependsNode*& RemapNode = RemapPair.Value;
1095 Объявляет — bool bKeepDependsNode = DependsNode == RemapNode;
1096 Объявляет — const FAssetIdentifier& Id = DependsNode->GetIdentifier();
1104 Если (Id.IsValue())
1108   Записывает в bKeepDependsNode значение !Options.bFilterSearchableNames
1110 Иначе
1110   Если (Id.PrimaryAssetType.IsValid())
1112     Объявляет — const FPrimaryAssetId PrimaryAssetId = Id.GetPrimaryAssetId();
1113     Если (!PrimaryAssetId.IsValid())
1115       Вызывает UE_LOGF(LogAssetRegistry, Warning, "FAssetRegistryState::Prune: Unknown type of DependsNode: %ls", *Id.ToString())
1116       Записывает в bKeepDependsNode значение false
1118     Иначе
1124       Обновляет bKeepDependsNode операцией |= с !PruneOptions.bRemoveDependenciesWithoutPackages || PruneOptions.RemoveDependenciesWithoutPackagesKeepPrimaryAssetTypes.Contains( PrimaryAssetId.PrimaryAssetType)
1129   Иначе
1129     Если (Id.IsPackage())
1133       Обновляет bKeepDependsNode операцией |= с FPackageName::IsScriptPackage(WriteToString<256>(Id.PackageName))
1135     Иначе
1135       Если (!Id.PackageName.IsNone() && !Id.ObjectName.IsNone())
1138         Записывает в bKeepDependsNode значение false
1140       Иначе
1143         Записывает в bKeepDependsNode значение false
1146 Записывает в RemapNode значение bKeepDependsNode ? DependsNode : nullptr
```

<a id="sym-1176130"></a>

## FAssetRegistryState::Prune::__anond736cbd51102

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1188 · function

```
FAssetRegistryState::Prune::__anond736cbd51102(int32 Index)
```

Лямбда AST · строки 1188–1239

```
1187 Захват лямбды — [&RemapNodes, &ReferencersToAdd, &PotentialOrphans, &Options, &PruneOptions]
1189 Объявляет — FSetElementId SetId = FSetElementId::FromInteger(Index);
1190 Если (!RemapNodes.IsValidId(SetId))
1192   Завершает вызов без значения
1194 Объявляет — TPair<FDependsNode*, FDependsNode*>& RemapPair = RemapNodes.Get(SetId);
1195 Объявляет — bool bKeepDependsNode = RemapPair.Key == RemapPair.Value;
1196 Если (bKeepDependsNode)
1198   Объявляет — FDependsNode* DependsNode = RemapPair.Key;
1199   Вызывает DependsNode->RemapDependencies( [DependsNode, &RemapNodes, &ReferencersToAdd, &PotentialOrphans] (FDependsNode* ExistingDependsNode) { FDependsNode* Remapped = RemapNodes.FindChecked(ExistingDependsNode); // Remapped == Existing: it's a keeper.
						// Remapped == nullptr: pruned and either not redirected or target is also pruned; remove it.
						if (Remapped != ExistingDependsNode && Remapped != nullptr)
						{
							// Remapped == some other node: Apply the remap.
							// 
							// Since we are adding Remapped to DependsNode->Dependencies, we also need to add
							// DependsNode to Remapped->Referencers; we have to do that after leaving the
							// ParallelFor to avoid data race on Remapped->Referencers.
							// 
							// We don't worry about removing the Referencer from ExistingDependsNode, because we // are deleting that node and do not plan to read its Referencers anymore. ReferencersToAdd.Enqueue(TPair<FDependsNode*, FDependsNode*>{ Remapped, DependsNode }); } return Remapped; })
1221   Вызывает DependsNode->RemapReferencers([&RemapNodes](FDependsNode* ExistingDependsNode) { // Drop references from deleted nodes, no need to handle remapping them. FDependsNode* Remapped = RemapNodes.FindChecked(ExistingDependsNode); if (Remapped == ExistingDependsNode) { return ExistingDependsNode; } return (FDependsNode*)nullptr; })
1234   Если (DependsNode->GetConnectionCount() == 0)
1236     Вызывает PotentialOrphans.Enqueue(DependsNode)
```

<a id="sym-1176131"></a>

## FAssetRegistryState::Prune::__anond736cbd51102::__anond736cbd51202

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1202 · function

```
FAssetRegistryState::Prune::__anond736cbd51102::__anond736cbd51202(FDependsNode* ExistingDependsNode)
```

Лямбда AST · строки 1202–1220

```
1200 Захват лямбды — [DependsNode, &RemapNodes, &ReferencersToAdd, &PotentialOrphans]
1203 Объявляет — FDependsNode* Remapped = RemapNodes.FindChecked(ExistingDependsNode);
1207 Если (Remapped != ExistingDependsNode && Remapped != nullptr)
1217   Вызывает ReferencersToAdd.Enqueue(TPair<FDependsNode*, FDependsNode*>{ Remapped, DependsNode })
1219 Возвращает Remapped
```

<a id="sym-1176132"></a>

## FAssetRegistryState::Prune::__anond736cbd51102::__anond736cbd51302

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1222 · function

```
FAssetRegistryState::Prune::__anond736cbd51102::__anond736cbd51302(FDependsNode* ExistingDependsNode)
```

Лямбда AST · строки 1222–1230

```
1221 Захват лямбды — [&RemapNodes]
1224 Объявляет — FDependsNode* Remapped = RemapNodes.FindChecked(ExistingDependsNode);
1225 Если (Remapped == ExistingDependsNode)
1227   Возвращает ExistingDependsNode
1229 Возвращает (FDependsNode*)nullptr
```

<a id="sym-1176133"></a>

## FAssetRegistryState::HasAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1279 · function

```
bool FAssetRegistryState::HasAssets(const FName PackagePath,bool bSkipARFilteredAssets) const
```

AST · строки 1279–1295

```
1281 Объявляет — bool bHasAssets = false;
1282 Вызывает EnumerateAssetsByPackagePath(PackagePath, [this, bSkipARFilteredAssets, &bHasAssets](const FAssetData* AssetData) { if (AssetData && !IsPackageUnmountedAndFiltered(AssetData->PackageName) && (!bSkipARFilteredAssets || !UE::AssetRegistry::FFiltering::ShouldSkipAsset( AssetData->AssetClassPath, AssetData->PackageFlags))) { bHasAssets = true; return false; // Stop iterating } return true; // keep iterating })
1294 Возвращает bHasAssets
```

<a id="sym-1176134"></a>

## FAssetRegistryState::HasAssets::__anond736cbd51402

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1283 · function

```
FAssetRegistryState::HasAssets::__anond736cbd51402(const FAssetData* AssetData)
```

Лямбда AST · строки 1283–1293

```
1282 Захват лямбды — [this, bSkipARFilteredAssets, &bHasAssets]
1284 Если (AssetData && !IsPackageUnmountedAndFiltered(AssetData->PackageName) && (!bSkipARFilteredAssets || !UE::AssetRegistry::FFiltering::ShouldSkipAsset( AssetData->AssetClassPath, AssetData->PackageFlags)))
1289   Записывает в bHasAssets значение true
1290   Возвращает false
1292 Возвращает true
```

<a id="sym-1176135"></a>

## FAssetRegistryState::GetAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1297 · function

```
bool FAssetRegistryState::GetAssets(const FARCompiledFilter & Filter,const TSet<FName> & PackageNamesToSkip,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets) const
```

AST · строки 1297–1309

```
1300 Объявляет — const UE::AssetRegistry::EEnumerateAssetsFlags Flags = bSkipARFilteredAssets ? UE::AssetRegistry::EEnumerateAssetsFlags::None : UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets;
1303 Возвращает EnumerateAssets(Filter, PackageNamesToSkip, [&OutAssetData](const FAssetData& AssetData) { OutAssetData.Emplace(AssetData); return true; }, Flags)
```

<a id="sym-1176136"></a>

## FAssetRegistryState::GetAssets::__anond736cbd51502

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1304 · function

```
FAssetRegistryState::GetAssets::__anond736cbd51502(const FAssetData& AssetData)
```

Лямбда AST · строки 1304–1307

```
1303 Захват лямбды — [&OutAssetData]
1305 Вызывает OutAssetData.Emplace(AssetData)
1306 Возвращает true
```

<a id="sym-1176137"></a>

## UE::AssetRegistry::Private::DecideIntersectionMethod

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1314 · function

```
bool UE::AssetRegistry::Private::DecideIntersectionMethod(int32 PreviousSize,int32 FilterResultsSize,int32 FilterComplexity)
```

AST · строки 1314–1340

```
1318 Объявляет — constexpr uint64 TMapConstructionCost = 3;
1319 Объявляет — uint64 SmallSize;
1320 Объявляет — uint64 LargeSize;
1321 Если (PreviousSize < FilterResultsSize)
1323   Записывает в SmallSize значение (uint64)PreviousSize
1324   Записывает в LargeSize значение (uint64)FilterResultsSize
1326 Иначе
1328   Записывает в SmallSize значение (uint64)FilterResultsSize
1329   Записывает в LargeSize значение (uint64)PreviousSize
1331 Объявляет — uint64 ArrayCost = SmallSize * TMapConstructionCost + LargeSize;
1333 Объявляет — uint64 FilterCost = ((uint64)FilterComplexity) * ((uint64)PreviousSize);
1339 Возвращает FilterCost < ArrayCost
```

<a id="sym-1176138"></a>

## UE::AssetRegistry::Private::ArrayIntersection

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1342 · function

```
void UE::AssetRegistry::Private::ArrayIntersection(TArray<const FAssetData * > & InOutResults,TConstArrayView<TConstArrayView<const FAssetData * >> Matches,int32 TotalMatches)
```

AST · строки 1342–1387

```
1345 Если (InOutResults.Num() < TotalMatches)
1347   Объявляет — TMap<const FAssetData*, bool> Exists;
1348   Вызывает Exists.Reserve(InOutResults.Num())
1349   Перебор — for (const FAssetData* Result : InOutResults)
1351     Вызывает Exists.Add(Result, false)
1353   Вызывает InOutResults.Empty()
1354   Перебор — for (TConstArrayView<const FAssetData*> Assets : Matches)
1356     Перебор — for (const FAssetData* Asset : Assets)
1358       Объявляет — bool* Result = Exists.Find(Asset);
1359       Если (Result && !(*Result) // If there are duplicates of an Asset in multiple elements of Matches, // only add the first one )
1364         Записывает в *Result значение true
1365         Вызывает InOutResults.Add(Asset)
1370 Иначе
1372   Объявляет — TSet<const FAssetData*> Exists;
1373   Вызывает Exists.Reserve(TotalMatches)
1374   Перебор — for (TConstArrayView<const FAssetData*> Assets : Matches)
1376     Перебор — for (const FAssetData* Asset : Assets)
1378       Вызывает Exists.Add(Asset)
1382   Вызывает InOutResults.RemoveAllSwap([&Exists](const FAssetData* Asset) { return !Exists.Contains(Asset); })
```

<a id="sym-1176139"></a>

## UE::AssetRegistry::Private::ArrayIntersection::__anond736cbd51602

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1383 · function

```
UE::AssetRegistry::Private::ArrayIntersection::__anond736cbd51602(const FAssetData* Asset)
```

Лямбда AST · строки 1383–1385

```
1382 Захват лямбды — [&Exists]
1384 Возвращает !Exists.Contains(Asset)
```

<a id="sym-1176140"></a>

## UE::AssetRegistry::Private::ArrayIntersection

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1390 · function

```
void UE::AssetRegistry::Private::ArrayIntersection(TArray<const FAssetData * > & InOutResults,TConstArrayView<TConstArrayView<FAssetDataPtrIndex>> Matches,int32 TotalMatches,const FAssetDataMap & CachedAssets)
```

AST · строки 1390–1437

```
1394 Если (InOutResults.Num() < TotalMatches)
1396   Объявляет — TMap<const FAssetData*, bool> Exists;
1397   Вызывает Exists.Reserve(InOutResults.Num())
1398   Перебор — for (const FAssetData* Result : InOutResults)
1400     Вызывает Exists.Add(Result, false)
1402   Вызывает InOutResults.Empty()
1403   Перебор — for (TConstArrayView<FAssetDataPtrIndex> Assets : Matches)
1405     Перебор — for (FAssetDataPtrIndex AssetIndex: Assets)
1407       Объявляет — const FAssetData* Asset = CachedAssets[AssetIndex];
1408       Объявляет — bool* Result = Exists.Find(Asset);
1409       Если (Result && !(*Result) // If there are duplicates of an Asset in multiple elements of Matches, // only add the first one )
1414         Записывает в *Result значение true
1415         Вызывает InOutResults.Add(Asset)
1420 Иначе
1422   Объявляет — TSet<const FAssetData*> Exists;
1423   Вызывает Exists.Reserve(TotalMatches)
1424   Перебор — for (TConstArrayView<FAssetDataPtrIndex> Assets : Matches)
1426     Перебор — for (FAssetDataPtrIndex AssetIndex : Assets)
1428       Вызывает Exists.Add(CachedAssets[AssetIndex])
1432   Вызывает InOutResults.RemoveAllSwap([&Exists](const FAssetData* Asset) { return !Exists.Contains(Asset); })
```

<a id="sym-1176141"></a>

## UE::AssetRegistry::Private::ArrayIntersection::__anond736cbd51702

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1433 · function

```
UE::AssetRegistry::Private::ArrayIntersection::__anond736cbd51702(const FAssetData* Asset)
```

Лямбда AST · строки 1433–1435

```
1432 Захват лямбды — [&Exists]
1434 Возвращает !Exists.Contains(Asset)
```

<a id="sym-1176142"></a>

## UE::AssetRegistry::Private::FilterAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1441 · function

```
void UE::AssetRegistry::Private::FilterAssets(TArray<const FAssetData * > & InOutResults,const TMap<KeyType,ArrayType> & AccelerationMap,const TSet<KeyType> & Keys,CallbackType && FunctionToKeepAsset,int32 FilterComplexity,const FAssetDataMap & CachedAssets)
```

AST · строки 1441–1507

```
1444 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1445   Объявляет — TArray<TConstArrayView<const FAssetData*>, TInlineAllocator<10>> Matches;
1446   Ветка препроцессора — #else
1447     Объявляет — TArray<TConstArrayView<FAssetDataPtrIndex>, TInlineAllocator<10>> Matches;
1449 Вызывает Matches.Reserve(Keys.Num())
1450 Объявляет — uint32 TotalMatches = 0;
1452 Перебор — for (const KeyType& Key : Keys)
1454   Если (const ArrayType* Assets = AccelerationMap.Find(Key))
1456     Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1457       Объявляет — const FAssetData** AssetPtr = const_cast<const FAssetData**>(Assets->GetData());
1458       Вызывает Matches.Add(TConstArrayView<const FAssetData*>(AssetPtr, Assets->Num()))
1459       Ветка препроцессора — #else
1460         Объявляет — FAssetDataPtrIndex* AssetPtr = const_cast<FAssetDataPtrIndex*>(Assets->GetData());
1461         Вызывает Matches.Add(TConstArrayView<FAssetDataPtrIndex>(AssetPtr, Assets->Num()))
1463     Обновляет TotalMatches операцией += с Assets->Num()
1469 Если (InOutResults.IsEmpty())
1472   Вызывает InOutResults.Reserve(TotalMatches)
1473   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1474     Перебор — for (TConstArrayView<const FAssetData*> Assets : Matches)
1476       Вызывает InOutResults.Append(Assets)
1478     Ветка препроцессора — #else
1479       Перебор — for (TConstArrayView<FAssetDataPtrIndex> Assets : Matches)
1481         Перебор — for (FAssetDataPtrIndex AssetIndex : Assets)
1483           Вызывает InOutResults.Add(CachedAssets[AssetIndex])
1488 Иначе
1490   Объявляет — bool bUseFiltering = DecideIntersectionMethod(InOutResults.Num(), TotalMatches, FilterComplexity);
1491   Если (bUseFiltering)
1493     Вызывает InOutResults.RemoveAllSwap([&FunctionToKeepAsset](const FAssetData* AssetData) { return !FunctionToKeepAsset(AssetData); })
1498   Иначе
1500     Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1501       Вызывает ArrayIntersection(InOutResults, TConstArrayView<TConstArrayView<const FAssetData*>>(Matches), TotalMatches)
1502       Ветка препроцессора — #else
1503         Вызывает ArrayIntersection(InOutResults, TConstArrayView<TConstArrayView<FAssetDataPtrIndex>>(Matches), TotalMatches, CachedAssets)
```

<a id="sym-1176143"></a>

## UE::AssetRegistry::Private::FilterAssets::__anond736cbd51802

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1494 · function

```
UE::AssetRegistry::Private::FilterAssets::__anond736cbd51802(const FAssetData* AssetData)
```

Лямбда AST · строки 1494–1496

```
1493 Захват лямбды — [&FunctionToKeepAsset]
1495 Возвращает !FunctionToKeepAsset(AssetData)
```

<a id="sym-1176144"></a>

## UE::AssetRegistry::Private::FilterAssetsByPackageName

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1511 · function

```
void UE::AssetRegistry::Private::FilterAssetsByPackageName(TArray<const FAssetData * > & InOutResults,const FAssetPackageNameMap & AccelerationMap,const TSet<FName> & Keys,CallbackType && FunctionToKeepAsset,int32 FilterComplexity,const FAssetDataMap & CachedAssets)
```

AST · строки 1511–1559

```
1517 Объявляет — TArray<TConstArrayView<FAssetDataPtrIndex>, TInlineAllocator<10>> Matches;
1518 Вызывает Matches.Reserve(Keys.Num())
1519 Объявляет — uint32 TotalMatches = 0;
1521 Перебор — for (const FName& Key : Keys)
1523   Если (TOptional<TConstArrayView<FAssetDataPtrIndex>> Array = AccelerationMap.Find(Key))
1525     Вызывает Matches.Add(*Array)
1526     Обновляет TotalMatches операцией += с Array->Num()
1532 Если (InOutResults.IsEmpty())
1535   Вызывает InOutResults.Reserve(TotalMatches)
1536   Перебор — for (TConstArrayView<FAssetDataPtrIndex> Assets : Matches)
1538     Перебор — for (FAssetDataPtrIndex AssetIndex : Assets)
1540       Вызывает InOutResults.Add(CachedAssets[AssetIndex])
1544 Иначе
1546   Объявляет — bool bUseFiltering = DecideIntersectionMethod(InOutResults.Num(), TotalMatches, FilterComplexity);
1547   Если (bUseFiltering)
1549     Вызывает InOutResults.RemoveAllSwap([&FunctionToKeepAsset](const FAssetData* AssetData) { return !FunctionToKeepAsset(AssetData); })
1554   Иначе
1556     Вызывает ArrayIntersection(InOutResults, TConstArrayView<TConstArrayView<FAssetDataPtrIndex>>(Matches), TotalMatches, CachedAssets)
```

<a id="sym-1176145"></a>

## UE::AssetRegistry::Private::FilterAssetsByPackageName::__anond736cbd51902

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1550 · function

```
UE::AssetRegistry::Private::FilterAssetsByPackageName::__anond736cbd51902(const FAssetData* AssetData)
```

Лямбда AST · строки 1550–1552

```
1549 Захват лямбды — [&FunctionToKeepAsset]
1551 Возвращает !FunctionToKeepAsset(AssetData)
```

<a id="sym-1176146"></a>

## UE::AssetRegistry::Private::FilterAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1563 · function

```
void UE::AssetRegistry::Private::FilterAssets(TArray<const FAssetData * > & InOutResults,const UE::AssetRegistry::Private::FAssetDataMap & AccelerationMap,const TSet<FSoftObjectPath> & Keys,CallbackType && FunctionToKeepAsset,int32 FilterComplexity)
```

AST · строки 1563–1601

```
1567 Объявляет — TArray<const FAssetData*, TInlineAllocator<10>> Matches;
1568 Вызывает Matches.Reserve(Keys.Num())
1570 Перебор — for (const FSoftObjectPath& Key : Keys)
1572   Если (FAssetData* const* AssetDataPtr = AccelerationMap.Find(UE::AssetRegistry::Private::FCachedAssetKey(Key)))
1574     Вызывает Matches.Add(*AssetDataPtr)
1579 Если (InOutResults.IsEmpty())
1582   Записывает в InOutResults значение MoveTemp(Matches)
1584 Иначе
1586   Объявляет — bool bUseFiltering = DecideIntersectionMethod(InOutResults.Num(), Matches.Num(), FilterComplexity);
1587   Если (bUseFiltering)
1589     Вызывает InOutResults.RemoveAllSwap([&FunctionToKeepAsset](const FAssetData* AssetData) { return !FunctionToKeepAsset(AssetData); })
1594   Иначе
1596     Объявляет — TConstArrayView<const FAssetData*> ArrayView(Matches);
1597     Объявляет — TConstArrayView<TConstArrayView<const FAssetData*>> ArrayViewOfArrayViews(&ArrayView, 1);
1598     Вызывает ArrayIntersection(InOutResults, ArrayViewOfArrayViews, Matches.Num())
```

<a id="sym-1176147"></a>

## UE::AssetRegistry::Private::FilterAssets::__anond736cbd51a02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1590 · function

```
UE::AssetRegistry::Private::FilterAssets::__anond736cbd51a02(const FAssetData* AssetData)
```

Лямбда AST · строки 1590–1592

```
1589 Захват лямбды — [&FunctionToKeepAsset]
1591 Возвращает !FunctionToKeepAsset(AssetData)
```

<a id="sym-1176148"></a>

## UE::AssetRegistry::Private::AssetDataMatchesTag

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1603 · function

```
bool UE::AssetRegistry::Private::AssetDataMatchesTag(const FAssetData * AssetData,FName TagName,const TOptional<FString> & TagValue)
```

AST · строки 1603–1617

```
1605 Если (!AssetData)
1607   Возвращает false
1609 Если (!TagValue.IsSet())
1611   Возвращает AssetData->TagsAndValues.Contains(TagName)
1613 Иначе
1615   Возвращает AssetData->TagsAndValues.ContainsKeyValue(TagName, TagValue.GetValue())
```

<a id="sym-1176149"></a>

## UE::AssetRegistry::Private::FilterAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1620 · function

```
void UE::AssetRegistry::Private::FilterAssets(TArray<const FAssetData * > & InOutResults,const AccelerationMapType & AccelerationMap,const TMultiMap<FName,TOptional<FString>> & TagsAndValues,CallbackType && FunctionToKeepAsset,int32 FilterComplexity,const FAssetDataMap & CachedAssets)
```

AST с фрагментами · строки 1620–1718

```
1625 Операция — using AccelerationMapValueTypePtr = decltype(AccelerationMap.Find(FName()));
1626 Операция — struct FMatchData { FName TagName; const TOptional<FString>* TagValuePtr; AccelerationMapValueTypePtr AssetsWithTag; }
1633 Объявляет — TArray<FMatchData, TInlineAllocator<10>> Matches;
1634 Вызывает Matches.Reserve(TagsAndValues.Num())
1635 Объявляет — uint32 EstimateOfTotalMatches = 0;
1637 Перебор — for (const TPair<FName, TOptional<FString>>& TagPair : TagsAndValues)
1639   Объявляет — AccelerationMapValueTypePtr AssetsWithTag = AccelerationMap.Find(TagPair.Key);
1640   Если (AssetsWithTag)
1642     Вызывает Matches.Add({ TagPair.Key, &TagPair.Value, AssetsWithTag })
1643     Обновляет EstimateOfTotalMatches операцией += с AssetsWithTag->Num()
1647 Если (InOutResults.IsEmpty())
1650   Перебор — for (FMatchData& MatchData : Matches)
1652     Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1653       Перебор — for (FAssetData* AssetData : *MatchData.AssetsWithTag)
1655         Операция — #else
1656         Перебор — for (FAssetDataPtrIndex AssetIndex : *MatchData.AssetsWithTag)
1658           Объявляет — FAssetData* AssetData = CachedAssets[AssetIndex];
1659           Операция — #endif
1660           Если (AssetDataMatchesTag(AssetData, MatchData.TagName, *MatchData.TagValuePtr))
1662             Вызывает InOutResults.Add(AssetData)
1667       Вызывает Algo::Sort(InOutResults)
1668       Вызывает InOutResults.SetNum(Algo::Unique(InOutResults))
1670   Операция — else { bool bUseFiltering = DecideIntersectionMethod(InOutResults.Num(), EstimateOfTotalMatches, FilterComplexity)
1673   Если (bUseFiltering)
1675     Вызывает InOutResults.RemoveAllSwap([&FunctionToKeepAsset](const FAssetData* AssetData) { return !FunctionToKeepAsset(AssetData); })
1680   Иначе
1682     Объявляет — TArray<TArray<const FAssetData*>, TInlineAllocator<10>> MatchArrays;
1683     Вызывает MatchArrays.Reserve(Matches.Num())
1685     Объявляет — int32 TotalMatches = 0;
1686     Перебор — for (FMatchData& MatchData : Matches)
1688       Объявляет — TArray<const FAssetData*>& MatchArray = MatchArrays.Emplace_GetRef();
1689       Вызывает MatchArray.Reserve(MatchData.AssetsWithTag->Num())
1690       Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1691         Перебор — for (FAssetData* AssetData : *MatchData.AssetsWithTag)
1693           Операция — #else
1694           Перебор — for (FAssetDataPtrIndex AssetIndex : *MatchData.AssetsWithTag)
1696             Объявляет — FAssetData* AssetData = CachedAssets[AssetIndex];
1697             Операция — #endif
1698             Если (AssetDataMatchesTag(AssetData, MatchData.TagName, *MatchData.TagValuePtr))
1700               Вызывает MatchArray.Add(AssetData)
1701               Операция — ++TotalMatches
1707         Объявляет — TArray<TConstArrayView<const FAssetData*>, TInlineAllocator<10>> ArrayViewMatches;
1708         Вызывает ArrayViewMatches.Reserve(MatchArrays.Num())
1709         Перебор — for (TArray<const FAssetData*>& MatchesElement : MatchArrays)
1711           Вызывает ArrayViewMatches.Emplace(MatchesElement)
1715         Вызывает ArrayIntersection(InOutResults, ArrayViewMatches, TotalMatches)
```

<a id="sym-1176150"></a>

## UE::AssetRegistry::Private::FilterAssets::__anond736cbd51b02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1676 · function

```
UE::AssetRegistry::Private::FilterAssets::__anond736cbd51b02(const FAssetData* AssetData)
```

Лямбда AST · строки 1676–1678

```
1675 Захват лямбды — [&FunctionToKeepAsset]
1677 Возвращает !FunctionToKeepAsset(AssetData)
```

<a id="sym-1176151"></a>

## UE::AssetRegistry::Private::FilterAssetsByCachedClassesByTag

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1722 · function

```
void UE::AssetRegistry::Private::FilterAssetsByCachedClassesByTag(TArray<const FAssetData * > & InOutResults,const TMap<FName,TSet<FTopLevelAssetPath>> & CachedClassesByTag,const TMap<FTopLevelAssetPath,TArray<FAssetData * >> & CachedAssetsByClass,const TMultiMap<FName,TOptional<FString>> & TagsAndValues,CallbackType && FunctionToKeepAsset,int32 FilterComplexity,const FAssetDataMap & CachedAssets)
```

AST · строки 1722–1813

```
1733 Объявляет — TArray<TArray<const FAssetData*>, TInlineAllocator<10>> Matches;
1734 Вызывает Matches.Reserve(TagsAndValues.Num())
1735 Объявляет — uint32 TotalMatches = 0;
1737 Перебор — for (const TPair<FName, TOptional<FString>>& TagPair : TagsAndValues)
1739   Объявляет — TArray<const FAssetData*>& Results = Matches.Emplace_GetRef();
1744   Если (const TSet<FTopLevelAssetPath>* TagClasses = CachedClassesByTag.Find(TagPair.Key))
1746     Перебор — for (const FTopLevelAssetPath& ClassPath : *TagClasses)
1748       Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1749         Если (const TArray<FAssetData*>* ClassAssets = CachedAssetsByClass.Find(ClassPath))
1751           Вызывает Results.Append(*ClassAssets)
1753         Ветка препроцессора — #else
1754           Если (const TArray<FAssetDataPtrIndex>* ClassAssets = CachedAssetsByClass.Find(ClassPath))
1756             Вызывает Results.Reserve(Results.Num() + ClassAssets->Num())
1757             Перебор — for (FAssetDataPtrIndex Index : *ClassAssets)
1759               Вызывает Results.Add(CachedAssets[Index])
1766   Цикл — for (TArray<const FAssetData*>::TIterator Iter(Results); Iter; ++Iter)
1768     Объявляет — const FAssetData* AssetData = *Iter;
1769     Если (!AssetDataMatchesTag(AssetData, TagPair.Key, TagPair.Value))
1771       Вызывает Iter.RemoveCurrentSwap()
1774   Обновляет TotalMatches операцией += с Results.Num()
1777 Если (InOutResults.IsEmpty())
1780   Вызывает InOutResults.Reserve(TotalMatches)
1781   Перебор — for (TArray<const FAssetData*>& Assets : Matches)
1783     Вызывает InOutResults.Append(Assets)
1786   Вызывает Algo::Sort(InOutResults)
1787   Вызывает InOutResults.SetNum(Algo::Unique(InOutResults))
1789 Иначе
1791   Объявляет — bool bUseFiltering = DecideIntersectionMethod(InOutResults.Num(), TotalMatches, FilterComplexity);
1792   Если (bUseFiltering)
1794     Вызывает InOutResults.RemoveAllSwap([&FunctionToKeepAsset](const FAssetData* AssetData) { return !FunctionToKeepAsset(AssetData); })
1799   Иначе
1802     Объявляет — TArray<TConstArrayView<const FAssetData*>, TInlineAllocator<10>> ArrayViewMatches;
1803     Вызывает ArrayViewMatches.Reserve(Matches.Num())
1804     Перебор — for (TArray<const FAssetData*>& MatchesElement : Matches)
1806       Вызывает ArrayViewMatches.Emplace(MatchesElement)
1810     Вызывает ArrayIntersection(InOutResults, ArrayViewMatches, TotalMatches)
```

<a id="sym-1176152"></a>

## UE::AssetRegistry::Private::FilterAssetsByCachedClassesByTag::__anond736cbd51c02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1795 · function

```
UE::AssetRegistry::Private::FilterAssetsByCachedClassesByTag::__anond736cbd51c02(const FAssetData* AssetData)
```

Лямбда AST · строки 1795–1797

```
1794 Захват лямбды — [&FunctionToKeepAsset]
1796 Возвращает !FunctionToKeepAsset(AssetData)
```

<a id="sym-1176153"></a>

## FAssetRegistryState::EnumerateAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1818 · function

```
bool FAssetRegistryState::EnumerateAssets(const FARCompiledFilter & Filter,const TSet<FName> & PackageNamesToSkip,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

Текст тела в диапазоне Ctags · строки 1818–2024

```
1821 Строка реализации — using namespace UE::AssetRegistry::Private;
1824 Условие в исходнике — if (Filter.IsEmpty() || !IsFilterValid(Filter))
1826 Возвращает — return false;
1829 Строка реализации — const uint32 FilterWithoutPackageFlags = Filter.WithoutPackageFlags;
1830 Строка реализации — const uint32 FilterWithPackageFlags = Filter.WithPackageFlags;
1831 Строка реализации — auto ShouldSkipAssetData =
1832 Строка реализации — [this, &PackageNamesToSkip, InEnumerateFlags, FilterWithoutPackageFlags, FilterWithPackageFlags]
1833 Строка реализации — (const FAssetData* AssetData)
1835 Условие в исходнике — if (PackageNamesToSkip.Contains(AssetData->PackageName) |			//-V792
1836 Строка реализации — AssetData->HasAnyPackageFlags(FilterWithoutPackageFlags) |
1837 Строка реализации — !AssetData->HasAllPackageFlags(FilterWithPackageFlags))
1839 Возвращает — return true;
1842 Условие в исходнике — if (!EnumHasAnyFlags(InEnumerateFlags, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnmountedPaths)
1843 Строка реализации — && IsPackageUnmountedAndFiltered(AssetData->PackageName))
1845 Возвращает — return true;
1848 Возвращает — return (!EnumHasAnyFlags(InEnumerateFlags,
1849 Строка реализации — UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets)
1850 Строка реализации — && UE::AssetRegistry::FFiltering::ShouldSkipAsset(AssetData->AssetClassPath, AssetData->PackageFlags));
1861 Строка реализации — TArray<const FAssetData*> AccumulatedResults;
1863 Условие в исходнике — if (Filter.SoftObjectPaths.Num() > 0)
1865 Строка реализации — FilterAssets(AccumulatedResults, CachedAssets, Filter.SoftObjectPaths,
1866 Строка реализации — [&Filter](const FAssetData* AssetData)
1868 Возвращает — return Filter.SoftObjectPaths.Contains(AssetData->GetSoftObjectPath());
1869 Строка реализации — },
1870 Строка реализации — Filter.SoftObjectPaths.Num());
1871 Условие в исходнике — if (AccumulatedResults.IsEmpty())
1873 Возвращает — return true;
1877 Условие в исходнике — if (Filter.PackageNames.Num() > 0)
1879 Директива препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
1880 Строка реализации — FilterAssets(
1881 Директива препроцессора — #else
1882 Строка реализации — FilterAssetsByPackageName(
1883 Директива препроцессора — #endif
1884 Строка реализации — AccumulatedResults, CachedAssetsByPackageName, Filter.PackageNames,
1885 Строка реализации — [&Filter](const FAssetData* AssetData)
1887 Возвращает — return Filter.PackageNames.Contains(AssetData->PackageName);
1888 Строка реализации — },
1889 Строка реализации — Filter.PackageNames.Num(), CachedAssets);
1890 Условие в исходнике — if (AccumulatedResults.IsEmpty())
1892 Возвращает — return true;
1896 Условие в исходнике — if (Filter.PackagePaths.Num() > 0)
1898 Строка реализации — FilterAssets(AccumulatedResults, CachedAssetsByPath, Filter.PackagePaths,
1899 Строка реализации — [&Filter](const FAssetData* AssetData)
1901 Возвращает — return Filter.PackagePaths.Contains(AssetData->PackagePath);
1902 Строка реализации — },
1903 Строка реализации — Filter.PackagePaths.Num(), CachedAssets);
1904 Условие в исходнике — if (AccumulatedResults.IsEmpty())
1906 Возвращает — return true;
1910 Условие в исходнике — if (Filter.TagsAndValues.Num() > 0)
1912 Директива препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
1913 Строка реализации — FilterAssets(AccumulatedResults, CachedAssetsByTag,
1914 Директива препроцессора — #else
1915 Строка реализации — FilterAssetsByCachedClassesByTag(AccumulatedResults, CachedClassesByTag, CachedAssetsByClass,
1916 Директива препроцессора — #endif
1917 Строка реализации — Filter.TagsAndValues,
1918 Строка реализации — [&Filter](const FAssetData* AssetData)
1920 Цикл — for (const TPair<FName, TOptional<FString>>& TagPair : Filter.TagsAndValues)
1922 Условие в исходнике — if (AssetDataMatchesTag(AssetData, TagPair.Key, TagPair.Value))
1924 Возвращает — return true; // keep
1927 Возвращает — return false; // remove
1928 Строка реализации — },
1929 Строка реализации — Filter.TagsAndValues.Num(), CachedAssets);
1930 Условие в исходнике — if (AccumulatedResults.IsEmpty())
1932 Возвращает — return true;
1936 Условие в исходнике — if (Filter.ClassPaths.Num() > 0)
1938 Строка реализации — FilterAssets(AccumulatedResults, CachedAssetsByClass, Filter.ClassPaths,
1939 Строка реализации — [&Filter](const FAssetData* AssetData)
1941 Возвращает — return Filter.ClassPaths.Contains(AssetData->AssetClassPath);
1942 Строка реализации — },
1943 Строка реализации — Filter.ClassPaths.Num(), CachedAssets);
1944 Условие в исходнике — if (AccumulatedResults.IsEmpty())
1946 Возвращает — return true;
1952 Условие в исходнике — if (AccumulatedResults.IsEmpty())
1954 Строка реализации — AccumulatedResults.Reserve(CachedAssets.Num());
1955 Цикл — for (const FAssetData* AssetData : CachedAssets)
1957 Строка реализации — AccumulatedResults.Add(AssetData);
1963 Директива препроцессора — #if WITH_ENGINE && WITH_EDITOR
1968 Строка реализации — constexpr int32 ChecksPerCacheLine = PLATFORM_CACHE_LINE_SIZE / sizeof(bool);
1969 Условие в исходнике — if (IsInGameThread() && AccumulatedResults.Num() >= ChecksPerCacheLine)
1972 Строка реализации — UE::AssetRegistry::FFiltering::InitializeShouldSkipAsset();
1974 Строка реализации — TArray<bool, TAlignedHeapAllocator<PLATFORM_CACHE_LINE_SIZE>> ShouldSkip;
1975 Строка реализации — ShouldSkip.SetNum(AccumulatedResults.Num());
1977 Строка реализации — const int32 CacheLineBatches = FMath::DivideAndRoundUp(AccumulatedResults.Num(), ChecksPerCacheLine);
1979 Строка реализации — ParallelFor(CacheLineBatches, [&ShouldSkipAssetData, &AccumulatedResults, &ShouldSkip](int32 CacheLineIndex)
1981 Строка реализации — const int32 CacheLineOffset = CacheLineIndex * ChecksPerCacheLine;
1982 Цикл — for (int32 CheckIndex = 0; CheckIndex < ChecksPerCacheLine; ++CheckIndex)
1984 Строка реализации — const int32 AccumulatedResultsIndex = CacheLineOffset + CheckIndex;
1985 Условие в исходнике — if (AccumulatedResultsIndex < AccumulatedResults.Num())
1987 Строка реализации — ShouldSkip[AccumulatedResultsIndex] = ShouldSkipAssetData(AccumulatedResults[AccumulatedResultsIndex]);
1990 Строка реализации — });
1992 Цикл — for (int32 Index = 0; Index < AccumulatedResults.Num(); ++Index)
1994 Условие в исходнике — if (ShouldSkip[Index])
1996 Строка реализации — continue;
1998 Строка реализации — const FAssetData* AssetData = AccumulatedResults[Index];
1999 Строка реализации — bool bContinueFiltering = Callback(*AssetData);
2000 Условие в исходнике — if (!bContinueFiltering)
2002 Возвращает — return true;
2006 Альтернативная ветвь — else
2007 Директива препроцессора — #endif
2009 Цикл — for (const FAssetData* AssetData : AccumulatedResults)
2011 Условие в исходнике — if (ShouldSkipAssetData(AssetData))
2013 Строка реализации — continue;
2015 Строка реализации — bool bContinueFiltering = Callback(*AssetData);
2016 Условие в исходнике — if (!bContinueFiltering)
2018 Возвращает — return true;
2023 Возвращает — return true;
```

<a id="sym-1176154"></a>

## FAssetRegistryState::EnumerateAssets::__anond736cbd51d02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1834 · function

```
FAssetRegistryState::EnumerateAssets::__anond736cbd51d02(const FAssetData* AssetData)
```

Лямбда AST · строки 1834–1851

```
1832 Захват лямбды — [this, &PackageNamesToSkip, InEnumerateFlags, FilterWithoutPackageFlags, FilterWithPackageFlags]
1835 Если (PackageNamesToSkip.Contains(AssetData->PackageName) | //-V792 AssetData->HasAnyPackageFlags(FilterWithoutPackageFlags) | !AssetData->HasAllPackageFlags(FilterWithPackageFlags))
1839   Возвращает true
1842 Если (!EnumHasAnyFlags(InEnumerateFlags, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnmountedPaths) && IsPackageUnmountedAndFiltered(AssetData->PackageName))
1845   Возвращает true
1848 Возвращает (!EnumHasAnyFlags(InEnumerateFlags, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets) && UE::AssetRegistry::FFiltering::ShouldSkipAsset(AssetData->AssetClassPath, AssetData->PackageFlags))
```

<a id="sym-1176155"></a>

## FAssetRegistryState::EnumerateAssets::__anond736cbd51e02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1867 · function

```
FAssetRegistryState::EnumerateAssets::__anond736cbd51e02(const FAssetData* AssetData)
```

Лямбда AST · строки 1867–1869

```
1866 Захват лямбды — [&Filter]
1868 Возвращает Filter.SoftObjectPaths.Contains(AssetData->GetSoftObjectPath())
```

<a id="sym-1176156"></a>

## FAssetRegistryState::EnumerateAssets::__anond736cbd51f02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1886 · function

```
FAssetRegistryState::EnumerateAssets::__anond736cbd51f02(const FAssetData* AssetData)
```

Лямбда AST · строки 1886–1888

```
1885 Захват лямбды — [&Filter]
1887 Возвращает Filter.PackageNames.Contains(AssetData->PackageName)
```

<a id="sym-1176157"></a>

## FAssetRegistryState::EnumerateAssets::__anond736cbd52002

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1900 · function

```
FAssetRegistryState::EnumerateAssets::__anond736cbd52002(const FAssetData* AssetData)
```

Лямбда AST · строки 1900–1902

```
1899 Захват лямбды — [&Filter]
1901 Возвращает Filter.PackagePaths.Contains(AssetData->PackagePath)
```

<a id="sym-1176158"></a>

## FAssetRegistryState::EnumerateAssets::__anond736cbd52102

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1919 · function

```
FAssetRegistryState::EnumerateAssets::__anond736cbd52102(const FAssetData* AssetData)
```

Лямбда AST · строки 1919–1928

```
1918 Захват лямбды — [&Filter]
1920 Перебор — for (const TPair<FName, TOptional<FString>>& TagPair : Filter.TagsAndValues)
1922   Если (AssetDataMatchesTag(AssetData, TagPair.Key, TagPair.Value))
1924     Возвращает true
1927 Возвращает false
```

<a id="sym-1176159"></a>

## FAssetRegistryState::EnumerateAssets::__anond736cbd52202

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1940 · function

```
FAssetRegistryState::EnumerateAssets::__anond736cbd52202(const FAssetData* AssetData)
```

Лямбда AST · строки 1940–1942

```
1939 Захват лямбды — [&Filter]
1941 Возвращает Filter.ClassPaths.Contains(AssetData->AssetClassPath)
```

<a id="sym-1176160"></a>

## FAssetRegistryState::EnumerateAssets::__anond736cbd52302

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 1980 · function

```
FAssetRegistryState::EnumerateAssets::__anond736cbd52302(int32 CacheLineIndex)
```

Лямбда AST · строки 1980–1990

```
1979 Захват лямбды — [&ShouldSkipAssetData, &AccumulatedResults, &ShouldSkip]
1981 Объявляет — const int32 CacheLineOffset = CacheLineIndex * ChecksPerCacheLine;
1982 Цикл — for (int32 CheckIndex = 0; CheckIndex < ChecksPerCacheLine; ++CheckIndex)
1984   Объявляет — const int32 AccumulatedResultsIndex = CacheLineOffset + CheckIndex;
1985   Если (AccumulatedResultsIndex < AccumulatedResults.Num())
1987     Записывает в ShouldSkip[AccumulatedResultsIndex] значение ShouldSkipAssetData(AccumulatedResults[AccumulatedResultsIndex])
```

<a id="sym-1176161"></a>

## FAssetRegistryState::GetAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2026 · function

```
bool FAssetRegistryState::GetAllAssets(const TSet<FName> & PackageNamesToSkip,TArray<FAssetData> & OutAssetData,bool bSkipARFilteredAssets) const
```

AST · строки 2026–2039

```
2029 Объявляет — const UE::AssetRegistry::EEnumerateAssetsFlags EnumerateFlags = bSkipARFilteredAssets ? UE::AssetRegistry::EEnumerateAssetsFlags::None : UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets;
2032 Вызывает OutAssetData.Reserve(OutAssetData.Num() + CachedAssets.Num() - PackageNamesToSkip.Num())
2033 Возвращает EnumerateAllAssets(PackageNamesToSkip, [&OutAssetData](const FAssetData& AssetData) { OutAssetData.Emplace(AssetData); return true; }, EnumerateFlags)
```

<a id="sym-1176162"></a>

## FAssetRegistryState::GetAllAssets::__anond736cbd52402

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2034 · function

```
FAssetRegistryState::GetAllAssets::__anond736cbd52402(const FAssetData& AssetData)
```

Лямбда AST · строки 2034–2037

```
2033 Захват лямбды — [&OutAssetData]
2035 Вызывает OutAssetData.Emplace(AssetData)
2036 Возвращает true
```

<a id="sym-1176163"></a>

## FAssetRegistryState::EnumerateAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2041 · function

```
void FAssetRegistryState::EnumerateAllAssets(TFunctionRef<void (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 2041–2048

```
2044 Вызывает EnumerateAllMutableAssets([&Callback](FAssetData& AssetData) { Callback(AssetData); }, InEnumerateFlags)
```

<a id="sym-1176164"></a>

## FAssetRegistryState::EnumerateAllAssets::__anond736cbd52502

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2045 · function

```
FAssetRegistryState::EnumerateAllAssets::__anond736cbd52502(FAssetData& AssetData)
```

Лямбда AST · строки 2045–2047

```
2044 Захват лямбды — [&Callback]
2046 Вызывает Callback(AssetData)
```

<a id="sym-1176165"></a>

## FAssetRegistryState::EnumerateAllMutableAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2050 · function

```
void FAssetRegistryState::EnumerateAllMutableAssets(TFunctionRef<void (FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 2050–2118

```
2053 Объявляет — using namespace UE::AssetRegistry;
2055 Объявляет — bool bAllowUnfilteredAssets = EnumHasAnyFlags(InEnumerateFlags, EEnumerateAssetsFlags::AllowUnfilteredArAssets);
2056 Объявляет — bool bAllowUnmountedPaths = EnumHasAnyFlags(InEnumerateFlags, EEnumerateAssetsFlags::AllowUnmountedPaths);
2057 Если (bAllowUnfilteredAssets && bAllowUnmountedPaths)
2059   Если (EnumHasAnyFlags(InEnumerateFlags, EEnumerateAssetsFlags::Parallel))
2061     Объявляет — int32 MaxId = CachedAssets.GetMaxIndex();
2062     Вызывает ParallelFor(MaxId, [this, &Callback](int32 Index) { FSetElementId Id = FSetElementId::FromInteger(Index); if (CachedAssets.IsValidId(Id)) { FAssetData* AssetData = CachedAssets.Get(Id); check(AssetData); Callback(*AssetData); } })
2073   Иначе
2075     Перебор — for (FAssetData* AssetData : CachedAssets)
2077       Вызывает check(AssetData)
2078       Вызывает Callback(*AssetData)
2082 Иначе
2084   Если (EnumHasAnyFlags(InEnumerateFlags, EEnumerateAssetsFlags::Parallel))
2086     Объявляет — int32 MaxId = CachedAssets.GetMaxIndex();
2087     Вызывает ParallelFor(MaxId, [this, &Callback, InEnumerateFlags, bAllowUnfilteredAssets, bAllowUnmountedPaths] (int32 Index) { FSetElementId Id = FSetElementId::FromInteger(Index); if (CachedAssets.IsValidId(Id)) { FAssetData* AssetData = CachedAssets.Get(Id); check(AssetData); if ((bAllowUnmountedPaths || !IsPackageUnmountedAndFiltered(AssetData->PackageName)) && (bAllowUnfilteredAssets || !FFiltering::ShouldSkipAsset(AssetData->AssetClassPath, AssetData->PackageFlags))) { Callback(*AssetData); } } })
2104   Иначе
2106     Перебор — for (FAssetData* AssetData : CachedAssets)
2108       Вызывает check(AssetData)
2109       Если ((bAllowUnmountedPaths || !IsPackageUnmountedAndFiltered(AssetData->PackageName)) && (bAllowUnfilteredAssets || !FFiltering::ShouldSkipAsset(AssetData->AssetClassPath, AssetData->PackageFlags)))
2113         Вызывает Callback(*AssetData)
```

<a id="sym-1176166"></a>

## FAssetRegistryState::EnumerateAllMutableAssets::__anond736cbd52602

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2063 · function

```
FAssetRegistryState::EnumerateAllMutableAssets::__anond736cbd52602(int32 Index)
```

Лямбда AST · строки 2063–2071

```
2062 Захват лямбды — [this, &Callback]
2064 Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
2065 Если (CachedAssets.IsValidId(Id))
2067   Объявляет — FAssetData* AssetData = CachedAssets.Get(Id);
2068   Вызывает check(AssetData)
2069   Вызывает Callback(*AssetData)
```

<a id="sym-1176167"></a>

## FAssetRegistryState::EnumerateAllMutableAssets::__anond736cbd52702

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2089 · function

```
FAssetRegistryState::EnumerateAllMutableAssets::__anond736cbd52702(int32 Index)
```

Лямбда AST · строки 2089–2102

```
2087 Захват лямбды — [this, &Callback, InEnumerateFlags, bAllowUnfilteredAssets, bAllowUnmountedPaths]
2090 Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
2091 Если (CachedAssets.IsValidId(Id))
2093   Объявляет — FAssetData* AssetData = CachedAssets.Get(Id);
2094   Вызывает check(AssetData)
2095   Если ((bAllowUnmountedPaths || !IsPackageUnmountedAndFiltered(AssetData->PackageName)) && (bAllowUnfilteredAssets || !FFiltering::ShouldSkipAsset(AssetData->AssetClassPath, AssetData->PackageFlags)))
2099     Вызывает Callback(*AssetData)
```

<a id="sym-1176168"></a>

## FAssetRegistryState::EnumerateAllAssets

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2120 · function

```
bool FAssetRegistryState::EnumerateAllAssets(const TSet<FName> & PackageNamesToSkip,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags) const
```

AST · строки 2120–2138

```
2124 Объявляет — using namespace UE::AssetRegistry;
2126 Вызывает EnumerateAllMutableAssets([&PackageNamesToSkip, &Callback, this](const FAssetData& AssetData) { if (!PackageNamesToSkip.Contains(AssetData.PackageName)) { if (!Callback(AssetData)) { return false; // Stop iterating } } return true; // keep iterating }, InEnumerateFlags)
2137 Возвращает true
```

<a id="sym-1176169"></a>

## FAssetRegistryState::EnumerateAllAssets::__anond736cbd52802

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2127 · function

```
FAssetRegistryState::EnumerateAllAssets::__anond736cbd52802(const FAssetData& AssetData)
```

Лямбда AST · строки 2127–2136

```
2126 Захват лямбды — [&PackageNamesToSkip, &Callback, this]
2128 Если (!PackageNamesToSkip.Contains(AssetData.PackageName))
2130   Если (!Callback(AssetData))
2132     Возвращает false
2135 Возвращает true
```

<a id="sym-1176170"></a>

## FAssetRegistryState::EnumerateAllPaths

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2140 · function

```
void FAssetRegistryState::EnumerateAllPaths(TFunctionRef<void (FName PathName)> Callback) const
```

AST · строки 2140–2146

```
2142 Перебор — for (const auto& Pair : CachedAssetsByPath)
2144   Вызывает Callback(Pair.Key)
```

<a id="sym-1176171"></a>

## FAssetRegistryState::GetPackagesByName

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2148 · function

```
void FAssetRegistryState::GetPackagesByName(FStringView PackageName,TArray<FName> & OutPackageNames) const
```

AST · строки 2148–2173

```
2152 Если (!FPackageName::IsShortPackageName(PackageName))
2154   Объявляет — FName PackageFName(PackageName);
2155   Если (CachedAssetsByPackageName.Contains(PackageFName))
2157     Вызывает OutPackageNames.Add(PackageFName)
2160 Иначе
2162   Объявляет — TStringBuilder<128> PackageNameStr;
2163   Перебор — for (const auto& It : CachedAssetsByPackageName)
2165     Вызывает It.Key.ToString(PackageNameStr)
2166     Объявляет — FStringView ExistingBaseName = FPathViews::GetBaseFilename(PackageNameStr);
2167     Если (ExistingBaseName.Equals(PackageName, ESearchCase::IgnoreCase))
2169       Вызывает OutPackageNames.Add(It.Key)
```

<a id="sym-1176172"></a>

## FAssetRegistryState::GetFirstPackageByName

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2175 · function

```
FName FAssetRegistryState::GetFirstPackageByName(FStringView PackageName) const
```

AST · строки 2175–2192

```
2177 Объявляет — TArray<FName> LongPackageNames;
2178 Вызывает GetPackagesByName(PackageName, LongPackageNames)
2179 Если (LongPackageNames.Num() == 0)
2181   Возвращает NAME_None
2183 Если (LongPackageNames.Num() > 1)
2185   Вызывает LongPackageNames.Sort(FNameLexicalLess())
2186   Вызывает UE_LOGF(LogAssetRegistry, Warning, "GetFirstPackageByName('%.*ls') is returning '%ls', but it also found '%ls'%ls.", PackageName.Len(), PackageName.GetData(), *LongPackageNames[0].ToString(), *LongPackageNames[1].ToString(), (LongPackageNames.Num() > 2 ? *FString::Printf(TEXT(" and %d others"), LongPackageNames.Num() - 2) : TEXT("")))
2191 Возвращает LongPackageNames[0]
```

<a id="sym-1176173"></a>

## FAssetRegistryState::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2194 · function

```
bool FAssetRegistryState::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 2194–2214

```
2198 Объявляет — const FDependsNode* const* NodePtr = CachedDependsNodes.Find(AssetIdentifier);
2199 Объявляет — const FDependsNode* Node = nullptr;
2200 Если (NodePtr != nullptr)
2202   Записывает в Node значение *NodePtr
2205 Если (Node != nullptr)
2207   Вызывает Node->GetDependencies(OutDependencies, Category, Flags)
2208   Возвращает true
2210 Иначе
2212   Возвращает false
```

<a id="sym-1176174"></a>

## FAssetRegistryState::GetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2216 · function

```
bool FAssetRegistryState::GetDependencies(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 2216–2236

```
2220 Объявляет — const FDependsNode* const* NodePtr = CachedDependsNodes.Find(AssetIdentifier);
2221 Объявляет — const FDependsNode* Node = nullptr;
2222 Если (NodePtr != nullptr)
2224   Записывает в Node значение *NodePtr
2227 Если (Node != nullptr)
2229   Вызывает Node->GetDependencies(OutDependencies, Category, Flags)
2230   Возвращает true
2232 Иначе
2234   Возвращает false
```

<a id="sym-1176175"></a>

## FAssetRegistryState::ContainsDependency

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2238 · function

```
bool FAssetRegistryState::ContainsDependency(const FAssetIdentifier & AssetIdentifier,const FAssetIdentifier & QueryAsset,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 2238–2250

```
2242 Объявляет — const FDependsNode* const* NodePtr = CachedDependsNodes.Find(AssetIdentifier);
2243 Объявляет — const FDependsNode* const* QueryNodePtr = CachedDependsNodes.Find(QueryAsset);
2244 Если (!NodePtr || !QueryNodePtr)
2246   Возвращает false
2249 Возвращает (*NodePtr)->ContainsDependency(*QueryNodePtr, Category, Flags)
```

<a id="sym-1176176"></a>

## FAssetRegistryState::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2252 · function

```
bool FAssetRegistryState::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetIdentifier> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 2252–2281

```
2256 Объявляет — const FDependsNode* const* NodePtr = CachedDependsNodes.Find(AssetIdentifier);
2257 Объявляет — const FDependsNode* Node = nullptr;
2259 Если (NodePtr != nullptr)
2261   Записывает в Node значение *NodePtr
2264 Если (Node != nullptr)
2266   Объявляет — TArray<FDependsNode*> DependencyNodes;
2267   Вызывает Node->GetReferencers(DependencyNodes, Category, Flags)
2269   Вызывает OutReferencers.Reserve(OutReferencers.Num() + DependencyNodes.Num())
2270   Перебор — for (FDependsNode* DependencyNode : DependencyNodes)
2272     Вызывает OutReferencers.Add(DependencyNode->GetIdentifier())
2275   Возвращает true
2277 Иначе
2279   Возвращает false
```

<a id="sym-1176177"></a>

## FAssetRegistryState::GetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2283 · function

```
bool FAssetRegistryState::GetReferencers(const FAssetIdentifier & AssetIdentifier,TArray<FAssetDependency> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 2283–2304

```
2287 Объявляет — const FDependsNode* const* NodePtr = CachedDependsNodes.Find(AssetIdentifier);
2288 Объявляет — const FDependsNode* Node = nullptr;
2290 Если (NodePtr != nullptr)
2292   Записывает в Node значение *NodePtr
2295 Если (Node != nullptr)
2297   Вызывает Node->GetReferencers(OutReferencers, Category, Flags)
2298   Возвращает true
2300 Иначе
2302   Возвращает false
```

<a id="sym-1176178"></a>

## FAssetRegistryState::ClearDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2306 · function

```
void FAssetRegistryState::ClearDependencies(const FAssetIdentifier & AssetIdentifier,UE::AssetRegistry::EDependencyCategory Category)
```

AST · строки 2306–2326

```
2309 Объявляет — FDependsNode* ReferencerNode = FindDependsNode(AssetIdentifier);
2310 Если (!ReferencerNode)
2312   Завершает вызов без значения
2315 Объявляет — TArray<FDependsNode*> OldDependencies;
2316 Вызывает ReferencerNode->GetDependencies(OldDependencies)
2317 Вызывает ReferencerNode->ClearDependencies(Category)
2319 Перебор — for (FDependsNode* DependencyNode : OldDependencies)
2321   Если (!ReferencerNode->ContainsDependency(DependencyNode))
2323     Вызывает DependencyNode->RemoveReferencer(ReferencerNode)
```

<a id="sym-1176179"></a>

## FAssetRegistryState::AddDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2328 · function

```
void FAssetRegistryState::AddDependencies(const FAssetIdentifier & AssetIdentifier,TConstArrayView<FAssetDependency> Dependencies)
```

AST · строки 2328–2342

```
2331 Если (Dependencies.IsEmpty())
2333   Завершает вызов без значения
2335 Объявляет — FDependsNode* ReferencerNode = CreateOrFindDependsNode(AssetIdentifier);
2336 Перебор — for (const FAssetDependency& Dependency : Dependencies)
2338   Объявляет — FDependsNode* DependencyNode = CreateOrFindDependsNode(Dependency.AssetId);
2339   Вызывает ReferencerNode->AddDependency(DependencyNode, Dependency.Category, Dependency.Properties)
2340   Вызывает DependencyNode->AddReferencer(ReferencerNode)
```

<a id="sym-1176180"></a>

## FAssetRegistryState::SetDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2344 · function

```
void FAssetRegistryState::SetDependencies(const FAssetIdentifier & AssetIdentifier,TConstArrayView<FAssetDependency> Dependencies,UE::AssetRegistry::EDependencyCategory Category)
```

AST · строки 2344–2356

```
2347 Перебор — for (const FAssetDependency& Dependency : Dependencies)
2349   Вызывает checkf(!(Dependency.Category & ~Category), TEXT("Input dependency has category %d which is outside of the requested categories %d."), (int32)Dependency.Category, (int32)Category)
2354 Вызывает ClearDependencies(AssetIdentifier, Category)
2355 Вызывает AddDependencies(AssetIdentifier, Dependencies)
```

<a id="sym-1176181"></a>

## FAssetRegistryState::ClearReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2358 · function

```
void FAssetRegistryState::ClearReferencers(const FAssetIdentifier & AssetIdentifier,UE::AssetRegistry::EDependencyCategory Category)
```

AST · строки 2358–2377

```
2361 Объявляет — FDependsNode* DependencyNode = FindDependsNode(AssetIdentifier);
2362 Если (!DependencyNode)
2364   Завершает вызов без значения
2367 Объявляет — TArray<FDependsNode*> OldExisting;
2368 Вызывает DependencyNode->GetReferencers(OldExisting, Category)
2369 Перебор — for (FDependsNode* ReferencerNode : OldExisting)
2371   Вызывает ReferencerNode->RemoveDependency(DependencyNode, Category)
2372   Если (!ReferencerNode->ContainsDependency(DependencyNode))
2374     Вызывает DependencyNode->RemoveReferencer(ReferencerNode)
```

<a id="sym-1176182"></a>

## FAssetRegistryState::AddReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2379 · function

```
void FAssetRegistryState::AddReferencers(const FAssetIdentifier & AssetIdentifier,TConstArrayView<FAssetDependency> Referencers)
```

AST · строки 2379–2393

```
2382 Если (Referencers.IsEmpty())
2384   Завершает вызов без значения
2386 Объявляет — FDependsNode* DependencyNode = CreateOrFindDependsNode(AssetIdentifier);
2387 Перебор — for (const FAssetDependency& Referencer : Referencers)
2389   Объявляет — FDependsNode* ReferencerNode = CreateOrFindDependsNode(Referencer.AssetId);
2390   Вызывает ReferencerNode->AddDependency(DependencyNode, Referencer.Category, Referencer.Properties)
2391   Вызывает DependencyNode->AddReferencer(ReferencerNode)
```

<a id="sym-1176183"></a>

## FAssetRegistryState::SetReferencers

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2395 · function

```
void FAssetRegistryState::SetReferencers(const FAssetIdentifier & AssetIdentifier,TConstArrayView<FAssetDependency> Referencers,UE::AssetRegistry::EDependencyCategory Category)
```

AST · строки 2395–2407

```
2398 Перебор — for (const FAssetDependency& Referencer : Referencers)
2400   Вызывает checkf(!(Referencer.Category & ~Category), TEXT("Input referencer has category %d which is outside of the requested categories %d."), (int32)Referencer.Category, (int32)Category)
2405 Вызывает ClearReferencers(AssetIdentifier, Category)
2406 Вызывает AddReferencers(AssetIdentifier, Referencers)
```

<a id="sym-1176184"></a>

## FAssetRegistryState::Serialize

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2409 · function

```
bool FAssetRegistryState::Serialize(FArchive & Ar,const FAssetRegistrySerializationOptions & Options)
```

AST · строки 2409–2412

```
2411 Возвращает Ar.IsSaving() ? Save(Ar, Options) : Load(Ar, FAssetRegistryLoadOptions(Options))
```

<a id="sym-1176185"></a>

## ToLowerStrNDup

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2414 · function

```
UTF8CHAR * ToLowerStrNDup(UE::FLinearBlockAllocatorThreadAccessor & Allocator,const UTF8CHAR * Src,int32 Len)
```

AST · строки 2414–2428

```
2416 Если (!Src || Len == 0)
2418   Возвращает nullptr
2421 Объявляет — UTF8CHAR* Dest = reinterpret_cast<UTF8CHAR*>(Allocator.Malloc((Len + 1) * sizeof(UTF8CHAR), alignof(UTF8CHAR)));
2422 Цикл — for (int32 N = 0; N < Len; ++N)
2424   Записывает в Dest[N] значение TChar<UTF8CHAR>::ToLower(Src[N])
2426 Записывает в Dest[Len] значение '\0'
2427 Возвращает Dest
```

<a id="sym-1176186"></a>

## FAssetRegistryState::GetMutableAssetsSortedByObjectPath

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2430 · function

```
TArray<FAssetData * > FAssetRegistryState::GetMutableAssetsSortedByObjectPath()
```

AST · строки 2430–2510

```
2432 Операция — struct FSortData { FAssetData* AssetData; // Components of AssetData.GetSoftObjectPath, separated for faster sorting UTF8CHAR* PackageName; FName AssetName; UTF8CHAR* SubPath; }
2441 Объявляет — TArray<FSortData> SortDatas;
2442 Вызывает SortDatas.Reserve(CachedAssets.Num())
2443 Вызывает EnumerateAllMutableAssets([&SortDatas](FAssetData& AssetData) { SortDatas.Emplace_GetRef().AssetData = &AssetData; })
2448 Объявляет — UE::FLinearBlockAllocator SharedAllocator(nullptr, 0U, ESPMode::NotThreadSafe);
2449 Объявляет — TArray<UE::FLinearBlockAllocatorThreadAccessor> ThreadAllocators;
2451 Объявляет — constexpr int32 MinSetupBatchSize = 500;
2452 Объявляет — int32 CachedAssetsMaxIndex = CachedAssets.GetMaxIndex();
2453 Вызывает ParallelForWithTaskContext(TEXT("GetMutableAssetsSortedByObjectPath"), ThreadAllocators, SortDatas.Num(), MinSetupBatchSize, // ContextConstructor [&SharedAllocator](int32 ThreadIndex, int32 NumThreads) -> UE::FLinearBlockAllocator& { // ParallelFor passes return value into the FLinearBlockAllocatorThreadAccessor constructor. return SharedAllocator; }, // Body [this, &SortDatas](UE::FLinearBlockAllocatorThreadAccessor& Allocator, int32 Index) { FSortData& Data = SortDatas[Index]; FSoftObjectPath AssetId = Data.AssetData->GetSoftObjectPath(); TUtf8StringBuilder<1024> PackageName(InPlace, AssetId.GetLongPackageFName()); Data.PackageName = ToLowerStrNDup(Allocator, PackageName.GetData(), PackageName.Len()); Data.AssetName = AssetId.GetAssetFName(); const FUtf8String& SubPath = AssetId.GetSubPathUtf8String(); Data.SubPath = ToLowerStrNDup(Allocator, GetData(SubPath), SubPath.Len()); } )
2475 Объявляет — auto CompareSortData = [](const FSortData& A, const FSortData& B) { int32 PackageNameDiff = TCString<UTF8CHAR>::Strcmp(A.PackageName, B.PackageName); if (PackageNameDiff != 0) { return PackageNameDiff < 0; } int32 AssetNameDiff = A.AssetName.Compare(B.AssetName); if (AssetNameDiff != 0) { return AssetNameDiff < 0; } if ((A.SubPath == nullptr) != (B.SubPath == nullptr)) { return A.SubPath == nullptr; } if (A.SubPath) { int32 SubPathDiff = TCString<UTF8CHAR>::Strcmp(A.SubPath, B.SubPath); if (SubPathDiff != 0) { return SubPathDiff < 0; } } return false; };
2501 Вызывает Algo::ParallelSort(SortDatas, CompareSortData)
2503 Объявляет — TArray<FAssetData*> Result;
2504 Вызывает Result.Reserve(SortDatas.Num())
2505 Перебор — for (const FSortData& SortData : SortDatas)
2507   Вызывает Result.Add(SortData.AssetData)
2509 Возвращает Result
```

<a id="sym-1176187"></a>

## FAssetRegistryState::GetMutableAssetsSortedByObjectPath::__anond736cbd52902

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2444 · function

```
FAssetRegistryState::GetMutableAssetsSortedByObjectPath::__anond736cbd52902(FAssetData& AssetData)
```

Лямбда AST · строки 2444–2446

```
2443 Захват лямбды — [&SortDatas]
2445 Записывает в SortDatas.Emplace_GetRef().AssetData значение &AssetData
```

<a id="sym-1176188"></a>

## FAssetRegistryState::GetMutableAssetsSortedByObjectPath::__anond736cbd52a02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2457 · function

```
UE::FLinearBlockAllocator & FAssetRegistryState::GetMutableAssetsSortedByObjectPath::__anond736cbd52a02(int32 ThreadIndex, int32 NumThreads)
```

Лямбда AST · строки 2457–2460

```
2456 Захват лямбды — [&SharedAllocator]
2459 Возвращает SharedAllocator
```

<a id="sym-1176189"></a>

## FAssetRegistryState::GetMutableAssetsSortedByObjectPath::__anond736cbd52b02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2463 · function

```
FAssetRegistryState::GetMutableAssetsSortedByObjectPath::__anond736cbd52b02(UE::FLinearBlockAllocatorThreadAccessor& Allocator, int32 Index)
```

Лямбда AST · строки 2463–2472

```
2462 Захват лямбды — [this, &SortDatas]
2464 Объявляет — FSortData& Data = SortDatas[Index];
2465 Объявляет — FSoftObjectPath AssetId = Data.AssetData->GetSoftObjectPath();
2467 Объявляет — TUtf8StringBuilder<1024> PackageName(InPlace, AssetId.GetLongPackageFName());
2468 Записывает в Data.PackageName значение ToLowerStrNDup(Allocator, PackageName.GetData(), PackageName.Len())
2469 Записывает в Data.AssetName значение AssetId.GetAssetFName()
2470 Объявляет — const FUtf8String& SubPath = AssetId.GetSubPathUtf8String();
2471 Записывает в Data.SubPath значение ToLowerStrNDup(Allocator, GetData(SubPath), SubPath.Len())
```

<a id="sym-1176190"></a>

## FAssetRegistryState::GetMutableAssetsSortedByObjectPath::__anond736cbd52c02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2476 · function

```
FAssetRegistryState::GetMutableAssetsSortedByObjectPath::__anond736cbd52c02(const FSortData& A, const FSortData& B)
```

Лямбда AST · строки 2476–2500

```
2475 Захват лямбды — []
2477 Объявляет — int32 PackageNameDiff = TCString<UTF8CHAR>::Strcmp(A.PackageName, B.PackageName);
2478 Если (PackageNameDiff != 0)
2480   Возвращает PackageNameDiff < 0
2482 Объявляет — int32 AssetNameDiff = A.AssetName.Compare(B.AssetName);
2483 Если (AssetNameDiff != 0)
2485   Возвращает AssetNameDiff < 0
2487 Если ((A.SubPath == nullptr) != (B.SubPath == nullptr))
2489   Возвращает A.SubPath == nullptr
2491 Если (A.SubPath)
2493   Объявляет — int32 SubPathDiff = TCString<UTF8CHAR>::Strcmp(A.SubPath, B.SubPath);
2494   Если (SubPathDiff != 0)
2496     Возвращает SubPathDiff < 0
2499 Возвращает false
```

<a id="sym-1176191"></a>

## FAssetRegistryState::Save

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2512 · function

```
bool FAssetRegistryState::Save(FArchive & OriginalAr,const FAssetRegistrySerializationOptions & Options)
```

AST · строки 2512–2643

```
2514 Вызывает SCOPED_BOOT_TIMING("FAssetRegistryState::Save")
2516 Вызывает check(!OriginalAr.IsLoading())
2518 Ветка препроцессора — #if !ALLOW_NAME_BATCH_SAVING
2519   Вызывает checkf(false, TEXT("Cannot save cooked AssetRegistryState in this configuration"))
2520   Ветка препроцессора — #else
2521     Вызывает check(CachedAssets.Num() == NumAssets)
2523     Объявляет — FAssetRegistryHeader Header;
2524     Записывает в Header.Version значение FAssetRegistryVersion::LatestVersion
2525     Записывает в Header.bFilterEditorOnlyData значение OriginalAr.IsFilterEditorOnly()
2526     Вызывает Header.SerializeHeader(OriginalAr)
2529     Объявляет — FAssetRegistryWriter Ar(FAssetRegistryWriterOptions(Options), OriginalAr);
2532     Объявляет — int32 AssetCount = CachedAssets.Num();
2533     Операция — Ar << AssetCount
2537     Объявляет — TArray<FAssetData*> SortedAssetsByObjectPath = GetMutableAssetsSortedByObjectPath();
2538     Перебор — for (FAssetData* Asset : SortedAssetsByObjectPath)
2542       Вызывает Asset->SerializeForCache(Ar)
2548     Объявляет — int64 OffsetToDependencySectionSize = Ar.Tell();
2549     Объявляет — int64 DependencySectionSize = 0;
2550     Операция — Ar << DependencySectionSize
2551     Объявляет — int64 DependencySectionStart = Ar.Tell();
2552     Если (!Options.bSerializeDependencies)
2554       Объявляет — int32 NumDependencies = 0;
2555       Операция — Ar << NumDependencies
2557     Иначе
2559       Объявляет — TArray<FDependsNode*> Dependencies;
2562       Перебор — for (TPair<FAssetIdentifier, FDependsNode*>& Pair : CachedDependsNodes)
2564         Объявляет — FDependsNode* Node = Pair.Value;
2566         Если (Node->GetIdentifier().IsPackage() || (Options.bSerializeSearchableNameDependencies && Node->GetIdentifier().IsValue()) || (Options.bSerializeManageDependencies && Node->GetIdentifier().GetPrimaryAssetId().IsValid()))
2570           Вызывает Dependencies.Add(Node)
2573       Вызывает Algo::Sort(Dependencies, [](FDependsNode* A, FDependsNode* B) { return A->GetIdentifier().LexicalLess(B->GetIdentifier()); })
2577       Объявляет — int32 NumDependencies = Dependencies.Num();
2579       Объявляет — TMap<FDependsNode*, int32> DependsIndexMap;
2580       Вызывает DependsIndexMap.Reserve(NumDependencies)
2581       Объявляет — int32 Index = 0;
2582       Перебор — for (FDependsNode* Node : Dependencies)
2584         Вызывает DependsIndexMap.Add(Node, Index++)
2587       Объявляет — TUniqueFunction<int32(FDependsNode*, bool bAsReferencer)> GetSerializeIndexFromNode = [this, &DependsIndexMap](FDependsNode* InDependency, bool bAsReferencer) { if (!InDependency) { return -1; } int32* DependencyIndex = DependsIndexMap.Find(InDependency); if (!DependencyIndex) { return -1; } return *DependencyIndex; };
2602       Объявляет — FDependsNode::FSaveScratch Scratch;
2603       Операция — Ar << NumDependencies
2604       Перебор — for (FDependsNode* DependentNode : Dependencies)
2606         Вызывает DependentNode->SerializeSave(Ar, GetSerializeIndexFromNode, Scratch, Options)
2610     Объявляет — int64 DependencySectionEnd = Ar.Tell();
2611     Записывает в DependencySectionSize значение DependencySectionEnd - DependencySectionStart
2612     Вызывает Ar.Seek(OffsetToDependencySectionSize)
2613     Операция — Ar << DependencySectionSize
2614     Вызывает check(Ar.Tell() == DependencySectionStart)
2615     Вызывает Ar.Seek(DependencySectionEnd)
2619     Объявляет — int32 PackageDataCount = 0;
2620     Если (Options.bSerializePackageData)
2622       Записывает в PackageDataCount значение CachedPackageData.Num()
2623       Операция — Ar << PackageDataCount
2625       Объявляет — TArray<TPair<FName, FAssetPackageData*>> SortedPackageData = CachedPackageData.Array();
2626       Вызывает Algo::Sort(SortedPackageData, [](TPair<FName, FAssetPackageData*>& A, TPair<FName, FAssetPackageData*>& B) { return A.Key.LexicalLess(B.Key); })
2630       Перебор — for (TPair<FName, FAssetPackageData*>& Pair : SortedPackageData)
2632         Операция — Ar << Pair.Key
2633         Вызывает Pair.Value->SerializeForCache(Ar)
2636     Иначе
2638       Операция — Ar << PackageDataCount
2642 Возвращает !OriginalAr.IsError()
```

<a id="sym-1176192"></a>

## FAssetRegistryState::Save::__anond736cbd52d02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2574 · function

```
FAssetRegistryState::Save::__anond736cbd52d02(FDependsNode* A, FDependsNode* B)
```

Лямбда AST · строки 2574–2576

```
2573 Захват лямбды — []
2575 Возвращает A->GetIdentifier().LexicalLess(B->GetIdentifier())
```

<a id="sym-1176193"></a>

## FAssetRegistryState::Save::__anond736cbd52e02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2589 · function

```
FAssetRegistryState::Save::__anond736cbd52e02(FDependsNode* InDependency, bool bAsReferencer)
```

Лямбда AST · строки 2589–2600

```
2588 Захват лямбды — [this, &DependsIndexMap]
2590 Если (!InDependency)
2592   Возвращает -1
2594 Объявляет — int32* DependencyIndex = DependsIndexMap.Find(InDependency);
2595 Если (!DependencyIndex)
2597   Возвращает -1
2599 Возвращает *DependencyIndex
```

<a id="sym-1176194"></a>

## FAssetRegistryState::Save::__anond736cbd52f02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2627 · function

```
FAssetRegistryState::Save::__anond736cbd52f02(TPair<FName, FAssetPackageData*>& A, TPair<FName, FAssetPackageData*>& B)
```

Лямбда AST · строки 2627–2629

```
2626 Захват лямбды — []
2628 Возвращает A.Key.LexicalLess(B.Key)
```

<a id="sym-1176195"></a>

## FAssetRegistryState::Load

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2645 · function

```
bool FAssetRegistryState::Load(FArchive & OriginalAr,const FAssetRegistryLoadOptions & Options,FAssetRegistryVersion::Type * OutVersion)
```

AST · строки 2645–2655

```
2648 Объявляет — FAssetRegistryLoadResults Results;
2649 Объявляет — bool bResult = Load(OriginalAr, Options, Results);
2650 Если (OutVersion)
2652   Записывает в *OutVersion значение Results.Version
2654 Возвращает bResult
```

<a id="sym-1176196"></a>

## FAssetRegistryState::Load

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2657 · function

```
bool FAssetRegistryState::Load(FArchive & OriginalAr,const FAssetRegistryLoadOptions & Options,FAssetRegistryLoadResults & OutResults)
```

AST · строки 2657–2698

```
2660 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
2661 Объявляет — FAssetRegistryHeader Header;
2662 Вызывает Header.SerializeHeader(OriginalAr)
2663 Записывает в OutResults.Version значение Header.Version
2664 Записывает в OutResults.Store значение FixedTagPrivate::FWeakStorePtr()
2666 Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::NonPackage, ESoftObjectPathSerializeType::AlwaysSerialize);
2669 Если (Header.Version < FAssetRegistryVersion::RemovedMD5Hash)
2672   Возвращает false
2674 Иначе
2674   Если (Header.Version < FAssetRegistryVersion::FixedTags)
2676     Объявляет — FNameTableArchiveReader NameTableReader(OriginalAr);
2677     Вызывает Load(NameTableReader, Header, Options)
2679   Иначе
2681     Объявляет — FAssetRegistryReader Reader(OriginalAr, nullptr /* BackingFile */, Options.Store, Options.ParallelWorkers, Header);
2684     Если (Reader.IsError())
2686       Возвращает false
2691     Вызывает Load(Reader, Header, Options)
2693     Вызывает Reader.WaitForTasks()
2694     Записывает в OutResults.Store значение FixedTagPrivate::FWeakStorePtr(Reader.GetTags())
2697 Возвращает !OriginalAr.IsError()
```

<a id="sym-1176197"></a>

## FAssetRegistryState::LoadFromDisk

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2700 · function

```
bool FAssetRegistryState::LoadFromDisk(const TCHAR * InPath,const FAssetRegistryLoadOptions & InOptions,FAssetRegistryState & OutState,FAssetRegistryVersion::Type * OutVersion)
```

AST · строки 2700–2720

```
2703 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAssetRegistryState::LoadFromDisk")
2704 Вызывает check(InPath)
2706 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(InPath));
2707 Если (FileReader)
2710   Объявляет — TArray64<uint8> Data;
2711   Вызывает Data.SetNumUninitialized(FileReader->TotalSize())
2712   Вызывает FileReader->Serialize(Data.GetData(), Data.Num())
2713   Вызывает check(!FileReader->IsError())
2715   Объявляет — FLargeMemoryReader MemoryReader(Data.GetData(), Data.Num());
2716   Возвращает OutState.Load(MemoryReader, InOptions, OutVersion)
2719 Возвращает false
```

<a id="sym-1176198"></a>

## FAssetRegistryState::Load

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2723 · function

```
void FAssetRegistryState::Load(Archive && Ar,const FAssetRegistryHeader & Header,const FAssetRegistryLoadOptions & Options)
```

AST · строки 2723–2832

```
2726 Объявляет — FAssetRegistryVersion::Type Version = Header.Version;
2729 Объявляет — int32 LocalNumAssets = 0;
2730 Операция — Ar << LocalNumAssets
2733 Объявляет — TArray<FAssetData*> AllocatedAssets;
2734 Если (!Options.bMountPointsRequireSeparateAllocationBlocks)
2736   Вызывает AllocatedAssets.SetNumUninitialized(LocalNumAssets)
2737   Объявляет — FAssetData* PreallocatedAssetDataBuffer = new FAssetData[LocalNumAssets];
2738   Вызывает PreallocatedAssetDataBuffers.Add(PreallocatedAssetDataBuffer)
2739   Цикл — for (int32 Index = 0; Index < LocalNumAssets; ++Index)
2741     Записывает в AllocatedAssets[Index] значение &PreallocatedAssetDataBuffer[Index]
2744 Иначе
2746   Вызывает AllocatedAssets.SetNumZeroed(LocalNumAssets)
2749 Перебор — for (FAssetData*& NewAssetData : AllocatedAssets)
2751   Если (!NewAssetData)
2753     Записывает в NewAssetData значение new FAssetData()
2758   Если (Version == FAssetRegistryVersion::LatestVersion)
2760     Вызывает NewAssetData->SerializeForCache(Ar)
2762   Иначе
2764     Вызывает NewAssetData->SerializeForCacheOldVersion(Ar, Version)
2767   Если (Options.ShouldKeepPackage && !Options.ShouldKeepPackage(NewAssetData->PackageName))
2769     Если (!PreallocatedAssetDataBuffers.Num())
2771       Операция — delete NewAssetData
2773     Записывает в NewAssetData значение nullptr
2776 Вызывает SetAssetDatas(AllocatedAssets, Options)
2778 Вызывает LoadDependencies(Ar, Options, Version)
2780 Объявляет — int32 LocalNumPackageData = 0;
2781 Операция — Ar << LocalNumPackageData
2783 Если (LocalNumPackageData > 0)
2785   Объявляет — FAssetPackageData SerializedElement;
2786   Объявляет — FAssetPackageData* PreallocatedPackageDataBuffer = nullptr;
2787   Если (Options.bLoadPackageData)
2789     Вызывает CachedPackageData.Reserve(LocalNumPackageData)
2790     Если (!Options.bMountPointsRequireSeparateAllocationBlocks)
2792       Записывает в PreallocatedPackageDataBuffer значение new FAssetPackageData[LocalNumPackageData]
2793       Вызывает PreallocatedPackageDataBuffers.Add(PreallocatedPackageDataBuffer)
2797   Цикл — for (int32 PackageDataIndex = 0; PackageDataIndex < LocalNumPackageData; PackageDataIndex++)
2799     Объявляет — FName PackageName;
2800     Операция — Ar << PackageName
2801     Объявляет — FAssetPackageData* NewPackageData = nullptr;
2802     Если (!Options.bLoadPackageData || (Options.ShouldKeepPackage && !Options.ShouldKeepPackage(PackageName)))
2805       Записывает в NewPackageData значение &SerializedElement
2807     Иначе
2809       Если (!Options.bMountPointsRequireSeparateAllocationBlocks)
2811         Записывает в NewPackageData значение &PreallocatedPackageDataBuffer[PackageDataIndex]
2813       Иначе
2815         Записывает в NewPackageData значение new FAssetPackageData()
2817       Вызывает CachedPackageData.Add(PackageName, NewPackageData)
2818       Операция — ++NumPackageData
2820     Вызывает check(NewPackageData)
2822     Если (Version >= FAssetRegistryVersion::LatestVersion)
2824       Вызывает NewPackageData->SerializeForCache(Ar)
2826     Иначе
2828       Вызывает NewPackageData->SerializeForCacheOldVersion(Ar, Version)
```

<a id="sym-1176199"></a>

## FAssetRegistryState::LoadDependencies

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2834 · function

```
void FAssetRegistryState::LoadDependencies(FArchive & Ar,const FAssetRegistryLoadOptions & Options,FAssetRegistryVersion::Type Version)
```

AST · строки 2834–2872

```
2837 Если (Version < FAssetRegistryVersion::AddedDependencyFlags)
2840   Вызывает check(!Options.ShouldKeepPackage)
2842   Вызывает check(!Options.bMountPointsRequireSeparateAllocationBlocks)
2843   Вызывает LegacyLoadDependencies_BeforeFlags(Ar, Options.bLoadDependencies, Version)
2845 Иначе
2847   Объявляет — int64 DependencySectionSize;
2848   Операция — Ar << DependencySectionSize
2849   Объявляет — int64 DependencySectionEnd = Ar.Tell() + DependencySectionSize;
2851   Ветка препроцессора — #if ASSET_REGISTRY_ALLOW_DEPENDENCY_SERIALIZATION
2852     Если (Options.bLoadDependencies)
2854       Если (Version == FAssetRegistryVersion::LatestVersion)
2856         Вызывает LoadDependenciesImpl<true>(Ar, Options, Version)
2858       Иначе
2860         Вызывает LoadDependenciesImpl<false>(Ar, Options, Version)
2864     Если (!Options.bLoadDependencies || Ar.IsError())
2866       Вызывает Ar.Seek(DependencySectionEnd)
2868     Ветка препроцессора — #else
2869       Вызывает Ar.Seek(DependencySectionEnd)
```

<a id="sym-1176200"></a>

## FAssetRegistryState::LoadDependenciesImpl

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2875 · function

```
void FAssetRegistryState::LoadDependenciesImpl(FArchive & Ar,const FAssetRegistryLoadOptions & Options,FAssetRegistryVersion::Type Version)
```

AST · строки 2875–2965

```
2878 Объявляет — int32 LocalNumDependsNodes = 0;
2879 Операция — Ar << LocalNumDependsNodes
2881 Если (LocalNumDependsNodes <= 0)
2883   Завершает вызов без значения
2886 Объявляет — TArray<FDependsNode*> AllocatedNodes;
2887 Вызывает AllocatedNodes.SetNumUninitialized(LocalNumDependsNodes)
2888 Если (!Options.bMountPointsRequireSeparateAllocationBlocks)
2890   Объявляет — FDependsNode* PreallocatedDependsNodeDataBuffer = new FDependsNode[LocalNumDependsNodes];
2891   Вызывает PreallocatedDependsNodeDataBuffers.Add(PreallocatedDependsNodeDataBuffer)
2892   Цикл — for (int32 Index = 0; Index < LocalNumDependsNodes; ++Index)
2894     Записывает в AllocatedNodes[Index] значение &PreallocatedDependsNodeDataBuffer[Index]
2897 Иначе
2899   Перебор — for (FDependsNode*& DependsNode : AllocatedNodes)
2901     Записывает в DependsNode значение new FDependsNode()
2904 Вызывает CachedDependsNodes.Reserve(LocalNumDependsNodes)
2906 Объявляет — TUniqueFunction<FDependsNode*(int32)> GetNodeFromSerializeIndex = [&AllocatedNodes, LocalNumDependsNodes](int32 Index) -> FDependsNode* { if (Index < 0 || LocalNumDependsNodes <= Index) { return nullptr; } return AllocatedNodes[Index]; };
2916 Объявляет — TSet<FDependsNode*> RemoveNodes;
2918 Объявляет — FDependsNode::FLoadScratch Scratch;
2919 Цикл — for (int32 DependsNodeIndex = 0; DependsNodeIndex < LocalNumDependsNodes; DependsNodeIndex++)
2921   Объявляет — FDependsNode* DependsNode = AllocatedNodes[DependsNodeIndex];
2922   Вызывает DependsNode->SerializeLoad<bLatestVersion>(Ar, GetNodeFromSerializeIndex, Scratch, Version)
2923   Если (Options.ShouldKeepPackage && !Options.ShouldKeepPackage(DependsNode->GetPackageName()))
2925     Вызывает RemoveNodes.Add(DependsNode)
2927   Иначе
2929     Вызывает CachedDependsNodes.Add(DependsNode->GetIdentifier(), DependsNode)
2930     Операция — ++NumDependsNodes
2934 Если (!RemoveNodes.IsEmpty())
2936   Перебор — for (FDependsNode* RemoveNode : RemoveNodes)
2938     Вызывает RemoveNode->IterateOverDependencies([&RemoveNodes, RemoveNode](FDependsNode* Dependency, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, bool bDuplicate) { if (!bDuplicate && !RemoveNodes.Contains(Dependency)) { Dependency->RemoveReferencer(RemoveNode); } })
2948     Вызывает RemoveNode->IterateOverReferencers([&RemoveNodes, RemoveNode](FDependsNode* Referencer) { if (!RemoveNodes.Contains(Referencer)) { Referencer->RemoveDependency(RemoveNode); } })
2955     Вызывает RemoveNode->Empty()
2957   Если (Options.bMountPointsRequireSeparateAllocationBlocks)
2959     Перебор — for (FDependsNode* RemoveNode : RemoveNodes)
2961       Операция — delete RemoveNode
```

<a id="sym-1176201"></a>

## FAssetRegistryState::LoadDependenciesImpl::__anond736cbd53002

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2908 · function

```
FDependsNode * FAssetRegistryState::LoadDependenciesImpl::__anond736cbd53002(int32 Index)
```

Лямбда AST · строки 2908–2914

```
2907 Захват лямбды — [&AllocatedNodes, LocalNumDependsNodes]
2909 Если (Index < 0 || LocalNumDependsNodes <= Index)
2911   Возвращает nullptr
2913 Возвращает AllocatedNodes[Index]
```

<a id="sym-1176202"></a>

## FAssetRegistryState::LoadDependenciesImpl::__anond736cbd53102

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2942 · function

```
FAssetRegistryState::LoadDependenciesImpl::__anond736cbd53102(FDependsNode* Dependency, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 2942–2947

```
2938 Захват лямбды — [&RemoveNodes, RemoveNode]
2943 Если (!bDuplicate && !RemoveNodes.Contains(Dependency))
2945   Вызывает Dependency->RemoveReferencer(RemoveNode)
```

<a id="sym-1176203"></a>

## FAssetRegistryState::LoadDependenciesImpl::__anond736cbd53202

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2949 · function

```
FAssetRegistryState::LoadDependenciesImpl::__anond736cbd53202(FDependsNode* Referencer)
```

Лямбда AST · строки 2949–2954

```
2948 Захват лямбды — [&RemoveNodes, RemoveNode]
2950 Если (!RemoveNodes.Contains(Referencer))
2952   Вызывает Referencer->RemoveDependency(RemoveNode)
```

<a id="sym-1176204"></a>

## FAssetRegistryState::LegacyLoadDependencies_BeforeFlags

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2967 · function

```
void FAssetRegistryState::LegacyLoadDependencies_BeforeFlags(FArchive & Ar,bool bSerializeDependencies,FAssetRegistryVersion::Type Version)
```

AST · строки 2967–3015

```
2970 Объявляет — int32 LocalNumDependsNodes = 0;
2971 Операция — Ar << LocalNumDependsNodes
2973 Объявляет — FDependsNode Placeholder;
2974 Объявляет — FDependsNode* PreallocatedDependsNodeDataBuffer = nullptr;
2975 Если (bSerializeDependencies && LocalNumDependsNodes > 0)
2977   Записывает в PreallocatedDependsNodeDataBuffer значение new FDependsNode[LocalNumDependsNodes]
2978   Вызывает PreallocatedDependsNodeDataBuffers.Add(PreallocatedDependsNodeDataBuffer)
2979   Вызывает CachedDependsNodes.Reserve(LocalNumDependsNodes)
2981 Объявляет — TUniqueFunction<FDependsNode* (int32)> GetNodeFromSerializeIndex = [&PreallocatedDependsNodeDataBuffer, LocalNumDependsNodes](int32 Index)->FDependsNode * { if (Index < 0 || LocalNumDependsNodes <= Index) { return nullptr; } return &PreallocatedDependsNodeDataBuffer[Index]; };
2991 Объявляет — TArray<FDependsNode*> DependsNodes;
2992 Цикл — for (int32 DependsNodeIndex = 0; DependsNodeIndex < LocalNumDependsNodes; DependsNodeIndex++)
2995   Объявляет — FDependsNode* DependsNode = nullptr;
2996   Если (bSerializeDependencies)
2998     Записывает в DependsNode значение &PreallocatedDependsNodeDataBuffer[DependsNodeIndex]
3000   Иначе
3002     Записывает в DependsNode значение &Placeholder
3006   Вызывает DependsNode->LegacySerializeLoad_BeforeFlags(Ar, Version, PreallocatedDependsNodeDataBuffer, LocalNumDependsNodes, bSerializeDependencies)
3010   Если (bSerializeDependencies)
3012     Вызывает CachedDependsNodes.Add(DependsNode->GetIdentifier(), DependsNode)
```

<a id="sym-1176205"></a>

## FAssetRegistryState::LegacyLoadDependencies_BeforeFlags::__anond736cbd53302

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 2983 · function

```
FDependsNode * FAssetRegistryState::LegacyLoadDependencies_BeforeFlags::__anond736cbd53302(int32 Index)
```

Лямбда AST · строки 2983–2989

```
2982 Захват лямбды — [&PreallocatedDependsNodeDataBuffer, LocalNumDependsNodes]
2984 Если (Index < 0 || LocalNumDependsNodes <= Index)
2986   Возвращает nullptr
2988 Возвращает &PreallocatedDependsNodeDataBuffer[Index]
```

<a id="sym-1176206"></a>

## FAssetRegistryState::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3017 · function

```
SIZE_T FAssetRegistryState::GetAllocatedSize(bool bLogDetailed) const
```

AST с фрагментами · строки 3017–3152

```
3019 Объявляет — SIZE_T MapMemory = CachedAssets.GetAllocatedSize();
3020 Ветка препроцессора — #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3021   Обновляет MapMemory операцией += с IndirectAssetDataArrays.GetAllocatedSize()
3023 Обновляет MapMemory операцией += с CachedAssetsByPackageName.GetAllocatedSize()
3024 Обновляет MapMemory операцией += с CachedAssetsByPath.GetAllocatedSize()
3025 Обновляет MapMemory операцией += с CachedAssetsByClass.GetAllocatedSize()
3026 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3027   Обновляет MapMemory операцией += с CachedAssetsByTag.GetAllocatedSize()
3028   Ветка препроцессора — #else
3029     Обновляет MapMemory операцией += с CachedClassesByTag.GetAllocatedSize()
3031 Обновляет MapMemory операцией += с CachedDependsNodes.GetAllocatedSize()
3032 Обновляет MapMemory операцией += с CachedPackageData.GetAllocatedSize()
3033 Обновляет MapMemory операцией += с PreallocatedAssetDataBuffers.GetAllocatedSize()
3034 Обновляет MapMemory операцией += с PreallocatedDependsNodeDataBuffers.GetAllocatedSize()
3035 Обновляет MapMemory операцией += с PreallocatedPackageDataBuffers.GetAllocatedSize()
3037 Объявляет — SIZE_T MapArrayMemory = 0;
3038 Объявляет — auto SubArray = [&MapArrayMemory](const auto& A) { for (auto& Pair : A) { MapArrayMemory += Pair.Value.GetAllocatedSize(); } };
3046 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3047   Вызывает SubArray(CachedAssetsByPackageName)
3049 Вызывает SubArray(CachedAssetsByPath)
3051 Перебор — for (auto& Pair : CachedAssetsByClass)
3053   Обновляет MapArrayMemory операцией += с Pair.Value.GetAllocatedSize()
3056 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3057   Вызывает SubArray(CachedAssetsByTag)
3058   Ветка препроцессора — #else
3059     Вызывает SubArray(CachedClassesByTag)
3062 Если (bLogDetailed)
3064   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("Index Size: %" SIZE_T_FMT "k"), MapMemory / 1024)
3067 Объявляет — SIZE_T AssetDataSize = 0;
3068 Объявляет — SIZE_T AssetBundlesSize = 0;
3069 Объявляет — SIZE_T NumAssetBundles = 0;
3070 Объявляет — SIZE_T NumSoftObjectPaths = 0;
3071 Объявляет — SIZE_T NumTopLevelAssetPaths = 0;
3072 Объявляет — FAssetDataTagMapSharedView::FMemoryCounter TagMemoryUsage;
3074 Вызывает EnumerateAllAssets( [&AssetDataSize, &TagMemoryUsage, &NumAssetBundles, &NumSoftObjectPaths, &AssetBundlesSize, &NumTopLevelAssetPaths] (const FAssetData& AssetData) { AssetDataSize += sizeof(AssetData); TagMemoryUsage.Include(AssetData.TagsAndValues); if (AssetData.TaggedAssetBundles.IsValid()) { AssetBundlesSize += sizeof(FAssetBundleData); AssetBundlesSize += AssetData.TaggedAssetBundles->Bundles.GetAllocatedSize(); NumAssetBundles += AssetData.TaggedAssetBundles->Bundles.Num(); for (const FAssetBundleEntry& Entry : AssetData.TaggedAssetBundles->Bundles) { #if WITH_EDITORONLY_DATA PRAGMA_DISABLE_DEPRECATION_WARNINGS; AssetBundlesSize += Entry.BundleAssets.GetAllocatedSize(); NumSoftObjectPaths += Entry.BundleAssets.Num(); for (const FSoftObjectPath& Path : Entry.BundleAssets) { AssetBundlesSize += Path.GetSubPathString().GetAllocatedSize(); } PRAGMA_ENABLE_DEPRECATION_WARNINGS; #endif AssetBundlesSize += Entry.AssetPaths.GetAllocatedSize(); NumTopLevelAssetPaths += Entry.AssetPaths.Num(); } } })
3104 Если (bLogDetailed)
3106   Вызывает UE_LOGF(LogAssetRegistry, Log, "AssetData Count: %d", CachedAssets.Num())
3107   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetData Static Size: %" SIZE_T_FMT "k"), AssetDataSize / 1024)
3108   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("Loose Tags: %" SIZE_T_FMT "k"), TagMemoryUsage.GetLooseSize() / 1024)
3109   Вызывает TagMemoryUsage.ReportFixedStoreBreakdown()
3110   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("Fixed Tags: %" SIZE_T_FMT "k"), TagMemoryUsage.GetFixedSize() / 1024)
3111   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("TArray<FAssetData*>: %" SIZE_T_FMT "k"), MapArrayMemory / 1024)
3112   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetBundle Count: %" SIZE_T_FMT ), NumAssetBundles)
3113   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetBundle Size: %" SIZE_T_FMT "k"), AssetBundlesSize / 1024)
3114   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetBundle FSoftObjectPath Count: %" SIZE_T_FMT), NumSoftObjectPaths)
3115   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("AssetBundle FTopLevelAssetPath Count: %" SIZE_T_FMT), NumTopLevelAssetPaths)
3118 Объявляет — SIZE_T DependNodesSize = 0, DependenciesSize = 0;
3120 Перебор — for (const TPair<FAssetIdentifier, FDependsNode*>& DependsNodePair : CachedDependsNodes)
3122   Объявляет — const FDependsNode& DependsNode = *DependsNodePair.Value;
3123   Обновляет DependNodesSize операцией += с sizeof(DependsNode)
3125   Обновляет DependenciesSize операцией += с DependsNode.GetAllocatedSize()
3128 Если (bLogDetailed)
3130   Вызывает UE_LOGF(LogAssetRegistry, Log, "Dependency Node Count: %d", CachedDependsNodes.Num())
3131   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("Dependency Node Static Size: %" SIZE_T_FMT "k"), DependNodesSize / 1024)
3132   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("Dependency Arrays Size: %" SIZE_T_FMT "k"), DependenciesSize / 1024)
3135 Объявляет — SIZE_T PackageDataSize = CachedPackageData.Num() * (sizeof(FAssetPackageData) + sizeof(FAssetPackageData*));
3136 Перебор — for (const TPair<FName, FAssetPackageData*>& PackageDataPair : CachedPackageData)
3138   Обновляет PackageDataSize операцией += с PackageDataPair.Value->GetAllocatedSize()
3141 Объявляет — SIZE_T TotalBytes = MapMemory + AssetDataSize + AssetBundlesSize + TagMemoryUsage.GetFixedSize() + TagMemoryUsage.GetLooseSize() + DependNodesSize + DependenciesSize + PackageDataSize + MapArrayMemory;
3144 Если (bLogDetailed)
3146   Вызывает UE_LOGF(LogAssetRegistry, Log, "PackageData Count: %d", CachedPackageData.Num())
3147   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("PackageData Static Size: %" SIZE_T_FMT "k"), PackageDataSize / 1024)
3148   Вызывает UE_LOG(LogAssetRegistry, Log, TEXT("Total State Size: %" SIZE_T_FMT "k"), TotalBytes / 1024)
3151 Возвращает TotalBytes
```

<a id="sym-1176207"></a>

## FAssetRegistryState::GetAllocatedSize::__anond736cbd53402

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3040 · function

```
FAssetRegistryState::GetAllocatedSize::__anond736cbd53402(const auto& A)
```

Лямбда AST · строки 3040–3045

```
3039 Захват лямбды — [&MapArrayMemory]
3041 Перебор — for (auto& Pair : A)
3043   Обновляет MapArrayMemory операцией += с Pair.Value.GetAllocatedSize()
```

<a id="sym-1176208"></a>

## FAssetRegistryState::GetAllocatedSize::__anond736cbd53502

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3078 · function

```
FAssetRegistryState::GetAllocatedSize::__anond736cbd53502(const FAssetData& AssetData)
```

Лямбда AST · строки 3078–3102

```
3075 Захват лямбды — [&AssetDataSize, &TagMemoryUsage, &NumAssetBundles, &NumSoftObjectPaths, &AssetBundlesSize, &NumTopLevelAssetPaths]
3079 Обновляет AssetDataSize операцией += с sizeof(AssetData)
3080 Вызывает TagMemoryUsage.Include(AssetData.TagsAndValues)
3081 Если (AssetData.TaggedAssetBundles.IsValid())
3083   Обновляет AssetBundlesSize операцией += с sizeof(FAssetBundleData)
3084   Обновляет AssetBundlesSize операцией += с AssetData.TaggedAssetBundles->Bundles.GetAllocatedSize()
3085   Обновляет NumAssetBundles операцией += с AssetData.TaggedAssetBundles->Bundles.Num()
3086   Перебор — for (const FAssetBundleEntry& Entry : AssetData.TaggedAssetBundles->Bundles)
3088     Ветка препроцессора — #if WITH_EDITORONLY_DATA
3089       Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3090       Обновляет AssetBundlesSize операцией += с Entry.BundleAssets.GetAllocatedSize()
3091       Обновляет NumSoftObjectPaths операцией += с Entry.BundleAssets.Num()
3092       Перебор — for (const FSoftObjectPath& Path : Entry.BundleAssets)
3094         Обновляет AssetBundlesSize операцией += с Path.GetSubPathString().GetAllocatedSize()
3096       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3098     Обновляет AssetBundlesSize операцией += с Entry.AssetPaths.GetAllocatedSize()
3099     Обновляет NumTopLevelAssetPaths операцией += с Entry.AssetPaths.Num()
```

<a id="sym-1176209"></a>

## FAssetRegistryState::ResolveRedirector

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3154 · function

```
FDependsNode * FAssetRegistryState::ResolveRedirector(FDependsNode * InDependency,const FAssetDataMap & InAllowedAssets,TMap<FDependsNode *,FDependsNode * > & InCache) const
```

AST · строки 3154–3243

```
3158 Если (InCache.Contains(InDependency))
3160   Возвращает InCache[InDependency]
3163 Объявляет — FDependsNode* CurrentDependency = InDependency;
3164 Объявляет — FDependsNode* Result = nullptr;
3166 Объявляет — TSet<FName> EncounteredDependencies;
3168 Цикл с условием — while (Result == nullptr)
3170   Вызывает checkSlow(CurrentDependency)
3172   Если (EncounteredDependencies.Contains(CurrentDependency->GetPackageName()))
3174     Выходит из ближайшего цикла или switch — break;
3177   Вызывает EncounteredDependencies.Add(CurrentDependency->GetPackageName())
3179   Если (CachedAssetsByPackageName.Contains(CurrentDependency->GetPackageName()))
3182     Вызывает EnumerateAssetsByPackageName(CurrentDependency->GetPackageName(), [&CurrentDependency, &InAllowedAssets, &Result, this](const FAssetData* Asset) { if (Asset->IsRedirector()) { FDependsNode* ChainedRedirector = nullptr; // This asset is a redirector, so we want to look at its dependencies and find the asset that // it is redirecting to CurrentDependency->IterateOverDependencies( [&InAllowedAssets, &ChainedRedirector, &Result, this](FDependsNode* InDepends, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Property, bool bDuplicate) { if (bDuplicate) { return; // Already looked at this dependency node } const FAssetIdentifier& AssetId = InDepends->GetIdentifier(); FSoftObjectPath AssetPath(FTopLevelAssetPath(AssetId.PackageName, AssetId.ObjectName), FString()); if (InAllowedAssets.Contains(FCachedAssetKey(AssetPath))) { // This asset is in the allowed asset list, so take this as the redirect target Result = InDepends; } else if (CachedAssetsByPackageName.Contains(InDepends->GetPackageName())) { // This dependency isn't in the allowed list, but it is a valid asset in the registry.
							// Because this is a redirector, this should mean that the redirector is pointing at
							// ANOTHER redirector (or itself in some horrible situations) so we'll move to that node // and try again ChainedRedirector = InDepends; } }, UE::AssetRegistry::EDependencyCategory::Package); if (ChainedRedirector) { CurrentDependency = ChainedRedirector; return false; // Found a redirector, stop iterating assets for the current package } } else { Result = CurrentDependency; } if (Result) { // We found an allowed asset from the original dependency node. We're finished! return false; // stop iterating assets for the current package } return true; // keep iterating assets for the current package })
3235   Иначе
3237     Записывает в Result значение CurrentDependency
3241 Вызывает InCache.Add(InDependency, Result)
3242 Возвращает Result
```

<a id="sym-1176210"></a>

## FAssetRegistryState::ResolveRedirector::__anond736cbd53602

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3184 · function

```
FAssetRegistryState::ResolveRedirector::__anond736cbd53602(const FAssetData* Asset)
```

Лямбда AST · строки 3184–3233

```
3183 Захват лямбды — [&CurrentDependency, &InAllowedAssets, &Result, this]
3185 Если (Asset->IsRedirector())
3187   Объявляет — FDependsNode* ChainedRedirector = nullptr;
3190   Вызывает CurrentDependency->IterateOverDependencies( [&InAllowedAssets, &ChainedRedirector, &Result, this](FDependsNode* InDepends, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Property, bool bDuplicate) { if (bDuplicate) { return; // Already looked at this dependency node } const FAssetIdentifier& AssetId = InDepends->GetIdentifier(); FSoftObjectPath AssetPath(FTopLevelAssetPath(AssetId.PackageName, AssetId.ObjectName), FString()); if (InAllowedAssets.Contains(FCachedAssetKey(AssetPath))) { // This asset is in the allowed asset list, so take this as the redirect target Result = InDepends; } else if (CachedAssetsByPackageName.Contains(InDepends->GetPackageName())) { // This dependency isn't in the allowed list, but it is a valid asset in the registry.
							// Because this is a redirector, this should mean that the redirector is pointing at
							// ANOTHER redirector (or itself in some horrible situations) so we'll move to that node // and try again ChainedRedirector = InDepends; } }, UE::AssetRegistry::EDependencyCategory::Package)
3216   Если (ChainedRedirector)
3218     Записывает в CurrentDependency значение ChainedRedirector
3219     Возвращает false
3222 Иначе
3224   Записывает в Result значение CurrentDependency
3227 Если (Result)
3230   Возвращает false
3232 Возвращает true
```

<a id="sym-1176211"></a>

## FAssetRegistryState::ResolveRedirector::__anond736cbd53602::__anond736cbd53702

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3194 · function

```
FAssetRegistryState::ResolveRedirector::__anond736cbd53602::__anond736cbd53702(FDependsNode* InDepends, UE::AssetRegistry::EDependencyCategory Category, UE::AssetRegistry::EDependencyProperty Property, bool bDuplicate)
```

Лямбда AST · строки 3194–3214

```
3191 Захват лямбды — [&InAllowedAssets, &ChainedRedirector, &Result, this]
3195 Если (bDuplicate)
3197   Завершает вызов без значения
3199 Объявляет — const FAssetIdentifier& AssetId = InDepends->GetIdentifier();
3200 Объявляет — FSoftObjectPath AssetPath(FTopLevelAssetPath(AssetId.PackageName, AssetId.ObjectName), FString());
3201 Если (InAllowedAssets.Contains(FCachedAssetKey(AssetPath)))
3204   Записывает в Result значение InDepends
3206 Иначе
3206   Если (CachedAssetsByPackageName.Contains(InDepends->GetPackageName()))
3212     Записывает в ChainedRedirector значение InDepends
```

<a id="sym-1176212"></a>

## ShrinkMultimap

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3246 · function

```
void ShrinkMultimap(TMap<KeyType,TArray<ValueType>> & Map)
```

AST · строки 3246–3253

```
3248 Вызывает Map.Shrink()
3249 Перебор — for (auto& Pair : Map)
3251   Вызывает Pair.Value.Shrink()
```

<a id="sym-1176213"></a>

## FAssetRegistryState::SetAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3255 · function

```
void FAssetRegistryState::SetAssetDatas(TConstArrayView<FAssetData * > AssetDatas,const FAssetRegistryLoadOptions & Options)
```

AST · строки 3255–3420

```
3257 Объявляет — using namespace UE::AssetRegistry::Private;
3259 Вызывает UE_CLOGF(NumAssets != 0, LogAssetRegistry, Fatal, "Can only load into empty asset registry states. Load into temporary and append using InitializeFromExisting() instead.")
3262 Перебор — for (FAssetData* AssetData : AssetDatas)
3264   Если (AssetData)
3266     Операция — ++NumAssets
3270 Объявляет — auto SetObjectPathCache = [this, &AssetDatas]() { CachedAssets.Empty(NumAssets); for (FAssetData* AssetData : AssetDatas) { if (AssetData) { CachedAssets.Add(AssetData); } } ensure(NumAssets == CachedAssets.Num()); };
3285 Объявляет — auto SetPackageNameCache = [this, &AssetDatas]() { CachedAssetsByPackageName.Empty(AssetDatas.Num()); #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS for (FAssetData* AssetData : AssetDatas) { if (AssetData) { CachedAssetsByPackageName.FindOrAdd(AssetData->PackageName).Add(AssetData); } } #else CachedAssets.Enumerate([this](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex) { CachedAssetsByPackageName.Add(AssetData.PackageName, AssetIndex); return true; }); #endif };
3305 Объявляет — auto SetPackagePathCache = [this, &AssetDatas]() { CachedAssetsByPath.Empty(); #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS for (FAssetData* AssetData : AssetDatas) { if (AssetData) { CachedAssetsByPath.FindOrAdd(AssetData->PackagePath).Add(AssetData); } } #else CachedAssets.Enumerate([this](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex) { CachedAssetsByPath.FindOrAdd(AssetData.PackagePath).Add(AssetIndex); return true; }); #endif ShrinkMultimap(CachedAssetsByPath); };
3326 Объявляет — auto SetClassAndTagCaches = [this, &AssetDatas]() { CachedAssetsByClass.Empty(); #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS for (FAssetData* AssetData : AssetDatas) { if (AssetData) { CachedAssetsByClass.FindOrAdd(AssetData->AssetClassPath).Add(AssetData); } } #else CachedAssets.Enumerate([this](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex) { CachedAssetsByClass.FindOrAdd(AssetData.AssetClassPath).Add(AssetIndex); return true; }); #endif ShrinkMultimap(CachedAssetsByClass); #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG CachedAssetsByTag.Empty(); #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS for (FAssetData* AssetData : AssetDatas) { if (AssetData) { for (const TPair<FName, FAssetTagValueRef>& Pair : AssetData->TagsAndValues) { CachedAssetsByTag.FindOrAdd(Pair.Key).Add(AssetData); } } } #else CachedAssets.Enumerate([this](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex) { for (const TPair<FName, FAssetTagValueRef>& Pair : AssetData.TagsAndValues) { CachedAssetsByTag.FindOrAdd(Pair.Key).Add(AssetIndex); } return true; }); #endif CachedAssetsByTag.Shrink(); for (auto& Pair : CachedAssetsByTag) { Pair.Value.Shrink(); } #else CachedClassesByTag.Empty(); for (FAssetData* AssetData : AssetDatas) { if (AssetData) { for (const TPair<FName, FAssetTagValueRef>& Pair : AssetData->TagsAndValues) { CachedClassesByTag.FindOrAdd(Pair.Key).Add(AssetData->AssetClassPath); } } } CachedClassesByTag.Shrink(); for (TPair<FName, TSet<FTopLevelAssetPath>>& Pair : CachedClassesByTag) { Pair.Value.Shrink(); } #endif };
3395 Если (Options.ParallelWorkers <= 1)
3397   Вызывает SetObjectPathCache()
3398   Вызывает SetPackageNameCache()
3399   Вызывает SetPackagePathCache()
3400   Вызывает SetClassAndTagCaches()
3402 Иначе
3404   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3405     Объявляет — TFuture<void> Task1 = Async(EAsyncExecution::TaskGraph, [&SetObjectPathCache]() { SetObjectPathCache(); });
3406     Объявляет — TFuture<void> Task2 = Async(EAsyncExecution::TaskGraph, [&SetPackageNameCache]() { SetPackageNameCache(); });
3407     Вызывает SetPackagePathCache()
3408     Вызывает SetClassAndTagCaches()
3409     Вызывает Task1.Wait()
3410     Вызывает Task2.Wait()
3411     Ветка препроцессора — #else
3412       Вызывает SetObjectPathCache()
3413       Объявляет — TFuture<void> Task1 = Async(EAsyncExecution::TaskGraph, [&SetPackagePathCache]() { SetPackagePathCache(); });
3414       Объявляет — TFuture<void> Task2 = Async(EAsyncExecution::TaskGraph, [&SetPackageNameCache]() { SetPackageNameCache(); });
3415       Вызывает SetClassAndTagCaches()
3416       Вызывает Task1.Wait()
3417       Вызывает Task2.Wait()
```

<a id="sym-1176214"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd53802

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3271 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd53802()
```

Лямбда AST · строки 3271–3281

```
3270 Захват лямбды — [this, &AssetDatas]
3272 Вызывает CachedAssets.Empty(NumAssets)
3273 Перебор — for (FAssetData* AssetData : AssetDatas)
3275   Если (AssetData)
3277     Вызывает CachedAssets.Add(AssetData)
3280 Вызывает ensure(NumAssets == CachedAssets.Num())
```

<a id="sym-1176215"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd53902

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3286 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd53902()
```

Лямбда AST · строки 3286–3303

```
3285 Захват лямбды — [this, &AssetDatas]
3287 Вызывает CachedAssetsByPackageName.Empty(AssetDatas.Num())
3288 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3289   Перебор — for (FAssetData* AssetData : AssetDatas)
3291     Если (AssetData)
3293       Вызывает CachedAssetsByPackageName.FindOrAdd(AssetData->PackageName).Add(AssetData)
3296   Ветка препроцессора — #else
3297     Вызывает CachedAssets.Enumerate([this](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex) { CachedAssetsByPackageName.Add(AssetData.PackageName, AssetIndex); return true; })
```

<a id="sym-1176216"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd53902::__anond736cbd53a02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3298 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd53902::__anond736cbd53a02(FAssetData& AssetData, FAssetDataPtrIndex AssetIndex)
```

Лямбда AST · строки 3298–3301

```
3297 Захват лямбды — [this]
3299 Вызывает CachedAssetsByPackageName.Add(AssetData.PackageName, AssetIndex)
3300 Возвращает true
```

<a id="sym-1176217"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd53b02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3306 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd53b02()
```

Лямбда AST · строки 3306–3324

```
3305 Захват лямбды — [this, &AssetDatas]
3307 Вызывает CachedAssetsByPath.Empty()
3308 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3309   Перебор — for (FAssetData* AssetData : AssetDatas)
3311     Если (AssetData)
3313       Вызывает CachedAssetsByPath.FindOrAdd(AssetData->PackagePath).Add(AssetData)
3316   Ветка препроцессора — #else
3317     Вызывает CachedAssets.Enumerate([this](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex) { CachedAssetsByPath.FindOrAdd(AssetData.PackagePath).Add(AssetIndex); return true; })
3323 Вызывает ShrinkMultimap(CachedAssetsByPath)
```

<a id="sym-1176218"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd53b02::__anond736cbd53c02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3318 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd53b02::__anond736cbd53c02(FAssetData& AssetData, FAssetDataPtrIndex AssetIndex)
```

Лямбда AST · строки 3318–3321

```
3317 Захват лямбды — [this]
3319 Вызывает CachedAssetsByPath.FindOrAdd(AssetData.PackagePath).Add(AssetIndex)
3320 Возвращает true
```

<a id="sym-1176219"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd53d02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3327 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd53d02()
```

Лямбда AST · строки 3327–3393

```
3326 Захват лямбды — [this, &AssetDatas]
3328 Вызывает CachedAssetsByClass.Empty()
3329 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3330   Перебор — for (FAssetData* AssetData : AssetDatas)
3332     Если (AssetData)
3334       Вызывает CachedAssetsByClass.FindOrAdd(AssetData->AssetClassPath).Add(AssetData)
3337   Ветка препроцессора — #else
3338     Вызывает CachedAssets.Enumerate([this](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex) { CachedAssetsByClass.FindOrAdd(AssetData.AssetClassPath).Add(AssetIndex); return true; })
3344 Вызывает ShrinkMultimap(CachedAssetsByClass)
3346 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3347   Вызывает CachedAssetsByTag.Empty()
3348   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3349     Перебор — for (FAssetData* AssetData : AssetDatas)
3351       Если (AssetData)
3353         Перебор — for (const TPair<FName, FAssetTagValueRef>& Pair : AssetData->TagsAndValues)
3355           Вызывает CachedAssetsByTag.FindOrAdd(Pair.Key).Add(AssetData)
3359     Ветка препроцессора — #else
3360       Вызывает CachedAssets.Enumerate([this](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex) { for (const TPair<FName, FAssetTagValueRef>& Pair : AssetData.TagsAndValues) { CachedAssetsByTag.FindOrAdd(Pair.Key).Add(AssetIndex); } return true; })
3369   Вызывает CachedAssetsByTag.Shrink()
3370   Перебор — for (auto& Pair : CachedAssetsByTag)
3372     Вызывает Pair.Value.Shrink()
3374   Ветка препроцессора — #else
3375     Вызывает CachedClassesByTag.Empty()
3376     Перебор — for (FAssetData* AssetData : AssetDatas)
3378       Если (AssetData)
3380         Перебор — for (const TPair<FName, FAssetTagValueRef>& Pair : AssetData->TagsAndValues)
3382           Вызывает CachedClassesByTag.FindOrAdd(Pair.Key).Add(AssetData->AssetClassPath)
3387     Вызывает CachedClassesByTag.Shrink()
3388     Перебор — for (TPair<FName, TSet<FTopLevelAssetPath>>& Pair : CachedClassesByTag)
3390       Вызывает Pair.Value.Shrink()
```

<a id="sym-1176220"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd53d02::__anond736cbd53e02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3339 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd53d02::__anond736cbd53e02(FAssetData& AssetData, FAssetDataPtrIndex AssetIndex)
```

Лямбда AST · строки 3339–3342

```
3338 Захват лямбды — [this]
3340 Вызывает CachedAssetsByClass.FindOrAdd(AssetData.AssetClassPath).Add(AssetIndex)
3341 Возвращает true
```

<a id="sym-1176221"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd53d02::__anond736cbd53f02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3361 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd53d02::__anond736cbd53f02(FAssetData& AssetData, FAssetDataPtrIndex AssetIndex)
```

Лямбда AST · строки 3361–3367

```
3360 Захват лямбды — [this]
3362 Перебор — for (const TPair<FName, FAssetTagValueRef>& Pair : AssetData.TagsAndValues)
3364   Вызывает CachedAssetsByTag.FindOrAdd(Pair.Key).Add(AssetIndex)
3366 Возвращает true
```

<a id="sym-1176222"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd54002

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3405 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd54002()
```

Лямбда AST · строки 3405–3405

```
3405 Захват лямбды — [&SetObjectPathCache]
3405 Вызывает SetObjectPathCache()
```

<a id="sym-1176223"></a>

## FAssetRegistryState::SetAssetDatas::__anond736cbd54102

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3406 · function

```
FAssetRegistryState::SetAssetDatas::__anond736cbd54102()
```

Лямбда AST · строки 3406–3406

```
3406 Захват лямбды — [&SetPackageNameCache]
3406 Вызывает SetPackageNameCache()
```

<a id="sym-1176224"></a>

## FAssetRegistryState::AddAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3422 · function

```
void FAssetRegistryState::AddAssetData(FAssetData * AssetData)
```

AST · строки 3422–3461

```
3424 Объявляет — using namespace UE::AssetRegistry::Private;
3426 Объявляет — bool bAlreadyInSet = false;
3427 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3428   Вызывает CachedAssets.Add(AssetData, &bAlreadyInSet)
3429   Объявляет — FAssetData* MapElement = AssetData;
3430   Ветка препроцессора — #else
3431     Объявляет — FAssetDataPtrIndex MapElement = CachedAssets.Add(AssetData, &bAlreadyInSet);
3433 Если (bAlreadyInSet)
3435   Вызывает UE_LOGF(LogAssetRegistry, Error, "AddAssetData called with ObjectPath %ls which already exists. " "This will overwrite and leak the existing AssetData.", *FCachedAssetKey(*AssetData).ToString())
3438 Иначе
3440   Операция — ++NumAssets
3443 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3444   Вызывает CachedAssetsByPackageName.FindOrAdd(AssetData->PackageName).Add(MapElement)
3445   Ветка препроцессора — #else
3446     Вызывает CachedAssetsByPackageName.Add(AssetData->PackageName, MapElement)
3448 Вызывает CachedAssetsByPath.FindOrAdd(AssetData->PackagePath).Add(MapElement)
3449 Вызывает CachedAssetsByClass.FindOrAdd(AssetData->AssetClassPath).Add(MapElement)
3451 Цикл — for (auto TagIt = AssetData->TagsAndValues.CreateConstIterator(); TagIt; ++TagIt)
3453   Объявляет — FName Key = TagIt.Key();
3455   Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3456     Вызывает CachedAssetsByTag.FindOrAdd(Key).Add(MapElement)
3457     Ветка препроцессора — #else
3458       Вызывает CachedClassesByTag.FindOrAdd(Key).Add(AssetData->AssetClassPath)
```

<a id="sym-1176225"></a>

## FAssetRegistryState::AddTagsToAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3463 · function

```
void FAssetRegistryState::AddTagsToAssetData(const FSoftObjectPath & InObjectPath,FAssetDataTagMap && InTagsAndValues)
```

AST с фрагментами · строки 3463–3489

```
3465 Объявляет — using namespace UE::AssetRegistry::Private;
3467 Если (InTagsAndValues.IsEmpty())
3469   Завершает вызов без значения
3472 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3473   Объявляет — FSetElementId Id = CachedAssets.FindId(FCachedAssetKey(InObjectPath));
3474   Если (!Id.IsValidId())
3474     Операция — 
3475   Ветка препроцессора — #else
3476     Объявляет — FAssetDataPtrIndex Id = CachedAssets.FindId(FCachedAssetKey(InObjectPath));
3477     Если (Id == AssetDataPtrIndexInvalid)
3477       Операция — 
3480 Вызывает UE_LOGF(LogAssetRegistry, Warning, "AddTagsToAssetData called with asset data that doesn't exist! Tags not added. ObjectPath: %ls", *InObjectPath.ToString())
3483 Завершает вызов без значения
3485 Объявляет — FAssetData* AssetData = CachedAssets[Id];
3486 Объявляет — FAssetDataTagMap Tags = AssetData->TagsAndValues.CopyMap();
3487 Вызывает Tags.Append(MoveTemp(InTagsAndValues))
3488 Вызывает SetTagsOnExistingAsset(AssetData, MoveTemp(Tags))
```

<a id="sym-1176226"></a>

## FAssetRegistryState::FilterTags

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3492 · function

```
void FAssetRegistryState::FilterTags(const FAssetRegistrySerializationOptions & Options)
```

Текст тела в диапазоне Ctags · строки 3492–3538

```
3494 Строка реализации — using namespace UE::AssetRegistry::Private;
3500 Директива препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3501 Цикл — for (auto& Pair : CachedAssetsByTag)
3503 Строка реализации — Pair.Value.Reset();
3505 Директива препроцессора — #else
3506 Цикл — for (TPair<FName, TSet<FTopLevelAssetPath>>& Pair : CachedClassesByTag)
3508 Строка реализации — Pair.Value.Reset();
3510 Директива препроцессора — #endif
3512 Директива препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3513 Цикл — for (FAssetData* AssetDataPtr : CachedAssets)
3515 Строка реализации — FAssetData& AssetData = *AssetDataPtr;
3516 Строка реализации — FAssetData* AssetIndex = AssetDataPtr;
3517 Директива препроцессора — #else
3518 Строка реализации — CachedAssets.Enumerate([this, &Options](FAssetData& AssetData, FAssetDataPtrIndex AssetIndex)
3520 Директива препроцессора — #endif
3521 Строка реализации — FilterTags(AssetData, Options);
3524 Цикл — for (auto TagIt = AssetData.TagsAndValues.CreateConstIterator(); TagIt; ++TagIt)
3526 Директива препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3527 Строка реализации — CachedAssetsByTag.FindOrAdd(TagIt.Key()).Add(AssetIndex);
3528 Директива препроцессора — #else
3529 Строка реализации — CachedClassesByTag.FindOrAdd(TagIt.Key()).Add(AssetData.AssetClassPath);
3530 Директива препроцессора — #endif
3532 Директива препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3534 Директива препроцессора — #else
3535 Возвращает — return true;
3536 Строка реализации — });
3537 Директива препроцессора — #endif
```

<a id="sym-1176227"></a>

## FAssetRegistryState::FilterTags

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3540 · function

```
void FAssetRegistryState::FilterTags(FAssetData & InOutAssetData,const FAssetRegistrySerializationOptions & Options)
```

AST · строки 3540–3550

```
3542 Объявляет — FAssetDataTagMap LocalTagsAndValues;
3543 Вызывает FilterTags(InOutAssetData.TagsAndValues, LocalTagsAndValues, Options.CookFilterlistTagsByClass.Find(InOutAssetData.AssetClassPath), Options)
3545 Если (LocalTagsAndValues != InOutAssetData.TagsAndValues)
3547   Записывает в InOutAssetData.TagsAndValues значение FAssetDataTagMapSharedView(MoveTemp(LocalTagsAndValues))
3549 Записывает в InOutAssetData.TaggedAssetBundles значение FAssetRegistryState::FilterBundles(InOutAssetData.TaggedAssetBundles, Options)
```

<a id="sym-1176228"></a>

## FAssetRegistryState::SetTagsOnExistingAsset

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3552 · function

```
void FAssetRegistryState::SetTagsOnExistingAsset(FAssetData * AssetData,FAssetDataTagMap && NewTags)
```

AST · строки 3552–3593

```
3555 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3556   Объявляет — FAssetData* AssetIndex = AssetData;
3557   Ветка препроцессора — #else
3558     Объявляет — FAssetDataPtrIndex AssetIndex = CachedAssets.FindId(FCachedAssetKey(AssetData));
3560 Цикл — for (auto TagIt = AssetData->TagsAndValues.CreateConstIterator(); TagIt; ++TagIt)
3562   Объявляет — const FName FNameKey = TagIt.Key();
3564   Если (!NewTags.Contains(FNameKey))
3566     Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3567       Объявляет — auto* OldTagAssets = CachedAssetsByTag.Find(FNameKey);
3568       Если (OldTagAssets)
3570         Вызывает OldTagAssets->Remove(AssetIndex)
3572       Ветка препроцессора — #else
3579 Цикл — for (auto TagIt = NewTags.CreateConstIterator(); TagIt; ++TagIt)
3581   Объявляет — const FName FNameKey = TagIt.Key();
3583   Если (!AssetData->TagsAndValues.Contains(FNameKey))
3585     Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3586       Вызывает CachedAssetsByTag.FindOrAdd(FNameKey).Add(AssetIndex)
3587       Ветка препроцессора — #else
3588         Вызывает CachedClassesByTag.FindOrAdd(FNameKey).Add(AssetData->AssetClassPath)
3592 Записывает в AssetData->TagsAndValues значение FAssetDataTagMapSharedView(MoveTemp(NewTags))
```

<a id="sym-1176229"></a>

## FAssetRegistryState::SetDependencyNodeSorting

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3595 · function

```
void FAssetRegistryState::SetDependencyNodeSorting(bool bSortDependencies,bool bSortReferencers)
```

AST · строки 3595–3606

```
3597 Перебор — for (TPair<FAssetIdentifier, FDependsNode*>& Pair : CachedDependsNodes)
3599   Объявляет — FDependsNode* DependsNode = Pair.Value;
3600   Объявляет — const bool bOldAllowShrinking = DependsNode->GetAllowShrinking();
3601   Вызывает DependsNode->SetAllowShrinking(true)
3602   Вызывает DependsNode->SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, bSortDependencies)
3603   Вызывает DependsNode->SetIsReferencersSorted(bSortReferencers)
3604   Вызывает DependsNode->SetAllowShrinking(bOldAllowShrinking)
```

<a id="sym-1176230"></a>

## FAssetRegistryState::UpdateAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3608 · function

```
void FAssetRegistryState::UpdateAssetData(const FAssetData & NewAssetData,bool bCreateIfNotExists)
```

AST · строки 3608–3619

```
3610 Объявляет — FAssetData* AssetData = GetMutableAssetByObjectPath(FCachedAssetKey(NewAssetData));
3611 Если (AssetData)
3613   Вызывает UpdateAssetData(AssetData, NewAssetData)
3615 Иначе
3615   Если (bCreateIfNotExists)
3617     Вызывает AddAssetData(new FAssetData(NewAssetData))
```

<a id="sym-1176231"></a>

## FAssetRegistryState::UpdateAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3621 · function

```
void FAssetRegistryState::UpdateAssetData(FAssetData && NewAssetData,bool bCreateIfNotExists)
```

AST · строки 3621–3632

```
3623 Объявляет — FAssetData* AssetData = GetMutableAssetByObjectPath(FCachedAssetKey(NewAssetData));
3624 Если (AssetData)
3626   Вызывает UpdateAssetData(AssetData, MoveTemp(NewAssetData))
3628 Иначе
3628   Если (bCreateIfNotExists)
3630     Вызывает AddAssetData(new FAssetData(MoveTemp(NewAssetData)))
```

<a id="sym-1176232"></a>

## FAssetRegistryState::UpdateAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3634 · function

```
void FAssetRegistryState::UpdateAssetData(FAssetData * AssetData,const FAssetData & NewAssetData,bool * bOutModified)
```

AST · строки 3634–3637

```
3636 Вызывает UpdateAssetData(AssetData, FAssetData(NewAssetData), bOutModified)
```

<a id="sym-1176233"></a>

## FAssetRegistryState::UpdateAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3639 · function

```
void FAssetRegistryState::UpdateAssetData(FAssetData * AssetData,FAssetData && NewAssetData,bool * bOutModified)
```

AST · строки 3639–3788

```
3641 Объявляет — using namespace UE::AssetRegistry::Private;
3643 Объявляет — bool bKeyFieldIsModified = false;
3644 Объявляет — FCachedAssetKey OldKey(AssetData);
3645 Объявляет — FCachedAssetKey NewKey(NewAssetData);
3647 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3648   Объявляет — FAssetData* AssetIndex = AssetData;
3649   Ветка препроцессора — #else
3650     Объявляет — FAssetDataPtrIndex AssetIndex = CachedAssets.FindId(OldKey);
3651     Вызывает check(AssetIndex != AssetDataPtrIndexInvalid)
3655 Если (OldKey != NewKey)
3657   Записывает в bKeyFieldIsModified значение true
3658   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3659     Объявляет — int32 NumRemoved = CachedAssets.Remove(OldKey);
3660     Ветка препроцессора — #else
3661       Объявляет — int32 NumRemoved = CachedAssets.RemoveOnlyKeyLookup(OldKey);
3663   Вызывает check(NumRemoved <= 1)
3664   Если (NumRemoved == 0)
3666     Вызывает UE_LOGF(LogAssetRegistry, Error, "UpdateAssetData called on AssetData %ls that is not present in the AssetRegistry.", *AssetData->GetObjectPathString())
3670   Обновляет NumAssets операцией -= с NumRemoved
3674 Если (AssetData->PackageName != NewAssetData.PackageName)
3676   Записывает в bKeyFieldIsModified значение true
3677   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3678     Вызывает CachedAssetsByPackageName.Find(AssetData->PackageName)->Remove(AssetIndex)
3679     Вызывает CachedAssetsByPackageName.FindOrAdd(NewAssetData.PackageName).Add(AssetIndex)
3680     Ветка препроцессора — #else
3681       Вызывает CachedAssetsByPackageName.Remove(AssetData->PackageName, AssetIndex)
3682       Вызывает CachedAssetsByPackageName.Add(NewAssetData.PackageName, AssetIndex)
3687 Если (AssetData->PackagePath != NewAssetData.PackagePath)
3689   Записывает в bKeyFieldIsModified значение true
3691   Вызывает CachedAssetsByPath.Find(AssetData->PackagePath)->Remove(AssetIndex)
3692   Вызывает CachedAssetsByPath.FindOrAdd(NewAssetData.PackagePath).Add(AssetIndex)
3698 Если (AssetData->AssetClassPath != NewAssetData.AssetClassPath)
3700   Записывает в bKeyFieldIsModified значение true
3702   Вызывает CachedAssetsByClass.Find(AssetData->AssetClassPath)->Remove(AssetIndex)
3703   Вызывает CachedAssetsByClass.FindOrAdd(NewAssetData.AssetClassPath).Add(AssetIndex)
3709 Если (AssetData->TagsAndValues != NewAssetData.TagsAndValues)
3711   Записывает в bKeyFieldIsModified значение true
3712   Цикл — for (auto TagIt = AssetData->TagsAndValues.CreateConstIterator(); TagIt; ++TagIt)
3714     Объявляет — const FName FNameKey = TagIt.Key();
3716     Если (!NewAssetData.TagsAndValues.Contains(FNameKey))
3718       Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3719         Вызывает CachedAssetsByTag.Find(FNameKey)->Remove(AssetIndex)
3720         Ветка препроцессора — #else
3727   Цикл — for (auto TagIt = NewAssetData.TagsAndValues.CreateConstIterator(); TagIt; ++TagIt)
3729     Объявляет — const FName FNameKey = TagIt.Key();
3731     Если (!AssetData->TagsAndValues.Contains(FNameKey))
3733       Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
3734         Вызывает CachedAssetsByTag.FindOrAdd(FNameKey).Add(AssetIndex)
3735         Ветка препроцессора — #else
3736           Вызывает CachedClassesByTag.FindOrAdd(FNameKey).Add(AssetData->AssetClassPath)
3746 Если (bOutModified)
3752   Записывает в *bOutModified значение bKeyFieldIsModified || AssetData->AssetName != NewAssetData.AssetName || AssetData->PackageFlags != NewAssetData.PackageFlags || !AssetData->HasSameChunkIDs(NewAssetData) || (AssetData->TaggedAssetBundles.IsValid() != NewAssetData.TaggedAssetBundles.IsValid() || (AssetData->TaggedAssetBundles.IsValid() && // First check whether the pointers are the same AssetData->TaggedAssetBundles.Get() != NewAssetData.TaggedAssetBundles.Get() // If the pointers differ, check whether the contents differ && *AssetData->TaggedAssetBundles != *NewAssetData.TaggedAssetBundles ))
3766 Записывает в *AssetData значение MoveTemp(NewAssetData)
3769 Если (OldKey != NewKey)
3771   Объявляет — bool bExisting = false;
3772   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3773     Вызывает CachedAssets.Add(AssetData, &bExisting)
3774     Ветка препроцессора — #else
3775       Вызывает CachedAssets.AddKeyLookup(AssetData, AssetIndex, &bExisting)
3777   Если (bExisting)
3779     Вызывает UE_LOGF(LogAssetRegistry, Error, "UpdateAssetData called with a change in ObjectPath from Old=\"%ls\" to New=\"%ls\", " "but the new ObjectPath is already present with another AssetData. This will overwrite and leak the existing AssetData.", *OldKey.ToString(), *NewKey.ToString())
3783   Иначе
3785     Операция — ++NumAssets
```

<a id="sym-1176234"></a>

## FAssetRegistryState::UpdateAssetDataPackageFlags

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3790 · function

```
bool FAssetRegistryState::UpdateAssetDataPackageFlags(FName PackageName,uint32 PackageFlags)
```

AST · строки 3790–3800

```
3792 Объявляет — bool bFoundValue = false;
3793 Вызывает EnumerateMutableAssetsByPackageName(PackageName, [&bFoundValue, PackageFlags](FAssetData* AssetData) { AssetData->PackageFlags = PackageFlags; bFoundValue = true; return true; })
3799 Возвращает bFoundValue
```

<a id="sym-1176235"></a>

## FAssetRegistryState::UpdateAssetDataPackageFlags::__anond736cbd54202

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3794 · function

```
FAssetRegistryState::UpdateAssetDataPackageFlags::__anond736cbd54202(FAssetData* AssetData)
```

Лямбда AST · строки 3794–3798

```
3793 Захват лямбды — [&bFoundValue, PackageFlags]
3795 Записывает в AssetData->PackageFlags значение PackageFlags
3796 Записывает в bFoundValue значение true
3797 Возвращает true
```

<a id="sym-1176236"></a>

## FAssetRegistryState::RemoveAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3802 · function

```
void FAssetRegistryState::RemoveAssetData(FAssetData * AssetData,bool bRemoveDependencyData,bool & bOutRemovedAssetData,bool & bOutRemovedPackageData)
```

AST · строки 3802–3810

```
3805 Объявляет — TBitArray<> bOutRemovedAssetDatas(false, 1);
3806 Объявляет — TBitArray<> bOutRemovedPackageDatas(false, 1);
3807 Вызывает RemoveAssetDatas({ &AssetData, 1 }, bRemoveDependencyData, bOutRemovedAssetDatas, bOutRemovedPackageDatas)
3808 Записывает в bOutRemovedAssetData значение bOutRemovedAssetDatas[0]
3809 Записывает в bOutRemovedPackageData значение bOutRemovedPackageDatas[0]
```

<a id="sym-1176237"></a>

## FAssetRegistryState::RemoveAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3812 · function

```
void FAssetRegistryState::RemoveAssetDatas(TArrayView<FAssetData * > AssetDatas,bool bRemoveDependencyData,TBitArray<> & bOutRemovedAssetData,TBitArray<> & bOutRemovedPackageData)
```

Передаёт управление RemoveAssetDatasImpl с аргументами AssetDatas, bRemoveDependencyData, bOutRemovedAssetData, bOutRemovedPackageData. Сам вызов записан как отдельная инструкция.

AST · строки 3812–3816

```
3815 Вызывает RemoveAssetDatasImpl(AssetDatas, bRemoveDependencyData, bOutRemovedAssetData, bOutRemovedPackageData)
```

<a id="sym-1176238"></a>

## FAssetRegistryState::RemoveAssetDatasImpl

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3819 · function

```
void FAssetRegistryState::RemoveAssetDatasImpl(TArrayView<FAssetData * > AssetDatas,bool bRemoveDependencyData,TBitArray<BitArrayAllocator> & bOutRemovedAssetDatas,TBitArray<BitArrayAllocator> & bOutRemovedPackageDatas)
```

AST с фрагментами · строки 3819–3855

```
3822 Объявляет — using namespace UE::AssetRegistry::Private;
3824 Вызывает bOutRemovedAssetDatas.SetNum(AssetDatas.Num(), false)
3825 Вызывает bOutRemovedPackageDatas.SetNum(AssetDatas.Num(), false)
3827 Объявляет — TArray<FCachedAssetKey, TInlineAllocator<1>> AssetKeys;
3828 Вызывает AssetKeys.Reserve(AssetDatas.Num())
3829 Ветка препроцессора — #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3830   Объявляет — TArray<FAssetDataPtrIndex, TInlineAllocator<1>> AssetIndices;
3831   Вызывает AssetIndices.Reserve(AssetDatas.Num())
3833 Перебор — for (FAssetData* AssetData : AssetDatas)
3835   Объявляет — FCachedAssetKey& AssetKey = AssetKeys.Emplace_GetRef(AssetData);
3836   Операция — (void) AssetKey
3837   Ветка препроцессора — #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3838     Вызывает AssetIndices.Add(CachedAssets.FindId(AssetKey))
3842 Вызывает RemoveAssetDatasImpl(AssetDatas, AssetKeys, bRemoveDependencyData, #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS AssetIndices, #endif bOutRemovedAssetDatas, bOutRemovedPackageDatas )
3849 Цикл — for (TBitArray<>::FConstIterator It(bOutRemovedAssetDatas); It; ++It)
3851   Вызывает UE_CLOGF(!It.GetValue(), LogAssetRegistry, Error, "RemoveAssetData called on AssetData %ls that is not present in the AssetRegistry.", *FCachedAssetKey(*AssetDatas[It.GetIndex()]).ToString())
```

<a id="sym-1176239"></a>

## FAssetRegistryState::RemoveAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3857 · function

```
void FAssetRegistryState::RemoveAssetData(const FSoftObjectPath & AssetPath,bool bRemoveDependencyData,bool & bOutRemovedAssetData,bool & bOutRemovedPackageData)
```

AST с фрагментами · строки 3857–3882

```
3860 Объявляет — using namespace UE::AssetRegistry::Private;
3862 Объявляет — FCachedAssetKey Key(AssetPath);
3863 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3864   Объявляет — FAssetData** AssetDataPtrPtr = CachedAssets.Find(Key);
3865   Объявляет — FAssetData* AssetData = AssetDataPtrPtr ? *AssetDataPtrPtr : nullptr;
3866   Ветка препроцессора — #else
3867     Объявляет — FAssetDataPtrIndex AssetIndex = CachedAssets.FindId(Key);
3868     Объявляет — FAssetData* AssetData = AssetIndex != AssetDataPtrIndexInvalid ? CachedAssets[AssetIndex] : nullptr;
3870 Если (!AssetData)
3872   Записывает в bOutRemovedAssetData значение false
3873   Записывает в bOutRemovedPackageData значение false
3874   Завершает вызов без значения
3876 Вызывает RemoveAssetData(AssetData, Key, bRemoveDependencyData, #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS AssetIndex, #endif bOutRemovedAssetData, bOutRemovedPackageData )
```

<a id="sym-1176240"></a>

## FAssetRegistryState::RemoveAssetData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3884 · function

```
void FAssetRegistryState::RemoveAssetData(FAssetData * AssetData,const FCachedAssetKey & Key,bool bRemoveDependencyData,UE::AssetRegistry::Private::FAssetDataPtrIndex AssetIndex,bool & bOutRemovedAssetData,bool & bOutRemovedPackageData)
```

AST с фрагментами · строки 3884–3902

```
3892 Объявляет — TBitArray<> bOutRemovedAssetDatas(false, 1);
3893 Объявляет — TBitArray<> bOutRemovedPackageDatas(false, 1);
3894 Вызывает RemoveAssetDatasImpl({ &AssetData, 1 }, { &Key, 1 }, bRemoveDependencyData, #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS { &AssetIndex, 1 }, #endif bOutRemovedAssetDatas, bOutRemovedPackageDatas )
3900 Записывает в bOutRemovedAssetData значение bOutRemovedAssetDatas[0]
3901 Записывает в bOutRemovedPackageData значение bOutRemovedPackageDatas[0]
```

<a id="sym-1176241"></a>

## FAssetRegistryState::RemoveAssetDatasImpl

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3905 · function

```
void FAssetRegistryState::RemoveAssetDatasImpl(TArrayView<FAssetData * > AssetDatas,TArrayView<const FCachedAssetKey> Keys,bool bRemoveDependencyData,TArrayView<UE::AssetRegistry::Private::FAssetDataPtrIndex> AssetIndices,TBitArray<BitArrayAllocator> & bOutRemovedAssetDatas,TBitArray<BitArrayAllocator> & bOutRemovedPackageDatas)
```

AST с фрагментами · строки 3905–4088

```
3913 Объявляет — using namespace UE::AssetRegistry::Private;
3914 Объявляет — using namespace UE::Tasks;
3916 Объявляет — auto RemoveFromPackageAssets = [this, AssetDatas, Keys, bRemoveDependencyData, &bOutRemovedPackageDatas #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS ,AssetIndices #endif ]() { TSet<FAssetIdentifier, DefaultKeyFuncs<FAssetIdentifier>, TInlineSetAllocator<1>> PackagesToRemove; PackagesToRemove.Reserve(Keys.Num()); for (int32 Index = 0; Index < Keys.Num(); Index++) { bOutRemovedPackageDatas[Index] = false; FAssetData* AssetData = AssetDatas[Index]; #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS FAssetData* AssetIndex = AssetData; TArray<FAssetData*, TInlineAllocator<1>>* OldPackageAssets = CachedAssetsByPackageName.Find(AssetData->PackageName); bool bRemovedAssetFromPackageAssets = OldPackageAssets->RemoveSingleSwap(AssetIndex, EAllowShrinking::No) > 0; bool bOldPackageAssetsEmpty = bRemovedAssetFromPackageAssets && OldPackageAssets->Num() == 0; if (bOldPackageAssetsEmpty) { CachedAssetsByPackageName.Remove(AssetData->PackageName); } #else UE::AssetRegistry::Private::FAssetDataPtrIndex AssetIndex = AssetIndices[Index]; bool bRemovedAssetFromPackageAssets = CachedAssetsByPackageName.Remove(AssetData->PackageName, AssetIndex) > 0; bool bOldPackageAssetsEmpty = bRemovedAssetFromPackageAssets && !CachedAssetsByPackageName.Contains(AssetData->PackageName); #endif if (bOldPackageAssetsEmpty) { PackagesToRemove.Add(AssetData->PackageName); } bOutRemovedPackageDatas[Index] = bOldPackageAssetsEmpty; } // Only remove dependencies and package data if there are no other known assets in the package if (bRemoveDependencyData && !PackagesToRemove.IsEmpty()) { // We need to update the cached dependencies references cache so that they know we no // longer exist and so don't reference them.
				if (PackagesToRemove.Num() == 1)
				{
					// It's common enough to remove a single package at // a time we should special case it RemoveDependsNode(*PackagesToRemove.FindArbitraryElement()); } else { RemoveDependsNodes(PackagesToRemove); } } // Remove the package data as well RemovePackageData(PackagesToRemove); };
3976 Объявляет — auto RemoveFromOtherAccelerators = [this, AssetDatas, Keys #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS , AssetIndices #endif ]() { #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS TMap<FTopLevelAssetPath, TSet<FAssetData*>> RemovedAssetsForClass; #else TMap<FTopLevelAssetPath, TSet<UE::AssetRegistry::Private::FAssetDataPtrIndex>> RemovedAssetsForClass; #endif for (int32 Index = 0; Index < Keys.Num(); Index++) { FAssetData* AssetData = AssetDatas[Index]; #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS FAssetData* AssetIndex = AssetData; #else UE::AssetRegistry::Private::FAssetDataPtrIndex AssetIndex = AssetIndices[Index]; #endif CachedAssetsByPath.Find(AssetData->PackagePath)->RemoveSingleSwap(AssetIndex); auto& ArrayOfAssetIndex = RemovedAssetsForClass.FindOrAdd(AssetData->AssetClassPath); if (ArrayOfAssetIndex.IsEmpty()) { ArrayOfAssetIndex.Reserve(CachedAssetsByClass.Find(AssetData->AssetClassPath)->Num()); } ArrayOfAssetIndex.Add(AssetIndex); #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG for (auto TagIt = AssetData->TagsAndValues.CreateConstIterator(); TagIt; ++TagIt) { CachedAssetsByTag.Find(TagIt.Key())->Remove(AssetIndex); } #else // For CachedClassesByTag, we do not need to remove the asset's class from the entries // for the old tags. The class is not changed and still has the possibility of containing the tags. #endif } // Remove the FAssetData from their class list. We do this as one operation per class, and with the removed // AssetDatas in a TSet, because the class list is a TArray and it would be expensive to find each removed // AssetData in the TArray and call RemoveSwap on it. for (const auto& ClassPathAndSetOfAssetIndexPair : RemovedAssetsForClass) { const FTopLevelAssetPath& ClassPath = ClassPathAndSetOfAssetIndexPair.Key; const auto& SetOfRemovedAssetIndex = ClassPathAndSetOfAssetIndexPair.Value; CachedAssetsByClass.Find(ClassPath)->RemoveAllSwap([&SetOfRemovedAssetIndex](auto ExistingAssetIndex) { return SetOfRemovedAssetIndex.Contains(ExistingAssetIndex); }, EAllowShrinking::Yes); } };
4032 Объявляет — auto RemoveFromCachedAssets = [this, Keys, &bOutRemovedAssetDatas]() { for (int32 Index = 0; Index < Keys.Num(); Index++) { const FCachedAssetKey& Key = Keys[Index]; int32 NumRemoved = CachedAssets.Remove(Key); bOutRemovedAssetDatas[Index] = NumRemoved > 0; if (NumRemoved > 0) { NumAssets--; } } };
4047 Объявляет — constexpr int32 MinCountForMultiThreaded = 100;
4048 Если (Keys.Num() < MinCountForMultiThreaded)
4051   Вызывает RemoveFromPackageAssets()
4052   Вызывает RemoveFromOtherAccelerators()
4053   Вызывает RemoveFromCachedAssets()
4055 Иначе
4057   Объявляет — FTask RemoveFromPackageAssetsTask = Launch(TEXT("RemoveAssetDatasImpl_PackageAssets"), MoveTemp(RemoveFromPackageAssets), ETaskPriority::Default, EExtendedTaskPriority::None);
4059   Объявляет — FTask RemoveFromOtherAcceleratorsTask = Launch(TEXT("RemoveAssetDatasImpl_OtherAccelerators"), MoveTemp(RemoveFromOtherAccelerators), ETaskPriority::Default, EExtendedTaskPriority::None);
4061   Объявляет — FTask RemoveFromCachedAssetsTask = Launch(TEXT("RemoveAssetDatasImpl_CachedAssets"), MoveTemp(RemoveFromCachedAssets), #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS // In the UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS case the other containers hold an index into // CachedAssets, so we can only remove from CachedAssets after removing from all other containers. UE::Tasks::Prerequisites(RemoveFromPackageAssetsTask, RemoveFromOtherAcceleratorsTask), #endif ETaskPriority::Default, EExtendedTaskPriority::None);
4070   Вызывает RemoveFromPackageAssetsTask.Wait()
4071   Вызывает RemoveFromOtherAcceleratorsTask.Wait()
4072   Вызывает RemoveFromCachedAssetsTask.Wait()
4077 Если (PreallocatedAssetDataBuffers.Num() == 0)
4079   Цикл — for (int32 Index = 0; Index < Keys.Num(); Index++)
4081     Объявляет — FAssetData* AssetData = AssetDatas[Index];
4082     Если (bOutRemovedAssetDatas[Index])
4084       Операция — delete AssetData
```

<a id="sym-1176242"></a>

## FAssetRegistryState::RemoveAssetDatasImpl::__anond736cbd54302

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3922 · function

```
FAssetRegistryState::RemoveAssetDatasImpl::__anond736cbd54302()
```

Лямбда AST · строки 3922–3974

```
3917 Захват лямбды — [this, AssetDatas, Keys, bRemoveDependencyData, &bOutRemovedPackageDatas #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS ,AssetIndices #endif ]
3923 Объявляет — TSet<FAssetIdentifier, DefaultKeyFuncs<FAssetIdentifier>, TInlineSetAllocator<1>> PackagesToRemove;
3924 Вызывает PackagesToRemove.Reserve(Keys.Num())
3926 Цикл — for (int32 Index = 0; Index < Keys.Num(); Index++)
3928   Записывает в bOutRemovedPackageDatas[Index] значение false
3930   Объявляет — FAssetData* AssetData = AssetDatas[Index];
3932   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3933     Объявляет — FAssetData* AssetIndex = AssetData;
3935     Объявляет — TArray<FAssetData*, TInlineAllocator<1>>* OldPackageAssets = CachedAssetsByPackageName.Find(AssetData->PackageName);
3936     Объявляет — bool bRemovedAssetFromPackageAssets = OldPackageAssets->RemoveSingleSwap(AssetIndex, EAllowShrinking::No) > 0;
3937     Объявляет — bool bOldPackageAssetsEmpty = bRemovedAssetFromPackageAssets && OldPackageAssets->Num() == 0;
3938     Если (bOldPackageAssetsEmpty)
3940       Вызывает CachedAssetsByPackageName.Remove(AssetData->PackageName)
3942     Ветка препроцессора — #else
3943       Объявляет — UE::AssetRegistry::Private::FAssetDataPtrIndex AssetIndex = AssetIndices[Index];
3944       Объявляет — bool bRemovedAssetFromPackageAssets = CachedAssetsByPackageName.Remove(AssetData->PackageName, AssetIndex) > 0;
3945       Объявляет — bool bOldPackageAssetsEmpty = bRemovedAssetFromPackageAssets && !CachedAssetsByPackageName.Contains(AssetData->PackageName);
3947   Если (bOldPackageAssetsEmpty)
3949     Вызывает PackagesToRemove.Add(AssetData->PackageName)
3952   Записывает в bOutRemovedPackageDatas[Index] значение bOldPackageAssetsEmpty
3956 Если (bRemoveDependencyData && !PackagesToRemove.IsEmpty())
3960   Если (PackagesToRemove.Num() == 1)
3964     Вызывает RemoveDependsNode(*PackagesToRemove.FindArbitraryElement())
3966   Иначе
3968     Вызывает RemoveDependsNodes(PackagesToRemove)
3973 Вызывает RemovePackageData(PackagesToRemove)
```

<a id="sym-1176243"></a>

## FAssetRegistryState::RemoveAssetDatasImpl::__anond736cbd54402

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 3982 · function

```
FAssetRegistryState::RemoveAssetDatasImpl::__anond736cbd54402()
```

Лямбда AST · строки 3982–4030

```
3977 Захват лямбды — [this, AssetDatas, Keys #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS , AssetIndices #endif ]
3983 Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3984   Объявляет — TMap<FTopLevelAssetPath, TSet<FAssetData*>> RemovedAssetsForClass;
3985   Ветка препроцессора — #else
3986     Объявляет — TMap<FTopLevelAssetPath, TSet<UE::AssetRegistry::Private::FAssetDataPtrIndex>> RemovedAssetsForClass;
3989 Цикл — for (int32 Index = 0; Index < Keys.Num(); Index++)
3991   Объявляет — FAssetData* AssetData = AssetDatas[Index];
3993   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
3994     Объявляет — FAssetData* AssetIndex = AssetData;
3995     Ветка препроцессора — #else
3996       Объявляет — UE::AssetRegistry::Private::FAssetDataPtrIndex AssetIndex = AssetIndices[Index];
3999   Вызывает CachedAssetsByPath.Find(AssetData->PackagePath)->RemoveSingleSwap(AssetIndex)
4000   Объявляет — auto& ArrayOfAssetIndex = RemovedAssetsForClass.FindOrAdd(AssetData->AssetClassPath);
4001   Если (ArrayOfAssetIndex.IsEmpty())
4003     Вызывает ArrayOfAssetIndex.Reserve(CachedAssetsByClass.Find(AssetData->AssetClassPath)->Num())
4005   Вызывает ArrayOfAssetIndex.Add(AssetIndex)
4007   Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
4008     Цикл — for (auto TagIt = AssetData->TagsAndValues.CreateConstIterator(); TagIt; ++TagIt)
4010       Вызывает CachedAssetsByTag.Find(TagIt.Key())->Remove(AssetIndex)
4012     Ветка препроцессора — #else
4021 Перебор — for (const auto& ClassPathAndSetOfAssetIndexPair : RemovedAssetsForClass)
4023   Объявляет — const FTopLevelAssetPath& ClassPath = ClassPathAndSetOfAssetIndexPair.Key;
4024   Объявляет — const auto& SetOfRemovedAssetIndex = ClassPathAndSetOfAssetIndexPair.Value;
4025   Вызывает CachedAssetsByClass.Find(ClassPath)->RemoveAllSwap([&SetOfRemovedAssetIndex](auto ExistingAssetIndex) { return SetOfRemovedAssetIndex.Contains(ExistingAssetIndex); }, EAllowShrinking::Yes)
```

<a id="sym-1176244"></a>

## FAssetRegistryState::RemoveAssetDatasImpl::__anond736cbd54402::__anond736cbd54502

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4026 · function

```
FAssetRegistryState::RemoveAssetDatasImpl::__anond736cbd54402::__anond736cbd54502(auto ExistingAssetIndex)
```

Лямбда AST · строки 4026–4028

```
4025 Захват лямбды — [&SetOfRemovedAssetIndex]
4027 Возвращает SetOfRemovedAssetIndex.Contains(ExistingAssetIndex)
```

<a id="sym-1176245"></a>

## FAssetRegistryState::RemoveAssetDatasImpl::__anond736cbd54602

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4034 · function

```
FAssetRegistryState::RemoveAssetDatasImpl::__anond736cbd54602()
```

Лямбда AST · строки 4034–4045

```
4033 Захват лямбды — [this, Keys, &bOutRemovedAssetDatas]
4035 Цикл — for (int32 Index = 0; Index < Keys.Num(); Index++)
4037   Объявляет — const FCachedAssetKey& Key = Keys[Index];
4038   Объявляет — int32 NumRemoved = CachedAssets.Remove(Key);
4039   Записывает в bOutRemovedAssetDatas[Index] значение NumRemoved > 0
4040   Если (NumRemoved > 0)
4042     Операция — NumAssets--
```

<a id="sym-1176246"></a>

## FAssetRegistryState::Shrink

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4090 · function

```
void FAssetRegistryState::Shrink()
```

AST · строки 4090–4110

```
4092 Вызывает CachedAssets.Shrink()
4094 Ветка препроцессора — #if UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
4095   Вызывает IndirectAssetDataArrays.Shrink()
4098 Вызывает CachedAssetsByPackageName.Shrink()
4099 Вызывает ShrinkMultimap(CachedAssetsByPath)
4100 Вызывает ShrinkMultimap(CachedAssetsByClass)
4102 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
4103   Вызывает CachedAssetsByTag.Shrink()
4104   Ветка препроцессора — #else
4105     Вызывает CachedClassesByTag.Shrink()
4108 Вызывает CachedDependsNodes.Shrink()
4109 Вызывает CachedPackageData.Shrink()
```

<a id="sym-1176247"></a>

## FAssetRegistryState::FindDependsNode

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4112 · function

```
FDependsNode * FAssetRegistryState::FindDependsNode(const FAssetIdentifier & Identifier) const
```

AST · строки 4112–4123

```
4114 Объявляет — FDependsNode*const* FoundNode = CachedDependsNodes.Find(Identifier);
4115 Если (FoundNode)
4117   Возвращает *FoundNode
4119 Иначе
4121   Возвращает nullptr
```

<a id="sym-1176248"></a>

## FAssetRegistryState::CreateOrFindDependsNode

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4125 · function

```
FDependsNode * FAssetRegistryState::CreateOrFindDependsNode(const FAssetIdentifier & Identifier,bool * bAlreadyExists)
```

AST · строки 4125–4142

```
4127 Объявляет — bool bLocalAlreadyExists = true;
4128 Объявляет — FDependsNode*& Node = CachedDependsNodes.FindOrAdd(Identifier);
4129 Если (Node == nullptr)
4131   Записывает в bLocalAlreadyExists значение false
4132   Записывает в Node значение new FDependsNode(Identifier)
4133   Операция — NumDependsNodes++
4136 Если (bAlreadyExists)
4138   Записывает в *bAlreadyExists значение bLocalAlreadyExists
4141 Возвращает Node
```

<a id="sym-1176249"></a>

## FAssetRegistryState::RemoveDependsNode

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4144 · function

```
bool FAssetRegistryState::RemoveDependsNode(const FAssetIdentifier & Identifier)
```

AST · строки 4144–4187

```
4146 Объявляет — FDependsNode** NodePtr = CachedDependsNodes.Find(Identifier);
4148 Если (NodePtr != nullptr)
4150   Объявляет — FDependsNode* Node = *NodePtr;
4151   Если (Node != nullptr)
4153     Объявляет — TArray<FDependsNode*> DependencyNodes;
4154     Вызывает Node->GetDependencies(DependencyNodes)
4157     Перебор — for (FDependsNode* DependencyNode : DependencyNodes)
4159       Вызывает DependencyNode->RemoveReferencer(Node)
4162     Объявляет — TArray<FDependsNode*> ReferencerNodes;
4163     Вызывает Node->GetReferencers(ReferencerNodes)
4166     Перебор — for (FDependsNode* ReferencerNode : ReferencerNodes)
4168       Вызывает ReferencerNode->RemoveDependency(Node)
4172     Вызывает CachedDependsNodes.Remove(Identifier)
4173     Операция — NumDependsNodes--
4177     Если (PreallocatedDependsNodeDataBuffers.Num() == 0)
4179       Операция — delete Node
4182     Возвращает true
4186 Возвращает false
```

<a id="sym-1176250"></a>

## FAssetRegistryState::RemoveDependsNodes

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4189 · function

```
bool FAssetRegistryState::RemoveDependsNodes(const TSet<FAssetIdentifier> & Identifiers,ERemoveDependsFlags Flags)
```

AST · строки 4189–4326

```
4192 Объявляет — using namespace UE::Tasks;
4194 Объявляет — const bool bRemoveOrphans = EnumHasAnyFlags(Flags, ERemoveDependsFlags::RemoveOrphans);
4195 Объявляет — TSet<FDependsNode*> NodesToRemove;
4196 Вызывает NodesToRemove.Reserve(Identifiers.Num())
4199 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemoveDependsNode_UpdateCachedDependsNode)
4200 Перебор — for (FAssetIdentifier Identifier : Identifiers)
4202   Объявляет — FDependsNode** NodePtr = CachedDependsNodes.Find(Identifier);
4203   Если (NodePtr)
4205     Если (FDependsNode* Node = *NodePtr)
4207       Вызывает NodesToRemove.Add(Node)
4208       Вызывает CachedDependsNodes.Remove(Identifier)
4214 Объявляет — TMpscQueue<FDependsNode*> OrphansToRemoveQueue;
4215 Объявляет — TMap<FDependsNode*, TSet<FDependsNode*>> RemovedReferences;
4216 Объявляет — FTask PopulateTask = Launch(TEXT("RemoveDependsNode_PopulateSchedule"), [&NodesToRemove, &RemovedReferences, bRemoveOrphans, &OrphansToRemoveQueue]() { for (FDependsNode* Node : NodesToRemove) { TArray<FDependsNode*> ReferencerNodes; Node->GetReferencers(ReferencerNodes); // Remove the reference to this node from all referencers for (FDependsNode* ReferencerNode : ReferencerNodes) { // Only update nodes that will live after removal if (!NodesToRemove.Contains(ReferencerNode)) { ReferencerNode->RemoveDependency(Node); if (bRemoveOrphans && ReferencerNode->GetConnectionCount() == 0) { OrphansToRemoveQueue.Enqueue(ReferencerNode); } } } } for (FDependsNode* Node : NodesToRemove) { TArray<FDependsNode*> DependencyNodes; Node->GetDependencies(DependencyNodes); // Remove the reference to this node from all dependencies for (FDependsNode* DependencyNode : DependencyNodes) { // Only update nodes that will live after removal if (!NodesToRemove.Contains(DependencyNode)) { TSet<FDependsNode*>& Nodes = RemovedReferences.FindOrAdd(DependencyNode); Nodes.Add(Node); } } } }, ETaskPriority::Default, EExtendedTaskPriority::None);
4257 Объявляет — FTask RemoveTask = Launch(TEXT("RemoveDependsNode_RemoveReferencerSchedule"), [&RemovedReferences, bRemoveOrphans, &OrphansToRemoveQueue]() { TArray<FDependsNode*> DependenciesToUpdate; RemovedReferences.GetKeys(DependenciesToUpdate); ParallelFor(TEXT("RemoveDependsNode_RemoveReferencerParallel"), DependenciesToUpdate.Num(), 1, [&DependenciesToUpdate, &RemovedReferences, bRemoveOrphans, &OrphansToRemoveQueue](int32 Index) { FDependsNode* DependencyNode = DependenciesToUpdate[Index]; TSet<FDependsNode*>* Nodes = RemovedReferences.Find(DependencyNode); DependencyNode->RemoveReferencers(*Nodes); if (bRemoveOrphans && DependencyNode->GetConnectionCount() == 0) { OrphansToRemoveQueue.Enqueue(DependencyNode); } }, EParallelForFlags::Unbalanced); }, PopulateTask);
4277 Объявляет — const bool bDeleteRemovedNodes = PreallocatedDependsNodeDataBuffers.Num() == 0;
4278 Объявляет — FTask DeleteTask;
4279 Если (bDeleteRemovedNodes)
4281   Записывает в DeleteTask значение Launch(TEXT("RemoveDependsNode_DeleteNodes"), [&NodesToRemove]() { for (FDependsNode* Node : NodesToRemove) { delete Node; } }, PopulateTask)
4289 Обновляет NumDependsNodes операцией -= с NodesToRemove.Num()
4291 Вызывает RemoveTask.Wait()
4292 Вызывает DeleteTask.Wait()
4294 Если (!OrphansToRemoveQueue.IsEmpty())
4297   Объявляет — TArray<FDependsNode*> OrphansToRemove;
4298   Объявляет — FDependsNode* Orphan;
4299   Цикл с условием — while (OrphansToRemoveQueue.Dequeue(Orphan))
4301     Вызывает OrphansToRemove.Add(Orphan)
4303   Вызывает Algo::Sort(OrphansToRemove)
4304   Объявляет — int32 PreUniqueNum = OrphansToRemove.Num();
4305   Вызывает OrphansToRemove.SetNum(Algo::Unique(OrphansToRemove))
4306   Если (OrphansToRemove.Num() != PreUniqueNum)
4308     Вызывает UE_LOGFMT(LogAssetRegistry, Error, "Logic error in FAssetRegistryState::RemoveDependsNodes, OrphansToRemove had duplicates. PreUniqueNum={PreUniqueNum}, UniqueNum={UniqueNum}.", PreUniqueNum, OrphansToRemove.Num())
4315   Перебор — for (FDependsNode* Node : OrphansToRemove)
4317     Объявляет — int32 NumRemoved = CachedDependsNodes.Remove(Node->GetIdentifier());
4318     Обновляет NumDependsNodes операцией -= с NumRemoved
4319     Если (bDeleteRemovedNodes)
4321       Операция — delete Node
4325 Возвращает !NodesToRemove.IsEmpty()
```

<a id="sym-1176251"></a>

## FAssetRegistryState::RemoveDependsNodes::__anond736cbd54702

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4218 · function

```
FAssetRegistryState::RemoveDependsNodes::__anond736cbd54702()
```

Лямбда AST · строки 4218–4255

```
4217 Захват лямбды — [&NodesToRemove, &RemovedReferences, bRemoveOrphans, &OrphansToRemoveQueue]
4219 Перебор — for (FDependsNode* Node : NodesToRemove)
4221   Объявляет — TArray<FDependsNode*> ReferencerNodes;
4222   Вызывает Node->GetReferencers(ReferencerNodes)
4225   Перебор — for (FDependsNode* ReferencerNode : ReferencerNodes)
4228     Если (!NodesToRemove.Contains(ReferencerNode))
4230       Вызывает ReferencerNode->RemoveDependency(Node)
4231       Если (bRemoveOrphans && ReferencerNode->GetConnectionCount() == 0)
4233         Вызывает OrphansToRemoveQueue.Enqueue(ReferencerNode)
4239 Перебор — for (FDependsNode* Node : NodesToRemove)
4241   Объявляет — TArray<FDependsNode*> DependencyNodes;
4242   Вызывает Node->GetDependencies(DependencyNodes)
4245   Перебор — for (FDependsNode* DependencyNode : DependencyNodes)
4248     Если (!NodesToRemove.Contains(DependencyNode))
4250       Объявляет — TSet<FDependsNode*>& Nodes = RemovedReferences.FindOrAdd(DependencyNode);
4251       Вызывает Nodes.Add(Node)
```

<a id="sym-1176252"></a>

## FAssetRegistryState::RemoveDependsNodes::__anond736cbd54802

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4259 · function

```
FAssetRegistryState::RemoveDependsNodes::__anond736cbd54802()
```

Лямбда AST · строки 4259–4273

```
4258 Захват лямбды — [&RemovedReferences, bRemoveOrphans, &OrphansToRemoveQueue]
4260 Объявляет — TArray<FDependsNode*> DependenciesToUpdate;
4261 Вызывает RemovedReferences.GetKeys(DependenciesToUpdate)
4262 Вызывает ParallelFor(TEXT("RemoveDependsNode_RemoveReferencerParallel"), DependenciesToUpdate.Num(), 1, [&DependenciesToUpdate, &RemovedReferences, bRemoveOrphans, &OrphansToRemoveQueue](int32 Index) { FDependsNode* DependencyNode = DependenciesToUpdate[Index]; TSet<FDependsNode*>* Nodes = RemovedReferences.Find(DependencyNode); DependencyNode->RemoveReferencers(*Nodes); if (bRemoveOrphans && DependencyNode->GetConnectionCount() == 0) { OrphansToRemoveQueue.Enqueue(DependencyNode); } }, EParallelForFlags::Unbalanced)
```

<a id="sym-1176253"></a>

## FAssetRegistryState::RemoveDependsNodes::__anond736cbd54802::__anond736cbd54902

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4264 · function

```
FAssetRegistryState::RemoveDependsNodes::__anond736cbd54802::__anond736cbd54902(int32 Index)
```

Лямбда AST · строки 4264–4272

```
4263 Захват лямбды — [&DependenciesToUpdate, &RemovedReferences, bRemoveOrphans, &OrphansToRemoveQueue]
4265 Объявляет — FDependsNode* DependencyNode = DependenciesToUpdate[Index];
4266 Объявляет — TSet<FDependsNode*>* Nodes = RemovedReferences.Find(DependencyNode);
4267 Вызывает DependencyNode->RemoveReferencers(*Nodes)
4268 Если (bRemoveOrphans && DependencyNode->GetConnectionCount() == 0)
4270   Вызывает OrphansToRemoveQueue.Enqueue(DependencyNode)
```

<a id="sym-1176254"></a>

## FAssetRegistryState::RemoveDependsNodes::__anond736cbd54a02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4282 · function

```
FAssetRegistryState::RemoveDependsNodes::__anond736cbd54a02()
```

Лямбда AST · строки 4282–4287

```
4281 Захват лямбды — [&NodesToRemove]
4283 Перебор — for (FDependsNode* Node : NodesToRemove)
4285   Операция — delete Node
```

<a id="sym-1176255"></a>

## FAssetRegistryState::GetPrimaryAssetsIds

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4328 · function

```
void FAssetRegistryState::GetPrimaryAssetsIds(TSet<FPrimaryAssetId> & OutPrimaryAssets) const
```

AST · строки 4328–4338

```
4330 Вызывает EnumerateAllAssets([&OutPrimaryAssets](const FAssetData& AssetData) { FPrimaryAssetId PrimaryAssetId = AssetData.GetPrimaryAssetId(); if (PrimaryAssetId.IsValid()) { OutPrimaryAssets.Add(PrimaryAssetId); } })
```

<a id="sym-1176256"></a>

## FAssetRegistryState::GetPrimaryAssetsIds::__anond736cbd54b02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4331 · function

```
FAssetRegistryState::GetPrimaryAssetsIds::__anond736cbd54b02(const FAssetData& AssetData)
```

Лямбда AST · строки 4331–4337

```
4330 Захват лямбды — [&OutPrimaryAssets]
4332 Объявляет — FPrimaryAssetId PrimaryAssetId = AssetData.GetPrimaryAssetId();
4333 Если (PrimaryAssetId.IsValid())
4335   Вызывает OutPrimaryAssets.Add(PrimaryAssetId)
```

<a id="sym-1176257"></a>

## FAssetRegistryState::GetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4340 · function

```
const FAssetPackageData * FAssetRegistryState::GetAssetPackageData(FName PackageName) const
```

AST · строки 4340–4344

```
4342 Объявляет — FAssetPackageData* const* FoundData = CachedPackageData.Find(PackageName);
4343 Возвращает FoundData ? *FoundData : nullptr
```

<a id="sym-1176258"></a>

## FAssetRegistryState::GetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4346 · function

```
FAssetPackageData * FAssetRegistryState::GetAssetPackageData(FName PackageName)
```

AST · строки 4346–4350

```
4348 Объявляет — FAssetPackageData** FoundData = CachedPackageData.Find(PackageName);
4349 Возвращает FoundData ? *FoundData : nullptr
```

<a id="sym-1176259"></a>

## FAssetRegistryState::GetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4352 · function

```
const FAssetPackageData * FAssetRegistryState::GetAssetPackageData(FName PackageName,FName & OutCorrectCasePackageName) const
```

AST · строки 4352–4369

```
4359 Объявляет — TMap<FName, FAssetPackageData*>::TConstKeyIterator It = CachedPackageData.CreateConstKeyIterator(PackageName);
4360 Объявляет — FSetElementId Id = It.GetId();
4361 Если (!Id.IsValidId())
4363   Возвращает nullptr
4366 Объявляет — const TPair<FName, FAssetPackageData*>& Pair = CachedPackageData.Get(Id);
4367 Записывает в OutCorrectCasePackageName значение Pair.Key
4368 Возвращает Pair.Value
```

<a id="sym-1176260"></a>

## FAssetRegistryState::CreateOrGetAssetPackageData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4371 · function

```
FAssetPackageData * FAssetRegistryState::CreateOrGetAssetPackageData(FName PackageName)
```

AST · строки 4371–4380

```
4373 Объявляет — FAssetPackageData*& Data = CachedPackageData.FindOrAdd(PackageName);
4374 Если (Data == nullptr)
4376   Записывает в Data значение new FAssetPackageData()
4377   Операция — NumPackageData++
4379 Возвращает Data
```

<a id="sym-1176261"></a>

## FAssetRegistryState::RemovePackageData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4382 · function

```
bool FAssetRegistryState::RemovePackageData(FName PackageName)
```

AST · строки 4382–4386

```
4384 Объявляет — const TSet<FAssetIdentifier, DefaultKeyFuncs<FAssetIdentifier>, TInlineSetAllocator<1>> PackageNames({ PackageName });
4385 Возвращает RemovePackageData(PackageNames)
```

<a id="sym-1176262"></a>

## FAssetRegistryState::RemovePackageDatas

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4388 · function

```
bool FAssetRegistryState::RemovePackageDatas(const TSet<FAssetIdentifier> & PackageNames)
```

Возвращает результат RemovePackageData с аргументами PackageNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4388–4392

```
4391 Возвращает RemovePackageData(PackageNames)
```

<a id="sym-1176263"></a>

## FAssetRegistryState::RemovePackageData

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4395 · function

```
bool FAssetRegistryState::RemovePackageData(const TSet<FAssetIdentifier,SetKeyFuncs,SetAllocator> & AssetIdentifiers)
```

AST · строки 4395–4420

```
4397 Объявляет — bool bRemoved = false;
4398 Перебор — for (const FAssetIdentifier& AssetIdentifier : AssetIdentifiers)
4400   Объявляет — FAssetPackageData* Data;
4401   Если (CachedPackageData.RemoveAndCopyValue(AssetIdentifier.PackageName, Data))
4403     Если (Data != nullptr)
4405       Операция — NumPackageData--
4409       Если (PreallocatedPackageDataBuffers.Num() == 0)
4411         Операция — delete Data
4414       Записывает в bRemoved значение true
4419 Возвращает bRemoved
```

<a id="sym-1176264"></a>

## FAssetRegistryState::IsFilterValid

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4422 · function

```
bool FAssetRegistryState::IsFilterValid(const FARCompiledFilter & Filter)
```

Возвращает результат UE::AssetRegistry::Utils::IsFilterValid с аргументами Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4422–4425

```
4424 Возвращает UE::AssetRegistry::Utils::IsFilterValid(Filter)
```

<a id="sym-1176265"></a>

## FAssetRegistryState::EnumerateAssetsByTagName

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4427 · function

```
void FAssetRegistryState::EnumerateAssetsByTagName(const FName TagName,TFunctionRef<bool (const FAssetData * AssetData)> Callback) const
```

AST · строки 4427–4502

```
4430 Объявляет — using namespace UE::AssetRegistry::Private;
4432 Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
4433   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
4434     Объявляет — const TSet<FAssetData*>* FoundAssets = CachedAssetsByTag.Find(TagName);
4435     Если (FoundAssets)
4437       Перебор — for (const FAssetData* AssetData : *FoundAssets)
4439         Если (!Callback(AssetData))
4441           Выходит из ближайшего цикла или switch — break;
4445     Ветка препроцессора — #else
4446       Объявляет — const TSet<FAssetDataPtrIndex>* FoundAssets = CachedAssetsByTag.Find(TagName);
4447       Если (FoundAssets)
4449         Перебор — for (FAssetDataPtrIndex AssetIndex : *FoundAssets)
4451           Если (!Callback(CachedAssets[AssetIndex]))
4453             Выходит из ближайшего цикла или switch — break;
4458   Ветка препроцессора — #else
4459     Объявляет — const TSet<FTopLevelAssetPath>* FoundClasses = CachedClassesByTag.Find(TagName);
4460     Если (!FoundClasses)
4462       Завершает вызов без значения
4468     Объявляет — TArray<FAssetData*> PossibleAssets;
4469     Перебор — for (const FTopLevelAssetPath& ClassPath : *FoundClasses)
4471       Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
4472         Объявляет — const TArray<FAssetData*>* ClassAssets = CachedAssetsByClass.Find(ClassPath);
4473         Если (ClassAssets)
4475           Вызывает PossibleAssets.Append(*ClassAssets)
4477         Ветка препроцессора — #else
4478           Объявляет — const TArray<FAssetDataPtrIndex>* ClassAssets = CachedAssetsByClass.Find(ClassPath);
4479           Если (ClassAssets)
4481             Вызывает PossibleAssets.Reserve(PossibleAssets.Num() + ClassAssets->Num())
4482             Перебор — for (FAssetDataPtrIndex AssetIndex : *ClassAssets)
4484               Вызывает PossibleAssets.Add(CachedAssets[AssetIndex])
4490     Перебор — for (const FAssetData* AssetData : PossibleAssets)
4493       Если (AssetData->FindTag(TagName))
4495         Если (!Callback(AssetData))
4497           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1176266"></a>

## FAssetRegistryState::EnumerateTagToAssetDatas

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4504 · function

```
void FAssetRegistryState::EnumerateTagToAssetDatas(TFunctionRef<bool (FName TagName,IAssetRegistry::FEnumerateAssetDatasFunc EnumerateAssets)> Callback) const
```

Текст тела в диапазоне Ctags · строки 4504–4563

```
4507 Директива препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
4508 Директива препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
4509 Цикл — for (const TPair<FName, TSet<FAssetData*>>& Pair : CachedAssetsByTag)
4511 Директива препроцессора — #else
4512 Цикл — for (const TPair<FName, TSet<FAssetDataPtrIndex>>& Pair : CachedAssetsByTag)
4514 Директива препроцессора — #endif
4515 Строка реализации — const bool bKeepEnumerating = Callback(Pair.Key,
4516 Строка реализации — [&Pair, this](IAssetRegistry::FAssetDataFunc AssetCallback)
4518 Директива препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
4519 Цикл — for (const FAssetData* AssetData : Pair.Value)
4521 Директива препроцессора — #else
4522 Цикл — for (FAssetDataPtrIndex AssetIndex : Pair.Value)
4524 Строка реализации — FAssetData* AssetData = CachedAssets[AssetIndex];
4525 Директива препроцессора — #endif
4526 Условие в исходнике — if (!AssetCallback(AssetData))
4528 Возвращает — return false;
4532 Возвращает — return true;
4533 Строка реализации — });
4535 Условие в исходнике — if (!bKeepEnumerating)
4537 Строка реализации — break;
4540 Директива препроцессора — #else
4541 Цикл — for (const TPair<FName, TSet<FTopLevelAssetPath>>& Pair : CachedClassesByTag)
4543 Строка реализации — const bool bKeepEnumerating = Callback(Pair.Key, [&Pair, this](IAssetRegistry::FAssetDataFunc AssetCallback)
4545 Строка реализации — EnumerateAssetsByTagName(Pair.Key, [&AssetCallback](const FAssetData* AssetData)
4547 Условие в исходнике — if (!AssetCallback(AssetData))
4549 Возвращает — return false;
4551 Возвращает — return true;
4552 Строка реализации — });
4554 Возвращает — return true;
4555 Строка реализации — });
4557 Условие в исходнике — if (!bKeepEnumerating)
4559 Строка реализации — break;
4562 Директива препроцессора — #endif
```

<a id="sym-1176267"></a>

## FAssetRegistryState::EnumerateTagToAssetDatas::__anond736cbd54c02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4517 · function

```
FAssetRegistryState::EnumerateTagToAssetDatas::__anond736cbd54c02(IAssetRegistry::FAssetDataFunc AssetCallback)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1176267)

<a id="sym-1176268"></a>

## FAssetRegistryState::IsPackageUnmountedAndFiltered

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4565 · function

```
bool FAssetRegistryState::IsPackageUnmountedAndFiltered(const FName PackageName) const
```

AST · строки 4565–4576

```
4568 Ветка препроцессора — #if WITH_EDITOR
4572   Возвращает bCookedGlobalAssetRegistryState && GIsEditor && !FPackageName::IsValidPath(WriteToString<256>(PackageName))
4573   Ветка препроцессора — #else
4574     Возвращает false
```

<a id="sym-1176269"></a>

## UE::AssetRegistry::Utils::IsFilterValid

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4581 · function

```
bool UE::AssetRegistry::Utils::IsFilterValid(const FARCompiledFilter & Filter)
```

AST · строки 4581–4594

```
4583 Если (Filter.PackageNames.Contains(NAME_None) || Filter.PackagePaths.Contains(NAME_None) || Filter.SoftObjectPaths.Contains(FSoftObjectPath()) || Filter.ClassPaths.Contains(FTopLevelAssetPath()) || Filter.TagsAndValues.Contains(NAME_None) )
4590   Возвращает false
4593 Возвращает true
```

<a id="sym-1176270"></a>

## UE::AssetRegistry::PropertiesToString

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4602 · function

```
void UE::AssetRegistry::PropertiesToString(EDependencyProperty Properties,FStringBuilderBase & Builder,EDependencyCategory CategoryFilter)
```

AST · строки 4602–4638

```
4604 Объявляет — bool bFirst = true;
4605 Объявляет — auto AppendPropertyName = [&Properties, &Builder, &bFirst](EDependencyProperty TestProperty, const TCHAR* NameWith, const TCHAR* NameWithout) { if (!bFirst) { Builder.Append(TEXT(",")); } if (!!(Properties & TestProperty)) { Builder.Append(NameWith); } else { Builder.Append(NameWithout); } bFirst = false; };
4622 Если (!!(CategoryFilter & EDependencyCategory::Package))
4624   Вызывает AppendPropertyName(EDependencyProperty::Hard, TEXT("Hard"), TEXT("Soft"))
4625   Вызывает AppendPropertyName(EDependencyProperty::Game, TEXT("Game"), TEXT("EditorOnly"))
4626   Вызывает AppendPropertyName(EDependencyProperty::Build, TEXT("Build"), TEXT("NotBuild"))
4628 Если (!!(CategoryFilter & EDependencyCategory::Manage))
4630   Вызывает AppendPropertyName(EDependencyProperty::Direct, TEXT("Direct"), TEXT("Indirect"))
4631   Вызывает AppendPropertyName(EDependencyProperty::CookRule, TEXT("CookRule"), TEXT("ChunkOnly"))
4633 Операция — static_assert((EDependencyProperty::PackageMask | EDependencyProperty::SearchableNameMask | EDependencyProperty::ManageMask) == EDependencyProperty::AllMask, "Need to handle new flags in this function");
```

<a id="sym-1176271"></a>

## UE::AssetRegistry::PropertiesToString::__anond736cbd54d02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4607 · function

```
UE::AssetRegistry::PropertiesToString::__anond736cbd54d02(EDependencyProperty TestProperty, const TCHAR* NameWith, const TCHAR* NameWithout)
```

Лямбда AST · строки 4607–4621

```
4605 Захват лямбды — [&Properties, &Builder, &bFirst]
4608 Если (!bFirst)
4610   Вызывает Builder.Append(TEXT(","))
4612 Если (!!(Properties & TestProperty))
4614   Вызывает Builder.Append(NameWith)
4616 Иначе
4618   Вызывает Builder.Append(NameWithout)
4620 Записывает в bFirst значение false
```

<a id="sym-1176272"></a>

## PrintAssetDataMapKeyIsLess

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4642 · function

```
bool PrintAssetDataMapKeyIsLess(FName A,FName B)
```

AST · строки 4642–4645

```
4644 Возвращает A.Compare(B) < 0
```

<a id="sym-1176273"></a>

## PrintAssetDataMapKeyIsLess

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4647 · function

```
bool PrintAssetDataMapKeyIsLess(const FString & A,const FString & B)
```

AST · строки 4647–4650

```
4649 Возвращает A.Compare(B, ESearchCase::IgnoreCase) < 0
```

<a id="sym-1176274"></a>

## PrintAssetDataMapKeyIsLess

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4652 · function

```
bool PrintAssetDataMapKeyIsLess(const FTopLevelAssetPath & A,const FTopLevelAssetPath & B)
```

AST · строки 4652–4655

```
4654 Возвращает A.Compare(B) < 0
```

<a id="sym-1176275"></a>

## FPrintAssetDataMapKeyIsLess::operator ()

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4660 · function

```
bool FPrintAssetDataMapKeyIsLess::operator ()(const KeyType & A,const KeyType & B) const
```

Возвращает результат PrintAssetDataMapKeyIsLess с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4660–4663

```
4662 Возвращает PrintAssetDataMapKeyIsLess(A, B)
```

<a id="sym-1176276"></a>

## PrintAssetDataMap

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4667 · function

```
void PrintAssetDataMap(FString Name,const MapType & AssetMap,TStringBuilder<16> & PageBuffer,const TFunctionRef<void ()> & AddLine,const UE::AssetRegistry::Private::FAssetDataMap & CachedAssets,TUniqueFunction<void (const typename MapType::KeyType & Key,const FAssetData & Data)> && PrintValue={})
```

AST · строки 4667–4728

```
4672 Объявляет — using namespace UE::AssetRegistry::Private;
4674 Вызывает PageBuffer.Appendf(TEXT("--- Begin %s ---"), *Name)
4675 Вызывает AddLine()
4677 Объявляет — TArray<typename MapType::KeyType> Keys;
4678 Вызывает AssetMap.GenerateKeyArray(Keys)
4680 Вызывает Keys.Sort(FPrintAssetDataMapKeyIsLess<typename MapType::KeyType>())
4682 Объявляет — TArray<FAssetData*> Items;
4683 Вызывает Items.Reserve(1024)
4685 Объявляет — int32 ValidCount = 0;
4686 Перебор — for (const typename MapType::KeyType& Key : Keys)
4688   Объявляет — const auto& AssetArray = AssetMap.FindChecked(Key);
4689   Если (AssetArray.Num() == 0)
4691     Переходит к следующей итерации — continue;
4693   Операция — ++ValidCount
4695   Вызывает Items.Reset()
4696   Вызывает Items.Reserve(AssetArray.Num())
4697   Перебор — for (const auto& It : AssetArray)
4699     Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
4700       Вызывает Items.Add(It)
4701       Ветка препроцессора — #else
4702         Вызывает Items.Add(CachedAssets[It])
4705   Вызывает Items.Sort([](const FAssetData& A, const FAssetData& B) { return A.GetSoftObjectPath().LexicalLess(B.GetSoftObjectPath()); })
4710   Вызывает PageBuffer.Append(TEXT("\t"))
4711   Вызывает Key.AppendString(PageBuffer)
4712   Вызывает PageBuffer.Appendf(TEXT(" : %d item(s)"), Items.Num())
4713   Вызывает AddLine()
4714   Перебор — for (const FAssetData* Data : Items)
4716     Вызывает PageBuffer.Append(TEXT("\t\t"))
4717     Вызывает Data->AppendObjectPath(PageBuffer)
4718     Если (PrintValue)
4720       Вызывает PrintValue(Key, *Data)
4722     Вызывает AddLine()
4726 Вызывает PageBuffer.Appendf(TEXT("--- End %s : %d entries ---"), *Name, ValidCount)
4727 Вызывает AddLine()
```

<a id="sym-1176277"></a>

## PrintAssetDataMap::__anond736cbd54e02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4706 · function

```
PrintAssetDataMap::__anond736cbd54e02(const FAssetData& A, const FAssetData& B)
```

Лямбда AST · строки 4706–4708

```
4705 Захват лямбды — []
4707 Возвращает A.GetSoftObjectPath().LexicalLess(B.GetSoftObjectPath())
```

<a id="sym-1176278"></a>

## PrintClassDataMap

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4731 · function

```
void PrintClassDataMap(FString Name,const MapType & ClassPathMap,TStringBuilder<16> & PageBuffer,const TFunctionRef<void ()> & AddLine)
```

AST · строки 4731–4780

```
4734 Вызывает PageBuffer.Appendf(TEXT("--- Begin %s ---"), *Name)
4735 Вызывает AddLine()
4737 Объявляет — TArray<typename MapType::KeyType> Keys;
4738 Вызывает ClassPathMap.GenerateKeyArray(Keys)
4740 Вызывает Keys.Sort(FPrintAssetDataMapKeyIsLess<typename MapType::KeyType>())
4742 Объявляет — TArray<FTopLevelAssetPath> Items;
4743 Вызывает Items.Reserve(1024)
4745 Объявляет — int32 ValidCount = 0;
4746 Перебор — for (const typename MapType::KeyType& Key : Keys)
4748   Объявляет — const TSet<FTopLevelAssetPath>& ClassPaths = ClassPathMap.FindChecked(Key);
4749   Если (ClassPaths.Num() == 0)
4751     Переходит к следующей итерации — continue;
4753   Операция — ++ValidCount
4755   Вызывает Items.Reset()
4756   Вызывает Items.Reserve(ClassPaths.Num())
4757   Перебор — for (const FTopLevelAssetPath& ClassPath : ClassPaths)
4759     Вызывает Items.Add(ClassPath)
4761   Вызывает Items.Sort([](const FTopLevelAssetPath& A, const FTopLevelAssetPath& B) { return A.Compare(B) < 0; })
4766   Вызывает PageBuffer.Append(TEXT("\t"))
4767   Вызывает Key.AppendString(PageBuffer)
4768   Вызывает PageBuffer.Appendf(TEXT(" : %d item(s)"), Items.Num())
4769   Вызывает AddLine()
4770   Перебор — for (const FTopLevelAssetPath& Data : Items)
4772     Вызывает PageBuffer.Append(TEXT("\t\t"))
4773     Вызывает Data.AppendString(PageBuffer)
4774     Вызывает AddLine()
4778 Вызывает PageBuffer.Appendf(TEXT("--- End %s : %d entries ---"), *Name, ValidCount)
4779 Вызывает AddLine()
```

<a id="sym-1176279"></a>

## PrintClassDataMap::__anond736cbd54f02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4762 · function

```
PrintClassDataMap::__anond736cbd54f02(const FTopLevelAssetPath& A, const FTopLevelAssetPath& B)
```

Лямбда AST · строки 4762–4764

```
4761 Захват лямбды — []
4763 Возвращает A.Compare(B) < 0
```

<a id="sym-1176280"></a>

## PrintPackageNameMap

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4784 · function

```
void PrintPackageNameMap(FString Name,const MapType & AssetMap,TStringBuilder<16> & PageBuffer,const TFunctionRef<void ()> & AddLine,const UE::AssetRegistry::Private::FAssetDataMap & CachedAssets)
```

AST · строки 4784–4838

```
4788 Объявляет — using namespace UE::AssetRegistry::Private;
4790 Вызывает PageBuffer.Appendf(TEXT("--- Begin %s ---"), *Name)
4791 Вызывает AddLine()
4793 Объявляет — TArray<typename MapType::KeyType> Keys;
4794 Вызывает AssetMap.GenerateKeyArray(Keys)
4796 Вызывает Keys.Sort(FPrintAssetDataMapKeyIsLess<typename MapType::KeyType>())
4798 Объявляет — TArray<FAssetData*> Items;
4799 Вызывает Items.Reserve(1024)
4801 Объявляет — int32 ValidCount = 0;
4802 Перебор — for (const typename MapType::KeyType& Key : Keys)
4804   Объявляет — TOptional<TConstArrayView<FAssetDataPtrIndex>> AssetArrayPtr = AssetMap.Find(Key);
4805   Объявляет — TConstArrayView<FAssetDataPtrIndex> AssetArray = AssetArrayPtr ? *AssetArrayPtr : TConstArrayView<FAssetDataPtrIndex>();
4807   Если (AssetArray.Num() == 0)
4809     Переходит к следующей итерации — continue;
4811   Операция — ++ValidCount
4813   Вызывает Items.Reset()
4814   Вызывает Items.Reserve(AssetArray.Num())
4815   Перебор — for (const auto& It : AssetArray)
4817     Вызывает Items.Add(CachedAssets[It])
4819   Вызывает Items.Sort([](const FAssetData& A, const FAssetData& B) { return A.GetSoftObjectPath().LexicalLess(B.GetSoftObjectPath()); })
4824   Вызывает PageBuffer.Append(TEXT("\t"))
4825   Вызывает Key.AppendString(PageBuffer)
4826   Вызывает PageBuffer.Appendf(TEXT(" : %d item(s)"), Items.Num())
4827   Вызывает AddLine()
4828   Перебор — for (const FAssetData* Data : Items)
4830     Вызывает PageBuffer.Append(TEXT("\t\t"))
4831     Вызывает Data->AppendObjectPath(PageBuffer)
4832     Вызывает AddLine()
4836 Вызывает PageBuffer.Appendf(TEXT("--- End %s : %d entries ---"), *Name, ValidCount)
4837 Вызывает AddLine()
```

<a id="sym-1176281"></a>

## PrintPackageNameMap::__anond736cbd55002

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4820 · function

```
PrintPackageNameMap::__anond736cbd55002(const FAssetData& A, const FAssetData& B)
```

Лямбда AST · строки 4820–4822

```
4819 Захват лямбды — []
4821 Возвращает A.GetSoftObjectPath().LexicalLess(B.GetSoftObjectPath())
```

<a id="sym-1176282"></a>

## FAssetRegistryState::Dump

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4841 · function

```
void FAssetRegistryState::Dump(const TArray<FString> & Arguments,TArray<FString> & OutPages,int32 LinesPerPage) const
```

AST с фрагментами · строки 4841–5344

```
4843 Объявляет — int32 ExpectedNumLines = 14 + CachedAssets.Num() * 5 + CachedDependsNodes.Num() + CachedPackageData.Num();
4844 Объявляет — const int32 EstimatedLinksPerNode = 10*2;
4845 Объявляет — const int32 EstimatedCharactersPerLine = 100;
4846 Объявляет — bool bAllFields = Arguments.Contains(TEXT("All"));
4848 Объявляет — const bool bDumpDependencyDetails = bAllFields || Arguments.Contains(TEXT("DependencyDetails"));
4849 Если (bDumpDependencyDetails)
4851   Обновляет ExpectedNumLines операцией += с CachedDependsNodes.Num() * (3 + EstimatedLinksPerNode)
4853 Записывает в LinesPerPage значение FMath::Max(0, LinesPerPage)
4854 Объявляет — const int32 ExpectedNumPages = LinesPerPage > 0 ? (ExpectedNumLines / LinesPerPage) : 1;
4855 Объявляет — const int32 PageEndSearchLength = FMath::Min(LinesPerPage, ExpectedNumLines) / 20;
4857 Объявляет — const uint32 HashStartValue = MAX_uint32 - 49979693;
4858 Объявляет — const uint32 HashMultiplier = 67867967;
4859 Объявляет — TStringBuilder<16> PageBuffer;
4860 Объявляет — TStringBuilder<16> OverflowText;
4862 Вызывает OutPages.Reserve(ExpectedNumPages)
4864 Вызывает PageBuffer.AddUninitialized(FMath::Min(LinesPerPage, ExpectedNumLines) * EstimatedCharactersPerLine)
4865 Вызывает PageBuffer.Reset()
4866 Вызывает OverflowText.AddUninitialized(PageEndSearchLength * EstimatedCharactersPerLine)
4867 Вызывает OverflowText.Reset()
4868 Объявляет — int32 NumLinesInPage = 0;
4869 Объявляет — const int32 LineTerminatorLen = TCString<TCHAR>::Strlen(LINE_TERMINATOR);
4871 Объявляет — auto FinishPage = [&PageBuffer, &NumLinesInPage, HashStartValue, HashMultiplier, PageEndSearchLength, &OutPages, &OverflowText, LineTerminatorLen](bool bManualPageBreak) { int32 PageEndIndex = PageBuffer.Len(); const TCHAR* BufferEnd = PageBuffer.GetData() + PageEndIndex; int32 NumOverflowLines = 0; // We want to facilitate diffing dumps between two different versions that should be similar, // but naively breaking up the dump into pages makes this difficult. // because after one missing or added line, every page from that point on will be offset and // therefore different, making false positive differences. // To make pages after one missing or added line the same, we look for a good page ending based // on the text of all the lines near the end of the current page. // By choosing specific-valued texts as page breaks, we will usually randomly get lucky and // have the two diffs pick the same line for the end of the page. if (!bManualPageBreak && NumLinesInPage > PageEndSearchLength) { const TCHAR* WinningLineEnd = BufferEnd; uint32 WinningLineValue = 0; int32 WinningSearchIndex = 0; const TCHAR* LineEnd = BufferEnd; for (int32 SearchIndex = 0; SearchIndex < PageEndSearchLength; ++SearchIndex) { uint32 LineValue = HashStartValue; const TCHAR* LineStart = LineEnd; while (LineStart[-LineTerminatorLen] != LINE_TERMINATOR[0] || TCString<TCHAR>::Strncmp(LINE_TERMINATOR, LineStart - LineTerminatorLen, LineTerminatorLen) != 0) { --LineStart; LineValue = LineValue * HashMultiplier + static_cast<uint32>(TChar<TCHAR>::ToLower(*LineStart)); } // We arbitrarily choose the smallest hash as the winning value if (SearchIndex == 0 || LineValue < WinningLineValue) { WinningLineValue = LineValue; WinningLineEnd = LineEnd; WinningSearchIndex = SearchIndex; } LineEnd = LineStart - LineTerminatorLen; } if (WinningLineEnd != BufferEnd) { PageEndIndex = UE_PTRDIFF_TO_INT32(WinningLineEnd - PageBuffer.GetData()); NumOverflowLines = WinningSearchIndex; } } OutPages.Add(FString::ConstructFromPtrSize(PageBuffer.GetData(), PageEndIndex)); if (PageEndIndex != PageBuffer.Len()) { PageEndIndex += LineTerminatorLen; // Skip the newline OverflowText.Reset(); OverflowText.Append(PageBuffer.GetData() + PageEndIndex, PageBuffer.Len() - PageEndIndex); PageBuffer.Reset(); PageBuffer.Append(OverflowText); PageBuffer.Append(LINE_TERMINATOR); NumLinesInPage = NumOverflowLines; } else { PageBuffer.Reset(); NumLinesInPage = 0; } };
4935 Объявляет — auto AddLine = [&PageBuffer, LinesPerPage, &NumLinesInPage, &FinishPage, &OutPages]() { if (LinesPerPage == 1) { OutPages.Add(FString::ConstructFromPtrSize(PageBuffer.GetData(), PageBuffer.Len())); PageBuffer.Reset(); } else { ++NumLinesInPage; if (LinesPerPage == 0 || NumLinesInPage < LinesPerPage) { PageBuffer.Append(LINE_TERMINATOR); } else { FinishPage(false); } } };
4955 Объявляет — auto AddPageBreak = [LinesPerPage, &NumLinesInPage, &FinishPage]() { if (LinesPerPage > 1 && NumLinesInPage != 0) { FinishPage(true); } };
4963 Если (bAllFields || Arguments.Contains(TEXT("ObjectPath")))
4965   Вызывает AddPageBreak()
4966   Вызывает PageBuffer.Append(TEXT("--- Begin CachedAssetsByObjectPath ---"))
4967   Вызывает AddLine()
4969   Объявляет — TArray<FCachedAssetKey> Keys;
4970   Вызывает Keys.Reserve(CachedAssets.Num())
4971   Вызывает EnumerateAllAssets([&Keys](const FAssetData& AssetData) { Keys.Emplace(FCachedAssetKey(AssetData)); })
4975   Вызывает Keys.Sort([](const FCachedAssetKey& A, const FCachedAssetKey& B) { return WriteToString<1024>(A).ToView().Compare(WriteToString<1024>(B).ToView(), ESearchCase::IgnoreCase) < 0; })
4980   Перебор — for (const FCachedAssetKey& Key : Keys)
4982     Вызывает PageBuffer.Append(TEXT("	"))
4983     Вызывает Key.AppendString(PageBuffer)
4984     Вызывает AddLine()
4987   Вызывает PageBuffer.Appendf(TEXT("--- End CachedAssetsByObjectPath : %d entries ---"), CachedAssets.Num())
4988   Вызывает AddLine()
4991 Если (bAllFields || Arguments.Contains(TEXT("PackageName")))
4993   Вызывает AddPageBreak()
4994   Ветка препроцессора — #if !UE_ASSETREGISTRY_INDIRECT_ASSETDATA_POINTERS
4995     Вызывает PrintAssetDataMap(TEXT("CachedAssetsByPackageName"), CachedAssetsByPackageName, PageBuffer, AddLine, CachedAssets)
4996     Ветка препроцессора — #else
4997       Вызывает PrintPackageNameMap(TEXT("CachedAssetsByPackageName"), CachedAssetsByPackageName, PageBuffer, AddLine, CachedAssets)
5001 Если (bAllFields || Arguments.Contains(TEXT("Path")))
5003   Вызывает AddPageBreak()
5004   Вызывает PrintAssetDataMap(TEXT("CachedAssetsByPath"), CachedAssetsByPath, PageBuffer, AddLine, CachedAssets)
5007 Если (bAllFields || Arguments.Contains(TEXT("Class")))
5009   Вызывает AddPageBreak()
5010   Вызывает PrintAssetDataMap(TEXT("CachedAssetsByClass"), CachedAssetsByClass, PageBuffer, AddLine, CachedAssets)
5014 Если (Arguments.Contains(TEXT("Tag")))
5016   Вызывает AddPageBreak()
5017   Ветка препроцессора — #if UE_ASSETREGISTRY_CACHEDASSETSBYTAG
5018     Вызывает PrintAssetDataMap(TEXT("CachedAssetsByTag"), CachedAssetsByTag, PageBuffer, AddLine, CachedAssets, [&PageBuffer, &AddLine](const FName& TagName, const FAssetData& Data) { PageBuffer << TEXT(", ") << Data.TagsAndValues.FindTag(TagName).ToLoose(); })
5023     Ветка препроцессора — #else
5024       Вызывает PrintClassDataMap(TEXT("CachedClassesByTag"), CachedClassesByTag, PageBuffer, AddLine)
5028 Объявляет — TArray<const FAssetData*> SortedAssets;
5029 Объявляет — auto InitializeSortedAssets = [&SortedAssets, this]() { if (SortedAssets.Num() != CachedAssets.Num()) { SortedAssets.Reserve(CachedAssets.Num()); EnumerateAllAssets([&SortedAssets](const FAssetData& AssetData) { SortedAssets.Add(&AssetData); }); Algo::Sort(SortedAssets, [](const FAssetData* A, const FAssetData* B) { return A->GetSoftObjectPath().LexicalLess(B->GetSoftObjectPath()); } ); } };
5044 Если (bAllFields || Arguments.Contains(TEXT("AssetTags")))
5046   Объявляет — int32 Counter = 0;
5047   Вызывает AddPageBreak()
5048   Вызывает PageBuffer.Append(TEXT("--- Begin AssetTags ---"))
5049   Вызывает AddLine()
5051   Вызывает InitializeSortedAssets()
5052   Объявляет — TArray<FName> SortedTagKeys;
5053   Перебор — for (const FAssetData* AssetData : SortedAssets)
5055     Если (AssetData->TagsAndValues.Num() == 0)
5057       Переходит к следующей итерации — continue;
5059     Операция — ++Counter
5061     Операция — PageBuffer << TEXT("  ") << FCachedAssetKey(AssetData)
5062     Вызывает AddLine()
5064     Вызывает SortedTagKeys.Reset()
5065     Вызывает AssetData->TagsAndValues.ForEach([&SortedTagKeys](const TPair<FName, FAssetTagValueRef>& TagPair) { SortedTagKeys.Add(TagPair.Key); })
5069     Вызывает Algo::Sort(SortedTagKeys, FNameLexicalLess())
5070     Перебор — for (FName TagKey : SortedTagKeys)
5072       Объявляет — FAssetTagValueRef Value = AssetData->TagsAndValues.FindTag(TagKey);
5073       Операция — PageBuffer << TEXT("    ") << TagKey << TEXT(" : ") << *Value.AsString()
5074       Вызывает AddLine()
5078   Вызывает PageBuffer.Appendf(TEXT("--- End AssetTags : %d entries ---"), Counter)
5079   Вызывает AddLine()
5083 Если ((bAllFields || Arguments.Contains(TEXT("Dependencies"))) && !bDumpDependencyDetails)
5085   Вызывает AddPageBreak()
5086   Вызывает PageBuffer.Appendf(TEXT("--- Begin CachedDependsNodes ---"))
5087   Вызывает AddLine()
5089   Объявляет — TArray<FDependsNode*> Nodes;
5090   Вызывает CachedDependsNodes.GenerateValueArray(Nodes)
5091   Вызывает Nodes.Sort([](const FDependsNode& A, const FDependsNode& B) { return A.GetIdentifier().ToString() < B.GetIdentifier().ToString(); } )
5095   Перебор — for (const FDependsNode* Node : Nodes)
5097     Вызывает PageBuffer.Append(TEXT("	"))
5098     Вызывает Node->GetIdentifier().AppendString(PageBuffer)
5099     Вызывает PageBuffer.Appendf(TEXT(" : %d connection(s)"), Node->GetConnectionCount())
5100     Вызывает AddLine()
5103   Вызывает PageBuffer.Appendf(TEXT("--- End CachedDependsNodes : %d entries ---"), CachedDependsNodes.Num())
5104   Вызывает AddLine()
5107 Если (bDumpDependencyDetails)
5109   Объявляет — using namespace UE::AssetRegistry;
5110   Вызывает AddPageBreak()
5111   Вызывает PageBuffer.Append(TEXT("--- Begin CachedDependsNodes ---"))
5112   Вызывает AddLine()
5114   Объявляет — auto SortByAssetID = [](const FDependsNode& A, const FDependsNode& B) { return A.GetIdentifier().ToString() < B.GetIdentifier().ToString(); };
5118   Объявляет — TArray<FDependsNode*> Nodes;
5119   Вызывает CachedDependsNodes.GenerateValueArray(Nodes)
5120   Вызывает Nodes.Sort(SortByAssetID)
5122   Если (Arguments.Contains(TEXT("LegacyDependencies")))
5124     Объявляет — EDependencyCategory CategoryTypes[] = { EDependencyCategory::Package, EDependencyCategory::Package, EDependencyCategory::SearchableName, EDependencyCategory::Manage, EDependencyCategory::Manage, EDependencyCategory::None };
5133     Объявляет — EDependencyQuery CategoryQueries[] = { EDependencyQuery::Hard, EDependencyQuery::Soft, EDependencyQuery::NoRequirements, EDependencyQuery::Direct, EDependencyQuery::Indirect, EDependencyQuery::NoRequirements };
5142     Объявляет — const TCHAR* CategoryNames[] = { TEXT("Hard"), TEXT("Soft"), TEXT("SearchableName"), TEXT("HardManage"), TEXT("SoftManage"), TEXT("References") };
5151     Объявляет — const int NumCategories = UE_ARRAY_COUNT(CategoryTypes);
5152     Вызывает check(NumCategories == UE_ARRAY_COUNT(CategoryNames) && NumCategories == UE_ARRAY_COUNT(CategoryQueries))
5154     Объявляет — TArray<FDependsNode*> Links;
5155     Перебор — for (const FDependsNode* Node : Nodes)
5157       Вызывает PageBuffer.Append(TEXT("	"))
5158       Вызывает Node->GetIdentifier().AppendString(PageBuffer)
5159       Вызывает AddLine()
5160       Цикл — for (int CategoryIndex = 0; CategoryIndex < NumCategories; ++CategoryIndex)
5162         Объявляет — EDependencyCategory CategoryType = CategoryTypes[CategoryIndex];
5163         Объявляет — EDependencyQuery CategoryQuery = CategoryQueries[CategoryIndex];
5164         Объявляет — const TCHAR* CategoryName = CategoryNames[CategoryIndex];
5165         Вызывает Links.Reset()
5166         Если (CategoryType != EDependencyCategory::None)
5168           Вызывает Node->GetDependencies(Links, CategoryType, CategoryQuery)
5170         Иначе
5172           Вызывает Node->GetReferencers(Links)
5174         Если (Links.Num() > 0)
5176           Вызывает PageBuffer.Appendf(TEXT("		%s"), CategoryName)
5177           Вызывает AddLine()
5178           Вызывает Links.Sort(SortByAssetID)
5179           Перебор — for (FDependsNode* LinkNode : Links)
5181             Вызывает PageBuffer.Append(TEXT("			"))
5182             Вызывает LinkNode->GetIdentifier().AppendString(PageBuffer)
5183             Вызывает AddLine()
5189   Иначе
5191     Объявляет — EDependencyCategory CategoryTypes[] = { EDependencyCategory::Package, EDependencyCategory::SearchableName, EDependencyCategory::Manage, EDependencyCategory::None };
5198     Объявляет — const TCHAR* CategoryNames[] = { TEXT("Package"), TEXT("SearchableName"), TEXT("Manage"), TEXT("References") };
5205     Объявляет — const int NumCategories = UE_ARRAY_COUNT(CategoryTypes);
5206     Вызывает check(NumCategories == UE_ARRAY_COUNT(CategoryNames))
5208     Объявляет — TArray<FAssetDependency> Dependencies;
5209     Объявляет — TArray<FDependsNode*> References;
5210     Перебор — for (const FDependsNode* Node : Nodes)
5212       Вызывает PageBuffer.Append(TEXT("	"))
5213       Вызывает Node->GetIdentifier().AppendString(PageBuffer)
5214       Вызывает AddLine()
5215       Цикл — for (int CategoryIndex = 0; CategoryIndex < NumCategories; ++CategoryIndex)
5217         Объявляет — EDependencyCategory CategoryType = CategoryTypes[CategoryIndex];
5218         Объявляет — const TCHAR* CategoryName = CategoryNames[CategoryIndex];
5219         Если (CategoryType != EDependencyCategory::None)
5221           Вызывает Dependencies.Reset()
5222           Вызывает Node->GetDependencies(Dependencies, CategoryType)
5223           Если (Dependencies.Num() > 0)
5225             Вызывает PageBuffer.Appendf(TEXT("		%s"), CategoryName)
5226             Вызывает AddLine()
5227             Вызывает Dependencies.Sort([](const FAssetDependency& A, const FAssetDependency& B) { FString AString = A.AssetId.ToString(); FString BString = B.AssetId.ToString(); if (AString != BString) { return AString < BString; } return A.Properties < B.Properties; })
5237             Перебор — for (const FAssetDependency& AssetDependency : Dependencies)
5239               Вызывает PageBuffer.Append(TEXT("			"))
5240               Вызывает AssetDependency.AssetId.AppendString(PageBuffer)
5241               Вызывает PageBuffer.Append(TEXT("\t\t{"))
5242               Вызывает PropertiesToString(AssetDependency.Properties, PageBuffer, AssetDependency.Category)
5243               Вызывает PageBuffer.Append(TEXT("}"))
5244               Вызывает AddLine()
5248         Иначе
5250           Вызывает References.Reset()
5251           Вызывает Node->GetReferencers(References)
5252           Если (References.Num() > 0)
5254             Вызывает PageBuffer.Appendf(TEXT("		%s"), CategoryName)
5255             Вызывает AddLine()
5256             Вызывает References.Sort(SortByAssetID)
5257             Перебор — for (const FDependsNode* Reference : References)
5259               Вызывает PageBuffer.Append(TEXT("			"))
5260               Вызывает Reference->GetIdentifier().AppendString(PageBuffer)
5261               Вызывает AddLine()
5269   Вызывает PageBuffer.Appendf(TEXT("--- End CachedDependsNodes : %d entries ---"), CachedDependsNodes.Num())
5270   Вызывает AddLine()
5272 Если (bAllFields || Arguments.Contains(TEXT("PackageData")))
5274   Вызывает AddPageBreak()
5275   Вызывает PageBuffer.Append(TEXT("--- Begin CachedPackageData ---"))
5276   Вызывает AddLine()
5278   Объявляет — TArray<FName> Keys;
5279   Вызывает CachedPackageData.GenerateKeyArray(Keys)
5280   Вызывает Keys.Sort(FNameLexicalLess())
5282   Перебор — for (const FName& Key : Keys)
5284     Объявляет — const FAssetPackageData* PackageData = CachedPackageData.FindChecked(Key);
5285     Вызывает PageBuffer.Append(TEXT("	"))
5286     Вызывает Key.AppendString(PageBuffer)
5287     Вызывает PageBuffer.Append(TEXT(" : "))
5288     Ветка препроцессора — #if WITH_EDITORONLY_DATA
5289       Операция — PageBuffer << PackageData->GetPackageSavedHash()
5290       Ветка препроцессора — #else
5291         Операция — PageBuffer << FIoHash()
5293     Вызывает PageBuffer.Appendf(TEXT(" : %" INT64_FMT " bytes"), PackageData->DiskSize)
5294     Вызывает AddLine()
5297   Вызывает PageBuffer.Appendf(TEXT("--- End CachedPackageData : %d entries ---"), CachedPackageData.Num())
5298   Вызывает AddLine()
5301 Если (bAllFields || Arguments.Contains(TEXT("AssetBundles")))
5303   Объявляет — int32 Counter = 0;
5304   Вызывает AddPageBreak()
5305   Вызывает PageBuffer.Append(TEXT("--- Begin AssetBundles ---"))
5306   Вызывает AddLine()
5308   Вызывает InitializeSortedAssets()
5309   Перебор — for (const FAssetData* AssetData : SortedAssets)
5311     Если (AssetData->TaggedAssetBundles.IsValid())
5313       Операция — ++Counter
5314       Перебор — for (const FAssetBundleEntry& Entry : AssetData->TaggedAssetBundles->Bundles)
5316         Операция — PageBuffer << TEXT("  Owner: ") << FCachedAssetKey(AssetData) << TEXT(" BundleName: ") << Entry.BundleName
5318         Вызывает AddLine()
5320         Перебор — for (const FTopLevelAssetPath& Path : Entry.AssetPaths)
5322           Операция — PageBuffer << TEXT("    ") << Path
5323           Вызывает AddLine()
5329   Вызывает PageBuffer.Appendf(TEXT("--- End AssetBundles : %d entries ---"), Counter)
5330   Вызывает AddLine()
5333 Если (PageBuffer.Len() > 0)
5335   Если (LinesPerPage == 1)
5337     Вызывает AddLine()
5339   Иначе
5341     Вызывает FinishPage(true)
```

<a id="sym-1176283"></a>

## FAssetRegistryState::Dump::__anond736cbd55102

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4873 · function

```
FAssetRegistryState::Dump::__anond736cbd55102(bool bManualPageBreak)
```

Лямбда AST · строки 4873–4934

```
4871 Захват лямбды — [&PageBuffer, &NumLinesInPage, HashStartValue, HashMultiplier, PageEndSearchLength, &OutPages, &OverflowText, LineTerminatorLen]
4874 Объявляет — int32 PageEndIndex = PageBuffer.Len();
4875 Объявляет — const TCHAR* BufferEnd = PageBuffer.GetData() + PageEndIndex;
4876 Объявляет — int32 NumOverflowLines = 0;
4885 Если (!bManualPageBreak && NumLinesInPage > PageEndSearchLength)
4887   Объявляет — const TCHAR* WinningLineEnd = BufferEnd;
4888   Объявляет — uint32 WinningLineValue = 0;
4889   Объявляет — int32 WinningSearchIndex = 0;
4890   Объявляет — const TCHAR* LineEnd = BufferEnd;
4891   Цикл — for (int32 SearchIndex = 0; SearchIndex < PageEndSearchLength; ++SearchIndex)
4893     Объявляет — uint32 LineValue = HashStartValue;
4894     Объявляет — const TCHAR* LineStart = LineEnd;
4895     Цикл с условием — while (LineStart[-LineTerminatorLen] != LINE_TERMINATOR[0] || TCString<TCHAR>::Strncmp(LINE_TERMINATOR, LineStart - LineTerminatorLen, LineTerminatorLen) != 0)
4899       Операция — --LineStart
4900       Записывает в LineValue значение LineValue * HashMultiplier + static_cast<uint32>(TChar<TCHAR>::ToLower(*LineStart))
4903     Если (SearchIndex == 0 || LineValue < WinningLineValue)
4905       Записывает в WinningLineValue значение LineValue
4906       Записывает в WinningLineEnd значение LineEnd
4907       Записывает в WinningSearchIndex значение SearchIndex
4909     Записывает в LineEnd значение LineStart - LineTerminatorLen
4911   Если (WinningLineEnd != BufferEnd)
4913     Записывает в PageEndIndex значение UE_PTRDIFF_TO_INT32(WinningLineEnd - PageBuffer.GetData())
4914     Записывает в NumOverflowLines значение WinningSearchIndex
4918 Вызывает OutPages.Add(FString::ConstructFromPtrSize(PageBuffer.GetData(), PageEndIndex))
4919 Если (PageEndIndex != PageBuffer.Len())
4921   Обновляет PageEndIndex операцией += с LineTerminatorLen
4922   Вызывает OverflowText.Reset()
4923   Вызывает OverflowText.Append(PageBuffer.GetData() + PageEndIndex, PageBuffer.Len() - PageEndIndex)
4924   Вызывает PageBuffer.Reset()
4925   Вызывает PageBuffer.Append(OverflowText)
4926   Вызывает PageBuffer.Append(LINE_TERMINATOR)
4927   Записывает в NumLinesInPage значение NumOverflowLines
4929 Иначе
4931   Вызывает PageBuffer.Reset()
4932   Записывает в NumLinesInPage значение 0
```

<a id="sym-1176284"></a>

## FAssetRegistryState::Dump::__anond736cbd55202

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4936 · function

```
FAssetRegistryState::Dump::__anond736cbd55202()
```

Лямбда AST · строки 4936–4954

```
4935 Захват лямбды — [&PageBuffer, LinesPerPage, &NumLinesInPage, &FinishPage, &OutPages]
4937 Если (LinesPerPage == 1)
4939   Вызывает OutPages.Add(FString::ConstructFromPtrSize(PageBuffer.GetData(), PageBuffer.Len()))
4940   Вызывает PageBuffer.Reset()
4942 Иначе
4944   Операция — ++NumLinesInPage
4945   Если (LinesPerPage == 0 || NumLinesInPage < LinesPerPage)
4947     Вызывает PageBuffer.Append(LINE_TERMINATOR)
4949   Иначе
4951     Вызывает FinishPage(false)
```

<a id="sym-1176285"></a>

## FAssetRegistryState::Dump::__anond736cbd55302

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4956 · function

```
FAssetRegistryState::Dump::__anond736cbd55302()
```

Лямбда AST · строки 4956–4961

```
4955 Захват лямбды — [LinesPerPage, &NumLinesInPage, &FinishPage]
4957 Если (LinesPerPage > 1 && NumLinesInPage != 0)
4959   Вызывает FinishPage(true)
```

<a id="sym-1176286"></a>

## FAssetRegistryState::Dump::__anond736cbd55402

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4972 · function

```
FAssetRegistryState::Dump::__anond736cbd55402(const FAssetData& AssetData)
```

Лямбда AST · строки 4972–4974

```
4971 Захват лямбды — [&Keys]
4973 Вызывает Keys.Emplace(FCachedAssetKey(AssetData))
```

<a id="sym-1176287"></a>

## FAssetRegistryState::Dump::__anond736cbd55502

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 4975 · function

```
FAssetRegistryState::Dump::__anond736cbd55502(const FCachedAssetKey& A, const FCachedAssetKey& B)
```

Лямбда AST · строки 4975–4978

```
4975 Захват лямбды — []
4976 Возвращает WriteToString<1024>(A).ToView().Compare(WriteToString<1024>(B).ToView(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-1176288"></a>

## FAssetRegistryState::Dump::__anond736cbd55602

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5020 · function

```
FAssetRegistryState::Dump::__anond736cbd55602(const FName& TagName, const FAssetData& Data)
```

Лямбда AST · строки 5020–5022

```
5019 Захват лямбды — [&PageBuffer, &AddLine]
5021 Операция — PageBuffer << TEXT(", ") << Data.TagsAndValues.FindTag(TagName).ToLoose()
```

<a id="sym-1176289"></a>

## FAssetRegistryState::Dump::__anond736cbd55702

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5030 · function

```
FAssetRegistryState::Dump::__anond736cbd55702()
```

Лямбда AST · строки 5030–5042

```
5029 Захват лямбды — [&SortedAssets, this]
5031 Если (SortedAssets.Num() != CachedAssets.Num())
5033   Вызывает SortedAssets.Reserve(CachedAssets.Num())
5034   Вызывает EnumerateAllAssets([&SortedAssets](const FAssetData& AssetData) { SortedAssets.Add(&AssetData); })
5038   Вызывает Algo::Sort(SortedAssets, [](const FAssetData* A, const FAssetData* B) { return A->GetSoftObjectPath().LexicalLess(B->GetSoftObjectPath()); } )
```

<a id="sym-1176290"></a>

## FAssetRegistryState::Dump::__anond736cbd55702::__anond736cbd55802

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5035 · function

```
FAssetRegistryState::Dump::__anond736cbd55702::__anond736cbd55802(const FAssetData& AssetData)
```

Лямбда AST · строки 5035–5037

```
5034 Захват лямбды — [&SortedAssets]
5036 Вызывает SortedAssets.Add(&AssetData)
```

<a id="sym-1176291"></a>

## FAssetRegistryState::Dump::__anond736cbd55702::__anond736cbd55902

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5039 · function

```
FAssetRegistryState::Dump::__anond736cbd55702::__anond736cbd55902(const FAssetData* A, const FAssetData* B)
```

Лямбда AST · строки 5039–5039

```
5038 Захват лямбды — []
5039 Возвращает A->GetSoftObjectPath().LexicalLess(B->GetSoftObjectPath())
```

<a id="sym-1176292"></a>

## FAssetRegistryState::Dump::__anond736cbd55a02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5066 · function

```
FAssetRegistryState::Dump::__anond736cbd55a02(const TPair<FName, FAssetTagValueRef>& TagPair)
```

Лямбда AST · строки 5066–5068

```
5065 Захват лямбды — [&SortedTagKeys]
5067 Вызывает SortedTagKeys.Add(TagPair.Key)
```

<a id="sym-1176293"></a>

## FAssetRegistryState::Dump::__anond736cbd55b02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5092 · function

```
FAssetRegistryState::Dump::__anond736cbd55b02(const FDependsNode& A, const FDependsNode& B)
```

Лямбда AST · строки 5092–5092

```
5091 Захват лямбды — []
5092 Возвращает A.GetIdentifier().ToString() < B.GetIdentifier().ToString()
```

<a id="sym-1176294"></a>

## FAssetRegistryState::Dump::__anond736cbd55c02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5115 · function

```
FAssetRegistryState::Dump::__anond736cbd55c02(const FDependsNode& A, const FDependsNode& B)
```

Лямбда AST · строки 5115–5117

```
5114 Захват лямбды — []
5116 Возвращает A.GetIdentifier().ToString() < B.GetIdentifier().ToString()
```

<a id="sym-1176295"></a>

## FAssetRegistryState::Dump::__anond736cbd55d02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5228 · function

```
FAssetRegistryState::Dump::__anond736cbd55d02(const FAssetDependency& A, const FAssetDependency& B)
```

Лямбда AST · строки 5228–5236

```
5227 Захват лямбды — []
5229 Объявляет — FString AString = A.AssetId.ToString();
5230 Объявляет — FString BString = B.AssetId.ToString();
5231 Если (AString != BString)
5233   Возвращает AString < BString
5235 Возвращает A.Properties < B.Properties
```

<a id="sym-1176296"></a>

## FAssetRegistryAssetPathStringsTest::RunTest

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5362 · function

```
bool FAssetRegistryAssetPathStringsTest::RunTest(const FString & Parameters)
```

AST · строки 5362–5441

```
5364 Объявляет — using namespace UE::AssetRegistry::Private;
5367 Объявляет — const FName TopLevelOuter = "/Path/To/PackageName";
5368 Объявляет — const FName DirectSubObjectOuter = "/Path/To/PackageName.OuterName";
5369 Объявляет — const FName SubSubObjectOuter = "/Path/To/PackageName.OuterName:SubOuterName";
5370 Объявляет — const FName AssetName = "AssetName";
5372 Объявляет — const FString TopLevelPathString = FString::Printf(TEXT("%s.%s"), *TopLevelOuter.ToString(), *AssetName.ToString());
5374 Объявляет — const FString DirectSubObjectPathString = FString::Printf(TEXT("%s:%s"), *DirectSubObjectOuter.ToString(), *AssetName.ToString());
5376 Объявляет — const FString SubSubObjectPathString = FString::Printf(TEXT("%s.%s"), *SubSubObjectOuter.ToString(), *AssetName.ToString());
5379 Объявляет — const FSoftObjectPath TopLevelPath(TopLevelPathString);
5380 Объявляет — const FSoftObjectPath DirectSubObjectPath(DirectSubObjectPathString);
5381 Объявляет — const FSoftObjectPath SubSubObjectPath(SubSubObjectPathString);
5383 Вызывает TestEqual(TEXT("SoftObjectPath::ToString() correct for top-level asset"), TopLevelPath.ToString(), TopLevelPathString)
5385 Вызывает TestEqual(TEXT("SoftObjectPath::ToString() correct for subobject asset"), DirectSubObjectPath.ToString(), DirectSubObjectPathString)
5387 Вызывает TestEqual(TEXT("SoftObjectPath::ToString() correct for sub-subobject asset"), SubSubObjectPath.ToString(), SubSubObjectPathString)
5391 Объявляет — const FCachedAssetKey TopLevelAssetKey(TopLevelPath);
5392 Вызывает TestEqual(TEXT("FCachedAssetKey::OuterPath correct for top-level asset"), TopLevelAssetKey.OuterPath.ToString(), TopLevelOuter.ToString())
5394 Вызывает TestEqual(TEXT("FCachedAssetKey::ObjectName correct for top-level asset"), TopLevelAssetKey.ObjectName.ToString(), AssetName.ToString())
5397 Объявляет — const FCachedAssetKey DirectSubObjectKey(DirectSubObjectPath);
5398 Вызывает TestEqual(TEXT("FCachedAssetKey::OuterPath correct for subobject asset"), DirectSubObjectKey.OuterPath.ToString(), DirectSubObjectOuter.ToString())
5400 Вызывает TestEqual(TEXT("FCachedAssetKey::ObjectName correct for subobject asset"), DirectSubObjectKey.ObjectName.ToString(), AssetName.ToString())
5403 Объявляет — const FCachedAssetKey SubSubObjectKey(SubSubObjectPath);
5404 Вызывает TestEqual(TEXT("FCachedAssetKey::OuterPath correct for sub-subobject asset"), SubSubObjectKey.OuterPath.ToString(), SubSubObjectOuter.ToString())
5406 Вызывает TestEqual(TEXT("FCachedAssetKey::ObjectName correct for sub-subobject asset"), SubSubObjectKey.ObjectName.ToString(), AssetName.ToString())
5410 Вызывает TestEqual(TEXT("FCachedAssetKey::ToString() correct for top-level asset"), TopLevelAssetKey.ToString(), TopLevelPathString)
5412 Вызывает TestEqual(TEXT("FCachedAssetKey::ToString() correct for subobject asset"), DirectSubObjectKey.ToString(), DirectSubObjectPathString)
5414 Вызывает TestEqual(TEXT("FCachedAssetKey::ToString() correct for sub-subobject asset"), SubSubObjectKey.ToString(), SubSubObjectPathString)
5417 Объявляет — auto PathToAssetData = [](const FString& Path) { FString PackageName = FPackageName::ObjectPathToPackageName(Path); return FAssetData(PackageName, Path, FTopLevelAssetPath("/Script/CoreUObject.Object")); };
5423 Объявляет — FAssetData TopLevelAssetData = PathToAssetData(TopLevelPathString);
5424 Объявляет — FAssetData DirectSubObjectAssetData = PathToAssetData(DirectSubObjectPathString);
5425 Объявляет — FAssetData SubSubObjectAssetData = PathToAssetData(SubSubObjectPathString);
5428 Вызывает TestEqual(TEXT("FAssetData::AppendPath() correct for top-level asset"), TopLevelAssetData.GetObjectPathString(), TopLevelPathString)
5431 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5434   Вызывает TestEqual(TEXT("FAssetData::AppendPath() correct for subobject asset"), DirectSubObjectAssetData.GetObjectPathString(), DirectSubObjectPathString)
5436   Вызывает TestEqual(TEXT("FAssetData::AppendPath() correct for sub-subobject asset"), SubSubObjectAssetData.GetObjectPathString(), SubSubObjectPathString)
5440 Возвращает true
```

<a id="sym-1176297"></a>

## FAssetRegistryAssetPathStringsTest::RunTest::__anond736cbd55e02

Source/Runtime/AssetRegistry/Private/AssetRegistryState.cpp, строка 5418 · function

```
FAssetRegistryAssetPathStringsTest::RunTest::__anond736cbd55e02(const FString& Path)
```

Лямбда AST · строки 5418–5421

```
5417 Захват лямбды — []
5419 Объявляет — FString PackageName = FPackageName::ObjectPathToPackageName(Path);
5420 Возвращает FAssetData(PackageName, Path, FTopLevelAssetPath("/Script/CoreUObject.Object"))
```

<a id="sym-1176298"></a>

## FEnumerateAssetsPerformance::RunTest

Source/Runtime/AssetRegistry/Private/AssetRegistryStateTest.cpp, строка 17 · function

```
bool FEnumerateAssetsPerformance::RunTest(const FString & Parameters)
```

AST · строки 17–63

```
19 Объявляет — constexpr int32 NumAssets = 1000000;
20 Объявляет — constexpr FStringView PackageNameDirStr = TEXTVIEW("/Engine/AssetRegistryStateTest");
21 Объявляет — FName PackageNameDirName(PackageNameDirStr);
22 Объявляет — FTopLevelAssetPath BlueprintClassPath(TEXT("/Script/Engine.Blueprint"));
24 Объявляет — FAssetRegistryState State;
26 Объявляет — FName PackageNameToQuery;
28 Цикл — for (int32 Index = 0; Index < NumAssets; ++Index)
30   Объявляет — TStringBuilder<256> PackageNameStr(InPlace, PackageNameDirStr, TEXT("/Package"), Index);
31   Объявляет — TStringBuilder<16> AssetName(InPlace, TEXT("Package"), Index);
32   Объявляет — FName PackageNameFName(PackageNameStr);
33   Объявляет — FAssetData* AssetData = new FAssetData(PackageNameFName, PackageNameDirName, FName(AssetName), BlueprintClassPath);
34   Вызывает State.AddAssetData(AssetData)
35   Записывает в PackageNameToQuery значение PackageNameFName
38 Объявляет — FARCompiledFilter Filter;
39 Вызывает Filter.PackageNames.Add(PackageNameToQuery)
40 Вызывает Filter.ClassPaths.Add(BlueprintClassPath)
41 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
43 Объявляет — TSet<FName> PackageNamesToSkip;
47 Объявляет — constexpr int32 NumIterations = 10;
49 Цикл — for (int32 IterationIndex = 0; IterationIndex < NumIterations; ++IterationIndex)
51   Объявляет — int32 Count = 0;
52   Вызывает State.EnumerateAssets(Filter, PackageNamesToSkip, [&Count](const FAssetData& AssetData) { ++Count; return true; })
59   Вызывает TestEqual(TEXT("EnumerateAssets: Expected number of assets was found."), Count, 1)
62 Возвращает true
```

<a id="sym-1176299"></a>

## FEnumerateAssetsPerformance::RunTest::__anon9dcf8a950102

Source/Runtime/AssetRegistry/Private/AssetRegistryStateTest.cpp, строка 54 · function

```
FEnumerateAssetsPerformance::RunTest::__anon9dcf8a950102(const FAssetData& AssetData)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [&Count]
55 Операция — ++Count
56 Возвращает true
```

<a id="sym-1176300"></a>

## FCriticalSectionQueryable::FCriticalSectionQueryable

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 15 · prototype

```
FCriticalSectionQueryable::FCriticalSectionQueryable(const FCriticalSectionQueryable &)
```

Явное объявление · строки 15–15

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1176301"></a>

## FCriticalSectionQueryable::FCriticalSectionQueryable

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 16 · prototype

```
FCriticalSectionQueryable::FCriticalSectionQueryable(FCriticalSectionQueryable &&)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1176302"></a>

## FCriticalSectionQueryable::operator =

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 17 · prototype

```
FCriticalSectionQueryable & FCriticalSectionQueryable::operator =(const FCriticalSectionQueryable &)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1176303"></a>

## FCriticalSectionQueryable::operator =

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 18 · prototype

```
FCriticalSectionQueryable & FCriticalSectionQueryable::operator =(FCriticalSectionQueryable &&)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1176304"></a>

## FCriticalSectionQueryable::FCriticalSectionQueryable

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 20 · function

```
FCriticalSectionQueryable::FCriticalSectionQueryable()
```

AST · строки 20–23

```
21 Инициализирует — : OwnerThreadId(0)
22 Пустое тело функции.
```

<a id="sym-1176305"></a>

## FCriticalSectionQueryable::Lock

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 25 · function

```
void FCriticalSectionQueryable::Lock()
```

AST · строки 25–29

```
27 Вызывает Inner.Lock()
28 Вызывает SetOwner()
```

<a id="sym-1176306"></a>

## FCriticalSectionQueryable::TryLock

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 31 · function

```
bool FCriticalSectionQueryable::TryLock()
```

AST · строки 31–39

```
33 Если (Inner.TryLock())
35   Вызывает SetOwner()
36   Возвращает true
38 Возвращает false
```

<a id="sym-1176307"></a>

## FCriticalSectionQueryable::Unlock

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 41 · function

```
void FCriticalSectionQueryable::Unlock()
```

AST · строки 41–46

```
43 Вызывает check(IsLockedOnCurrentThread())
44 Вызывает ClearOwner()
45 Вызывает Inner.Unlock()
```

<a id="sym-1176308"></a>

## FCriticalSectionQueryable::IsLockedOnCurrentThread

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 48 · function

```
bool FCriticalSectionQueryable::IsLockedOnCurrentThread() const
```

AST · строки 48–51

```
50 Возвращает OwnerThreadId.load(std::memory_order_relaxed) == FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1176309"></a>

## FCriticalSectionQueryable::SetOwner

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 54 · function

```
void FCriticalSectionQueryable::SetOwner()
```

AST · строки 54–57

```
56 Вызывает OwnerThreadId.store(FPlatformTLS::GetCurrentThreadId(), std::memory_order_relaxed)
```

<a id="sym-1176310"></a>

## FCriticalSectionQueryable::ClearOwner

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 59 · function

```
void FCriticalSectionQueryable::ClearOwner()
```

Передаёт управление OwnerThreadId.store с аргументами 0, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает OwnerThreadId.store(0, std::memory_order_relaxed)
```

<a id="sym-1176311"></a>

## FScopeLockQueryable::FScopeLockQueryable

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 74 · prototype

```
FScopeLockQueryable::FScopeLockQueryable()
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1176312"></a>

## FScopeLockQueryable::FScopeLockQueryable

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 75 · prototype

```
FScopeLockQueryable::FScopeLockQueryable(const FScopeLockQueryable & InScopeLock)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1176313"></a>

## FScopeLockQueryable::FScopeLockQueryable

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 76 · prototype

```
FScopeLockQueryable::FScopeLockQueryable(FScopeLockQueryable && InScopeLock)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1176314"></a>

## FScopeLockQueryable::operator =

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 77 · prototype

```
FScopeLockQueryable & FScopeLockQueryable::operator =(FScopeLockQueryable & InScopeLock)
```

Явное объявление · строки 77–77

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1176315"></a>

## FScopeLockQueryable::operator =

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 78 · prototype

```
FScopeLockQueryable & FScopeLockQueryable::operator =(FScopeLockQueryable && InScopeLock)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1176316"></a>

## FScopeLockQueryable::FScopeLockQueryable

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 80 · function

```
FScopeLockQueryable::FScopeLockQueryable(FCriticalSectionQueryable * InSynchObject)
```

AST · строки 80–85

```
81 Инициализирует — : SynchObject(InSynchObject)
83 Вызывает check(SynchObject)
84 Вызывает SynchObject->Lock()
```

<a id="sym-1176317"></a>

## FScopeLockQueryable::~FScopeLockQueryable

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 88 · function

```
FScopeLockQueryable::~FScopeLockQueryable()
```

Передаёт управление Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Unlock()
```

<a id="sym-1176318"></a>

## FScopeLockQueryable::Unlock

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 93 · function

```
void FScopeLockQueryable::Unlock()
```

AST · строки 93–100

```
95 Если (SynchObject)
97   Вызывает SynchObject->Unlock()
98   Записывает в SynchObject значение nullptr
```

<a id="sym-1176319"></a>

## FThreadOwnerSection::TryTakeOwnership

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 118 · function

```
bool FThreadOwnerSection::TryTakeOwnership(FCriticalSectionQueryable & NotYetEnteredAegisLock)
```

AST · строки 118–122

```
120 Объявляет — FScopeLockQueryable ScopeLock(&NotYetEnteredAegisLock);
121 Возвращает TryTakeOwnershipWithinLock()
```

<a id="sym-1176320"></a>

## FThreadOwnerSection::TryTakeOwnership

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 123 · function

```
bool FThreadOwnerSection::TryTakeOwnership(FCriticalSection & NotYetEnteredAegisLock)
```

AST · строки 123–127

```
125 Объявляет — FScopeLock ScopeLock(&NotYetEnteredAegisLock);
126 Возвращает TryTakeOwnershipWithinLock()
```

<a id="sym-1176321"></a>

## FThreadOwnerSection::TryTakeOwnership

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 128 · function

```
bool FThreadOwnerSection::TryTakeOwnership(FScopeLockQueryable & AlreadyEnteredAegisScopeLock)
```

Возвращает результат TryTakeOwnershipWithinLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает TryTakeOwnershipWithinLock()
```

<a id="sym-1176322"></a>

## FThreadOwnerSection::TryTakeOwnership

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 132 · function

```
bool FThreadOwnerSection::TryTakeOwnership(FScopeLock & AlreadyEnteredAegisScopeLock)
```

Возвращает результат TryTakeOwnershipWithinLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает TryTakeOwnershipWithinLock()
```

<a id="sym-1176323"></a>

## FThreadOwnerSection::ReleaseOwnershipChecked

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 137 · function

```
void FThreadOwnerSection::ReleaseOwnershipChecked(FCriticalSectionQueryable & NotYetEnteredAegisLock)
```

AST · строки 137–141

```
139 Объявляет — FScopeLockQueryable ScopeLock(&NotYetEnteredAegisLock);
140 Вызывает ReleaseOwnershipCheckedWithinLock()
```

<a id="sym-1176324"></a>

## FThreadOwnerSection::ReleaseOwnershipChecked

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 142 · function

```
void FThreadOwnerSection::ReleaseOwnershipChecked(FCriticalSection & NotYetEnteredAegisLock)
```

AST · строки 142–146

```
144 Объявляет — FScopeLock ScopeLock(&NotYetEnteredAegisLock);
145 Вызывает ReleaseOwnershipCheckedWithinLock()
```

<a id="sym-1176325"></a>

## FThreadOwnerSection::ReleaseOwnershipChecked

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 147 · function

```
void FThreadOwnerSection::ReleaseOwnershipChecked(FScopeLockQueryable & AlreadyEnteredAegisScopeLock)
```

Передаёт управление ReleaseOwnershipCheckedWithinLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает ReleaseOwnershipCheckedWithinLock()
```

<a id="sym-1176326"></a>

## FThreadOwnerSection::ReleaseOwnershipChecked

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 151 · function

```
void FThreadOwnerSection::ReleaseOwnershipChecked(FScopeLock & AlreadyEnteredAegisScopeLock)
```

Передаёт управление ReleaseOwnershipCheckedWithinLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает ReleaseOwnershipCheckedWithinLock()
```

<a id="sym-1176327"></a>

## FThreadOwnerSection::IsOwned

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 156 · function

```
bool FThreadOwnerSection::IsOwned(FScopeLockQueryable & AlreadyEnteredAegisScopeLock) const
```

AST · строки 156–159

```
158 Возвращает bHasOwner
```

<a id="sym-1176328"></a>

## FThreadOwnerSection::IsOwned

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 160 · function

```
bool FThreadOwnerSection::IsOwned(FScopeLock & AlreadyEnteredAegisScopeLock) const
```

AST · строки 160–163

```
162 Возвращает bHasOwner
```

<a id="sym-1176329"></a>

## FThreadOwnerSection::IsOwnedByCurrentThread

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 165 · function

```
bool FThreadOwnerSection::IsOwnedByCurrentThread() const
```

AST · строки 165–168

```
167 Возвращает OwnerThreadId.load(std::memory_order_relaxed) == FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1176330"></a>

## FThreadOwnerSection::TryTakeOwnershipWithinLock

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 171 · function

```
bool FThreadOwnerSection::TryTakeOwnershipWithinLock()
```

AST · строки 171–180

```
173 Если (!bHasOwner)
175   Записывает в bHasOwner значение true
176   Вызывает OwnerThreadId.store(FPlatformTLS::GetCurrentThreadId(), std::memory_order_relaxed)
177   Возвращает true
179 Возвращает false
```

<a id="sym-1176331"></a>

## FThreadOwnerSection::ReleaseOwnershipCheckedWithinLock

Source/Runtime/AssetRegistry/Private/CriticalSectionQueryable.h, строка 181 · function

```
void FThreadOwnerSection::ReleaseOwnershipCheckedWithinLock()
```

AST · строки 181–186

```
183 Вызывает check(IsOwnedByCurrentThread())
184 Записывает в bHasOwner значение false
185 Вызывает OwnerThreadId.store(0, std::memory_order_relaxed)
```

<a id="sym-1176332"></a>

## SortDependencyList

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 10 · prototype

```
void SortDependencyList(TArray<FDependsNode * > & Dependencies,TBitArray<> * Flags,EAllowShrinking ShrinkPolicy)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176401)

<a id="sym-1176333"></a>

## FDependsNode::PrintNode

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 12 · function

```
void FDependsNode::PrintNode() const
```

AST · строки 12–19

```
14 Вызывает UE_LOGF(LogAssetRegistry, Log, "*** Printing DependsNode: %ls ***", *GetIdentifier().ToString())
15 Вызывает UE_LOGF(LogAssetRegistry, Log, "*** Dependencies:")
16 Вызывает PrintDependencies()
17 Вызывает UE_LOGF(LogAssetRegistry, Log, "*** Referencers:")
18 Вызывает PrintReferencers()
```

<a id="sym-1176334"></a>

## FDependsNode::PrintDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 21 · function

```
void FDependsNode::PrintDependencies() const
```

AST · строки 21–26

```
23 Объявляет — TSet<const FDependsNode*> VisitedNodes;
25 Вызывает PrintDependenciesRecursive(TEXT(""), VisitedNodes)
```

<a id="sym-1176335"></a>

## FDependsNode::PrintReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 28 · function

```
void FDependsNode::PrintReferencers() const
```

AST · строки 28–33

```
30 Объявляет — TSet<const FDependsNode*> VisitedNodes;
32 Вызывает PrintReferencersRecursive(TEXT(""), VisitedNodes)
```

<a id="sym-1176336"></a>

## FDependsNode::SetIdentifier

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 35 · function

```
void FDependsNode::SetIdentifier(const FAssetIdentifier & InIdentifier)
```

AST · строки 35–47

```
37 Записывает в Identifier значение InIdentifier
38 Если (!InIdentifier.PackageName.IsNone())
40   Объявляет — TStringBuilder<FName::StringBufferSize> PackageNameStr(InPlace, InIdentifier.PackageName);
41   Записывает в bScriptPath значение PackageNameStr.ToView().StartsWith(TEXT("/Script/"), ESearchCase::CaseSensitive) ? 1 : 0
43 Иначе
45   Записывает в bScriptPath значение 0
```

<a id="sym-1176337"></a>

## EnumerateMatchingDependencyFlags

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 57 · function

```
void EnumerateMatchingDependencyFlags(const TBitArray<> * FlagBits,UE::AssetRegistry::EDependencyProperty CategoryMask,UE::AssetRegistry::EDependencyProperty (* ByteToProperties)(uint8),int32 ListIndex,const UE::AssetRegistry::FDependencyQuery & SearchFlags,VisitorType && Visitor)
```

AST · строки 57–101

```
61 Объявляет — using namespace UE::AssetRegistry;
63 Операция — typedef TPropertyCombinationSet<FlagWidth> FCombinationSet;
64 Объявляет — constexpr uint32 FlagSetWidth = FCombinationSet::StorageBitCount;
66 Объявляет — EDependencyProperty RequiredProperties = SearchFlags.Required & CategoryMask;
67 Объявляет — EDependencyProperty ExcludedProperties = SearchFlags.Excluded & CategoryMask;
69 Объявляет — FCombinationSet DependsNodeFlagsSet(*FlagBits, ListIndex * FlagSetWidth);
70 Объявляет — bool bDuplicate = false;
71 Перебор — for (uint32 DependencyFlagBits : DependsNodeFlagsSet)
73   Объявляет — EDependencyProperty DependencyProperties = ByteToProperties(static_cast<uint8>(DependencyFlagBits));
74   Если (!EnumHasAllFlags(DependencyProperties, RequiredProperties))
76     Переходит к следующей итерации — continue;
78   Если (EnumHasAnyFlags(DependencyProperties, ExcludedProperties))
80     Переходит к следующей итерации — continue;
82   Объявляет — bool bPassesRequiredUnions = true;
83   Перебор — for (EDependencyProperty RequiredUnion : SearchFlags.RequiredUnions)
85     Объявляет — EDependencyProperty RequiredUnionProperty = RequiredUnion & CategoryMask;
86     Если (RequiredUnionProperty != EDependencyProperty::None && !EnumHasAnyFlags(DependencyProperties, RequiredUnionProperty))
89       Записывает в bPassesRequiredUnions значение false
90       Выходит из ближайшего цикла или switch — break;
93   Если (!bPassesRequiredUnions)
95     Переходит к следующей итерации — continue;
98   Вызывает Visitor(DependencyProperties, bDuplicate)
99   Записывает в bDuplicate значение true
```

<a id="sym-1176338"></a>

## IterateDependencyList

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 113 · function

```
void IterateDependencyList(CallbackType && InCallback,UE::AssetRegistry::EDependencyCategory SearchCategory,const UE::AssetRegistry::FDependencyQuery & SearchFlags,UE::AssetRegistry::EDependencyCategory ListCategory,UE::AssetRegistry::EDependencyProperty CategoryMask,const TArray<FDependsNode * > & Dependencies,const TBitArray<> * FlagBits,UE::AssetRegistry::EDependencyProperty (* ByteToProperties)(uint8),bool IsSorted)
```

AST · строки 113–149

```
123 Объявляет — using namespace UE::AssetRegistry;
124 Если (!(SearchCategory & ListCategory))
126   Завершает вызов без значения
129 Если (FlagWidth == 0)
131   Цикл — for (int32 ListIndex = 0; ListIndex < Dependencies.Num(); ++ListIndex)
133     Вызывает InCallback(Dependencies[ListIndex], ListCategory, EDependencyProperty::None, false /* bDuplicate */)
136 Иначе
138   Цикл — for (int32 ListIndex = 0; ListIndex < Dependencies.Num(); ++ListIndex)
140     Объявляет — FDependsNode* DependsNode = Dependencies[ListIndex];
141     Вызывает EnumerateMatchingDependencyFlags<FlagWidth>( FlagBits, CategoryMask, ByteToProperties, ListIndex, SearchFlags, [&InCallback, DependsNode, ListCategory](EDependencyProperty MatchingDependencyProperties, bool bDuplicate) { InCallback(DependsNode, ListCategory, MatchingDependencyProperties, bDuplicate); })
```

<a id="sym-1176339"></a>

## IterateDependencyList::__anon1ef1bf640102

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 144 · function

```
IterateDependencyList::__anon1ef1bf640102(EDependencyProperty MatchingDependencyProperties, bool bDuplicate)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [&InCallback, DependsNode, ListCategory]
145 Вызывает InCallback(DependsNode, ListCategory, MatchingDependencyProperties, bDuplicate)
```

<a id="sym-1176340"></a>

## IterateDependencyList

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 162 · function

```
void IterateDependencyList(CallbackType && InCallback,const FDependsNode * SearchNode,UE::AssetRegistry::EDependencyCategory SearchCategory,const UE::AssetRegistry::FDependencyQuery & SearchFlags,UE::AssetRegistry::EDependencyCategory ListCategory,UE::AssetRegistry::EDependencyProperty CategoryMask,const TArray<FDependsNode * > & Dependencies,const TBitArray<> * FlagBits,UE::AssetRegistry::EDependencyProperty (* ByteToProperties)(uint8),bool IsSorted)
```

AST · строки 162–215

```
173 Объявляет — using namespace UE::AssetRegistry;
174 Если (!(SearchCategory & ListCategory))
176   Завершает вызов без значения
179 Объявляет — auto ReportIndex = [&](int32 ListIndex) { if (FlagWidth == 0) { InCallback(Dependencies[ListIndex], ListCategory, EDependencyProperty::None, false /* bDuplicate */); } else { FDependsNode* DependsNode = Dependencies[ListIndex]; EnumerateMatchingDependencyFlags<FlagWidth>( FlagBits, CategoryMask, ByteToProperties, ListIndex, SearchFlags, [&InCallback, DependsNode, ListCategory](EDependencyProperty MatchingDependencyProperties, bool bDuplicate) { InCallback(DependsNode, ListCategory, MatchingDependencyProperties, bDuplicate); }); } };
197 Если (IsSorted)
199   Объявляет — int32 ListIndex = Algo::BinarySearch(Dependencies, SearchNode);
200   Если (ListIndex != INDEX_NONE)
202     Вызывает ReportIndex(ListIndex)
205 Иначе
207   Цикл — for (int32 ListIndex = 0, Num = Dependencies.Num(); ListIndex < Num; ++ListIndex)
209     Если (Dependencies[ListIndex] == SearchNode)
211       Вызывает ReportIndex(ListIndex)
```

<a id="sym-1176341"></a>

## IterateDependencyList::__anon1ef1bf640202

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 180 · function

```
IterateDependencyList::__anon1ef1bf640202(int32 ListIndex)
```

Лямбда AST · строки 180–195

```
179 Захват лямбды — [&]
181 Если (FlagWidth == 0)
183   Вызывает InCallback(Dependencies[ListIndex], ListCategory, EDependencyProperty::None, false /* bDuplicate */)
185 Иначе
187   Объявляет — FDependsNode* DependsNode = Dependencies[ListIndex];
188   Вызывает EnumerateMatchingDependencyFlags<FlagWidth>( FlagBits, CategoryMask, ByteToProperties, ListIndex, SearchFlags, [&InCallback, DependsNode, ListCategory](EDependencyProperty MatchingDependencyProperties, bool bDuplicate) { InCallback(DependsNode, ListCategory, MatchingDependencyProperties, bDuplicate); })
```

<a id="sym-1176342"></a>

## IterateDependencyList::__anon1ef1bf640202::__anon1ef1bf640302

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 191 · function

```
IterateDependencyList::__anon1ef1bf640202::__anon1ef1bf640302(EDependencyProperty MatchingDependencyProperties, bool bDuplicate)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [&InCallback, DependsNode, ListCategory]
192 Вызывает InCallback(DependsNode, ListCategory, MatchingDependencyProperties, bDuplicate)
```

<a id="sym-1176343"></a>

## FDependsNode::IterateOverDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 217 · function

```
void FDependsNode::IterateOverDependencies(const FIterateDependenciesCallback & InCallback,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 217–231

```
221 Объявляет — using namespace UE::AssetRegistry;
222 Вызывает IterateDependencyList<PackageFlagWidth>(InCallback, Category, Flags, EDependencyCategory::Package, EDependencyProperty::PackageMask, PackageDependencies, &PackageFlags, ByteToPackageProperties, PackageIsSorted)
225 Вызывает IterateDependencyList<SearchableNameFlagWidth>(InCallback, Category, Flags, EDependencyCategory::SearchableName, EDependencyProperty::SearchableNameMask, NameDependencies, nullptr, nullptr, SearchableNameIsSorted)
228 Вызывает IterateDependencyList<ManageFlagWidth>(InCallback, Category, Flags, EDependencyCategory::Manage, EDependencyProperty::ManageMask, ManageDependencies, &ManageFlags, ByteToManageProperties, ManageIsSorted)
```

<a id="sym-1176344"></a>

## FDependsNode::IterateOverDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 233 · function

```
void FDependsNode::IterateOverDependencies(const FIterateDependenciesCallback & InCallback,const FDependsNode * DependsNode,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 233–249

```
238 Объявляет — using namespace UE::AssetRegistry;
239 Вызывает IterateDependencyList<PackageFlagWidth>(InCallback, DependsNode, Category, Flags, EDependencyCategory::Package, EDependencyProperty::PackageMask, PackageDependencies, &PackageFlags, ByteToPackageProperties, PackageIsSorted)
242 Вызывает IterateDependencyList<SearchableNameFlagWidth>(InCallback, DependsNode, Category, Flags, EDependencyCategory::SearchableName, EDependencyProperty::SearchableNameMask, NameDependencies, nullptr, nullptr, SearchableNameIsSorted)
246 Вызывает IterateDependencyList<ManageFlagWidth>(InCallback, DependsNode, Category, Flags, EDependencyCategory::Manage, EDependencyProperty::ManageMask, ManageDependencies, &ManageFlags, ByteToManageProperties, ManageIsSorted)
```

<a id="sym-1176345"></a>

## FDependsNode::GetDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 251 · function

```
void FDependsNode::GetDependencies(TArray<FDependsNode * > & OutDependencies,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 251–266

```
255 Вызывает IterateOverDependencies([&OutDependencies](FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate) { if (!bDuplicate) { OutDependencies.Add(InDependency); } }, Category, Flags)
```

<a id="sym-1176346"></a>

## FDependsNode::GetDependencies::__anon1ef1bf640402

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 259 · function

```
FDependsNode::GetDependencies::__anon1ef1bf640402(FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate)
```

Лямбда AST · строки 259–264

```
255 Захват лямбды — [&OutDependencies]
260 Если (!bDuplicate)
262   Вызывает OutDependencies.Add(InDependency)
```

<a id="sym-1176347"></a>

## FDependsNode::GetDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 268 · function

```
void FDependsNode::GetDependencies(TArray<FAssetIdentifier> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 268–282

```
271 Вызывает IterateOverDependencies([&OutDependencies](const FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate) { if (!bDuplicate) { OutDependencies.Add(InDependency->GetIdentifier()); } }, Category, Flags)
```

<a id="sym-1176348"></a>

## FDependsNode::GetDependencies::__anon1ef1bf640502

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 275 · function

```
FDependsNode::GetDependencies::__anon1ef1bf640502(const FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate)
```

Лямбда AST · строки 275–280

```
271 Захват лямбды — [&OutDependencies]
276 Если (!bDuplicate)
278   Вызывает OutDependencies.Add(InDependency->GetIdentifier())
```

<a id="sym-1176349"></a>

## FDependsNode::GetDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 284 · function

```
void FDependsNode::GetDependencies(TArray<FAssetDependency> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 284–295

```
287 Вызывает IterateOverDependencies([&OutDependencies](const FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate) { OutDependencies.Add(FAssetDependency{ InDependency->GetIdentifier(), InCategory, InProperties }); }, Category, Flags)
```

<a id="sym-1176350"></a>

## FDependsNode::GetDependencies::__anon1ef1bf640602

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 291 · function

```
FDependsNode::GetDependencies::__anon1ef1bf640602(const FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate)
```

Лямбда AST · строки 291–293

```
287 Захват лямбды — [&OutDependencies]
292 Вызывает OutDependencies.Add(FAssetDependency{ InDependency->GetIdentifier(), InCategory, InProperties })
```

<a id="sym-1176351"></a>

## FDependsNode::GetReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 297 · function

```
void FDependsNode::GetReferencers(TArray<FDependsNode * > & OutReferencers,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 297–327

```
300 Перебор — for (FDependsNode* Referencer : Referencers)
302   Объявляет — bool bShouldAdd = false;
304   Если (Category != UE::AssetRegistry::EDependencyCategory::All || Flags.Required != UE::AssetRegistry::EDependencyProperty::None || Flags.Excluded != UE::AssetRegistry::EDependencyProperty::None || !Flags.RequiredUnions.IsEmpty())
309     Вызывает Referencer->IterateOverDependencies([&bShouldAdd](const FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate) { bShouldAdd = true; }, this, Category, Flags)
317   Иначе
319     Записывает в bShouldAdd значение true
322   Если (bShouldAdd)
324     Вызывает OutReferencers.Add(Referencer)
```

<a id="sym-1176352"></a>

## FDependsNode::GetReferencers::__anon1ef1bf640702

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 313 · function

```
FDependsNode::GetReferencers::__anon1ef1bf640702(const FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate)
```

Лямбда AST · строки 313–315

```
309 Захват лямбды — [&bShouldAdd]
314 Записывает в bShouldAdd значение true
```

<a id="sym-1176353"></a>

## FDependsNode::GetReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 329 · function

```
void FDependsNode::GetReferencers(TArray<FAssetDependency> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 329–342

```
332 Перебор — for (FDependsNode* Referencer : Referencers)
334   Вызывает Referencer->IterateOverDependencies([&OutReferencers, Referencer](const FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate) { OutReferencers.Add(FAssetDependency{ Referencer->GetIdentifier(), InCategory, InProperties }); }, this, Category, Flags)
```

<a id="sym-1176354"></a>

## FDependsNode::GetReferencers::__anon1ef1bf640802

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 338 · function

```
FDependsNode::GetReferencers::__anon1ef1bf640802(const FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate)
```

Лямбда AST · строки 338–340

```
334 Захват лямбды — [&OutReferencers, Referencer]
339 Вызывает OutReferencers.Add(FAssetDependency{ Referencer->GetIdentifier(), InCategory, InProperties })
```

<a id="sym-1176355"></a>

## FDependsNode::GetPackageReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 344 · function

```
void FDependsNode::GetPackageReferencers(TArray<TPair<FAssetIdentifier,FPackageFlagSet>> & OutReferencers)
```

AST · строки 344–355

```
346 Перебор — for (FDependsNode* Referencer : Referencers)
348   Объявляет — int32 Index = Algo::BinarySearch(Referencer->PackageDependencies, this);
349   Если (Index != INDEX_NONE)
351     Объявляет — FPackageFlagSet FlagList(Referencer->PackageFlags, Index * PackageFlagSetWidth);
352     Вызывает OutReferencers.Emplace(Referencer->GetIdentifier(), FlagList)
```

<a id="sym-1176356"></a>

## AddDependency

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 358 · function

```
void AddDependency(FDependsNode * InDependency,UE::AssetRegistry::EDependencyProperty AddProperties,UE::AssetRegistry::EDependencyProperty CategoryMask,TArray<FDependsNode * > & Dependencies,TBitArray<> * FlagBits,uint8 (* PropertiesToByte)(UE::AssetRegistry::EDependencyProperty),bool IsSorted)
```

AST · строки 358–393

```
362 Объявляет — using namespace UE::AssetRegistry;
364 Объявляет — bool bIsNew = false;
365 Объявляет — int32 ListIndex = IsSorted ? Algo::LowerBound(Dependencies, InDependency) : Dependencies.Num();
366 Если (Dependencies.Num() <= ListIndex || Dependencies[ListIndex] != InDependency)
368   Вызывает Dependencies.Insert(InDependency, ListIndex)
369   Записывает в bIsNew значение true
372 Если (FlagWidth == 0)
374   Завершает вызов без значения
376 Иначе
378   Объявляет — uint8 DependencyProperties = PropertiesToByte(CategoryMask & AddProperties);
379   Операция — typedef TPropertyCombinationSet<FlagWidth> FCombinationSet;
380   Объявляет — constexpr uint32 FlagSetWidth = FCombinationSet::StorageBitCount;
381   Объявляет — FCombinationSet DependsNodeFlagsSet;
382   Если (bIsNew)
384     Вызывает FlagBits->InsertUninitialized(ListIndex * FlagSetWidth, FlagSetWidth)
386   Иначе
388     Вызывает DependsNodeFlagsSet.Load(*FlagBits, ListIndex * FlagSetWidth)
390   Вызывает DependsNodeFlagsSet.Add(DependencyProperties)
391   Вызывает DependsNodeFlagsSet.Save(*FlagBits, ListIndex * FlagSetWidth)
```

<a id="sym-1176357"></a>

## FDependsNode::AddDependency

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 395 · function

```
void FDependsNode::AddDependency(FDependsNode * InDependency,UE::AssetRegistry::EDependencyCategory Category,UE::AssetRegistry::EDependencyProperty Properties)
```

AST · строки 395–425

```
398 Объявляет — using namespace UE::AssetRegistry;
399 Если (EnumHasAnyFlags(Category, UE::AssetRegistry::EDependencyCategory::Package))
401   Вызывает ::AddDependency<PackageFlagWidth>(InDependency, Properties, EDependencyProperty::PackageMask, PackageDependencies, &PackageFlags, PackagePropertiesToByte, PackageIsSorted)
404   Вызывает check((Category & ~EDependencyCategory::Package) == EDependencyCategory::None)
406 Иначе
406   Если (EnumHasAnyFlags(Category, EDependencyCategory::SearchableName))
408     Вызывает ::AddDependency<SearchableNameFlagWidth>(InDependency, Properties, EDependencyProperty::SearchableNameMask, NameDependencies, nullptr, nullptr, SearchableNameIsSorted)
411     Вызывает check((Category & ~EDependencyCategory::SearchableName) == EDependencyCategory::None)
413   Иначе
413     Если (EnumHasAnyFlags(Category, UE::AssetRegistry::EDependencyCategory::Manage))
415       Вызывает ::AddDependency<ManageFlagWidth>(InDependency, Properties, EDependencyProperty::ManageMask, ManageDependencies, &ManageFlags, ManagePropertiesToByte, ManageIsSorted)
418       Вызывает check((Category & ~EDependencyCategory::Manage) == EDependencyCategory::None)
420     Иначе
423       Вызывает check(false)
```

<a id="sym-1176358"></a>

## FDependsNode::AddPackageDependencySet

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 427 · function

```
void FDependsNode::AddPackageDependencySet(FDependsNode * InDependency,const FPackageFlagSet & PropertyCombinationSet)
```

AST · строки 427–436

```
429 Объявляет — int32 Index = PackageIsSorted ? Algo::LowerBound(PackageDependencies, InDependency) : PackageDependencies.Num();
430 Если (PackageDependencies.Num() <= Index || PackageDependencies[Index] != InDependency)
432   Вызывает PackageDependencies.Insert(InDependency, Index)
433   Вызывает PackageFlags.InsertUninitialized(Index * PackageFlagSetWidth, PackageFlagSetWidth)
435 Вызывает PropertyCombinationSet.Save(PackageFlags, Index * PackageFlagSetWidth)
```

<a id="sym-1176359"></a>

## FDependsNode::AddReferencer

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 438 · function

```
void FDependsNode::AddReferencer(FDependsNode * InReferencer)
```

AST · строки 438–443

```
440 Объявляет — using namespace UE::AssetRegistry;
441 Вызывает ::AddDependency<0>(InReferencer, EDependencyProperty::None, EDependencyProperty::None, Referencers, nullptr, nullptr, ReferencersIsSorted)
```

<a id="sym-1176360"></a>

## RemoveDependency

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 446 · function

```
void RemoveDependency(FDependsNode * InDependency,TArray<FDependsNode * > & Dependencies,TBitArray<> * FlagBits,bool IsSorted,bool bAllowShrinking)
```

AST · строки 446–489

```
452 Объявляет — const EAllowShrinking ShrinkPolicy = bAllowShrinking ? EAllowShrinking::Yes : EAllowShrinking::No;
453 Вызывает check(FlagWidth == 0 || FlagBits != nullptr)
454 Если (IsSorted)
456   Объявляет — int32 ListIndex = Algo::LowerBound(Dependencies, InDependency);
457   Если (Dependencies.Num() <= ListIndex || Dependencies[ListIndex] != InDependency)
459     Завершает вызов без значения
462   Вызывает Dependencies.RemoveAt(ListIndex, ShrinkPolicy)
463   Если (FlagWidth != 0)
465     Объявляет — constexpr uint32 FlagSetWidth = TPropertyCombinationSet<FlagWidth>::StorageBitCount;
466     Вызывает FlagBits->RemoveAt(ListIndex * FlagSetWidth, FlagSetWidth)
469 Иначе
472   Цикл — for (int32 ListIndex = 0; ListIndex < Dependencies.Num(); )
474     Если (Dependencies[ListIndex] != InDependency)
476       Операция — ++ListIndex
478     Иначе
480       Вызывает Dependencies.RemoveAtSwap(ListIndex, ShrinkPolicy)
481       Если (FlagWidth != 0)
483         Объявляет — constexpr uint32 FlagSetWidth = TPropertyCombinationSet<FlagWidth>::StorageBitCount;
484         Вызывает FlagBits->RemoveAtSwap(ListIndex * FlagSetWidth, FlagSetWidth)
```

<a id="sym-1176361"></a>

## FDependsNode::RemoveDependency

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 491 · function

```
void FDependsNode::RemoveDependency(FDependsNode * InDependency,UE::AssetRegistry::EDependencyCategory Category)
```

AST · строки 491–507

```
493 Если (!!(Category & UE::AssetRegistry::EDependencyCategory::Package))
495   Вызывает ::RemoveDependency<PackageFlagWidth>(InDependency, PackageDependencies, &PackageFlags, PackageIsSorted, bAllowShrinking)
498 Если (!!(Category & UE::AssetRegistry::EDependencyCategory::SearchableName))
500   Вызывает ::RemoveDependency<SearchableNameFlagWidth>(InDependency, NameDependencies, nullptr, SearchableNameIsSorted, bAllowShrinking)
503 Если (!!(Category & UE::AssetRegistry::EDependencyCategory::Manage))
505   Вызывает ::RemoveDependency<ManageFlagWidth>(InDependency, ManageDependencies, &ManageFlags, ManageIsSorted, bAllowShrinking)
```

<a id="sym-1176362"></a>

## FDependsNode::RemoveReferencer

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 509 · function

```
void FDependsNode::RemoveReferencer(FDependsNode * InReferencer)
```

AST · строки 509–512

```
511 Вызывает ::RemoveDependency<0>(InReferencer, Referencers, nullptr, ReferencersIsSorted, bAllowShrinking)
```

<a id="sym-1176363"></a>

## FDependsNode::RemoveReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 514 · function

```
void FDependsNode::RemoveReferencers(const TSet<FDependsNode * > & InReferencers)
```

AST · строки 514–533

```
516 Цикл — for (FDependsNodeList::TIterator It = Referencers.CreateIterator(); It; ++It)
518   Если (InReferencers.Contains(*It))
520     Вызывает It.RemoveCurrentSwap()
524 Если (ReferencersIsSorted)
526   Вызывает Algo::Sort(Referencers)
529 Если (bAllowShrinking)
531   Вызывает Referencers.Shrink()
```

<a id="sym-1176364"></a>

## FDependsNode::RefreshReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 535 · function

```
void FDependsNode::RefreshReferencers()
```

AST · строки 535–551

```
537 Если (IsReferencersSorted())
539   Вызывает Referencers.RemoveAll([this](FDependsNode* Referencer) { return !Referencer->ContainsDependency(this); })
544 Иначе
546   Вызывает Referencers.RemoveAllSwap([this](FDependsNode* Referencer) { return !Referencer->ContainsDependency(this); })
```

<a id="sym-1176365"></a>

## FDependsNode::RefreshReferencers::__anon1ef1bf640902

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 540 · function

```
FDependsNode::RefreshReferencers::__anon1ef1bf640902(FDependsNode* Referencer)
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [this]
541 Возвращает !Referencer->ContainsDependency(this)
```

<a id="sym-1176366"></a>

## FDependsNode::RefreshReferencers::__anon1ef1bf640a02

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 547 · function

```
FDependsNode::RefreshReferencers::__anon1ef1bf640a02(FDependsNode* Referencer)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — [this]
548 Возвращает !Referencer->ContainsDependency(this)
```

<a id="sym-1176367"></a>

## FDependsNode::ClearDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 553 · function

```
void FDependsNode::ClearDependencies(UE::AssetRegistry::EDependencyCategory Category)
```

AST · строки 553–586

```
555 Объявляет — using namespace UE::AssetRegistry;
556 Если (!!(Category & EDependencyCategory::Package))
558   Если (bAllowShrinking)
560     Вызывает PackageDependencies.Empty()
561     Вызывает PackageFlags.Empty()
563   Иначе
565     Вызывает PackageDependencies.Empty(PackageDependencies.Max())
566     Вызывает PackageFlags.Reset()
569 Если (!!(Category & EDependencyCategory::SearchableName))
571   Вызывает NameDependencies.Empty(bAllowShrinking ? 0 : NameDependencies.Max())
573 Если (!!(Category & EDependencyCategory::Manage))
575   Если (bAllowShrinking)
577     Вызывает ManageDependencies.Empty()
578     Вызывает ManageFlags.Empty()
580   Иначе
582     Вызывает ManageDependencies.Empty(ManageDependencies.Max())
583     Вызывает ManageFlags.Reset()
```

<a id="sym-1176368"></a>

## FDependsNode::ClearReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 588 · function

```
void FDependsNode::ClearReferencers()
```

AST · строки 588–591

```
590 Вызывает Referencers.Empty(bAllowShrinking ? 0 : Referencers.Max())
```

<a id="sym-1176369"></a>

## FDependsNode::RemoveManageReferencesToNode

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 593 · function

```
void FDependsNode::RemoveManageReferencesToNode()
```

AST · строки 593–614

```
595 Объявляет — const EAllowShrinking ShrinkPolicy = bAllowShrinking ? EAllowShrinking::Yes : EAllowShrinking::No;
596 Объявляет — UE::AssetRegistry::EDependencyCategory InCategory = UE::AssetRegistry::EDependencyCategory::Manage;
599 Цикл — for (int32 i = Referencers.Num() - 1; i >= 0; i--)
601   Вызывает Referencers[i]->RemoveDependency(this, InCategory)
602   Если (!Referencers[i]->ContainsDependency(this, UE::AssetRegistry::EDependencyCategory::All & ~InCategory))
604     Если (ReferencersIsSorted)
606       Вызывает Referencers.RemoveAt(i, ShrinkPolicy)
608     Иначе
610       Вызывает Referencers.RemoveAtSwap(i, ShrinkPolicy)
```

<a id="sym-1176370"></a>

## RemoveAll

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 617 · function

```
void RemoveAll(const TUniqueFunction<bool (const FDependsNode *)> & ShouldRemove,TArray<FDependsNode * > & Dependencies,TBitArray<> * FlagBits,bool IsSorted,EAllowShrinking ShrinkPolicy)
```

AST · строки 617–697

```
623 Вызывает check(FlagWidth == 0 || FlagBits != nullptr)
624 Если (IsSorted)
626   Если (FlagWidth == 0)
628     Вызывает Dependencies.RemoveAll(ShouldRemove)
630   Иначе
634     Объявляет — const int32 OriginalNum = Dependencies.Num();
635     Если (!OriginalNum)
637       Завершает вызов без значения
640     Объявляет — constexpr uint32 FlagSetWidth = TPropertyCombinationSet<FlagWidth>::StorageBitCount;
641     Объявляет — int32 WriteIndex = 0;
642     Объявляет — int32 ReadIndex = 0;
643     Объявляет — FDependsNode** DependencyData = Dependencies.GetData();
645     Объявляет — bool bKeep = !ShouldRemove(DependencyData[ReadIndex]);
646     Тело цикла — do
648       Объявляет — int32 RunStartIndex = ReadIndex++;
649       Цикл с условием — while (ReadIndex < OriginalNum && bKeep == !ShouldRemove(DependencyData[ReadIndex]))
651         Операция — ReadIndex++
653       Объявляет — int32 RunLength = ReadIndex - RunStartIndex;
654       Вызывает checkSlow(RunLength > 0)
655       Если (bKeep)
658         Если (WriteIndex != RunStartIndex)
660           Вызывает FMemory::Memmove(&DependencyData[WriteIndex], &DependencyData[RunStartIndex], sizeof(DependencyData[0]) * RunLength)
662           Вызывает FlagBits->SetRangeFromRange(WriteIndex * FlagSetWidth, FlagSetWidth * RunLength, FlagBits->GetData(), RunStartIndex * FlagSetWidth)
665         Обновляет WriteIndex операцией += с RunLength
667       Записывает в bKeep значение !bKeep
646     Условие продолжения — (ReadIndex < OriginalNum)
670     Вызывает Dependencies.SetNum(WriteIndex, ShrinkPolicy)
671     Вызывает FlagBits->SetNumUninitialized(WriteIndex * FlagSetWidth)
674 Иначе
676   Если (FlagWidth == 0)
678     Вызывает Dependencies.RemoveAllSwap(ShouldRemove, ShrinkPolicy)
680   Иначе
682     Объявляет — constexpr uint32 FlagSetWidth = TPropertyCombinationSet<FlagWidth>::StorageBitCount;
683     Цикл — for (int32 ListIndex = 0; ListIndex < Dependencies.Num(); )
685       Если (ShouldRemove(Dependencies[ListIndex]))
687         Вызывает Dependencies.RemoveAtSwap(ListIndex, ShrinkPolicy)
688         Вызывает FlagBits->RemoveAtSwap(ListIndex * FlagSetWidth, FlagSetWidth)
690       Иначе
692         Операция — ++ListIndex
```

<a id="sym-1176371"></a>

## FDependsNode::RemoveLinks

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 699 · function

```
void FDependsNode::RemoveLinks(const TUniqueFunction<bool (const FDependsNode *)> & ShouldRemove)
```

AST · строки 699–706

```
701 Объявляет — const EAllowShrinking ShrinkPolicy = bAllowShrinking ? EAllowShrinking::Yes : EAllowShrinking::No;
702 Вызывает ::RemoveAll<PackageFlagWidth>(ShouldRemove, PackageDependencies, &PackageFlags, PackageIsSorted, ShrinkPolicy)
703 Вызывает ::RemoveAll<SearchableNameFlagWidth>(ShouldRemove, NameDependencies, nullptr, SearchableNameIsSorted, ShrinkPolicy)
704 Вызывает ::RemoveAll<ManageFlagWidth>(ShouldRemove, ManageDependencies, &ManageFlags, ManageIsSorted, ShrinkPolicy)
705 Вызывает ::RemoveAll<0>(ShouldRemove, Referencers, nullptr, ReferencersIsSorted, ShrinkPolicy)
```

<a id="sym-1176372"></a>

## RemapLinks

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 709 · function

```
void RemapLinks(const TUniqueFunction<FDependsNode * (FDependsNode *)> & Remap,TArray<FDependsNode * > & Dependencies,TBitArray<> * FlagBits,bool IsSorted,EAllowShrinking ShrinkPolicy)
```

AST · строки 709–728

```
715 Перебор — for (FDependsNode*& OldNode : Dependencies)
717   Записывает в OldNode значение Remap(OldNode)
719 Вызывает ::RemoveAll<FlagWidth>([](const FDependsNode* Node) { return Node == nullptr; }, Dependencies, FlagBits, false /* IsSorted */, ShrinkPolicy)
724 Если (IsSorted)
726   Вызывает ::SortDependencyList<FlagWidth>(Dependencies, FlagBits, ShrinkPolicy)
```

<a id="sym-1176373"></a>

## RemapLinks::__anon1ef1bf640b02

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 720 · function

```
RemapLinks::__anon1ef1bf640b02(const FDependsNode* Node)
```

Лямбда AST · строки 720–722

```
719 Захват лямбды — []
721 Возвращает Node == nullptr
```

<a id="sym-1176374"></a>

## FDependsNode::RemapLinks

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 730 · function

```
void FDependsNode::RemapLinks(const TUniqueFunction<FDependsNode * (FDependsNode *)> & Remap)
```

AST · строки 730–734

```
732 Вызывает RemapDependencies(Remap)
733 Вызывает RemapReferencers(Remap)
```

<a id="sym-1176375"></a>

## FDependsNode::RemapDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 736 · function

```
void FDependsNode::RemapDependencies(const TUniqueFunction<FDependsNode * (FDependsNode *)> & Remap)
```

AST · строки 736–742

```
738 Объявляет — const EAllowShrinking ShrinkPolicy = bAllowShrinking ? EAllowShrinking::Yes : EAllowShrinking::No;
739 Вызывает ::RemapLinks<PackageFlagWidth>(Remap, PackageDependencies, &PackageFlags, PackageIsSorted, ShrinkPolicy)
740 Вызывает ::RemapLinks<SearchableNameFlagWidth>(Remap, NameDependencies, nullptr, SearchableNameIsSorted, ShrinkPolicy)
741 Вызывает ::RemapLinks<ManageFlagWidth>(Remap, ManageDependencies, &ManageFlags, ManageIsSorted, ShrinkPolicy)
```

<a id="sym-1176376"></a>

## FDependsNode::RemapReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 744 · function

```
void FDependsNode::RemapReferencers(const TUniqueFunction<FDependsNode * (FDependsNode *)> & Remap)
```

AST · строки 744–748

```
746 Объявляет — const EAllowShrinking ShrinkPolicy = bAllowShrinking ? EAllowShrinking::Yes : EAllowShrinking::No;
747 Вызывает ::RemapLinks<0>(Remap, Referencers, nullptr, ReferencersIsSorted, ShrinkPolicy)
```

<a id="sym-1176377"></a>

## FDependsNode::ContainsDependency

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 750 · function

```
bool FDependsNode::ContainsDependency(const FDependsNode * InDependency,UE::AssetRegistry::EDependencyCategory Category,const UE::AssetRegistry::FDependencyQuery & Flags) const
```

AST · строки 750–805

```
753 Объявляет — using namespace UE::AssetRegistry;
755 Объявляет — bool bExists = false;
756 Если (!!(Category & EDependencyCategory::Package))
758   Вызывает IterateDependencyList<PackageFlagWidth>([&bExists] (const FDependsNode* DependsNode, EDependencyCategory MatchingCategory, EDependencyProperty MatchingDependencyProperties, bool bDuplicate) { bExists = true; }, InDependency, Category, Flags, EDependencyCategory::Package, EDependencyProperty::PackageMask, PackageDependencies, &PackageFlags, ByteToPackageProperties, PackageIsSorted)
767   Если (bExists)
769     Возвращает true
772 Если (!!(Category & EDependencyCategory::SearchableName))
774   Вызывает IterateDependencyList<SearchableNameFlagWidth>([&bExists] (const FDependsNode* DependsNode, EDependencyCategory MatchingCategory, EDependencyProperty MatchingDependencyProperties, bool bDuplicate) { bExists = true; }, InDependency, Category, Flags, EDependencyCategory::SearchableName, EDependencyProperty::SearchableNameMask, NameDependencies, nullptr, nullptr, SearchableNameIsSorted)
783   Если (bExists)
785     Возвращает true
788 Если (!!(Category & EDependencyCategory::Manage))
790   Вызывает IterateDependencyList<ManageFlagWidth>([&bExists] (const FDependsNode* DependsNode, EDependencyCategory MatchingCategory, EDependencyProperty MatchingDependencyProperties, bool bDuplicate) { bExists = true; }, InDependency, Category, Flags, EDependencyCategory::Manage, EDependencyProperty::ManageMask, ManageDependencies, &ManageFlags, ByteToManageProperties, ManageIsSorted)
799   Если (bExists)
801     Возвращает true
804 Возвращает false
```

<a id="sym-1176378"></a>

## FDependsNode::ContainsDependency::__anon1ef1bf640c02

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 761 · function

```
FDependsNode::ContainsDependency::__anon1ef1bf640c02(const FDependsNode* DependsNode, EDependencyCategory MatchingCategory, EDependencyProperty MatchingDependencyProperties, bool bDuplicate)
```

Лямбда AST · строки 761–763

```
758 Захват лямбды — [&bExists]
762 Записывает в bExists значение true
```

<a id="sym-1176379"></a>

## FDependsNode::ContainsDependency::__anon1ef1bf640d02

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 777 · function

```
FDependsNode::ContainsDependency::__anon1ef1bf640d02(const FDependsNode* DependsNode, EDependencyCategory MatchingCategory, EDependencyProperty MatchingDependencyProperties, bool bDuplicate)
```

Лямбда AST · строки 777–779

```
774 Захват лямбды — [&bExists]
778 Записывает в bExists значение true
```

<a id="sym-1176380"></a>

## FDependsNode::ContainsDependency::__anon1ef1bf640e02

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 793 · function

```
FDependsNode::ContainsDependency::__anon1ef1bf640e02(const FDependsNode* DependsNode, EDependencyCategory MatchingCategory, EDependencyProperty MatchingDependencyProperties, bool bDuplicate)
```

Лямбда AST · строки 793–795

```
790 Захват лямбды — [&bExists]
794 Записывает в bExists значение true
```

<a id="sym-1176381"></a>

## FDependsNode::PrintDependenciesRecursive

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 807 · function

```
void FDependsNode::PrintDependenciesRecursive(const FString & Indent,TSet<const FDependsNode * > & VisitedNodes) const
```

AST с фрагментами · строки 807–835

```
809 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
815 Объявляет — else if ( VisitedNodes.Contains(this) )
817 Вызывает UE_LOGF(LogAssetRegistry, Log, "%ls[CircularReferenceTo]%ls", *Indent, *GetIdentifier().ToString())
819 Операция — else { UE_LOGF(LogAssetRegistry, Log, "%ls%ls", *Indent, *GetIdentifier().ToString())
822 Вызывает VisitedNodes.Add(this)
824 Вызывает IterateOverDependencies([&Indent, &VisitedNodes](FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate) { if (!bDuplicate) { InDependency->PrintDependenciesRecursive(Indent + TEXT("  "), VisitedNodes); } })
```

<a id="sym-1176382"></a>

## FDependsNode::PrintDependenciesRecursive::__anon1ef1bf640f02

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 828 · function

```
FDependsNode::PrintDependenciesRecursive::__anon1ef1bf640f02(FDependsNode* InDependency, UE::AssetRegistry::EDependencyCategory InCategory, UE::AssetRegistry::EDependencyProperty InProperties, bool bDuplicate)
```

Лямбда AST · строки 828–833

```
824 Захват лямбды — [&Indent, &VisitedNodes]
829 Если (!bDuplicate)
831   Вызывает InDependency->PrintDependenciesRecursive(Indent + TEXT("  "), VisitedNodes)
```

<a id="sym-1176383"></a>

## FDependsNode::PrintReferencersRecursive

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 837 · function

```
void FDependsNode::PrintReferencersRecursive(const FString & Indent,TSet<const FDependsNode * > & VisitedNodes) const
```

AST с фрагментами · строки 837–859

```
839 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
845 Объявляет — else if ( VisitedNodes.Contains(this) )
847 Вызывает UE_LOGF(LogAssetRegistry, Log, "%ls[CircularReferenceTo]%ls", *Indent, *GetIdentifier().ToString())
849 Операция — else { UE_LOGF(LogAssetRegistry, Log, "%ls%ls", *Indent, *GetIdentifier().ToString())
852 Вызывает VisitedNodes.Add(this)
854 Перебор — for (FDependsNode* Node : Referencers)
856   Вызывает Node->PrintReferencersRecursive(Indent + TEXT("  "), VisitedNodes)
```

<a id="sym-1176384"></a>

## FDependsNode::GetConnectionCount

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 861 · function

```
int32 FDependsNode::GetConnectionCount() const
```

AST · строки 861–864

```
863 Возвращает PackageDependencies.Num() + NameDependencies.Num() + ManageDependencies.Num() + Referencers.Num()
```

<a id="sym-1176385"></a>

## FDependsNode::SerializeSave

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 866 · function

```
void FDependsNode::SerializeSave(FArchive & Ar,const TUniqueFunction<int32 (FDependsNode *,bool)> & GetSerializeIndexFromNode,FSaveScratch & Scratch,const FAssetRegistrySerializationOptions & Options) const
```

AST · строки 866–929

```
871 Операция — Ar << const_cast<FAssetIdentifier&>(Identifier)
873 Объявляет — auto WriteDependencies = [&Ar, &GetSerializeIndexFromNode, &Scratch](const TArray<FDependsNode*>& InDependencies, const TBitArray<>* InFlagBits, int FlagSetWidth, bool bAsReferencer) { TArray<FSaveScratch::FSortInfo>& SortInfos = Scratch.SortInfos; TArray<int32>& OutDependencies = Scratch.OutDependencies; TBitArray<>& OutFlagBits = Scratch.OutFlagBits; SortInfos.Reset(InDependencies.Num()); for (int32 ListIndex = 0, End = InDependencies.Num(); ListIndex < End; ++ListIndex) { int32 SerializeIndex = GetSerializeIndexFromNode(InDependencies[ListIndex], bAsReferencer); if (SerializeIndex < 0) { continue; } SortInfos.Add({ SerializeIndex, ListIndex }); } // Sort the serialized dependencies to make the output deterministic. // OutDependencies and OutFlagBits (if present) are associated arrays and have to be sorted together Algo::Sort(SortInfos, [](const FSaveScratch::FSortInfo& A, const FSaveScratch::FSortInfo& B) { return A.SerializeIndex < B.SerializeIndex; }); int32 NumOutDependencies = SortInfos.Num(); OutDependencies.Reset(NumOutDependencies); for (const FSaveScratch::FSortInfo& SortInfo : SortInfos) { OutDependencies.Add(SortInfo.SerializeIndex); } Ar << OutDependencies; if (InFlagBits) { OutFlagBits.Reset(); for (const FSaveScratch::FSortInfo& SortInfo : SortInfos) { OutFlagBits.AddRange(*InFlagBits, FlagSetWidth, SortInfo.ListIndex * FlagSetWidth); } // We don't use BitArray::operator<< because we want to avoid the reallocation that operator<< does on load // and we want to avoid saving BitArray.Num when it can be derived from NumDependencies. int32 NumFlagBits = FlagSetWidth * NumOutDependencies; check(OutFlagBits.Num() == NumFlagBits); int32 NumFlagWords = FBitSet::CalculateNumWords(NumFlagBits); Ar.Serialize(OutFlagBits.GetData(), NumFlagWords * sizeof(uint32)); } };
923 Вызывает WriteDependencies(PackageDependencies, &PackageFlags, PackageFlagSetWidth, false)
924 Вызывает WriteDependencies(Options.bSerializeSearchableNameDependencies ? NameDependencies : FDependsNodeList(), nullptr, 0, false)
926 Вызывает WriteDependencies(Options.bSerializeManageDependencies ? ManageDependencies : FDependsNodeList(), Options.bSerializeManageDependencies ? &ManageFlags : nullptr, ManageFlagSetWidth, false)
928 Вызывает WriteDependencies(Referencers, nullptr, 0, true)
```

<a id="sym-1176386"></a>

## FDependsNode::SerializeSave::__anon1ef1bf641002

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 877 · function

```
FDependsNode::SerializeSave::__anon1ef1bf641002(const TArray<FDependsNode*>& InDependencies, const TBitArray<>* InFlagBits, int FlagSetWidth, bool bAsReferencer)
```

Лямбда AST · строки 877–921

```
873 Захват лямбды — [&Ar, &GetSerializeIndexFromNode, &Scratch]
878 Объявляет — TArray<FSaveScratch::FSortInfo>& SortInfos = Scratch.SortInfos;
879 Объявляет — TArray<int32>& OutDependencies = Scratch.OutDependencies;
880 Объявляет — TBitArray<>& OutFlagBits = Scratch.OutFlagBits;
882 Вызывает SortInfos.Reset(InDependencies.Num())
883 Цикл — for (int32 ListIndex = 0, End = InDependencies.Num(); ListIndex < End; ++ListIndex)
885   Объявляет — int32 SerializeIndex = GetSerializeIndexFromNode(InDependencies[ListIndex], bAsReferencer);
886   Если (SerializeIndex < 0)
888     Переходит к следующей итерации — continue;
890   Вызывает SortInfos.Add({ SerializeIndex, ListIndex })
894 Вызывает Algo::Sort(SortInfos, [](const FSaveScratch::FSortInfo& A, const FSaveScratch::FSortInfo& B) { return A.SerializeIndex < B.SerializeIndex; })
899 Объявляет — int32 NumOutDependencies = SortInfos.Num();
900 Вызывает OutDependencies.Reset(NumOutDependencies)
901 Перебор — for (const FSaveScratch::FSortInfo& SortInfo : SortInfos)
903   Вызывает OutDependencies.Add(SortInfo.SerializeIndex)
905 Операция — Ar << OutDependencies
906 Если (InFlagBits)
908   Вызывает OutFlagBits.Reset()
909   Перебор — for (const FSaveScratch::FSortInfo& SortInfo : SortInfos)
911     Вызывает OutFlagBits.AddRange(*InFlagBits, FlagSetWidth, SortInfo.ListIndex * FlagSetWidth)
916   Объявляет — int32 NumFlagBits = FlagSetWidth * NumOutDependencies;
917   Вызывает check(OutFlagBits.Num() == NumFlagBits)
918   Объявляет — int32 NumFlagWords = FBitSet::CalculateNumWords(NumFlagBits);
919   Вызывает Ar.Serialize(OutFlagBits.GetData(), NumFlagWords * sizeof(uint32))
```

<a id="sym-1176387"></a>

## FDependsNode::SerializeSave::__anon1ef1bf641002::__anon1ef1bf641102

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 895 · function

```
FDependsNode::SerializeSave::__anon1ef1bf641002::__anon1ef1bf641102(const FSaveScratch::FSortInfo& A, const FSaveScratch::FSortInfo& B)
```

Лямбда AST · строки 895–897

```
894 Захват лямбды — []
896 Возвращает A.SerializeIndex < B.SerializeIndex
```

<a id="sym-1176388"></a>

## FDependsNode::SerializeLoad_PackageDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 932 · function

```
void FDependsNode::SerializeLoad_PackageDependencies(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

AST · строки 932–996

```
938 Объявляет — TArray<FDependsNode*>& OutDependencies = this->PackageDependencies;
939 Объявляет — TBitArray<>& OutFlagBits = this->PackageFlags;
940 Объявляет — int FlagSetWidth = PackageFlagSetWidth;
942 Объявляет — TArray<int32>& InDependencies = Scratch.InDependencies;
943 Объявляет — TArray<uint32>& InFlagBits = Scratch.InFlagBits;
944 Объявляет — TArray<FDependsNode*>& PointerDependencies = Scratch.PointerDependencies;
945 Объявляет — TArray<int32>& SortIndexes = Scratch.SortIndexes;
946 Объявляет — int32 NumFlagBits = 0;
948 Вызывает InDependencies.Reset()
949 Операция — Ar << InDependencies
950 Объявляет — int32 NumDependencies = InDependencies.Num();
954 Записывает в NumFlagBits значение FlagSetWidth * NumDependencies
955 Объявляет — const int32 NumFlagWords = FBitSet::CalculateNumWords(NumFlagBits);
956 Вызывает InFlagBits.SetNumUninitialized(NumFlagWords)
957 Вызывает Ar.Serialize(InFlagBits.GetData(), NumFlagWords * sizeof(uint32))
959 Вызывает PointerDependencies.Reset(NumDependencies)
960 Перебор — for (int32 SerializeIndex : InDependencies)
962   Объявляет — FDependsNode* DependsNode = GetNodeFromSerializeIndex(SerializeIndex);
963   Если (!DependsNode)
965     Вызывает Ar.SetError()
966     Завершает вызов без значения
968   Вызывает PointerDependencies.Add(DependsNode)
971 Вызывает SortIndexes.Reset(NumDependencies)
972 Цикл — for (int Index = 0; Index < NumDependencies; ++Index)
974   Вызывает SortIndexes.Add(Index)
977 Вызывает Algo::Sort(SortIndexes, [&PointerDependencies](int32 A, int32 B) { return PointerDependencies[A] < PointerDependencies[B]; })
982 Вызывает OutDependencies.Empty(NumDependencies)
983 Перебор — for (int32 SortIndex : SortIndexes)
985   Вызывает OutDependencies.Add(PointerDependencies[SortIndex])
988 Вызывает OutFlagBits.SetNumUninitialized(NumFlagBits)
989 Объявляет — uint32* InFlagBitsData = InFlagBits.GetData();
990 Цикл — for (int32 WriteIndex = 0; WriteIndex < NumDependencies; ++WriteIndex)
992   Объявляет — int32 ReadIndex = SortIndexes[WriteIndex];
993   Вызывает OutFlagBits.SetRangeFromRange(WriteIndex * FlagSetWidth, FlagSetWidth, InFlagBitsData, ReadIndex * FlagSetWidth)
```

<a id="sym-1176389"></a>

## FDependsNode::SerializeLoad_PackageDependencies::__anon1ef1bf641202

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 978 · function

```
FDependsNode::SerializeLoad_PackageDependencies::__anon1ef1bf641202(int32 A, int32 B)
```

Лямбда AST · строки 978–980

```
977 Захват лямбды — [&PointerDependencies]
979 Возвращает PointerDependencies[A] < PointerDependencies[B]
```

<a id="sym-1176390"></a>

## FDependsNode::SerializeLoad_NameDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 999 · function

```
void FDependsNode::SerializeLoad_NameDependencies(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

AST · строки 999–1028

```
1005 Объявляет — TArray<FDependsNode*>& OutDependencies = this->NameDependencies;
1007 Объявляет — TArray<int32>& InDependencies = Scratch.InDependencies;
1008 Вызывает InDependencies.Reset()
1009 Операция — Ar << InDependencies
1010 Объявляет — int32 NumDependencies = InDependencies.Num();
1012 Вызывает OutDependencies.Reset(NumDependencies)
1013 Перебор — for (int32 SerializeIndex : InDependencies)
1015   Объявляет — FDependsNode* DependsNode = GetNodeFromSerializeIndex(SerializeIndex);
1016   Если (!DependsNode)
1018     Вызывает Ar.SetError()
1019     Завершает вызов без значения
1021   Вызывает OutDependencies.Add(DependsNode)
1024 Вызывает Algo::Sort(OutDependencies, [](FDependsNode* A, FDependsNode* B) { return A < B; })
```

<a id="sym-1176391"></a>

## FDependsNode::SerializeLoad_NameDependencies::__anon1ef1bf641302

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1025 · function

```
FDependsNode::SerializeLoad_NameDependencies::__anon1ef1bf641302(FDependsNode* A, FDependsNode* B)
```

Лямбда AST · строки 1025–1027

```
1024 Захват лямбды — []
1026 Возвращает A < B
```

<a id="sym-1176392"></a>

## FDependsNode::SerializeLoad_ManageDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1031 · function

```
void FDependsNode::SerializeLoad_ManageDependencies(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

AST · строки 1031–1138

```
1035 Объявляет — using namespace UE::AssetRegistry;
1039 Объявляет — TArray<FDependsNode*>& OutDependencies = this->ManageDependencies;
1040 Объявляет — TBitArray<>& OutFlagBits = this->ManageFlags;
1041 Объявляет — int OutFlagSetWidth = ManageFlagSetWidth;
1042 Объявляет — int InFlagSetWidth;
1043 Если (bLatestVersion || Version >= FAssetRegistryVersion::ManageDependenciesCookRule)
1045   Записывает в InFlagSetWidth значение OutFlagSetWidth
1047 Иначе
1050   Записывает в InFlagSetWidth значение 1
1053 Объявляет — TArray<int32>& InDependencies = Scratch.InDependencies;
1054 Объявляет — TArray<uint32>& InFlagBits = Scratch.InFlagBits;
1055 Объявляет — TArray<FDependsNode*>& PointerDependencies = Scratch.PointerDependencies;
1056 Объявляет — TArray<int32>& SortIndexes = Scratch.SortIndexes;
1057 Объявляет — int32 InNumFlagBits = 0;
1059 Вызывает InDependencies.Reset()
1060 Операция — Ar << InDependencies
1061 Объявляет — int32 NumDependencies = InDependencies.Num();
1065 Записывает в InNumFlagBits значение InFlagSetWidth * NumDependencies
1066 Объявляет — const int32 InNumFlagWords = FBitSet::CalculateNumWords(InNumFlagBits);
1067 Вызывает InFlagBits.SetNumUninitialized(InNumFlagWords)
1068 Вызывает Ar.Serialize(InFlagBits.GetData(), InNumFlagWords * sizeof(uint32))
1070 Вызывает PointerDependencies.Reset(NumDependencies)
1071 Перебор — for (int32 SerializeIndex : InDependencies)
1073   Объявляет — FDependsNode* DependsNode = GetNodeFromSerializeIndex(SerializeIndex);
1074   Если (!DependsNode)
1076     Вызывает Ar.SetError()
1077     Завершает вызов без значения
1079   Вызывает PointerDependencies.Add(DependsNode)
1082 Вызывает SortIndexes.Reset(NumDependencies)
1083 Цикл — for (int Index = 0; Index < NumDependencies; ++Index)
1085   Вызывает SortIndexes.Add(Index)
1088 Вызывает Algo::Sort(SortIndexes, [&PointerDependencies](int32 A, int32 B) { return PointerDependencies[A] < PointerDependencies[B]; })
1093 Вызывает OutDependencies.Empty(NumDependencies)
1094 Перебор — for (int32 SortIndex : SortIndexes)
1096   Вызывает OutDependencies.Add(PointerDependencies[SortIndex])
1099 Если (bLatestVersion || Version >= FAssetRegistryVersion::ManageDependenciesCookRule)
1101   Вызывает OutFlagBits.SetNumUninitialized(InNumFlagBits)
1102   Объявляет — uint32* InFlagBitsData = InFlagBits.GetData();
1103   Цикл — for (int32 WriteIndex = 0; WriteIndex < NumDependencies; ++WriteIndex)
1105     Объявляет — int32 ReadIndex = SortIndexes[WriteIndex];
1106     Вызывает OutFlagBits.SetRangeFromRange(WriteIndex * OutFlagSetWidth, OutFlagSetWidth, InFlagBitsData, ReadIndex * OutFlagSetWidth)
1110 Иначе
1118   Объявляет — TBitArray<> InFlagBitsAsBitArray;
1119   Вызывает InFlagBitsAsBitArray.SetNumUninitialized(InNumFlagBits)
1120   Вызывает InFlagBitsAsBitArray.SetRangeFromRange(0, InNumFlagBits, InFlagBits.GetData(), 0)
1122   Объявляет — int32 OutNumFlagBits = OutFlagSetWidth * NumDependencies;
1123   Вызывает OutFlagBits.SetNumUninitialized(OutNumFlagBits)
1124   Цикл — for (int32 WriteIndex = 0; WriteIndex < NumDependencies; ++WriteIndex)
1126     Объявляет — int32 ReadIndex = SortIndexes[WriteIndex];
1127     Объявляет — bool bInputIsDirect = InFlagBitsAsBitArray[ReadIndex*InFlagSetWidth];
1128     Объявляет — EDependencyProperty UpgradedInputProperty = (bInputIsDirect ? EDependencyProperty::Direct : EDependencyProperty::None) | EDependencyProperty::CookRule;
1131     Объявляет — FManageFlagSet UpgradedInputFlagSet;
1132     Вызывает UpgradedInputFlagSet.Add(ManagePropertiesToByte(UpgradedInputProperty))
1135     Вызывает UpgradedInputFlagSet.Save(OutFlagBits, WriteIndex * OutFlagSetWidth)
```

<a id="sym-1176393"></a>

## FDependsNode::SerializeLoad_ManageDependencies::__anon1ef1bf641402

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1089 · function

```
FDependsNode::SerializeLoad_ManageDependencies::__anon1ef1bf641402(int32 A, int32 B)
```

Лямбда AST · строки 1089–1091

```
1088 Захват лямбды — [&PointerDependencies]
1090 Возвращает PointerDependencies[A] < PointerDependencies[B]
```

<a id="sym-1176394"></a>

## FDependsNode::SerializeLoad_Referencers

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1141 · function

```
void FDependsNode::SerializeLoad_Referencers(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

AST · строки 1141–1170

```
1147 Объявляет — TArray<FDependsNode*>& OutDependencies = this->Referencers;
1149 Объявляет — TArray<int32>& InDependencies = Scratch.InDependencies;
1150 Вызывает InDependencies.Reset()
1151 Операция — Ar << InDependencies
1152 Объявляет — int32 NumDependencies = InDependencies.Num();
1154 Вызывает OutDependencies.Reset(NumDependencies)
1155 Перебор — for (int32 SerializeIndex : InDependencies)
1157   Объявляет — FDependsNode* DependsNode = GetNodeFromSerializeIndex(SerializeIndex);
1158   Если (!DependsNode)
1160     Вызывает Ar.SetError()
1161     Завершает вызов без значения
1163   Вызывает OutDependencies.Add(DependsNode)
1166 Вызывает Algo::Sort(OutDependencies, [](FDependsNode* A, FDependsNode* B) { return A < B; })
```

<a id="sym-1176395"></a>

## FDependsNode::SerializeLoad_Referencers::__anon1ef1bf641502

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1167 · function

```
FDependsNode::SerializeLoad_Referencers::__anon1ef1bf641502(FDependsNode* A, FDependsNode* B)
```

Лямбда AST · строки 1167–1169

```
1166 Захват лямбды — []
1168 Возвращает A < B
```

<a id="sym-1176396"></a>

## FDependsNode::SerializeLoad

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1173 · function

```
void FDependsNode::SerializeLoad(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

AST · строки 1173–1188

```
1177 Объявляет — using namespace UE::AssetRegistry;
1179 Операция — Ar << Identifier
1180 Вызывает SetIdentifier(Identifier)
1182 Вызывает SerializeLoad_PackageDependencies<bLatestVersion>(Ar, GetNodeFromSerializeIndex, Scratch, Version)
1183 Вызывает SerializeLoad_NameDependencies<bLatestVersion>(Ar, GetNodeFromSerializeIndex, Scratch, Version)
1184 Вызывает SerializeLoad_ManageDependencies<bLatestVersion>(Ar, GetNodeFromSerializeIndex, Scratch, Version)
1185 Вызывает SerializeLoad_Referencers<bLatestVersion>(Ar, GetNodeFromSerializeIndex, Scratch, Version)
1187 Вызывает SetIsScriptDependenciesInitialized(IsScriptPath())
```

<a id="sym-1176397"></a>

## FDependsNode::SerializeLoad

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1191 · prototype

```
void FDependsNode::SerializeLoad(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176396)

Комментарий исходника

```
We need Explicit instantiations of the template function because they are only called from other translation units.
```

<a id="sym-1176398"></a>

## FDependsNode::SerializeLoad

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1194 · prototype

```
void FDependsNode::SerializeLoad(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176396)

<a id="sym-1176399"></a>

## FDependsNode::LegacySerializeLoad_BeforeFlags

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1198 · function

```
void FDependsNode::LegacySerializeLoad_BeforeFlags(FArchive & Ar,FAssetRegistryVersion::Type Version,FDependsNode * PreallocatedDependsNodeDataBuffer,int32 NumDependsNodes,bool bSerializeDependencies)
```

AST · строки 1198–1323

```
1204 Операция — Ar << Identifier
1205 Вызывает SetIdentifier(Identifier)
1207 Объявляет — int32 NumHard, NumSoft, NumName, NumSoftManage, NumHardManage, NumReferencers;
1208 Операция — Ar << NumHard
1209 Операция — Ar << NumSoft
1210 Операция — Ar << NumName
1211 Операция — Ar << NumSoftManage
1212 Если (Version < FAssetRegistryVersion::AddedHardManage)
1214   Записывает в NumHardManage значение 0
1216 Иначе
1218   Операция — Ar << NumHardManage
1220 Операция — Ar << NumReferencers
1223 Вызывает PackageDependencies.Empty(NumHard + NumSoft)
1224 Вызывает NameDependencies.Empty(bSerializeDependencies ? NumName : 0)
1225 Вызывает ManageDependencies.Empty(bSerializeDependencies ? NumSoftManage + NumHardManage : 0)
1226 Вызывает Referencers.Empty(NumReferencers)
1228 Объявляет — auto SerializeNodeArray = [&Ar, PreallocatedDependsNodeDataBuffer, NumDependsNodes](int32 Num, TArray<FDependsNode*>& OutNodes, TBitArray<>* OutFlagBits, uint32 FlagSetWidth, uint32 FlagSetBits, bool bShouldOverwriteFlag, bool bAllowWrite) { for (int32 DependencyIndex = 0; DependencyIndex < Num; ++DependencyIndex) { int32 Index = 0; Ar << Index; if (Index < 0 || Index >= NumDependsNodes) { Ar.SetError(); return; } if (bAllowWrite) { FDependsNode* DependsNode = &PreallocatedDependsNodeDataBuffer[Index]; int32 OutNodeIndex = Algo::LowerBound(OutNodes, DependsNode); if (OutNodes.Num() <= OutNodeIndex || OutNodes[OutNodeIndex] != DependsNode) { OutNodes.Insert(DependsNode, OutNodeIndex); if (OutFlagBits) { OutFlagBits->InsertRange(&FlagSetBits, OutNodeIndex * FlagSetWidth, FlagSetWidth); } } else if (bShouldOverwriteFlag) { if (OutFlagBits) { OutFlagBits->SetRangeFromRange(OutNodeIndex * FlagSetWidth, FlagSetWidth, &FlagSetBits); } } } } };
1269 Если (NumHard > 0)
1272   Объявляет — uint32 HardBits = 0;
1273   Объявляет — FDependsNode::FPackageFlagSet FlagSet;
1274   Вызывает FlagSet.Add(PackagePropertiesToByte( UE::AssetRegistry::EDependencyProperty::Hard | UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build))
1277   Вызывает FlagSet.Save(&HardBits)
1278   Вызывает SerializeNodeArray(NumHard, PackageDependencies, &PackageFlags, PackageFlagSetWidth, HardBits, true, true)
1280 Если (NumSoft > 0)
1283   Объявляет — uint32 SoftBits = 0;
1284   Объявляет — FDependsNode::FPackageFlagSet FlagSet;
1285   Вызывает FlagSet.Add(PackagePropertiesToByte( UE::AssetRegistry::EDependencyProperty::Game | UE::AssetRegistry::EDependencyProperty::Build))
1287   Вызывает FlagSet.Save(&SoftBits)
1288   Вызывает SerializeNodeArray(NumSoft, PackageDependencies, &PackageFlags, PackageFlagSetWidth, SoftBits, false, true)
1290 Если (NumName > 0)
1292   Вызывает SerializeNodeArray(NumName, NameDependencies, nullptr, 0, 0, true, bSerializeDependencies)
1294 Если (NumSoftManage > 0)
1297   Объявляет — uint32 SoftManageBits = 0;
1298   Объявляет — FDependsNode::FManageFlagSet FlagSet;
1299   Вызывает FlagSet.Add(ManagePropertiesToByte( UE::AssetRegistry::EDependencyProperty::CookRule))
1301   Вызывает FlagSet.Save(&SoftManageBits)
1302   Вызывает SerializeNodeArray(NumSoftManage, ManageDependencies, &ManageFlags, ManageFlagSetWidth, SoftManageBits, true, bSerializeDependencies)
1305 Если (NumHardManage > 0)
1308   Объявляет — uint32 HardManageBits = 0;
1309   Объявляет — FDependsNode::FManageFlagSet FlagSet;
1310   Вызывает FlagSet.Add(ManagePropertiesToByte( UE::AssetRegistry::EDependencyProperty::Direct | UE::AssetRegistry::EDependencyProperty::CookRule))
1313   Вызывает FlagSet.Save(&HardManageBits)
1314   Вызывает SerializeNodeArray(NumHardManage, ManageDependencies, &ManageFlags, ManageFlagSetWidth, HardManageBits, true, bSerializeDependencies)
1317 Если (NumReferencers > 0)
1319   Вызывает SerializeNodeArray(NumReferencers, Referencers, nullptr, 0, 0, true, true)
1322 Вызывает SetIsScriptDependenciesInitialized(IsScriptPath())
```

<a id="sym-1176400"></a>

## FDependsNode::LegacySerializeLoad_BeforeFlags::__anon1ef1bf641602

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1235 · function

```
FDependsNode::LegacySerializeLoad_BeforeFlags::__anon1ef1bf641602(int32 Num, TArray<FDependsNode*>& OutNodes, TBitArray<>* OutFlagBits, uint32 FlagSetWidth, uint32 FlagSetBits, bool bShouldOverwriteFlag, bool bAllowWrite)
```

Лямбда AST · строки 1235–1266

```
1228 Захват лямбды — [&Ar, PreallocatedDependsNodeDataBuffer, NumDependsNodes]
1236 Цикл — for (int32 DependencyIndex = 0; DependencyIndex < Num; ++DependencyIndex)
1238   Объявляет — int32 Index = 0;
1239   Операция — Ar << Index
1240   Если (Index < 0 || Index >= NumDependsNodes)
1242     Вызывает Ar.SetError()
1243     Завершает вызов без значения
1245   Если (bAllowWrite)
1247     Объявляет — FDependsNode* DependsNode = &PreallocatedDependsNodeDataBuffer[Index];
1248     Объявляет — int32 OutNodeIndex = Algo::LowerBound(OutNodes, DependsNode);
1249     Если (OutNodes.Num() <= OutNodeIndex || OutNodes[OutNodeIndex] != DependsNode)
1251       Вызывает OutNodes.Insert(DependsNode, OutNodeIndex)
1252       Если (OutFlagBits)
1254         Вызывает OutFlagBits->InsertRange(&FlagSetBits, OutNodeIndex * FlagSetWidth, FlagSetWidth)
1257     Иначе
1257       Если (bShouldOverwriteFlag)
1259         Если (OutFlagBits)
1261           Вызывает OutFlagBits->SetRangeFromRange(OutNodeIndex * FlagSetWidth, FlagSetWidth, &FlagSetBits)
```

<a id="sym-1176401"></a>

## SortDependencyList

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1326 · function

```
void SortDependencyList(TArray<FDependsNode * > & Dependencies,TBitArray<> * Flags,EAllowShrinking ShrinkPolicy)
```

AST · строки 1326–1415

```
1328 Объявляет — const int32 Num = Dependencies.Num();
1329 Если (Num == 0)
1331   Завершает вызов без значения
1334 Объявляет — FDependsNode** const DependencyData = Dependencies.GetData();
1336 Если (FlagWidth == 0)
1339   Вызывает Algo::Sort(TArrayView<FDependsNode*>(DependencyData, Num))
1342   Объявляет — int32 WriteIndex;
1343   Цикл — for (WriteIndex = 0; WriteIndex < Num - 1; ++WriteIndex)
1345     Если (DependencyData[WriteIndex] == DependencyData[WriteIndex + 1])
1347       Выходит из ближайшего цикла или switch — break;
1350   Если (WriteIndex < Num - 1)
1352     Операция — ++WriteIndex
1353     Цикл — for (int32 ReadIndex = WriteIndex + 1; ReadIndex < Num; ++ReadIndex)
1355       Если (DependencyData[ReadIndex] != DependencyData[WriteIndex-1])
1357         Записывает в DependencyData[WriteIndex++] значение DependencyData[ReadIndex]
1360     Вызывает Dependencies.SetNum(WriteIndex, ShrinkPolicy)
1363 Иначе
1365   Вызывает check(Flags)
1367   Объявляет — TArray<int32> Order;
1368   Вызывает Order.SetNum(Num)
1369   Цикл — for (int n = 0; n < Num; ++n)
1371     Записывает в Order[n] значение n
1375   Вызывает Algo::Sort(Order, [&DependencyData](int32 A, int32 B) { return DependencyData[A] < DependencyData[B]; })
1381   Операция — typedef TPropertyCombinationSet<FlagWidth> FCombinationSet;
1382   Объявляет — constexpr uint32 FlagSetWidth = FCombinationSet::StorageBitCount;
1383   Объявляет — TArray<FDependsNode*> NewDependencies;
1384   Объявляет — TBitArray<> NewFlags;
1385   Вызывает NewDependencies.Reserve(Num)
1386   Вызывает NewFlags.Reserve(Num*FlagSetWidth)
1388   Объявляет — int ReadIndex = Order[0];
1389   Вызывает NewDependencies.Add(DependencyData[ReadIndex])
1390   Вызывает NewFlags.AddRange(*Flags, FlagSetWidth, ReadIndex * FlagSetWidth)
1392   Цикл — for (int OrderIndex = 1; OrderIndex < Num; ++OrderIndex)
1394     Записывает в ReadIndex значение Order[OrderIndex]
1395     Объявляет — FDependsNode* DependencyToAdd = DependencyData[ReadIndex];
1396     Если (DependencyToAdd != NewDependencies.Last())
1398       Вызывает NewDependencies.Add(DependencyToAdd)
1399       Вызывает NewFlags.AddRange(*Flags, FlagSetWidth, ReadIndex * FlagSetWidth)
1401     Иначе
1403       Объявляет — const int ExistingBitIndex = (NewDependencies.Num() - 1) * FlagSetWidth;
1404       Объявляет — FCombinationSet ExistingSet;
1405       Вызывает ExistingSet.Load(NewFlags, ExistingBitIndex)
1406       Объявляет — FCombinationSet NewSet;
1407       Вызывает NewSet.Load(*Flags, ReadIndex * FlagSetWidth)
1408       Вызывает ExistingSet.AddRange(NewSet)
1409       Вызывает ExistingSet.Save(NewFlags, ExistingBitIndex)
1412   Вызывает Swap(Dependencies, NewDependencies)
1413   Вызывает Swap(*Flags, NewFlags)
```

<a id="sym-1176402"></a>

## SortDependencyList::__anon1ef1bf641702

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1376 · function

```
SortDependencyList::__anon1ef1bf641702(int32 A, int32 B)
```

Лямбда AST · строки 1376–1378

```
1375 Захват лямбды — [&DependencyData]
1377 Возвращает DependencyData[A] < DependencyData[B]
```

<a id="sym-1176403"></a>

## FDependsNode::IsDependencyListSorted

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1417 · function

```
bool FDependsNode::IsDependencyListSorted(UE::AssetRegistry::EDependencyCategory Category) const
```

AST · строки 1417–1437

```
1419 Объявляет — using namespace UE::AssetRegistry;
1420 Если (Category == EDependencyCategory::Package)
1422   Возвращает PackageIsSorted
1424 Иначе
1424   Если (Category == EDependencyCategory::SearchableName)
1426     Возвращает SearchableNameIsSorted
1428   Иначе
1428     Если (Category == EDependencyCategory::Manage)
1430       Возвращает ManageIsSorted
1432     Иначе
1434       Вызывает check(false)
1435       Возвращает true
```

<a id="sym-1176404"></a>

## FDependsNode::SetIsDependencyListSorted

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1439 · function

```
void FDependsNode::SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory Category,bool bValue)
```

AST · строки 1439–1467

```
1441 Объявляет — using namespace UE::AssetRegistry;
1442 Объявляет — const EAllowShrinking ShrinkPolicy = bAllowShrinking ? EAllowShrinking::Yes : EAllowShrinking::No;
1443 Если (!!(Category & EDependencyCategory::Package))
1445   Если (bValue && PackageIsSorted == 0)
1447     Вызывает SortDependencyList<PackageFlagWidth>(PackageDependencies, &PackageFlags, ShrinkPolicy)
1449   Записывает в PackageIsSorted значение bValue ? 1 : 0
1451 Если (!!(Category & EDependencyCategory::SearchableName))
1453   Если (bValue && SearchableNameIsSorted == 0)
1455     Вызывает SortDependencyList<SearchableNameFlagWidth>(NameDependencies, nullptr, ShrinkPolicy)
1457   Записывает в SearchableNameIsSorted значение bValue ? 1 : 0
1459 Если (!!(Category & EDependencyCategory::Manage))
1461   Если (bValue && ManageIsSorted == 0)
1463     Вызывает SortDependencyList<ManageFlagWidth>(ManageDependencies, &ManageFlags, ShrinkPolicy)
1465   Записывает в ManageIsSorted значение bValue ? 1 : 0
```

<a id="sym-1176405"></a>

## FDependsNode::IsReferencersSorted

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1469 · function

```
bool FDependsNode::IsReferencersSorted() const
```

AST · строки 1469–1472

```
1471 Возвращает ReferencersIsSorted
```

<a id="sym-1176406"></a>

## FDependsNode::SetIsReferencersSorted

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1474 · function

```
void FDependsNode::SetIsReferencersSorted(bool bValue)
```

AST · строки 1474–1482

```
1476 Если (bValue && ReferencersIsSorted == 0)
1478   Объявляет — const EAllowShrinking ShrinkPolicy = bAllowShrinking ? EAllowShrinking::Yes : EAllowShrinking::No;
1479   Вызывает SortDependencyList<0>(Referencers, nullptr, ShrinkPolicy)
1481 Записывает в ReferencersIsSorted значение bValue ? 1 : 0
```

<a id="sym-1176407"></a>

## FDependsNode::IsScriptDependenciesInitialized

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1484 · function

```
bool FDependsNode::IsScriptDependenciesInitialized() const
```

AST · строки 1484–1487

```
1486 Возвращает DependenciesInitialized
```

<a id="sym-1176408"></a>

## FDependsNode::SetIsScriptDependenciesInitialized

Source/Runtime/AssetRegistry/Private/DependsNode.cpp, строка 1489 · function

```
void FDependsNode::SetIsScriptDependenciesInitialized(bool bValue)
```

AST · строки 1489–1492

```
1491 Записывает в DependenciesInitialized значение bValue ? 1 : 0
```

<a id="sym-1176409"></a>

## FDependsNode::FDependsNode

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 30 · prototype

```
FDependsNode::FDependsNode()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176474)

<a id="sym-1176410"></a>

## FDependsNode::FDependsNode

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 31 · prototype

```
FDependsNode::FDependsNode(const FAssetIdentifier & InIdentifier)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176475)

<a id="sym-1176411"></a>

## FDependsNode::Empty

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 32 · prototype

```
void FDependsNode::Empty()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176476)

<a id="sym-1176412"></a>

## FDependsNode::PrintNode

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 35 · prototype

```
void FDependsNode::PrintNode() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176333)

Комментарий исходника

```
Prints the dependencies and referencers for this node to the log
```

<a id="sym-1176413"></a>

## FDependsNode::PrintDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 37 · prototype

```
void FDependsNode::PrintDependencies() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176334)

Комментарий исходника

```
Prints the dependencies for this node to the log
```

<a id="sym-1176414"></a>

## FDependsNode::PrintReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 39 · prototype

```
void FDependsNode::PrintReferencers() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176335)

Комментарий исходника

```
Prints the referencers to this node to the log
```

<a id="sym-1176415"></a>

## FDependsNode::GetDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 41 · prototype

```
void FDependsNode::GetDependencies(TArray<FDependsNode * > & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176345)

Комментарий исходника

```
Gets the list of dependencies for this node
```

<a id="sym-1176416"></a>

## FDependsNode::GetDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 45 · prototype

```
void FDependsNode::GetDependencies(TArray<FAssetIdentifier> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176347)

Комментарий исходника

```
Gets the list of dependency names for this node
```

<a id="sym-1176417"></a>

## FDependsNode::GetDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 48 · prototype

```
void FDependsNode::GetDependencies(TArray<FAssetDependency> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176349)

<a id="sym-1176418"></a>

## FDependsNode::GetReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 52 · prototype

```
void FDependsNode::GetReferencers(TArray<FDependsNode * > & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176351)

Комментарий исходника

```
Gets the list of referencers to this node
```

<a id="sym-1176419"></a>

## FDependsNode::GetReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 55 · prototype

```
void FDependsNode::GetReferencers(TArray<FAssetDependency> & OutReferencers,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176353)

<a id="sym-1176420"></a>

## FDependsNode::GetPackageName

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 59 · prototype

```
FName FDependsNode::GetPackageName() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176477)

Комментарий исходника

```
Helper function to return GetIdentifier.PackageName.
```

<a id="sym-1176421"></a>

## FDependsNode::GetIdentifier

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 61 · prototype

```
const FAssetIdentifier & FDependsNode::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176478)

Комментарий исходника

```
Returns the entire identifier
```

<a id="sym-1176422"></a>

## FDependsNode::IsScriptPath

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 62 · prototype

```
bool FDependsNode::IsScriptPath() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176479)

<a id="sym-1176423"></a>

## FDependsNode::SetIdentifier

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 64 · prototype

```
void FDependsNode::SetIdentifier(const FAssetIdentifier & InIdentifier)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176336)

Комментарий исходника

```
Sets the entire identifier
```

<a id="sym-1176424"></a>

## FDependsNode::AddDependency

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 66 · prototype

```
void FDependsNode::AddDependency(FDependsNode * InDependency,UE::AssetRegistry::EDependencyCategory InDependencyType,UE::AssetRegistry::EDependencyProperty InProperties)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176357)

Комментарий исходника

```
Add a dependency to this node
```

<a id="sym-1176425"></a>

## FDependsNode::GetPackageReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 68 · prototype

```
void FDependsNode::GetPackageReferencers(TArray<TPair<FAssetIdentifier,FPackageFlagSet>> & OutReferencers)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176355)

<a id="sym-1176426"></a>

## FDependsNode::AddPackageDependencySet

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 69 · prototype

```
void FDependsNode::AddPackageDependencySet(FDependsNode * InDependency,const FPackageFlagSet & PropertyCombinationSet)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176358)

<a id="sym-1176427"></a>

## FDependsNode::AddReferencer

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 71 · prototype

```
void FDependsNode::AddReferencer(FDependsNode * InReferencer)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176359)

Комментарий исходника

```
Add a referencer to this node
```

<a id="sym-1176428"></a>

## FDependsNode::RemoveDependency

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 73 · prototype

```
void FDependsNode::RemoveDependency(FDependsNode * InDependency,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176361)

Комментарий исходника

```
Remove a dependency from this node
```

<a id="sym-1176429"></a>

## FDependsNode::RemoveReferencer

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 76 · prototype

```
void FDependsNode::RemoveReferencer(FDependsNode * InReferencer)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176362)

Комментарий исходника

```
Remove a referencer from this node
```

<a id="sym-1176430"></a>

## FDependsNode::RemoveReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 78 · prototype

```
void FDependsNode::RemoveReferencers(const TSet<FDependsNode * > & InReferencers)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176363)

Комментарий исходника

```
Remove a set of referencers from this node
```

<a id="sym-1176431"></a>

## FDependsNode::RefreshReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 80 · prototype

```
void FDependsNode::RefreshReferencers()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176364)

Комментарий исходника

```
Removes any referencers that no longer have this node as a dependency
```

<a id="sym-1176432"></a>

## FDependsNode::ContainsDependency

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 81 · prototype

```
bool FDependsNode::ContainsDependency(const FDependsNode * InDependency,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176377)

<a id="sym-1176433"></a>

## FDependsNode::ClearDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 85 · prototype

```
void FDependsNode::ClearDependencies(UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176367)

Комментарий исходника

```
Clear all dependency records from this node
```

<a id="sym-1176434"></a>

## FDependsNode::ClearReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 86 · prototype

```
void FDependsNode::ClearReferencers()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176368)

<a id="sym-1176435"></a>

## FDependsNode::RemoveManageReferencesToNode

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 91 · prototype

```
void FDependsNode::RemoveManageReferencesToNode()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176369)

Комментарий исходника

```
Removes Manage dependencies on this node and clean up referencers array.
Manage references are the only ones safe to remove at runtime.
```

<a id="sym-1176436"></a>

## FDependsNode::RemoveLinks

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 93 · prototype

```
void FDependsNode::RemoveLinks(const TUniqueFunction<bool (const FDependsNode *)> & ShouldRemove)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176371)

Комментарий исходника

```
Remove all nodes from referencers and dependencies for which ShouldRemove returns true
```

<a id="sym-1176437"></a>

## FDependsNode::RemapLinks

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 95 · function

```
void FDependsNode::RemapLinks(const TMap<FDependsNode *,FDependsNode * > & OldNodeToNewNode)
```

AST · строки 95–102

```
97 Вызывает RemapLinks([&OldNodeToNewNode](FDependsNode* Target) { FDependsNode*const* NewNodePtr = OldNodeToNewNode.Find(Target); return NewNodePtr ? *NewNodePtr : nullptr; })
```

<a id="sym-1176438"></a>

## FDependsNode::RemapLinks::__anon4f03bf890102

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 98 · function

```
FDependsNode::RemapLinks::__anon4f03bf890102(FDependsNode* Target)
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [&OldNodeToNewNode]
99 Объявляет — FDependsNode*const* NewNodePtr = OldNodeToNewNode.Find(Target);
100 Возвращает NewNodePtr ? *NewNodePtr : nullptr
```

<a id="sym-1176439"></a>

## FDependsNode::RemapLinks

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 104 · prototype

```
void FDependsNode::RemapLinks(const TUniqueFunction<FDependsNode * (FDependsNode *)> & Remapper)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176374)

Комментарий исходника

```
Replace nodes in referencers and dependencies with the Remapper[Target]; remove any that Remap to null.
```

<a id="sym-1176440"></a>

## FDependsNode::RemapDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 106 · prototype

```
void FDependsNode::RemapDependencies(const TUniqueFunction<FDependsNode * (FDependsNode *)> & Remapper)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176375)

Комментарий исходника

```
Replace nodes in dependencies with the Remapper[Target]; remove any that Remap to null.
```

<a id="sym-1176441"></a>

## FDependsNode::RemapReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 108 · prototype

```
void FDependsNode::RemapReferencers(const TUniqueFunction<FDependsNode * (FDependsNode *)> & Remapper)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176376)

Комментарий исходника

```
Replace nodes in referencers with the Remapper[Target]; remove any that Remap to null.
```

<a id="sym-1176442"></a>

## FDependsNode::GetConnectionCount

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 111 · prototype

```
int32 FDependsNode::GetConnectionCount() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176384)

Комментарий исходника

```
Returns number of connections this node has, both references and dependencies
```

<a id="sym-1176443"></a>

## FDependsNode::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 113 · prototype

```
SIZE_T FDependsNode::GetAllocatedSize(void) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176480)

Комментарий исходника

```
Returns amount of memory used by the arrays
```

<a id="sym-1176444"></a>

## FDependsNode::IterateOverDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 142 · prototype

```
void FDependsNode::IterateOverDependencies(const FIterateDependenciesCallback & InCallback,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176343)

Комментарий исходника

```
Iterate over all the dependencies of this node, optionally filtered by the target node, category and query,
and call the supplied lambda parameter on the record.
```

<a id="sym-1176445"></a>

## FDependsNode::IterateOverDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 145 · prototype

```
void FDependsNode::IterateOverDependencies(const FIterateDependenciesCallback & InCallback,const FDependsNode * DependsNode,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::All,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ()) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176344)

<a id="sym-1176446"></a>

## FDependsNode::IterateOverReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 152 · prototype

```
void FDependsNode::IterateOverReferencers(const T & InCallback) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176481)

Комментарий исходника

```
Iterate over all the referencers of this node and call the supplied lambda parameter on the referencer
```

<a id="sym-1176447"></a>

## FDependsNode::Reserve

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 154 · prototype

```
void FDependsNode::Reserve(int32 InNumPackageDependencies,int32 InNumNameDependencies,int32 InNumManageDependencies,int32 InNumReferencers)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176482)

<a id="sym-1176448"></a>

## FDependsNode::Reserve

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 156 · prototype

```
void FDependsNode::Reserve(const FDependsNodeReservations & InReservations)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176483)

<a id="sym-1176449"></a>

## FDependsNode::Reserve

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 157 · prototype

```
void FDependsNode::Reserve(const FDependsNode * Other)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176484)

<a id="sym-1176450"></a>

## FDependsNode::GetAllowShrinking

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 159 · prototype

```
bool FDependsNode::GetAllowShrinking() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176485)

<a id="sym-1176451"></a>

## FDependsNode::SetAllowShrinking

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 160 · prototype

```
void FDependsNode::SetAllowShrinking(bool bAllowShrinking)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176486)

<a id="sym-1176452"></a>

## FDependsNode::PackagePropertiesToByte

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 162 · prototype

```
uint8 FDependsNode::PackagePropertiesToByte(UE::AssetRegistry::EDependencyProperty Properties)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176487)

<a id="sym-1176453"></a>

## FDependsNode::ByteToPackageProperties

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 163 · prototype

```
UE::AssetRegistry::EDependencyProperty FDependsNode::ByteToPackageProperties(uint8 Bits)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176488)

<a id="sym-1176454"></a>

## FDependsNode::ManagePropertiesToByte

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 164 · prototype

```
uint8 FDependsNode::ManagePropertiesToByte(UE::AssetRegistry::EDependencyProperty Properties)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176489)

<a id="sym-1176455"></a>

## FDependsNode::ByteToManageProperties

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 165 · prototype

```
UE::AssetRegistry::EDependencyProperty FDependsNode::ByteToManageProperties(uint8 Bits)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176490)

<a id="sym-1176456"></a>

## FDependsNode::SerializeSave

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 178 · prototype

```
void FDependsNode::SerializeSave(FArchive & Ar,const TUniqueFunction<int32 (FDependsNode *,bool)> & GetSerializeIndexFromNode,FSaveScratch & Scratch,const FAssetRegistrySerializationOptions & Options) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176385)

<a id="sym-1176457"></a>

## FDependsNode::SerializeLoad

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 188 · prototype

```
void FDependsNode::SerializeLoad(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176396)

<a id="sym-1176458"></a>

## FDependsNode::LegacySerializeLoad_BeforeFlags

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 192 · prototype

```
void FDependsNode::LegacySerializeLoad_BeforeFlags(FArchive & Ar,FAssetRegistryVersion::Type Version,FDependsNode * PreallocatedDependsNodeDataBuffer,int32 NumDependsNodes,bool bSerializeDependencies)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176399)

<a id="sym-1176459"></a>

## FDependsNode::IsDependencyListSorted

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 195 · prototype

```
bool FDependsNode::IsDependencyListSorted(UE::AssetRegistry::EDependencyCategory Category) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176403)

<a id="sym-1176460"></a>

## FDependsNode::SetIsDependencyListSorted

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 196 · prototype

```
void FDependsNode::SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory Category,bool bValue)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176404)

<a id="sym-1176461"></a>

## FDependsNode::IsReferencersSorted

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 197 · prototype

```
bool FDependsNode::IsReferencersSorted() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176405)

<a id="sym-1176462"></a>

## FDependsNode::SetIsReferencersSorted

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 198 · prototype

```
void FDependsNode::SetIsReferencersSorted(bool bValue)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176406)

<a id="sym-1176463"></a>

## FDependsNode::IsScriptDependenciesInitialized

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 203 · prototype

```
bool FDependsNode::IsScriptDependenciesInitialized() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176407)

Комментарий исходника

```
Returns true if an IsScriptPath() FDependsNode has been initialized. FDependsNodes 
that are not IsScriptPath() will always return false.
```

<a id="sym-1176464"></a>

## FDependsNode::SetIsScriptDependenciesInitialized

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 204 · prototype

```
void FDependsNode::SetIsScriptDependenciesInitialized(bool bValue)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176408)

<a id="sym-1176465"></a>

## FDependsNode::PrintDependenciesRecursive

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 212 · prototype

```
void FDependsNode::PrintDependenciesRecursive(const FString & Indent,TSet<const FDependsNode * > & VisitedNodes) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176381)

Комментарий исходника

```
Recursively prints dependencies of the node starting with the specified indent.
VisitedNodes should be an empty set at first which is populated recursively.
```

<a id="sym-1176466"></a>

## FDependsNode::PrintReferencersRecursive

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 217 · prototype

```
void FDependsNode::PrintReferencersRecursive(const FString & Indent,TSet<const FDependsNode * > & VisitedNodes) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176383)

Комментарий исходника

```
Recursively prints referencers to the node starting with the specified indent.
VisitedNodes should be an empty set at first which is populated recursively.
```

<a id="sym-1176467"></a>

## FDependsNode::SerializeLoad_PackageDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 220 · prototype

```
void FDependsNode::SerializeLoad_PackageDependencies(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176388)

<a id="sym-1176468"></a>

## FDependsNode::SerializeLoad_NameDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 224 · prototype

```
void FDependsNode::SerializeLoad_NameDependencies(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176390)

<a id="sym-1176469"></a>

## FDependsNode::SerializeLoad_ManageDependencies

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 228 · prototype

```
void FDependsNode::SerializeLoad_ManageDependencies(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176392)

<a id="sym-1176470"></a>

## FDependsNode::SerializeLoad_Referencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 232 · prototype

```
void FDependsNode::SerializeLoad_Referencers(FArchive & Ar,const TUniqueFunction<FDependsNode * (int32)> & GetNodeFromSerializeIndex,FLoadScratch & Scratch,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176394)

<a id="sym-1176471"></a>

## FDependsNodeReservations::FDependsNodeReservations

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 265 · prototype

```
FDependsNodeReservations::FDependsNodeReservations()
```

Явное объявление · строки 265–265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1176472"></a>

## FDependsNodeReservations::FDependsNodeReservations

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 266 · function

```
FDependsNodeReservations::FDependsNodeReservations(const FDependsNode & Node)
```

AST · строки 266–272

```
268 Записывает в PackageDependenciesSize значение Node.PackageDependencies.Num()
269 Записывает в NameDependenciesSize значение Node.NameDependencies.Num()
270 Записывает в ManageDependenciesSize значение Node.ManageDependencies.Num()
271 Записывает в ReferencersSize значение Node.Referencers.Num()
```

<a id="sym-1176473"></a>

## operator <<

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 274 · function

```
FArchive & operator <<(FArchive & Ar,FDependsNodeReservations & Reservations)
```

Границы Ctags · строки 274–278

```
276 Операция — Ar << Reservations.PackageDependenciesSize << Reservations.NameDependenciesSize << Reservations.ManageDependenciesSize << Reservations.ReferencersSize
277 Возвращает Ar
```

<a id="sym-1176474"></a>

## FDependsNode::FDependsNode

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 285 · function

```
FDependsNode::FDependsNode()
```

AST · строки 285–287

```
286 Пустое тело функции.
```

<a id="sym-1176475"></a>

## FDependsNode::FDependsNode

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 289 · function

```
FDependsNode::FDependsNode(const FAssetIdentifier & InIdentifier)
```

Передаёт управление SetIdentifier с аргументами InIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает SetIdentifier(InIdentifier)
```

<a id="sym-1176476"></a>

## FDependsNode::Empty

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 294 · function

```
void FDependsNode::Empty()
```

AST · строки 294–299

```
296 Вызывает SetAllowShrinking(true)
297 Вызывает ClearDependencies()
298 Вызывает ClearReferencers()
```

<a id="sym-1176477"></a>

## FDependsNode::GetPackageName

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 301 · function

```
FName FDependsNode::GetPackageName() const
```

AST · строки 301–304

```
303 Возвращает Identifier.PackageName
```

<a id="sym-1176478"></a>

## FDependsNode::GetIdentifier

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 306 · function

```
const FAssetIdentifier & FDependsNode::GetIdentifier() const
```

Границы Ctags · строки 306–309

```
308 Возвращает Identifier
```

<a id="sym-1176479"></a>

## FDependsNode::IsScriptPath

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 311 · function

```
bool FDependsNode::IsScriptPath() const
```

Результат определяет оператор != для левого операнда bScriptPath и правого операнда 0.

AST · строки 311–314

```
313 Возвращает bScriptPath != 0
```

<a id="sym-1176480"></a>

## FDependsNode::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 316 · function

```
SIZE_T FDependsNode::GetAllocatedSize(void) const
```

AST · строки 316–321

```
318 Возвращает PackageDependencies.GetAllocatedSize() + PackageFlags.GetAllocatedSize() + NameDependencies.GetAllocatedSize() + ManageDependencies.GetAllocatedSize() + ManageFlags.GetAllocatedSize() + Referencers.GetAllocatedSize()
```

<a id="sym-1176481"></a>

## FDependsNode::IterateOverReferencers

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 324 · function

```
void FDependsNode::IterateOverReferencers(const T & InCallback) const
```

AST · строки 324–330

```
326 Перебор — for (FDependsNode* Referencer : Referencers)
328   Вызывает InCallback(Referencer)
```

<a id="sym-1176482"></a>

## FDependsNode::Reserve

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 332 · function

```
void FDependsNode::Reserve(int32 InNumPackageDependencies,int32 InNumNameDependencies,int32 InNumManageDependencies,int32 InNumReferencers)
```

AST · строки 332–341

```
335 Вызывает PackageDependencies.Reserve(InNumPackageDependencies)
336 Вызывает PackageFlags.Reserve(InNumPackageDependencies * PackageFlagSetWidth)
337 Вызывает NameDependencies.Reserve(InNumNameDependencies)
338 Вызывает ManageDependencies.Reserve(InNumManageDependencies)
339 Вызывает ManageFlags.Reserve(InNumManageDependencies * ManageFlagSetWidth)
340 Вызывает Referencers.Reserve(InNumReferencers)
```

<a id="sym-1176483"></a>

## FDependsNode::Reserve

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 343 · function

```
void FDependsNode::Reserve(const FDependsNodeReservations & InReservations)
```

Передаёт управление Reserve с аргументами InReservations.PackageDependenciesSize, InReservations.NameDependenciesSize, InReservations.ManageDependenciesSize, InReservations.ReferencersSize. Сам вызов записан как отдельная инструкция.

AST · строки 343–347

```
345 Вызывает Reserve(InReservations.PackageDependenciesSize, InReservations.NameDependenciesSize, InReservations.ManageDependenciesSize, InReservations.ReferencersSize)
```

<a id="sym-1176484"></a>

## FDependsNode::Reserve

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 349 · function

```
void FDependsNode::Reserve(const FDependsNode * Other)
```

AST · строки 349–353

```
351 Вызывает Reserve(Other->PackageDependencies.Num(), Other->NameDependencies.Num(), Other->ManageDependencies.Num(), Other->Referencers.Num())
```

<a id="sym-1176485"></a>

## FDependsNode::GetAllowShrinking

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 355 · function

```
bool FDependsNode::GetAllowShrinking() const
```

AST · строки 355–358

```
357 Возвращает bAllowShrinking
```

<a id="sym-1176486"></a>

## FDependsNode::SetAllowShrinking

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 360 · function

```
void FDependsNode::SetAllowShrinking(bool InAllowShrinking)
```

Выполняет присваивание bAllowShrinking из InAllowShrinking. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–363

```
362 Записывает в bAllowShrinking значение InAllowShrinking
```

<a id="sym-1176487"></a>

## FDependsNode::PackagePropertiesToByte

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 365 · function

```
uint8 FDependsNode::PackagePropertiesToByte(UE::AssetRegistry::EDependencyProperty Properties)
```

AST · строки 365–370

```
367 Возвращает (0x01 * (static_cast<uint8>(Properties & UE::AssetRegistry::EDependencyProperty::Hard) != 0)) | (0x02 * (static_cast<uint8>(Properties & UE::AssetRegistry::EDependencyProperty::Game) != 0)) | (0x04 * (static_cast<uint8>(Properties & UE::AssetRegistry::EDependencyProperty::Build) != 0))
```

<a id="sym-1176488"></a>

## FDependsNode::ByteToPackageProperties

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 372 · function

```
UE::AssetRegistry::EDependencyProperty FDependsNode::ByteToPackageProperties(uint8 Bits)
```

AST · строки 372–379

```
374 Возвращает static_cast<UE::AssetRegistry::EDependencyProperty>( (static_cast<uint32>(UE::AssetRegistry::EDependencyProperty::Hard) * ((Bits & 0x01) != 0)) | (static_cast<uint32>(UE::AssetRegistry::EDependencyProperty::Game) * ((Bits & 0x02) != 0)) | (static_cast<uint32>(UE::AssetRegistry::EDependencyProperty::Build) * ((Bits & 0x04) != 0)) )
```

<a id="sym-1176489"></a>

## FDependsNode::ManagePropertiesToByte

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 380 · function

```
uint8 FDependsNode::ManagePropertiesToByte(UE::AssetRegistry::EDependencyProperty Properties)
```

AST · строки 380–384

```
382 Возвращает (0x01 * (static_cast<uint8>(Properties & UE::AssetRegistry::EDependencyProperty::Direct) != 0)) | (0x02 * (static_cast<uint8>(Properties & UE::AssetRegistry::EDependencyProperty::CookRule) != 0))
```

<a id="sym-1176490"></a>

## FDependsNode::ByteToManageProperties

Source/Runtime/AssetRegistry/Private/DependsNode.h, строка 386 · function

```
UE::AssetRegistry::EDependencyProperty FDependsNode::ByteToManageProperties(uint8 Bits)
```

AST · строки 386–392

```
388 Возвращает static_cast<UE::AssetRegistry::EDependencyProperty>( (static_cast<uint32>(UE::AssetRegistry::EDependencyProperty::Direct) * ((Bits & 0x01) != 0)) | (static_cast<uint32>(UE::AssetRegistry::EDependencyProperty::CookRule) * ((Bits & 0x02) != 0)) )
```

<a id="sym-1176491"></a>

## __anon69e7ada40111::CombinationEquals

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 17 · function

```
bool __anon69e7ada40111::CombinationEquals(TArrayView<const ElementType> A,TArrayView<const ElementType> B)
```

AST · строки 17–48

```
19 Если (A.Num() != B.Num())
21   Возвращает false
24 Перебор — for (const ElementType& AObj : A)
26   Объявляет — int ACount = 0;
27   Перебор — for (const ElementType& AObj2 : A)
29     Если (AObj2 == AObj)
31       Операция — ++ACount
34   Объявляет — int BCount = 0;
35   Перебор — for (const ElementType& BObj : B)
37     Если (BObj == AObj)
39       Операция — ++BCount
42   Если (ACount != BCount)
44     Возвращает false
47 Возвращает true
```

<a id="sym-1176492"></a>

## __anon69e7ada40111::CombinationEquals

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 50 · function

```
bool __anon69e7ada40111::CombinationEquals(TArrayView<const ElementType> A,const ElementType & B)
```

AST · строки 50–53

```
52 Возвращает CombinationEquals(A, TArrayView<const ElementType>(&B, 1))
```

<a id="sym-1176493"></a>

## FDependsNodeTest::RunTest

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 56 · function

```
bool FDependsNodeTest::RunTest(const FString & Parameters)
```

AST · строки 56–1305

```
58 Объявляет — using namespace UE::AssetRegistry;
60 Объявляет — TArray<FDependsNode*> Dependencies;
61 Объявляет — TArray<FDependsNode*> Referencers;
62 Объявляет — EDependencyCategory AllCategories[] = { EDependencyCategory::Package, EDependencyCategory::SearchableName, EDependencyCategory::Manage };
63 Объявляет — constexpr int CategoryNum = UE_ARRAY_COUNT(AllCategories);
64 Объявляет — FDependsNode ScratchNodes[10];
68 Перебор — for (EDependencyCategory Category : {EDependencyCategory::Package, EDependencyCategory::SearchableName, EDependencyCategory::Manage})
70   Объявляет — FDependsNode A;
71   Объявляет — FDependsNode* PointerA = &A;
72   Объявляет — FDependsNode* B = &ScratchNodes[0];
73   Вызывает A.AddDependency(B, Category, EDependencyProperty::None)
74   Вызывает B->AddReferencer(PointerA)
76   Вызывает Dependencies.Reset()
77   Вызывает A.GetDependencies(Dependencies)
78   Вызывает Referencers.Reset()
79   Вызывает B->GetReferencers(Referencers)
80   Вызывает TestTrue(TEXT("GetDependencies single"), CombinationEquals<FDependsNode*>(Dependencies, B))
81   Вызывает TestTrue(TEXT("ContainsDependency AllCategory single"), A.ContainsDependency(B, EDependencyCategory::All))
82   Вызывает TestTrue(TEXT("ContainsDependency SpecificCategory single"), A.ContainsDependency(B, Category))
83   Вызывает TestTrue(TEXT("GetReferencers single"), CombinationEquals<FDependsNode*>(Referencers, PointerA))
85   Вызывает A.RemoveDependency(B, Category)
86   Вызывает B->RemoveReferencer(PointerA)
87   Вызывает Dependencies.Reset()
88   Вызывает A.GetDependencies(Dependencies)
89   Вызывает Referencers.Reset()
90   Вызывает B->GetReferencers(Referencers)
91   Вызывает TestTrue(TEXT("RemoveDependency"), Dependencies.Num() == 0)
92   Вызывает TestTrue(TEXT("ContainsDependency AllCategory single"), Referencers.Num() == 0)
98 Объявляет — int NodeIndex = 0;
99 Объявляет — FDependsNode A;
100 Объявляет — FDependsNode* PointerA = &A;
101 Объявляет — TArray<FDependsNode*> Expected[CategoryNum];
102 Объявляет — int CategoryIndex = 0;
103 Перебор — for (EDependencyCategory Category : AllCategories)
105   Вызывает check(NodeIndex < UE_ARRAY_COUNT(ScratchNodes))
106   Вызывает Expected[CategoryIndex].Add(&ScratchNodes[NodeIndex++])
107   Вызывает Expected[CategoryIndex].Add(&ScratchNodes[NodeIndex++])
108   Вызывает A.AddDependency(Expected[CategoryIndex][0], Category, EDependencyProperty::None)
109   Вызывает A.AddDependency(Expected[CategoryIndex][1], Category, EDependencyProperty::None)
110   Вызывает Expected[CategoryIndex][0]->AddReferencer(&A)
111   Вызывает Expected[CategoryIndex][1]->AddReferencer(&A)
112   Операция — ++CategoryIndex
115 Записывает в CategoryIndex значение 0
116 Перебор — for (EDependencyCategory Category : AllCategories)
118   Вызывает Dependencies.Reset()
119   Вызывает A.GetDependencies(Dependencies, Category)
120   Вызывает TestTrue(TEXT("GetDependencies multiple"), CombinationEquals<FDependsNode*>(Dependencies, Expected[CategoryIndex]))
121   Перебор — for (FDependsNode* ExpectedNode : Expected[CategoryIndex])
123     Вызывает TestTrue(TEXT("ContainsDependency AllCategory multiple"), A.ContainsDependency(ExpectedNode, EDependencyCategory::All))
124     Вызывает TestTrue(TEXT("ContainsDependency SpecificCategory multiple"), A.ContainsDependency(ExpectedNode, Category))
125     Вызывает Referencers.Reset()
126     Вызывает ExpectedNode->GetReferencers(Referencers, Category)
127     Вызывает TestTrue(TEXT("GetReferencers multiple"), CombinationEquals<FDependsNode*>(Referencers, PointerA))
129   Операция — ++CategoryIndex
132 Записывает в CategoryIndex значение 0
133 Перебор — for (EDependencyCategory Category : AllCategories)
135   Вызывает Expected[CategoryIndex][0]->RemoveReferencer(&A)
136   Вызывает Expected[CategoryIndex][1]->RemoveReferencer(&A)
137   Операция — ++CategoryIndex
142 Операция — enum class ESortTestType { AlwaysSorted, AlwaysUnsorted, UnsortedThenSorted, }
148 Перебор — for (ESortTestType SortTestType : { ESortTestType::AlwaysSorted, ESortTestType::AlwaysUnsorted, ESortTestType::UnsortedThenSorted })
150   Объявляет — TArray<FAssetDependency> ReferencersStructs;
151   Объявляет — int NodeIndex = 0;
152   Объявляет — FDependsNode A;
153   Объявляет — FName IdentifierA("IdentifierA");
154   Вызывает A.SetIdentifier(IdentifierA)
155   Объявляет — FDependsNode* PointerA = &A;
157   Операция — struct FTestDependency { FDependsNode* Node; EDependencyCategory Category; EDependencyProperty Properties; FTestDependency(const FTestDependency& Other, FDependsNode* NewNode) :Node(NewNode), Category(Other.Category), Properties(Other.Properties) {} FTestDependency(FDependsNode* InNode, EDependencyCategory InCategory, EDependencyProperty InProperties) :Node(InNode), Category(InCategory), Properties(InProperties) {} bool operator==(const FTestDependency& Other) const { return Node == Other.Node && Category == Other.Category && Properties == Other.Properties; } FAssetDependency AsAssetDependency() const { return FAssetDependency{ Node->GetIdentifier(), Category, Properties }; } }
178   Объявляет — FTestDependency TestDependencies[] = { {&ScratchNodes[0], EDependencyCategory::Package, EDependencyProperty::Hard | EDependencyProperty::Game | EDependencyProperty::Build}, {&ScratchNodes[1], EDependencyCategory::Package, EDependencyProperty::Hard}, {&ScratchNodes[2], EDependencyCategory::Package, EDependencyProperty::None}, {&ScratchNodes[3], EDependencyCategory::SearchableName, EDependencyProperty::None}, {&ScratchNodes[4], EDependencyCategory::Manage, EDependencyProperty::Direct | EDependencyProperty::CookRule}, {&ScratchNodes[5], EDependencyCategory::Manage, EDependencyProperty::Direct}, {&ScratchNodes[6], EDependencyCategory::Manage, EDependencyProperty::None } };
188   Объявляет — constexpr int NumUsedScratchNodes = UE_ARRAY_COUNT(TestDependencies);
189   Операция — static_assert(NumUsedScratchNodes <= UE_ARRAY_COUNT(ScratchNodes));
190   Если (SortTestType == ESortTestType::AlwaysUnsorted || SortTestType == ESortTestType::UnsortedThenSorted)
192     Вызывает A.SetIsDependencyListSorted(EDependencyCategory::All, false)
193     Цикл — for (int n = 0; n < NumUsedScratchNodes; ++n)
195       Вызывает ScratchNodes[n].SetIsReferencersSorted(false)
198   Перебор — for (EDependencyCategory Category : { EDependencyCategory::Package, EDependencyCategory::SearchableName, EDependencyCategory::Manage})
200     Вызывает TestEqual(TEXT("IsDependencyListSorted"), A.IsDependencyListSorted(Category), SortTestType == ESortTestType::AlwaysSorted)
202   Вызывает TestEqual(TEXT("IsReferencersSorted"), ScratchNodes[0].IsReferencersSorted(), SortTestType == ESortTestType::AlwaysSorted)
205   Перебор — for (FTestDependency& TestDependency : TestDependencies)
207     Вызывает A.AddDependency(TestDependency.Node, TestDependency.Category, TestDependency.Properties)
209   Цикл — for (int n = 0; n < NumUsedScratchNodes; ++n)
211     Вызывает ScratchNodes[n].AddReferencer(&A)
214   Если (SortTestType == ESortTestType::UnsortedThenSorted)
216     Вызывает A.SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, true)
217     Цикл — for (int n = 0; n < NumUsedScratchNodes; ++n)
219       Вызывает ScratchNodes[n].SetIsReferencersSorted(true)
225   Объявляет — FTestDependency MatchingDeps[] = { TestDependencies[0], TestDependencies[1], TestDependencies[2] };
226   Объявляет — FDependsNode* Matching[] = { &ScratchNodes[0], &ScratchNodes[1], &ScratchNodes[2] };
227   Вызывает Dependencies.Reset()
228   Вызывает A.GetDependencies(Dependencies, EDependencyCategory::Package)
229   Вызывает TestTrue(TEXT("Package dependency with no flags"), CombinationEquals<FDependsNode*>(Dependencies, Matching))
230   Цикл — for (int MatchingIndex = 0; MatchingIndex < UE_ARRAY_COUNT(Matching); ++MatchingIndex)
232     Объявляет — FDependsNode* Dependency = Matching[MatchingIndex];
233     Объявляет — FTestDependency& TestDependency = MatchingDeps[MatchingIndex];
234     Вызывает Referencers.Reset()
235     Вызывает ReferencersStructs.Reset()
236     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Package)
237     Вызывает Dependency->GetReferencers(ReferencersStructs, EDependencyCategory::Package)
238     Вызывает TestTrue(TEXT("Package referencers with no flags"), CombinationEquals<FDependsNode*>(Referencers, PointerA))
239     Вызывает TestTrue(TEXT("Package referencers with no flags"), CombinationEquals<FAssetDependency>(ReferencersStructs, FTestDependency(TestDependency, PointerA).AsAssetDependency()))
240     Объявляет — int IterateCount = 0;
241     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, &PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Package, no flags")); } })
249     Вызывает TestEqual(TEXT("IterateReferencers Package no flags, Count"), IterateCount, 1)
252   Объявляет — int IterateCount = 0;
253   Вызывает A.IterateOverDependencies([this, &IterateCount, &ScratchNodes](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateDependencies Package, no flags, Category"), Category == EDependencyCategory::Package); ++IterateCount; if (Dependency == &ScratchNodes[0]) { TestTrue(TEXT("IterateDependencies Package, no flags"), Properties == (EDependencyProperty::Hard | EDependencyProperty::Game | EDependencyProperty::Build) && !bDuplicate); } else if (Dependency == &ScratchNodes[1]) { TestTrue(TEXT("IterateDependencies Package, no flags"), Properties == EDependencyProperty::Hard && !bDuplicate); } else if (Dependency == &ScratchNodes[2]) { TestTrue(TEXT("IterateDependencies Package, no flags"), Properties == EDependencyProperty::None && !bDuplicate); } else { AddError(TEXT("IterateDependencies Package, no flags")); } }, EDependencyCategory::Package)
274   Вызывает TestEqual(TEXT("IterateDependencies Package, no flags, Count"), IterateCount, 3)
279   Объявляет — FTestDependency MatchingDeps[] = { TestDependencies[0], TestDependencies[1] };
280   Объявляет — FDependsNode* Matching[] = { &ScratchNodes[0], &ScratchNodes[1] };
281   Объявляет — FDependsNode* NonMatching[] = { &ScratchNodes[2] };
282   Вызывает Dependencies.Reset()
283   Вызывает A.GetDependencies(Dependencies, EDependencyCategory::Package, EDependencyQuery::Hard)
284   Вызывает TestTrue(TEXT("Package dependency with flags, Hard"), CombinationEquals<FDependsNode*>(Dependencies, Matching))
285   Цикл — for (int MatchingIndex = 0; MatchingIndex < UE_ARRAY_COUNT(Matching); ++MatchingIndex)
287     Объявляет — FDependsNode* Dependency = Matching[MatchingIndex];
288     Объявляет — FTestDependency TestDependency = MatchingDeps[MatchingIndex];
289     Вызывает Referencers.Reset()
290     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Package, EDependencyQuery::Hard)
291     Вызывает ReferencersStructs.Reset()
292     Вызывает Dependency->GetReferencers(ReferencersStructs, EDependencyCategory::Package, EDependencyQuery::Hard)
293     Вызывает TestTrue(TEXT("Package referencers with flags, Hard, matching"), CombinationEquals<FDependsNode*>(Referencers, PointerA))
294     Вызывает TestTrue(TEXT("Package referencers with flags, Hard, matching"), CombinationEquals<FAssetDependency>(ReferencersStructs, FTestDependency(TestDependency, PointerA).AsAssetDependency()))
295     Объявляет — int IterateCount = 0;
296     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Package, Hard, matching")); } })
304     Вызывает TestEqual(TEXT("IterateReferencers Package Hard, matching, Count"), IterateCount, 1)
306   Перебор — for (FDependsNode* Dependency : NonMatching)
308     Вызывает Referencers.Reset()
309     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Package, EDependencyQuery::Hard)
310     Вызывает TestTrue(TEXT("Package referencers with flags, Hard, nonmatching"), Referencers.Num() == 0)
311     Объявляет — int IterateCount = 0;
312     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Package, Hard, nonmatching")); } })
320     Вызывает TestEqual(TEXT("IterateReferencers Package Hard, nonmatching, Count"), IterateCount, 1)
323   Объявляет — int IterateCount = 0;
324   Вызывает A.IterateOverDependencies([this, &IterateCount, &ScratchNodes](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateDependencies Package, Hard, Category"), Category == EDependencyCategory::Package); ++IterateCount; if (Dependency == &ScratchNodes[0]) { TestTrue(TEXT("IterateDependencies Package, Hard"), Properties == (EDependencyProperty::Hard | EDependencyProperty::Game | EDependencyProperty::Build) && !bDuplicate); } else if (Dependency == &ScratchNodes[1]) { TestTrue(TEXT("IterateDependencies Package, Hard"), Properties == EDependencyProperty::Hard && !bDuplicate); } else { AddError(TEXT("IterateDependencies Package, Hard")); } }, EDependencyCategory::Package, EDependencyQuery::Hard)
341   Вызывает TestEqual(TEXT("IterateDependencies Package, Hard, Count"), IterateCount, 2)
346   Объявляет — FTestDependency MatchingDeps[] = { TestDependencies[2] };
347   Объявляет — FDependsNode* Matching[] = { &ScratchNodes[2] };
348   Объявляет — FDependsNode* NonMatching[] = { &ScratchNodes[0], &ScratchNodes[1] };
349   Вызывает Dependencies.Reset()
350   Вызывает A.GetDependencies(Dependencies, EDependencyCategory::Package, EDependencyQuery::Soft)
351   Вызывает TestTrue(TEXT("Package dependency with flags, Soft"), CombinationEquals<FDependsNode*>(Dependencies, Matching))
352   Цикл — for (int MatchingIndex = 0; MatchingIndex < UE_ARRAY_COUNT(Matching); ++MatchingIndex)
354     Объявляет — FDependsNode* Dependency = Matching[MatchingIndex];
355     Объявляет — FTestDependency TestDependency = MatchingDeps[MatchingIndex];
356     Вызывает Referencers.Reset()
357     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Package, EDependencyQuery::Soft)
358     Вызывает ReferencersStructs.Reset()
359     Вызывает Dependency->GetReferencers(ReferencersStructs, EDependencyCategory::Package, EDependencyQuery::Soft)
360     Вызывает TestTrue(TEXT("Package referencers with flags, Soft, matching"), CombinationEquals<FDependsNode*>(Referencers, PointerA))
361     Вызывает TestTrue(TEXT("Package referencers with flags, Soft, matching"), CombinationEquals<FAssetDependency>(ReferencersStructs, FTestDependency(TestDependency, PointerA).AsAssetDependency()))
362     Объявляет — int IterateCount = 0;
363     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Package, Soft, matching")); } })
371     Вызывает TestEqual(TEXT("IterateReferencers Package Soft, matching, Count"), IterateCount, 1)
373   Перебор — for (FDependsNode* Dependency : NonMatching)
375     Вызывает Referencers.Reset()
376     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Package, EDependencyQuery::Soft)
377     Вызывает TestTrue(TEXT("Package referencers with flags, Soft, nonmatching"), Referencers.Num() == 0)
378     Объявляет — int IterateCount = 0;
379     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Package, Soft, nonmatching")); } })
387     Вызывает TestEqual(TEXT("IterateReferencers Package Soft, nonmatching, Count"), IterateCount, 1)
390   Объявляет — int IterateCount = 0;
391   Вызывает A.IterateOverDependencies([this, &IterateCount, &ScratchNodes](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateDependencies Package, Soft, Category"), Category == EDependencyCategory::Package); ++IterateCount; if (Dependency == &ScratchNodes[2]) { TestTrue(TEXT("IterateDependencies Package, Soft"), Properties == EDependencyProperty::None && !bDuplicate); } else { AddError(TEXT("IterateDependencies Package, Soft")); } }, EDependencyCategory::Package, EDependencyQuery::Soft)
404   Вызывает TestEqual(TEXT("IterateDependencies Package, Soft, Count"), IterateCount, 1)
409   Объявляет — FTestDependency MatchingDeps[] = { TestDependencies[3] };
410   Объявляет — FDependsNode* Matching[] = { &ScratchNodes[3] };
411   Вызывает Dependencies.Reset()
412   Вызывает A.GetDependencies(Dependencies, EDependencyCategory::SearchableName)
413   Вызывает TestTrue(TEXT("SearchableName dependency with no flags"), CombinationEquals<FDependsNode*>(Dependencies, Matching))
414   Цикл — for (int MatchingIndex = 0; MatchingIndex < UE_ARRAY_COUNT(Matching); ++MatchingIndex)
416     Объявляет — FDependsNode* Dependency = Matching[MatchingIndex];
417     Объявляет — FTestDependency TestDependency = MatchingDeps[MatchingIndex];
418     Вызывает Referencers.Reset()
419     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::SearchableName)
420     Вызывает ReferencersStructs.Reset()
421     Вызывает Dependency->GetReferencers(ReferencersStructs, EDependencyCategory::SearchableName)
422     Вызывает TestTrue(TEXT("SearchableName referencers with no flags"), CombinationEquals<FDependsNode*>(Referencers,PointerA))
423     Вызывает TestTrue(TEXT("SearchableName referencers with no flags"), CombinationEquals<FAssetDependency>(ReferencersStructs, FTestDependency(TestDependency, PointerA).AsAssetDependency()))
424     Объявляет — int IterateCount = 0;
425     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers SearchableName, no flags")); } })
433     Вызывает TestEqual(TEXT("IterateReferencers SearchableName no flags, Count"), IterateCount, 1)
435   Объявляет — int IterateCount = 0;
436   Вызывает A.IterateOverDependencies([this, &IterateCount, &ScratchNodes](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateDependencies SearchableName Category"), Category == EDependencyCategory::SearchableName); ++IterateCount; if (Dependency == &ScratchNodes[3]) { TestTrue(TEXT("IterateDependencies SearchableName"), Properties == EDependencyProperty::None && !bDuplicate); } else { AddError(TEXT("IterateDependencies SearchableName")); } }, EDependencyCategory::SearchableName)
449   Вызывает TestEqual(TEXT("IterateDependencies SearchableName Count"), IterateCount, 1)
453   Объявляет — FTestDependency MatchingDeps[] = { TestDependencies[4], TestDependencies[5], TestDependencies[6] };
454   Объявляет — FDependsNode* Matching[] = { &ScratchNodes[4], &ScratchNodes[5], &ScratchNodes[6] };
455   Вызывает Dependencies.Reset()
456   Вызывает A.GetDependencies(Dependencies, EDependencyCategory::Manage)
457   Вызывает TestTrue(TEXT("Manage dependency with no flags"), CombinationEquals<FDependsNode*>(Dependencies, Matching))
458   Цикл — for (int MatchingIndex = 0; MatchingIndex < UE_ARRAY_COUNT(Matching); ++MatchingIndex)
460     Объявляет — FDependsNode* Dependency = Matching[MatchingIndex];
461     Объявляет — FTestDependency TestDependency = MatchingDeps[MatchingIndex];
462     Вызывает Referencers.Reset()
463     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Manage)
464     Вызывает ReferencersStructs.Reset()
465     Вызывает Dependency->GetReferencers(ReferencersStructs, EDependencyCategory::Manage)
466     Вызывает TestTrue(TEXT("Manage referencers with no flags"), CombinationEquals<FDependsNode*>(Referencers, PointerA))
467     Вызывает TestTrue(TEXT("Manage referencers with no flags"), CombinationEquals<FAssetDependency>(ReferencersStructs, FTestDependency(TestDependency, PointerA).AsAssetDependency()))
468     Объявляет — int IterateCount = 0;
469     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Manage, no flags")); } })
477     Вызывает TestEqual(TEXT("IterateReferencers Manage no flags, Count"), IterateCount, 1)
479   Объявляет — int IterateCount = 0;
480   Вызывает A.IterateOverDependencies([this, &IterateCount, &ScratchNodes](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateDependencies Manage, no flags, Category"), Category == EDependencyCategory::Manage); ++IterateCount; if (Dependency == &ScratchNodes[4]) { TestTrue(TEXT("IterateDependencies Manage, no flags"), Properties == (EDependencyProperty::Direct | EDependencyProperty::CookRule) && !bDuplicate); } else if (Dependency == &ScratchNodes[5]) { TestTrue(TEXT("IterateDependencies Manage, no flags"), Properties == EDependencyProperty::Direct && !bDuplicate); } else if (Dependency == &ScratchNodes[6]) { TestTrue(TEXT("IterateDependencies Manage, no flags"), Properties == EDependencyProperty::None && !bDuplicate); } else { AddError(TEXT("IterateDependencies Manage, no flags")); } }, EDependencyCategory::Manage)
501   Вызывает TestEqual(TEXT("IterateDependencies Manage, no flags, Count"), IterateCount, 3)
505   Объявляет — FTestDependency MatchingDeps[] = { TestDependencies[4], TestDependencies[5] };
506   Объявляет — FDependsNode* Matching[] = { &ScratchNodes[4], &ScratchNodes[5] };
507   Объявляет — FDependsNode* NonMatching[] = { &ScratchNodes[6] };
508   Вызывает Dependencies.Reset()
509   Вызывает A.GetDependencies(Dependencies, EDependencyCategory::Manage, EDependencyQuery::Direct)
510   Вызывает TestTrue(TEXT("Manage dependency with flags, Direct"), CombinationEquals<FDependsNode*>(Dependencies, Matching))
511   Цикл — for (int MatchingIndex = 0; MatchingIndex < UE_ARRAY_COUNT(Matching); ++MatchingIndex)
513     Объявляет — FDependsNode* Dependency = Matching[MatchingIndex];
514     Объявляет — FTestDependency TestDependency = MatchingDeps[MatchingIndex];
515     Вызывает Referencers.Reset()
516     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Manage, EDependencyQuery::Direct)
517     Вызывает ReferencersStructs.Reset()
518     Вызывает Dependency->GetReferencers(ReferencersStructs, EDependencyCategory::Manage, EDependencyQuery::Direct)
519     Вызывает TestTrue(TEXT("Manage referencers with flags, Direct, matching"), CombinationEquals<FDependsNode*>(Referencers, PointerA))
520     Вызывает TestTrue(TEXT("Manage referencers with flags, Direct, matching"), CombinationEquals<FAssetDependency>(ReferencersStructs, FTestDependency(TestDependency, PointerA).AsAssetDependency()))
521     Объявляет — int IterateCount = 0;
522     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Manage, Direct, matching")); } })
530     Вызывает TestEqual(TEXT("IterateReferencers Manage Direct, matching, Count"), IterateCount, 1)
532   Перебор — for (FDependsNode* Dependency : NonMatching)
534     Вызывает Referencers.Reset()
535     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Manage, EDependencyQuery::Direct)
536     Вызывает TestTrue(TEXT("Manage referencers with flags, Direct, nonmatching"), Referencers.Num() == 0)
537     Объявляет — int IterateCount = 0;
538     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Manage, Direct, nonmatching")); } })
546     Вызывает TestEqual(TEXT("IterateReferencers Manage Direct, nonmatching, Count"), IterateCount, 1)
548   Объявляет — int IterateCount = 0;
549   Вызывает A.IterateOverDependencies([this, &IterateCount, &ScratchNodes](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateDependencies Manage, Direct, Category"), Category == EDependencyCategory::Manage); ++IterateCount; if (Dependency == &ScratchNodes[4]) { TestTrue(TEXT("IterateDependencies Manage, Direct"), Properties == (EDependencyProperty::Direct | EDependencyProperty::CookRule) && !bDuplicate); } else if (Dependency == &ScratchNodes[5]) { TestTrue(TEXT("IterateDependencies Manage, Direct"), Properties == EDependencyProperty::Direct && !bDuplicate); } else { AddError(TEXT("IterateDependencies Manage, Direct")); } }, EDependencyCategory::Manage, EDependencyQuery::Direct)
566   Вызывает TestEqual(TEXT("IterateDependencies Manage, Direct, Count"), IterateCount, 2)
570   Объявляет — FTestDependency MatchingDeps[] = { TestDependencies[6] };
571   Объявляет — FDependsNode* Matching[] = { &ScratchNodes[6] };
572   Объявляет — FDependsNode* NonMatching[] = { &ScratchNodes[4], &ScratchNodes[5] };
573   Вызывает Dependencies.Reset()
574   Вызывает A.GetDependencies(Dependencies, EDependencyCategory::Manage, EDependencyQuery::Indirect)
575   Вызывает TestTrue(TEXT("Manage dependency with flags, Indirect"), CombinationEquals<FDependsNode*>(Dependencies, Matching))
576   Цикл — for (int MatchingIndex = 0; MatchingIndex < UE_ARRAY_COUNT(Matching); ++MatchingIndex)
578     Объявляет — FDependsNode* Dependency = Matching[MatchingIndex];
579     Объявляет — FTestDependency TestDependency = MatchingDeps[MatchingIndex];
580     Вызывает Referencers.Reset()
581     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Manage, EDependencyQuery::Indirect)
582     Вызывает ReferencersStructs.Reset()
583     Вызывает Dependency->GetReferencers(ReferencersStructs, EDependencyCategory::Manage, EDependencyQuery::Indirect)
584     Вызывает TestTrue(TEXT("Manage referencers with flags, Indirect, matching"), CombinationEquals<FDependsNode*>(Referencers, PointerA))
585     Вызывает TestTrue(TEXT("Manage referencers with flags, Indirect, matching"), CombinationEquals<FAssetDependency>(ReferencersStructs, FTestDependency(TestDependency, PointerA).AsAssetDependency()))
586     Объявляет — int IterateCount = 0;
587     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Manage, Indirect, matching")); } })
595     Вызывает TestEqual(TEXT("IterateReferencers Manage Indirect, matching, Count"), IterateCount, 1)
597   Перебор — for (FDependsNode* Dependency : NonMatching)
599     Вызывает Referencers.Reset()
600     Вызывает Dependency->GetReferencers(Referencers, EDependencyCategory::Manage, EDependencyQuery::Indirect)
601     Вызывает TestTrue(TEXT("Manage referencers with flags, Indirect, nonmatching"), Referencers.Num() == 0)
602     Объявляет — int IterateCount = 0;
603     Вызывает Dependency->IterateOverReferencers([this, &IterateCount, PointerA](FDependsNode* Referencer) { ++IterateCount; if (Referencer != PointerA) { AddError(TEXT("IterateReferencers Manage, Indirect, nonmatching")); } })
611     Вызывает TestEqual(TEXT("IterateReferencers Manage Indirect, nonmatching, Count"), IterateCount, 1)
613   Объявляет — int IterateCount = 0;
614   Вызывает A.IterateOverDependencies([this, &IterateCount, &ScratchNodes](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateDependencies Manage, Indirect, Category"), Category == EDependencyCategory::Manage); ++IterateCount; if (Dependency == &ScratchNodes[6]) { TestTrue(TEXT("IterateDependencies Manage, Indirect"), Properties == EDependencyProperty::None && !bDuplicate); } else { AddError(TEXT("IterateDependencies Manage, Indirect")); } }, EDependencyCategory::Manage, EDependencyQuery::Indirect)
627   Вызывает TestEqual(TEXT("IterateDependencies Manage, Indirect, Count"), IterateCount, 1)
630   Вызывает TestEqual(TEXT("RemoveDependency in dependency and referencer filtering loop"), A.GetConnectionCount(), NumUsedScratchNodes)
631   Цикл — for (int n = 0; n < NumUsedScratchNodes; ++n)
633     Вызывает ScratchNodes[n].RemoveReferencer(&A)
634     Вызывает ScratchNodes[n].SetIsReferencersSorted(true)
635     Вызывает A.RemoveDependency(&ScratchNodes[n])
636     Вызывает TestEqual(TEXT("RemoveDependency in dependency and referencer filtering loop"), A.GetConnectionCount(), NumUsedScratchNodes - 1 - n)
642 Объявляет — FDependsNode A;
643 Объявляет — FDependsNode B;
644 Объявляет — FDependsNode C;
645 Цикл — for (int Order = 0; Order < 2; ++Order)
647   Вызывает A.ClearDependencies()
648   Вызывает B.ClearReferencers()
649   Вызывает A.SetIsDependencyListSorted(EDependencyCategory::Package, false)
650   Вызывает B.SetIsReferencersSorted(false)
651   Если (Order == 0)
653     Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
654     Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
655     Вызывает A.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
656     Вызывает B.AddReferencer(&A)
657     Вызывает B.AddReferencer(&A)
658     Вызывает B.AddReferencer(&C)
660   Иначе
662     Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
663     Вызывает A.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
664     Вызывает A.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
665     Вызывает B.AddReferencer(&A)
666     Вызывает B.AddReferencer(&C)
667     Вызывает B.AddReferencer(&C)
669   Вызывает A.SetIsDependencyListSorted(EDependencyCategory::Package, true)
670   Вызывает B.SetIsReferencersSorted(true)
671   Вызывает Dependencies.Reset(0)
672   Вызывает A.GetDependencies(Dependencies)
673   Вызывает TestTrue(TEXT("Sorting a list removes duplicates"), CombinationEquals<FDependsNode* const>(Dependencies, TArrayView<FDependsNode* const>({ &B, &C })))
674   Вызывает Referencers.Reset()
675   Вызывает B.GetReferencers(Referencers)
676   Вызывает TestTrue(TEXT("Sorting a list removes duplicates"), CombinationEquals<FDependsNode* const>(Referencers, TArrayView<FDependsNode* const>({ &A, &C })))
680 Объявляет — FDependsNode A;
681 Объявляет — FDependsNode B;
682 Объявляет — FDependsNode C;
683 Вызывает A.SetIsDependencyListSorted(EDependencyCategory::Package, false)
684 Вызывает B.SetIsReferencersSorted(false)
685 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
686 Вызывает A.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
687 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
688 Вызывает B.AddReferencer(&A)
689 Вызывает B.AddReferencer(&C)
690 Вызывает B.AddReferencer(&A)
691 Вызывает B.AddReferencer(&C)
692 Вызывает C.AddReferencer(&A)
693 Вызывает A.SetIsDependencyListSorted(EDependencyCategory::Package, true)
694 Вызывает B.SetIsReferencersSorted(true)
695 Объявляет — int IterationIndex = 0;
696 Вызывает A.IterateOverDependencies([&IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { ++IterationIndex; })
700 Вызывает TestTrue(TEXT("Sorting a list removes duplicates"), IterationIndex == 2)
701 Вызывает Referencers.Reset()
702 Вызывает B.GetReferencers(Referencers)
703 Вызывает TestTrue(TEXT("Sorting a list removes duplicates"), Referencers.Num() == 2 && Referencers[0] != Referencers[1])
706 Объявляет — FDependsNode A;
707 Объявляет — FDependsNode B;
708 Объявляет — FDependsNode C;
709 Вызывает A.SetIsDependencyListSorted(EDependencyCategory::Package, false)
710 Вызывает B.SetIsReferencersSorted(false)
711 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Hard)
712 Вызывает A.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
713 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Game)
714 Вызывает A.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
715 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Hard)
716 Вызывает B.AddReferencer(&A)
717 Вызывает B.AddReferencer(&A)
718 Вызывает B.AddReferencer(&A)
719 Вызывает C.AddReferencer(&A)
720 Вызывает C.AddReferencer(&A)
721 Вызывает A.SetIsDependencyListSorted(EDependencyCategory::Package, true)
722 Вызывает B.SetIsReferencersSorted(true)
723 Объявляет — int IterationIndex = 0;
724 Объявляет — int DuplicateCount = 0;
725 Вызывает A.IterateOverDependencies([&IterationIndex, &DuplicateCount](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { ++IterationIndex; DuplicateCount += bDuplicate != 0; })
730 Вызывает TestTrue(TEXT("Sorting a list removes duplicates but keeps nonredundant corners"), IterationIndex == 3 && DuplicateCount == 1)
731 Вызывает Referencers.Reset()
732 Вызывает B.GetReferencers(Referencers)
733 Вызывает TestTrue(TEXT("Sorting a list removes duplicates"), Referencers.Num() == 1)
738 Объявляет — FDependsNode A;
739 Объявляет — FName AName("FDependsNodeA");
740 Вызывает A.SetIdentifier(AName)
741 Объявляет — FDependsNode B;
742 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
743 Вызывает B.AddReferencer(&A)
744 Объявляет — TArray<TPair<FAssetIdentifier, FDependsNode::FPackageFlagSet>> ReferencersResult;
745 Вызывает B.GetPackageReferencers(ReferencersResult)
746 Вызывает TestTrue(TEXT("GetPackageReferencers expecting 1"), ReferencersResult.Num() == 1 && ReferencersResult[0].Key.PackageName == AName)
747 Вызывает ReferencersResult.Reset()
748 Вызывает A.GetPackageReferencers(ReferencersResult)
749 Вызывает TestTrue(TEXT("GetPackageReferencers expecting 0"), ReferencersResult.Num() == 0)
754 Объявляет — FDependsNode A;
755 Объявляет — FDependsNode B;
756 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Game)
757 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Hard)
758 Вызывает B.AddReferencer(&A)
759 Объявляет — int IterationIndex = 0;
760 Объявляет — bool bHasGame = false;
761 Объявляет — bool bHasHard = false;
762 Вызывает A.IterateOverDependencies([this, &B, &IterationIndex, &bHasGame, &bHasHard](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateOverDependencies two property corners only two elements"), IterationIndex < 2); TestTrue(TEXT("IterateOverDependencies two property corners expected values"), Dependency == &B && Category == EDependencyCategory::Package && (Properties == EDependencyProperty::Game || Properties == EDependencyProperty::Hard)); TestTrue(TEXT("IterateOverDependencies two property corners bDuplicate is set correctly"), IterationIndex == 0 || bDuplicate); bHasGame = bHasGame || Properties == EDependencyProperty::Game; bHasHard = bHasHard || Properties == EDependencyProperty::Hard; IterationIndex++; })
771 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners hits both corners"), bHasGame && bHasHard)
773 Записывает в IterationIndex значение 0
774 Записывает в bHasGame значение false
775 Записывает в bHasHard значение false
776 Вызывает A.IterateOverDependencies([this, &B, &IterationIndex, &bHasGame, &bHasHard](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateOverDependencies two property corners, node-specific, only two elements"), IterationIndex < 2); TestTrue(TEXT("IterateOverDependencies two property corners, node-specific, expected values"), Dependency == &B && Category == EDependencyCategory::Package && (Properties == EDependencyProperty::Game || Properties == EDependencyProperty::Hard)); TestTrue(TEXT("IterateOverDependencies two property corners, node-specific, bDuplicate is set correctly"), IterationIndex == 0 || bDuplicate); bHasGame = bHasGame || Properties == EDependencyProperty::Game; bHasHard = bHasHard || Properties == EDependencyProperty::Hard; IterationIndex++; }, &B)
785 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners, node-specific, hits both corners"), bHasGame&& bHasHard)
787 Объявляет — TArray<FAssetIdentifier> Assets;
788 Вызывает A.GetDependencies(Assets)
789 Вызывает TestEqual(TEXT("GetDependencies with a lists of assets removes duplicates"), Assets.Num(), 1)
791 Объявляет — TArray<FAssetDependency> StructDependencies;
792 Вызывает A.GetDependencies(StructDependencies)
793 Вызывает TestEqual(TEXT("GetDependencies with a lists of dependency structs keeps duplicates"), StructDependencies.Num(), 2)
798 Объявляет — FDependsNode A;
799 Объявляет — FDependsNode B;
800 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Game)
801 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Game | EDependencyProperty::Hard)
802 Вызывает B.AddReferencer(&A)
803 Объявляет — int IterationIndex = 0;
804 Вызывает A.IterateOverDependencies([this, &B, &IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("IterateOverDependencies redundant corner only one element"), IterationIndex < 1); TestTrue(TEXT("IterateOverDependencies redundant corner expected values"), Dependency == &B && Category == EDependencyCategory::Package && (Properties == (EDependencyProperty::Game | EDependencyProperty::Hard))); TestTrue(TEXT("IterateOverDependencies redundant corner bDuplicate is set correctly"), IterationIndex == 0 || bDuplicate); IterationIndex++; })
811 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners hits the one non-redundant corners"), IterationIndex == 1)
816 Объявляет — FDependsNode A;
817 Объявляет — FDependsNode B;
818 Объявляет — FDependsNode::FPackageFlagSet PackageFlagSet;
819 Вызывает PackageFlagSet.Add(FDependsNode::PackagePropertiesToByte(EDependencyProperty::Game))
820 Вызывает PackageFlagSet.Add(FDependsNode::PackagePropertiesToByte(EDependencyProperty::Hard))
821 Вызывает A.AddPackageDependencySet(&B, PackageFlagSet)
822 Вызывает B.AddReferencer(&A)
823 Объявляет — int IterationIndex = 0;
824 Объявляет — bool bHasGame = false;
825 Объявляет — bool bHasHard = false;
826 Вызывает A.IterateOverDependencies([this, &B, &IterationIndex, &bHasGame, &bHasHard](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("AddPackageDependencySet only two elements"), IterationIndex < 2); TestTrue(TEXT("AddPackageDependencySets expected values"), Dependency == &B && Category == EDependencyCategory::Package && (Properties == EDependencyProperty::Game || Properties == EDependencyProperty::Hard)); bHasGame = bHasGame || Properties == EDependencyProperty::Game; bHasHard = bHasHard || Properties == EDependencyProperty::Hard; IterationIndex++; })
834 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners hits both corners"), bHasGame && bHasHard)
839 Объявляет — FDependsNode A;
840 Объявляет — FDependsNode B;
841 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Game)
842 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::Hard)
843 Вызывает B.AddReferencer(&A)
844 Вызывает A.ClearDependencies(EDependencyCategory::All)
845 Объявляет — int IterationIndex = 0;
846 Вызывает A.IterateOverDependencies([&IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { ++IterationIndex; })
850 Вызывает TestTrue(TEXT("ClearDependencies(All) results in 0 iteration"), IterationIndex == 0)
852 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
853 Вызывает A.AddDependency(&B, EDependencyCategory::Manage, EDependencyProperty::None)
854 Вызывает A.AddDependency(&B, EDependencyCategory::SearchableName, EDependencyProperty::None)
856 Записывает в IterationIndex значение 0
857 Вызывает A.IterateOverDependencies([&IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { ++IterationIndex; })
861 Вызывает TestTrue(TEXT("ClearDependencies partial, setup"), IterationIndex == 3)
863 Вызывает A.ClearDependencies(EDependencyCategory::Package)
864 Записывает в IterationIndex значение 0
865 Вызывает A.IterateOverDependencies([this, &IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("ClearDependencies partial, removed Package"), Category != EDependencyCategory::Package); ++IterationIndex; })
870 Вызывает TestTrue(TEXT("ClearDependencies partial, removed one"), IterationIndex == 2)
872 Вызывает A.ClearDependencies(EDependencyCategory::Manage)
873 Записывает в IterationIndex значение 0
874 Вызывает A.IterateOverDependencies([this, &IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("ClearDependencies partial, removed Package+Manage"), Category != EDependencyCategory::Package && Category != EDependencyCategory::Manage); ++IterationIndex; })
879 Вызывает TestTrue(TEXT("ClearDependencies partial, removed two"), IterationIndex == 1)
881 Вызывает A.ClearDependencies(EDependencyCategory::SearchableName)
882 Записывает в IterationIndex значение 0
883 Вызывает A.IterateOverDependencies([this, &IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { ++IterationIndex; })
887 Вызывает TestTrue(TEXT("ClearDependencies partial, removed three"), IterationIndex == 0)
891 Перебор — for (ESortTestType SortTestType : { ESortTestType::AlwaysSorted, ESortTestType::AlwaysUnsorted, ESortTestType::UnsortedThenSorted })
893   Объявляет — FDependsNode A;
894   Объявляет — FDependsNode B;
895   Объявляет — FDependsNode C;
896   Объявляет — FDependsNode D;
897   Если (SortTestType == ESortTestType::AlwaysUnsorted || SortTestType == ESortTestType::UnsortedThenSorted)
899     Вызывает A.SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, false)
900     Вызывает B.SetIsReferencersSorted(false)
901     Вызывает C.SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, false)
902     Вызывает D.SetIsReferencersSorted(false)
904   Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
905   Вызывает A.AddDependency(&B, EDependencyCategory::Manage, EDependencyProperty::None)
906   Вызывает A.AddDependency(&B, EDependencyCategory::SearchableName, EDependencyProperty::None)
907   Вызывает B.AddReferencer(&A)
908   Вызывает C.AddDependency(&D, EDependencyCategory::Manage, EDependencyProperty::None)
909   Вызывает D.AddReferencer(&C)
910   Если (SortTestType == ESortTestType::UnsortedThenSorted)
912     Вызывает A.SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, true)
913     Вызывает B.SetIsReferencersSorted(true)
914     Вызывает C.SetIsDependencyListSorted(UE::AssetRegistry::EDependencyCategory::All, true)
915     Вызывает D.SetIsReferencersSorted(true)
918   Вызывает B.RemoveManageReferencesToNode()
919   Объявляет — int IterationIndex = 0;
920   Вызывает A.IterateOverDependencies([this, &IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { TestTrue(TEXT("RemoveManageReferencesToNode removed the manage dependency"), Category != EDependencyCategory::Manage); ++IterationIndex; })
925   Вызывает TestTrue(TEXT("RemoveManageReferencesToNode removed just the manage dependency"), IterationIndex == 2)
926   Вызывает Referencers.Reset()
927   Вызывает B.GetReferencers(Referencers)
928   Вызывает TestTrue(TEXT("RemoveManageReferencesToNode did not remove the referencer when dependencies still existed"), Referencers.Num() == 1)
930   Вызывает D.RemoveManageReferencesToNode()
931   Записывает в IterationIndex значение 0
932   Вызывает C.IterateOverDependencies([this, &IterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { ++IterationIndex; })
936   Вызывает TestTrue(TEXT("RemoveManageReferencesToNode only manage reference - removed the manage dependency"), IterationIndex == 0)
937   Вызывает Referencers.Reset()
938   Вызывает D.GetReferencers(Referencers)
939   Вызывает TestTrue(TEXT("RemoveManageReferencesToNode only manage reference - removed the referencer"), Referencers.Num() == 0)
944 Объявляет — constexpr int NumLinkNodes = 5;
945 Объявляет — EDependencyProperty PackageProperties[NumLinkNodes];
946 Объявляет — EDependencyProperty ManageProperties[NumLinkNodes];
947 Объявляет — int UnsortedOrder[] = { 4,1,3,0,2 };
948 Цикл — for (int n = 0; n < NumLinkNodes; ++n)
950   Записывает в PackageProperties[n] значение (n & 0x1) ? EDependencyProperty::Hard : EDependencyProperty::None
951   Обновляет PackageProperties[n] операцией |= с (n & 0x2) ? EDependencyProperty::Game : EDependencyProperty::None
952   Обновляет PackageProperties[n] операцией |= с (n & 0x4) ? EDependencyProperty::Build : EDependencyProperty::None
953   Записывает в ManageProperties[n] значение (n & 0x1) ? EDependencyProperty::Direct : EDependencyProperty::None
954   Обновляет ManageProperties[n] операцией |= с (n & 0x2) ? EDependencyProperty::CookRule : EDependencyProperty::None
957 Перебор — for (ESortTestType SortTestType : { ESortTestType::AlwaysSorted, ESortTestType::UnsortedThenSorted, ESortTestType::AlwaysUnsorted})
959   Цикл — for (int FirstRemove = 0; FirstRemove < NumLinkNodes; ++FirstRemove)
961     Цикл — for (int SecondRemove = -1; SecondRemove < NumLinkNodes; ++SecondRemove)
963       Если (SecondRemove == FirstRemove)
965         Переходит к следующей итерации — continue;
967       Объявляет — int NumRemoves = SecondRemove == -1 ? 1 : 2;
969       Перебор — for (int NumElements : { 1, 2, NumLinkNodes})
971         Если (NumElements == 2 && SecondRemove != -1)
973           Переходит к следующей итерации — continue;
976         Объявляет — FDependsNode LinkHaver;
977         Объявляет — FDependsNode LinkNodes[NumLinkNodes];
978         Объявляет — auto AddLink = [&LinkHaver, PackageProperties, ManageProperties, &LinkNodes](int NodeIndex) { FDependsNode* LinkNode = &LinkNodes[NodeIndex]; LinkHaver.AddReferencer(LinkNode); LinkHaver.AddDependency(LinkNode, EDependencyCategory::Package, PackageProperties[NodeIndex]); LinkHaver.AddDependency(LinkNode, EDependencyCategory::SearchableName, EDependencyProperty::None); LinkHaver.AddDependency(LinkNode, EDependencyCategory::Manage, ManageProperties[NodeIndex]); };
986         Объявляет — auto GetNodeIndex = [&LinkNodes](const FDependsNode* Existing) { return UE_PTRDIFF_TO_INT32(Existing - &LinkNodes[0]); };
988         Если (SortTestType != ESortTestType::AlwaysSorted)
990           Перебор — for (EDependencyCategory Category : { EDependencyCategory::Manage, EDependencyCategory::SearchableName, EDependencyCategory::Package})
992             Вызывает LinkHaver.SetIsDependencyListSorted(Category, false)
994           Вызывает LinkHaver.SetIsReferencersSorted(false)
996         Если (NumElements <= 2)
998           Вызывает AddLink(FirstRemove)
999           Если (NumElements > 1)
1001             Вызывает AddLink(SecondRemove)
1004         Иначе
1006           Если (SortTestType == ESortTestType::AlwaysUnsorted)
1008             Цикл — for (int n = 0; n < NumLinkNodes; ++n)
1010               Вызывает AddLink(UnsortedOrder[n])
1013           Иначе
1015             Цикл — for (int n = 0; n < NumLinkNodes; ++n)
1017               Вызывает AddLink(n)
1022         Объявляет — TUniqueFunction<bool(const FDependsNode*)> ShouldRemove = [FirstRemove, SecondRemove, &LinkNodes, &GetNodeIndex](const FDependsNode* ExistingNode) { int NodeIndex = GetNodeIndex(ExistingNode); return NodeIndex == FirstRemove || NodeIndex == SecondRemove; };
1028         Вызывает LinkHaver.RemoveLinks(ShouldRemove)
1029         Если (NumElements <= 2)
1031           Вызывает TestTrue(TEXT("RemoveLinks with NumElements removes all"), LinkHaver.GetConnectionCount() == 0)
1033         Иначе
1035           Объявляет — int ExpectedCount = NumElements - NumRemoves;
1036           Объявляет — int Count = 0;
1037           Вызывает LinkHaver.IterateOverReferencers([this, &ShouldRemove, &Count](const FDependsNode* ExistingLink) { TestTrue(TEXT("RemoveLinks removes all requested referencers"), !ShouldRemove(ExistingLink)); ++Count; })
1042           Вызывает TestEqual(TEXT("RemoveLinks keeps the proper number of referencers"), ExpectedCount, Count)
1044           Перебор — for (EDependencyCategory Category : {EDependencyCategory::Package, EDependencyCategory::SearchableName, EDependencyCategory::Manage})
1046             Записывает в Count значение 0
1047             Вызывает LinkHaver.IterateOverDependencies([this, &ShouldRemove, &GetNodeIndex, Category, &Count, &PackageProperties, &ManageProperties](const FDependsNode* ExistingLink, EDependencyCategory ExistingCategory, EDependencyProperty ExistingProperty, bool bIsDuplicate) { TestTrue(TEXT("RemoveLinks removes all requested referencers"), !ShouldRemove(ExistingLink)); EDependencyProperty* Properties = nullptr; if (Category == EDependencyCategory::Package) Properties = PackageProperties; else if (Category == EDependencyCategory::Manage) Properties = ManageProperties; if (Properties) { TestTrue(TEXT("RemoveLinks keeps the proper properties"), ExistingProperty == Properties[GetNodeIndex(ExistingLink)]); } ++Count; }, Category)
1059             Вызывает TestEqual(TEXT("RemoveLinks keeps the proper number of dependencies"), ExpectedCount, Count)
1070 Объявляет — FDependsNode A;
1071 Объявляет — FDependsNode B;
1072 Объявляет — FDependsNode C;
1073 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
1074 Вызывает A.AddDependency(&B, EDependencyCategory::Manage, EDependencyProperty::None)
1075 Вызывает A.AddDependency(&B, EDependencyCategory::SearchableName, EDependencyProperty::None)
1076 Вызывает A.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
1077 Вызывает B.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
1078 Вызывает B.AddReferencer(&A)
1079 Вызывает C.AddReferencer(&A)
1080 Вызывает C.AddReferencer(&B)
1081 Вызывает TestEqual(TEXT("GetConnectionCount - Referencer - A"), A.GetConnectionCount(), 4)
1082 Вызывает TestEqual(TEXT("GetConnectionCount - Referencer - B"), B.GetConnectionCount(), 2)
1083 Вызывает TestEqual(TEXT("GetConnectionCount - Referencer - C"), C.GetConnectionCount(), 2)
1084 Вызывает TestTrue(TEXT("GetAllocatedSize"), A.GetAllocatedSize() > 0 && C.GetAllocatedSize() > 0)
1088 Операция — enum class EKeepNode2 { KeepAlways, KeepNever, KeepSaveButNotLoad, }
1094 Перебор — for (EKeepNode2 KeepNode2 : { EKeepNode2::KeepAlways, EKeepNode2::KeepNever, EKeepNode2::KeepSaveButNotLoad })
1096   Перебор — for (bool bKeepManageDependencies : { true, false})
1098     Перебор — for (bool bKeepNameDependencies : { true, false})
1100       Объявляет — FDependsNode::FSaveScratch SaveScratch;
1101       Объявляет — FDependsNode::FLoadScratch LoadScratch;
1102       Объявляет — FDependsNode A;
1103       Объявляет — FDependsNode B;
1104       Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
1105       Вызывает A.AddDependency(&B, EDependencyCategory::Manage, EDependencyProperty::None)
1106       Вызывает A.AddDependency(&B, EDependencyCategory::SearchableName, EDependencyProperty::None)
1107       Вызывает B.AddReferencer(&A)
1109       Объявляет — TUniqueFunction<int32(FDependsNode*, bool bAsReferencer)> GetSerializeIndexFromNode = [&A, &B, KeepNode2](FDependsNode* DependsNode, bool bAsReferencer) -> int32 { if (DependsNode == &A) return 0; if (KeepNode2 == EKeepNode2::KeepAlways || KeepNode2 == EKeepNode2::KeepSaveButNotLoad) { if (DependsNode == &B) return 1; } return -1; };
1118       Объявляет — FDependsNode LoadedA;
1119       Объявляет — FDependsNode LoadedB;
1120       Объявляет — TUniqueFunction<FDependsNode* (int32)> GetNodeFromSerializeIndex = [&LoadedA, &LoadedB, KeepNode2](int32 Index) -> FDependsNode* { if (Index == 0) return &LoadedA; if (KeepNode2 == EKeepNode2::KeepAlways) { if (Index == 1) return &LoadedB; } return nullptr; };
1130       Объявляет — FAssetRegistrySerializationOptions Options(UE::AssetRegistry::ESerializationTarget::ForDevelopment);
1131       Записывает в Options.bSerializeSearchableNameDependencies значение bKeepNameDependencies
1132       Записывает в Options.bSerializeManageDependencies значение bKeepManageDependencies
1134       Объявляет — TArray<uint8> Bytes;
1136       Объявляет — FMemoryWriter Writer(Bytes);
1137       Вызывает A.SerializeSave(Writer, GetSerializeIndexFromNode, SaveScratch, Options)
1138       Если (KeepNode2 == EKeepNode2::KeepAlways || KeepNode2 == EKeepNode2::KeepSaveButNotLoad)
1140         Вызывает B.SerializeSave(Writer, GetSerializeIndexFromNode, SaveScratch, Options)
1145       Объявляет — FMemoryReader Reader(Bytes);
1146       Операция — LoadedA.SerializeLoad<true>(Reader, GetNodeFromSerializeIndex, LoadScratch, FAssetRegistryVersion::LatestVersion)
1147       Если (KeepNode2 == EKeepNode2::KeepAlways)
1149         Операция — LoadedB.SerializeLoad<true>(Reader, GetNodeFromSerializeIndex, LoadScratch, FAssetRegistryVersion::LatestVersion)
1153       Объявляет — int AIterationIndex = 0;
1154       Объявляет — bool bHasPackage = false;
1155       Объявляет — bool bHasManage = false;
1156       Объявляет — bool bHasName = false;
1157       Вызывает LoadedA.IterateOverDependencies([this, &AIterationIndex, &bHasPackage, &bHasManage, &bHasName, &LoadedB](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { bHasPackage = bHasPackage || Category == EDependencyCategory::Package; bHasName = bHasName || Category == EDependencyCategory::SearchableName; bHasManage = bHasManage || Category == EDependencyCategory::Manage; TestTrue(TEXT("Serialize - ADependencies - Category one at a time"), Category == EDependencyCategory::Package || Category == EDependencyCategory::SearchableName || Category == EDependencyCategory::Manage); TestTrue(TEXT("Serialize - ADependencies - Expected values"), Dependency == &LoadedB && Properties == EDependencyProperty::None); ++AIterationIndex; })
1167       Объявляет — TArray<FDependsNode*> AReferencers, BReferencers;
1168       Вызывает LoadedA.GetReferencers(AReferencers)
1169       Вызывает LoadedB.GetReferencers(BReferencers)
1170       Объявляет — int BIterationIndex = 0;
1171       Вызывает LoadedB.IterateOverDependencies([&BIterationIndex](FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate) { ++BIterationIndex; })
1176       Вызывает TestTrue(TEXT("Serialize - AReferencers"), AReferencers.Num() == 0)
1177       Вызывает TestTrue(TEXT("Serialize - BDependencies"), BIterationIndex == 0)
1179       Если (KeepNode2 == EKeepNode2::KeepAlways)
1181         Вызывает TestTrue(TEXT("Serialize - ADependencies - All expected types"), bHasPackage && bHasName == bKeepNameDependencies && bHasManage == bKeepManageDependencies)
1182         Вызывает TestTrue(TEXT("Serialize - BReferencers"), BReferencers.Num() == 1 && BReferencers[0] == &LoadedA)
1184       Иначе
1186         Вызывает TestTrue(TEXT("Serialize - ADependencies - filtered out node2"), AIterationIndex == 0)
1193 Перебор — for (ESortTestType SortTestType : { ESortTestType::AlwaysSorted, ESortTestType::AlwaysUnsorted, ESortTestType::UnsortedThenSorted })
1195   Объявляет — FDependsNode Nodes[8];
1196   Объявляет — FDependsNode* NodeWithReferencers = &Nodes[7];
1197   Если (SortTestType != ESortTestType::AlwaysSorted)
1199     Вызывает NodeWithReferencers->SetIsReferencersSorted(false)
1201   Вызывает Nodes[0].AddDependency(&Nodes[7], EDependencyCategory::Package, EDependencyProperty::None)
1202   Вызывает Nodes[6].AddDependency(&Nodes[7], EDependencyCategory::Package, EDependencyProperty::None)
1203   Цикл — for (int Count = 0; Count < 2; ++Count)
1205     Цикл — for (int n = 0; n < UE_ARRAY_COUNT(Nodes); ++n)
1207       Если (&Nodes[n] != NodeWithReferencers)
1209         Вызывает NodeWithReferencers->AddReferencer(&Nodes[n])
1213   Вызывает NodeWithReferencers->RefreshReferencers()
1214   Если (SortTestType != ESortTestType::AlwaysUnsorted)
1216     Вызывает NodeWithReferencers->SetIsReferencersSorted(true)
1218   Вызывает Referencers.Reset()
1219   Вызывает NodeWithReferencers->GetReferencers(Referencers)
1220   Если (SortTestType != ESortTestType::AlwaysUnsorted)
1222     Вызывает TestTrue(TEXT("RefreshReferencers"), CombinationEquals<FDependsNode* const>(Referencers, TArrayView<FDependsNode* const>({ &Nodes[0], &Nodes[6] })))
1224   Иначе
1226     Вызывает TestTrue(TEXT("RefreshReferencers"), CombinationEquals<FDependsNode* const>(Referencers, TArrayView<FDependsNode* const>({ &Nodes[0], &Nodes[6], &Nodes[0], &Nodes[6] })))
1232 Объявляет — FDependsNode A;
1233 Объявляет — FDependsNode B;
1234 Объявляет — FDependsNode C;
1235 Объявляет — FDependsNode D;
1236 Объявляет — FDependsNode RemapA;
1237 Объявляет — FDependsNode RemapC;
1238 Вызывает A.AddDependency(&B, EDependencyCategory::Package, EDependencyProperty::None)
1239 Вызывает A.AddDependency(&B, EDependencyCategory::Manage, EDependencyProperty::None)
1240 Вызывает A.AddDependency(&B, EDependencyCategory::SearchableName, EDependencyProperty::None)
1241 Вызывает A.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
1242 Вызывает A.AddDependency(&D, EDependencyCategory::Package, EDependencyProperty::None)
1243 Вызывает B.AddDependency(&C, EDependencyCategory::Package, EDependencyProperty::None)
1244 Вызывает B.AddReferencer(&A)
1245 Вызывает C.AddReferencer(&A)
1246 Вызывает C.AddReferencer(&B)
1247 Вызывает D.AddReferencer(&A)
1249 Объявляет — TUniqueFunction<FDependsNode* (FDependsNode*)> Remapper = [&A, &B, &C, &RemapA, &RemapC](FDependsNode* Target) { if (Target == &A) { return &RemapA; } if (Target == &B) { return (FDependsNode*)nullptr; } if (Target == &C) { return &RemapC; } return Target; };
1266 Вызывает A.RemapLinks(Remapper)
1267 Вызывает B.RemapLinks(Remapper)
1268 Вызывает C.RemapLinks(Remapper)
1269 Вызывает D.RemapLinks(Remapper)
1271 Вызывает Dependencies.Reset()
1272 Вызывает Referencers.Reset()
1273 Вызывает A.GetDependencies(Dependencies)
1274 Вызывает A.GetReferencers(Referencers)
1275 Вызывает TestTrue(TEXT("RemapLinks.1"), CombinationEquals<FDependsNode*>(Dependencies, TArrayView<FDependsNode* const>({ &RemapC, &D })))
1276 Вызывает TestTrue(TEXT("RemapLinks.2"), CombinationEquals<FDependsNode*>(Referencers, TArrayView<FDependsNode* const>()))
1278 Вызывает Dependencies.Reset()
1279 Вызывает Referencers.Reset()
1280 Вызывает B.GetDependencies(Dependencies)
1281 Вызывает B.GetReferencers(Referencers)
1282 Вызывает TestTrue(TEXT("RemapLinks.3"), CombinationEquals<FDependsNode*>(Dependencies, TArrayView<FDependsNode* const>({ &RemapC })))
1283 Вызывает TestTrue(TEXT("RemapLinks.4"), CombinationEquals<FDependsNode*>(Referencers, TArrayView<FDependsNode* const>({ &RemapA })))
1285 Вызывает Dependencies.Reset()
1286 Вызывает Referencers.Reset()
1287 Вызывает C.GetDependencies(Dependencies)
1288 Вызывает C.GetReferencers(Referencers)
1289 Вызывает TestTrue(TEXT("RemapLinks.5"), CombinationEquals<FDependsNode*>(Dependencies, TArrayView<FDependsNode* const>()))
1290 Вызывает TestTrue(TEXT("RemapLinks.6"), CombinationEquals<FDependsNode*>(Referencers, TArrayView<FDependsNode* const>({ &RemapA })))
1292 Вызывает Dependencies.Reset()
1293 Вызывает Referencers.Reset()
1294 Вызывает D.GetDependencies(Dependencies)
1295 Вызывает D.GetReferencers(Referencers)
1296 Вызывает TestTrue(TEXT("RemapLinks.7"), CombinationEquals<FDependsNode*>(Dependencies, TArrayView<FDependsNode* const>()))
1297 Вызывает TestTrue(TEXT("RemapLinks.8"), CombinationEquals<FDependsNode*>(Referencers, TArrayView<FDependsNode* const>({ &RemapA })))
1300 Вызывает TestTrue(TEXT("RemapLinks.9"), RemapA.GetConnectionCount() == 0)
1301 Вызывает TestTrue(TEXT("RemapLinks.10"), RemapC.GetConnectionCount() == 0)
1304 Возвращает true
```

<a id="sym-1176494"></a>

## FDependsNodeTest::RunTest::FTestDependency::FTestDependency

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 163 · function

```
FDependsNodeTest::RunTest::FTestDependency::FTestDependency(const FTestDependency & Other,FDependsNode * NewNode)
```

AST · строки 163–165

```
164 Инициализирует — :Node(NewNode), Category(Other.Category), Properties(Other.Properties)
165 Пустое тело функции.
```

<a id="sym-1176495"></a>

## FDependsNodeTest::RunTest::FTestDependency::FTestDependency

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 166 · function

```
FDependsNodeTest::RunTest::FTestDependency::FTestDependency(FDependsNode * InNode,EDependencyCategory InCategory,EDependencyProperty InProperties)
```

AST · строки 166–168

```
167 Инициализирует — :Node(InNode), Category(InCategory), Properties(InProperties)
168 Пустое тело функции.
```

<a id="sym-1176496"></a>

## FDependsNodeTest::RunTest::FTestDependency::operator ==

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 169 · function

```
bool FDependsNodeTest::RunTest::FTestDependency::operator ==(const FTestDependency & Other) const
```

AST · строки 169–172

```
171 Возвращает Node == Other.Node && Category == Other.Category && Properties == Other.Properties
```

<a id="sym-1176497"></a>

## FDependsNodeTest::RunTest::FTestDependency::AsAssetDependency

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 173 · function

```
FAssetDependency FDependsNodeTest::RunTest::FTestDependency::AsAssetDependency() const
```

AST · строки 173–176

```
175 Возвращает FAssetDependency{ Node->GetIdentifier(), Category, Properties }
```

<a id="sym-1176498"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40202

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 242 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40202(FDependsNode* Referencer)
```

Лямбда AST · строки 242–248

```
241 Захват лямбды — [this, &IterateCount, &PointerA]
243 Операция — ++IterateCount
244 Если (Referencer != PointerA)
246   Вызывает AddError(TEXT("IterateReferencers Package, no flags"))
```

<a id="sym-1176499"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40302

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 254 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40302(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 254–273

```
253 Захват лямбды — [this, &IterateCount, &ScratchNodes]
255 Вызывает TestTrue(TEXT("IterateDependencies Package, no flags, Category"), Category == EDependencyCategory::Package)
256 Операция — ++IterateCount
257 Если (Dependency == &ScratchNodes[0])
259   Вызывает TestTrue(TEXT("IterateDependencies Package, no flags"), Properties == (EDependencyProperty::Hard | EDependencyProperty::Game | EDependencyProperty::Build) && !bDuplicate)
261 Иначе
261   Если (Dependency == &ScratchNodes[1])
263     Вызывает TestTrue(TEXT("IterateDependencies Package, no flags"), Properties == EDependencyProperty::Hard && !bDuplicate)
265   Иначе
265     Если (Dependency == &ScratchNodes[2])
267       Вызывает TestTrue(TEXT("IterateDependencies Package, no flags"), Properties == EDependencyProperty::None && !bDuplicate)
269     Иначе
271       Вызывает AddError(TEXT("IterateDependencies Package, no flags"))
```

<a id="sym-1176500"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40402

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 297 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40402(FDependsNode* Referencer)
```

Лямбда AST · строки 297–303

```
296 Захват лямбды — [this, &IterateCount, PointerA]
298 Операция — ++IterateCount
299 Если (Referencer != PointerA)
301   Вызывает AddError(TEXT("IterateReferencers Package, Hard, matching"))
```

<a id="sym-1176501"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40502

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 313 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40502(FDependsNode* Referencer)
```

Лямбда AST · строки 313–319

```
312 Захват лямбды — [this, &IterateCount, PointerA]
314 Операция — ++IterateCount
315 Если (Referencer != PointerA)
317   Вызывает AddError(TEXT("IterateReferencers Package, Hard, nonmatching"))
```

<a id="sym-1176502"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40602

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 325 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40602(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 325–340

```
324 Захват лямбды — [this, &IterateCount, &ScratchNodes]
326 Вызывает TestTrue(TEXT("IterateDependencies Package, Hard, Category"), Category == EDependencyCategory::Package)
327 Операция — ++IterateCount
328 Если (Dependency == &ScratchNodes[0])
330   Вызывает TestTrue(TEXT("IterateDependencies Package, Hard"), Properties == (EDependencyProperty::Hard | EDependencyProperty::Game | EDependencyProperty::Build) && !bDuplicate)
332 Иначе
332   Если (Dependency == &ScratchNodes[1])
334     Вызывает TestTrue(TEXT("IterateDependencies Package, Hard"), Properties == EDependencyProperty::Hard && !bDuplicate)
336   Иначе
338     Вызывает AddError(TEXT("IterateDependencies Package, Hard"))
```

<a id="sym-1176503"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40702

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 364 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40702(FDependsNode* Referencer)
```

Лямбда AST · строки 364–370

```
363 Захват лямбды — [this, &IterateCount, PointerA]
365 Операция — ++IterateCount
366 Если (Referencer != PointerA)
368   Вызывает AddError(TEXT("IterateReferencers Package, Soft, matching"))
```

<a id="sym-1176504"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40802

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 380 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40802(FDependsNode* Referencer)
```

Лямбда AST · строки 380–386

```
379 Захват лямбды — [this, &IterateCount, PointerA]
381 Операция — ++IterateCount
382 Если (Referencer != PointerA)
384   Вызывает AddError(TEXT("IterateReferencers Package, Soft, nonmatching"))
```

<a id="sym-1176505"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40902

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 392 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40902(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 392–403

```
391 Захват лямбды — [this, &IterateCount, &ScratchNodes]
393 Вызывает TestTrue(TEXT("IterateDependencies Package, Soft, Category"), Category == EDependencyCategory::Package)
394 Операция — ++IterateCount
395 Если (Dependency == &ScratchNodes[2])
397   Вызывает TestTrue(TEXT("IterateDependencies Package, Soft"), Properties == EDependencyProperty::None && !bDuplicate)
399 Иначе
401   Вызывает AddError(TEXT("IterateDependencies Package, Soft"))
```

<a id="sym-1176506"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40a02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 426 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40a02(FDependsNode* Referencer)
```

Лямбда AST · строки 426–432

```
425 Захват лямбды — [this, &IterateCount, PointerA]
427 Операция — ++IterateCount
428 Если (Referencer != PointerA)
430   Вызывает AddError(TEXT("IterateReferencers SearchableName, no flags"))
```

<a id="sym-1176507"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40b02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 437 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40b02(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 437–448

```
436 Захват лямбды — [this, &IterateCount, &ScratchNodes]
438 Вызывает TestTrue(TEXT("IterateDependencies SearchableName Category"), Category == EDependencyCategory::SearchableName)
439 Операция — ++IterateCount
440 Если (Dependency == &ScratchNodes[3])
442   Вызывает TestTrue(TEXT("IterateDependencies SearchableName"), Properties == EDependencyProperty::None && !bDuplicate)
444 Иначе
446   Вызывает AddError(TEXT("IterateDependencies SearchableName"))
```

<a id="sym-1176508"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40c02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 470 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40c02(FDependsNode* Referencer)
```

Лямбда AST · строки 470–476

```
469 Захват лямбды — [this, &IterateCount, PointerA]
471 Операция — ++IterateCount
472 Если (Referencer != PointerA)
474   Вызывает AddError(TEXT("IterateReferencers Manage, no flags"))
```

<a id="sym-1176509"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40d02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 481 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40d02(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 481–500

```
480 Захват лямбды — [this, &IterateCount, &ScratchNodes]
482 Вызывает TestTrue(TEXT("IterateDependencies Manage, no flags, Category"), Category == EDependencyCategory::Manage)
483 Операция — ++IterateCount
484 Если (Dependency == &ScratchNodes[4])
486   Вызывает TestTrue(TEXT("IterateDependencies Manage, no flags"), Properties == (EDependencyProperty::Direct | EDependencyProperty::CookRule) && !bDuplicate)
488 Иначе
488   Если (Dependency == &ScratchNodes[5])
490     Вызывает TestTrue(TEXT("IterateDependencies Manage, no flags"), Properties == EDependencyProperty::Direct && !bDuplicate)
492   Иначе
492     Если (Dependency == &ScratchNodes[6])
494       Вызывает TestTrue(TEXT("IterateDependencies Manage, no flags"), Properties == EDependencyProperty::None && !bDuplicate)
496     Иначе
498       Вызывает AddError(TEXT("IterateDependencies Manage, no flags"))
```

<a id="sym-1176510"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40e02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 523 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40e02(FDependsNode* Referencer)
```

Лямбда AST · строки 523–529

```
522 Захват лямбды — [this, &IterateCount, PointerA]
524 Операция — ++IterateCount
525 Если (Referencer != PointerA)
527   Вызывает AddError(TEXT("IterateReferencers Manage, Direct, matching"))
```

<a id="sym-1176511"></a>

## FDependsNodeTest::RunTest::__anon69e7ada40f02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 539 · function

```
FDependsNodeTest::RunTest::__anon69e7ada40f02(FDependsNode* Referencer)
```

Лямбда AST · строки 539–545

```
538 Захват лямбды — [this, &IterateCount, PointerA]
540 Операция — ++IterateCount
541 Если (Referencer != PointerA)
543   Вызывает AddError(TEXT("IterateReferencers Manage, Direct, nonmatching"))
```

<a id="sym-1176512"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41002

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 550 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41002(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 550–565

```
549 Захват лямбды — [this, &IterateCount, &ScratchNodes]
551 Вызывает TestTrue(TEXT("IterateDependencies Manage, Direct, Category"), Category == EDependencyCategory::Manage)
552 Операция — ++IterateCount
553 Если (Dependency == &ScratchNodes[4])
555   Вызывает TestTrue(TEXT("IterateDependencies Manage, Direct"), Properties == (EDependencyProperty::Direct | EDependencyProperty::CookRule) && !bDuplicate)
557 Иначе
557   Если (Dependency == &ScratchNodes[5])
559     Вызывает TestTrue(TEXT("IterateDependencies Manage, Direct"), Properties == EDependencyProperty::Direct && !bDuplicate)
561   Иначе
563     Вызывает AddError(TEXT("IterateDependencies Manage, Direct"))
```

<a id="sym-1176513"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41102

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 588 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41102(FDependsNode* Referencer)
```

Лямбда AST · строки 588–594

```
587 Захват лямбды — [this, &IterateCount, PointerA]
589 Операция — ++IterateCount
590 Если (Referencer != PointerA)
592   Вызывает AddError(TEXT("IterateReferencers Manage, Indirect, matching"))
```

<a id="sym-1176514"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41202

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 604 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41202(FDependsNode* Referencer)
```

Лямбда AST · строки 604–610

```
603 Захват лямбды — [this, &IterateCount, PointerA]
605 Операция — ++IterateCount
606 Если (Referencer != PointerA)
608   Вызывает AddError(TEXT("IterateReferencers Manage, Indirect, nonmatching"))
```

<a id="sym-1176515"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41302

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 615 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41302(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 615–626

```
614 Захват лямбды — [this, &IterateCount, &ScratchNodes]
616 Вызывает TestTrue(TEXT("IterateDependencies Manage, Indirect, Category"), Category == EDependencyCategory::Manage)
617 Операция — ++IterateCount
618 Если (Dependency == &ScratchNodes[6])
620   Вызывает TestTrue(TEXT("IterateDependencies Manage, Indirect"), Properties == EDependencyProperty::None && !bDuplicate)
622 Иначе
624   Вызывает AddError(TEXT("IterateDependencies Manage, Indirect"))
```

<a id="sym-1176516"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41402

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 697 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41402(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 697–699

```
696 Захват лямбды — [&IterationIndex]
698 Операция — ++IterationIndex
```

<a id="sym-1176517"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41502

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 726 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41502(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 726–729

```
725 Захват лямбды — [&IterationIndex, &DuplicateCount]
727 Операция — ++IterationIndex
728 Обновляет DuplicateCount операцией += с bDuplicate != 0
```

<a id="sym-1176518"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41602

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 763 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41602(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 763–770

```
762 Захват лямбды — [this, &B, &IterationIndex, &bHasGame, &bHasHard]
764 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners only two elements"), IterationIndex < 2)
765 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners expected values"), Dependency == &B && Category == EDependencyCategory::Package && (Properties == EDependencyProperty::Game || Properties == EDependencyProperty::Hard))
766 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners bDuplicate is set correctly"), IterationIndex == 0 || bDuplicate)
767 Записывает в bHasGame значение bHasGame || Properties == EDependencyProperty::Game
768 Записывает в bHasHard значение bHasHard || Properties == EDependencyProperty::Hard
769 Операция — IterationIndex++
```

<a id="sym-1176519"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41702

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 777 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41702(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 777–784

```
776 Захват лямбды — [this, &B, &IterationIndex, &bHasGame, &bHasHard]
778 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners, node-specific, only two elements"), IterationIndex < 2)
779 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners, node-specific, expected values"), Dependency == &B && Category == EDependencyCategory::Package && (Properties == EDependencyProperty::Game || Properties == EDependencyProperty::Hard))
780 Вызывает TestTrue(TEXT("IterateOverDependencies two property corners, node-specific, bDuplicate is set correctly"), IterationIndex == 0 || bDuplicate)
781 Записывает в bHasGame значение bHasGame || Properties == EDependencyProperty::Game
782 Записывает в bHasHard значение bHasHard || Properties == EDependencyProperty::Hard
783 Операция — IterationIndex++
```

<a id="sym-1176520"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41802

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 805 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41802(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 805–810

```
804 Захват лямбды — [this, &B, &IterationIndex]
806 Вызывает TestTrue(TEXT("IterateOverDependencies redundant corner only one element"), IterationIndex < 1)
807 Вызывает TestTrue(TEXT("IterateOverDependencies redundant corner expected values"), Dependency == &B && Category == EDependencyCategory::Package && (Properties == (EDependencyProperty::Game | EDependencyProperty::Hard)))
808 Вызывает TestTrue(TEXT("IterateOverDependencies redundant corner bDuplicate is set correctly"), IterationIndex == 0 || bDuplicate)
809 Операция — IterationIndex++
```

<a id="sym-1176521"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41902

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 827 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41902(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 827–833

```
826 Захват лямбды — [this, &B, &IterationIndex, &bHasGame, &bHasHard]
828 Вызывает TestTrue(TEXT("AddPackageDependencySet only two elements"), IterationIndex < 2)
829 Вызывает TestTrue(TEXT("AddPackageDependencySets expected values"), Dependency == &B && Category == EDependencyCategory::Package && (Properties == EDependencyProperty::Game || Properties == EDependencyProperty::Hard))
830 Записывает в bHasGame значение bHasGame || Properties == EDependencyProperty::Game
831 Записывает в bHasHard значение bHasHard || Properties == EDependencyProperty::Hard
832 Операция — IterationIndex++
```

<a id="sym-1176522"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41a02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 847 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41a02(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 847–849

```
846 Захват лямбды — [&IterationIndex]
848 Операция — ++IterationIndex
```

<a id="sym-1176523"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41b02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 858 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41b02(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 858–860

```
857 Захват лямбды — [&IterationIndex]
859 Операция — ++IterationIndex
```

<a id="sym-1176524"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41c02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 866 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41c02(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 866–869

```
865 Захват лямбды — [this, &IterationIndex]
867 Вызывает TestTrue(TEXT("ClearDependencies partial, removed Package"), Category != EDependencyCategory::Package)
868 Операция — ++IterationIndex
```

<a id="sym-1176525"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41d02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 875 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41d02(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 875–878

```
874 Захват лямбды — [this, &IterationIndex]
876 Вызывает TestTrue(TEXT("ClearDependencies partial, removed Package+Manage"), Category != EDependencyCategory::Package && Category != EDependencyCategory::Manage)
877 Операция — ++IterationIndex
```

<a id="sym-1176526"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41e02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 884 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41e02(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 884–886

```
883 Захват лямбды — [this, &IterationIndex]
885 Операция — ++IterationIndex
```

<a id="sym-1176527"></a>

## FDependsNodeTest::RunTest::__anon69e7ada41f02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 921 · function

```
FDependsNodeTest::RunTest::__anon69e7ada41f02(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 921–924

```
920 Захват лямбды — [this, &IterationIndex]
922 Вызывает TestTrue(TEXT("RemoveManageReferencesToNode removed the manage dependency"), Category != EDependencyCategory::Manage)
923 Операция — ++IterationIndex
```

<a id="sym-1176528"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42002

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 933 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42002(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 933–935

```
932 Захват лямбды — [this, &IterationIndex]
934 Операция — ++IterationIndex
```

<a id="sym-1176529"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42102

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 979 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42102(int NodeIndex)
```

Лямбда AST · строки 979–985

```
978 Захват лямбды — [&LinkHaver, PackageProperties, ManageProperties, &LinkNodes]
980 Объявляет — FDependsNode* LinkNode = &LinkNodes[NodeIndex];
981 Вызывает LinkHaver.AddReferencer(LinkNode)
982 Вызывает LinkHaver.AddDependency(LinkNode, EDependencyCategory::Package, PackageProperties[NodeIndex])
983 Вызывает LinkHaver.AddDependency(LinkNode, EDependencyCategory::SearchableName, EDependencyProperty::None)
984 Вызывает LinkHaver.AddDependency(LinkNode, EDependencyCategory::Manage, ManageProperties[NodeIndex])
```

<a id="sym-1176530"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42202

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 986 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42202(const FDependsNode* Existing)
```

Лямбда AST · строки 986–986

```
986 Захват лямбды — [&LinkNodes]
986 Возвращает UE_PTRDIFF_TO_INT32(Existing - &LinkNodes[0])
```

<a id="sym-1176531"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42302

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 1023 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42302(const FDependsNode* ExistingNode)
```

Лямбда AST · строки 1023–1026

```
1022 Захват лямбды — [FirstRemove, SecondRemove, &LinkNodes, &GetNodeIndex]
1024 Объявляет — int NodeIndex = GetNodeIndex(ExistingNode);
1025 Возвращает NodeIndex == FirstRemove || NodeIndex == SecondRemove
```

<a id="sym-1176532"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42402

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 1038 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42402(const FDependsNode* ExistingLink)
```

Лямбда AST · строки 1038–1041

```
1037 Захват лямбды — [this, &ShouldRemove, &Count]
1039 Вызывает TestTrue(TEXT("RemoveLinks removes all requested referencers"), !ShouldRemove(ExistingLink))
1040 Операция — ++Count
```

<a id="sym-1176533"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42502

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 1048 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42502(const FDependsNode* ExistingLink, EDependencyCategory ExistingCategory, EDependencyProperty ExistingProperty, bool bIsDuplicate)
```

Лямбда AST · строки 1048–1058

```
1047 Захват лямбды — [this, &ShouldRemove, &GetNodeIndex, Category, &Count, &PackageProperties, &ManageProperties]
1049 Вызывает TestTrue(TEXT("RemoveLinks removes all requested referencers"), !ShouldRemove(ExistingLink))
1050 Объявляет — EDependencyProperty* Properties = nullptr;
1051 Если (Category == EDependencyCategory::Package)
1051   Записывает в Properties значение PackageProperties
1052 Иначе
1052   Если (Category == EDependencyCategory::Manage)
1052     Записывает в Properties значение ManageProperties
1053 Если (Properties)
1055   Вызывает TestTrue(TEXT("RemoveLinks keeps the proper properties"), ExistingProperty == Properties[GetNodeIndex(ExistingLink)])
1057 Операция — ++Count
```

<a id="sym-1176534"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42602

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 1110 · function

```
int32 FDependsNodeTest::RunTest::__anon69e7ada42602(FDependsNode* DependsNode, bool bAsReferencer)
```

Лямбда AST · строки 1110–1117

```
1109 Захват лямбды — [&A, &B, KeepNode2]
1111 Если (DependsNode == &A)
1111   Возвращает 0
1112 Если (KeepNode2 == EKeepNode2::KeepAlways || KeepNode2 == EKeepNode2::KeepSaveButNotLoad)
1114   Если (DependsNode == &B)
1114     Возвращает 1
1116 Возвращает -1
```

<a id="sym-1176535"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42702

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 1121 · function

```
FDependsNode * FDependsNodeTest::RunTest::__anon69e7ada42702(int32 Index)
```

Лямбда AST · строки 1121–1128

```
1120 Захват лямбды — [&LoadedA, &LoadedB, KeepNode2]
1122 Если (Index == 0)
1122   Возвращает &LoadedA
1123 Если (KeepNode2 == EKeepNode2::KeepAlways)
1125   Если (Index == 1)
1125     Возвращает &LoadedB
1127 Возвращает nullptr
```

<a id="sym-1176536"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42802

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 1158 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42802(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 1158–1165

```
1157 Захват лямбды — [this, &AIterationIndex, &bHasPackage, &bHasManage, &bHasName, &LoadedB]
1159 Записывает в bHasPackage значение bHasPackage || Category == EDependencyCategory::Package
1160 Записывает в bHasName значение bHasName || Category == EDependencyCategory::SearchableName
1161 Записывает в bHasManage значение bHasManage || Category == EDependencyCategory::Manage
1162 Вызывает TestTrue(TEXT("Serialize - ADependencies - Category one at a time"), Category == EDependencyCategory::Package || Category == EDependencyCategory::SearchableName || Category == EDependencyCategory::Manage)
1163 Вызывает TestTrue(TEXT("Serialize - ADependencies - Expected values"), Dependency == &LoadedB && Properties == EDependencyProperty::None)
1164 Операция — ++AIterationIndex
```

<a id="sym-1176537"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42902

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 1172 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42902(FDependsNode* Dependency, EDependencyCategory Category, EDependencyProperty Properties, bool bDuplicate)
```

Лямбда AST · строки 1172–1174

```
1171 Захват лямбды — [&BIterationIndex]
1173 Операция — ++BIterationIndex
```

<a id="sym-1176538"></a>

## FDependsNodeTest::RunTest::__anon69e7ada42a02

Source/Runtime/AssetRegistry/Private/DependsNodeTest.cpp, строка 1251 · function

```
FDependsNodeTest::RunTest::__anon69e7ada42a02(FDependsNode* Target)
```

Лямбда AST · строки 1251–1265

```
1250 Захват лямбды — [&A, &B, &C, &RemapA, &RemapC]
1252 Если (Target == &A)
1254   Возвращает &RemapA
1256 Если (Target == &B)
1258   Возвращает (FDependsNode*)nullptr
1260 Если (Target == &C)
1262   Возвращает &RemapC
1264 Возвращает Target
```

<a id="sym-1176539"></a>

## operator <<

Source/Runtime/AssetRegistry/Private/DiskCachedAssetData.h, строка 20 · prototype

```
FArchive & operator <<(FArchive & Ar,UE::AssetRegistry::Private::EOptionalBool & Value)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176545)

<a id="sym-1176540"></a>

## BoolToOptionalBool

Source/Runtime/AssetRegistry/Private/DiskCachedAssetData.h, строка 21 · prototype

```
UE::AssetRegistry::Private::EOptionalBool BoolToOptionalBool(bool bValue)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176546)

<a id="sym-1176541"></a>

## FDiskCachedAssetData::FDiskCachedAssetData

Source/Runtime/AssetRegistry/Private/DiskCachedAssetData.h, строка 33 · function

```
FDiskCachedAssetData::FDiskCachedAssetData()
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-1176542"></a>

## FDiskCachedAssetData::FDiskCachedAssetData

Source/Runtime/AssetRegistry/Private/DiskCachedAssetData.h, строка 36 · function

```
FDiskCachedAssetData::FDiskCachedAssetData(const FDateTime & InModificationTime,const FDateTime & InLastSeen,FName InExtension)
```

AST · строки 36–40

```
37 Инициализирует — : ModificationTime(InModificationTime) , LastGatheredTime(InLastSeen) , Extension(InExtension)
40 Пустое тело функции.
```

<a id="sym-1176543"></a>

## FDiskCachedAssetData::SerializeForCache

Source/Runtime/AssetRegistry/Private/DiskCachedAssetData.h, строка 47 · function

```
void FDiskCachedAssetData::SerializeForCache(Archive && Ar)
```

AST · строки 47–68

```
49 Операция — Ar << ModificationTime
50 Операция — Ar << LastGatheredTime
51 Операция — Ar << Extension
52 Операция — Ar << HasMarkOfTheWeb
54 Объявляет — int32 AssetDataCount = AssetDataList.Num();
55 Операция — Ar << AssetDataCount
57 Если (Ar.IsLoading())
59   Вызывает AssetDataList.SetNum(AssetDataCount)
62 Цикл — for (int32 i = 0; i < AssetDataCount; i++)
64   Вызывает AssetDataList[i].SerializeForCache(Ar)
67 Вызывает DependencyData.SerializeForCache(Ar)
```

<a id="sym-1176544"></a>

## FDiskCachedAssetData::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/DiskCachedAssetData.h, строка 71 · function

```
SIZE_T FDiskCachedAssetData::GetAllocatedSize() const
```

AST · строки 71–77

```
73 Объявляет — SIZE_T Result = 0;
74 Обновляет Result операцией += с AssetDataList.GetAllocatedSize()
75 Обновляет Result операцией += с DependencyData.GetAllocatedSize()
76 Возвращает Result
```

<a id="sym-1176545"></a>

## operator <<

Source/Runtime/AssetRegistry/Private/DiskCachedAssetData.h, строка 80 · function

```
FArchive & operator <<(FArchive & Ar,UE::AssetRegistry::Private::EOptionalBool & Value)
```

Границы Ctags · строки 80–90

```
82 Объявляет — using namespace UE::AssetRegistry::Private;
83 Объявляет — uint8 ValueInt = static_cast<uint8>(Value);
84 Операция — Ar << ValueInt
85 Если (Ar.IsLoading())
87   Записывает в Value значение ValueInt <= (uint8)EOptionalBool::Max ? (EOptionalBool)ValueInt : EOptionalBool::Unset
89 Возвращает Ar
```

<a id="sym-1176546"></a>

## BoolToOptionalBool

Source/Runtime/AssetRegistry/Private/DiskCachedAssetData.h, строка 92 · function

```
UE::AssetRegistry::Private::EOptionalBool BoolToOptionalBool(bool bValue)
```

AST · строки 92–96

```
94 Объявляет — using namespace UE::AssetRegistry::Private;
95 Возвращает bValue ? EOptionalBool::True : EOptionalBool::False
```

<a id="sym-1176547"></a>

## FNameTableErrorArchive::FNameTableErrorArchive

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 13 · function

```
FNameTableErrorArchive::FNameTableErrorArchive()
```

Передаёт управление SetError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SetError()
```

<a id="sym-1176548"></a>

## FNameTableArchiveReader::FNameTableArchiveReader

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 20 · function

```
FNameTableArchiveReader::FNameTableArchiveReader(FArchive & WrappedArchive)
```

AST · строки 20–31

```
21 Инициализирует — : FArchive() , ProxyAr(&WrappedArchive)
24 Вызывает this->SetIsLoading(true)
26 Если (!SerializeNameMap())
28   Записывает в ProxyAr значение &GNameTableErrorArchive
29   Вызывает SetError()
```

<a id="sym-1176549"></a>

## FNameTableArchiveReader::SerializeNameMap

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 33 · function

```
bool FNameTableArchiveReader::SerializeNameMap()
```

AST · строки 33–77

```
35 Объявляет — int64 NameOffset = 0;
36 Операция — *this << NameOffset
38 Если (NameOffset > TotalSize())
41   Возвращает false
44 Если ( NameOffset > 0 )
46   Объявляет — int64 OriginalOffset = Tell();
47   Вызывает ProxyAr->Seek( NameOffset )
49   Объявляет — int32 NameCount = 0;
50   Операция — *this << NameCount
51   Если (IsError() || NameCount < 0)
53     Возвращает false
56   Объявляет — const int32 MinFNameEntrySize = sizeof(int32);
57   Объявляет — const int64 MaxReservation = ((TotalSize() - Tell()) / MinFNameEntrySize);
58   Вызывает NameMap.Reserve((int32)FMath::Min<int64>(NameCount, MaxReservation))
59   Цикл — for ( int32 NameMapIdx = 0; NameMapIdx < NameCount; ++NameMapIdx )
62     Объявляет — FNameEntrySerialized NameEntry(ENAME_LinkerConstructor);
63     Операция — *this << NameEntry
65     Если (IsError())
67       Возвращает false
70     Вызывает NameMap.Add(FName(NameEntry).GetDisplayIndex())
73   Вызывает ProxyAr->Seek(OriginalOffset)
76 Возвращает true
```

<a id="sym-1176550"></a>

## FNameTableArchiveReader::Serialize

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 79 · function

```
void FNameTableArchiveReader::Serialize(void * V,int64 Length)
```

AST · строки 79–88

```
81 Вызывает ProxyAr->Serialize(V, Length)
83 Если (ProxyAr->IsError())
85   Записывает в ProxyAr значение &GNameTableErrorArchive
86   Вызывает SetError()
```

<a id="sym-1176551"></a>

## FNameTableArchiveReader::Precache

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 90 · function

```
bool FNameTableArchiveReader::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

AST · строки 90–98

```
92 Если (!IsError())
94   Возвращает ProxyAr->Precache(PrecacheOffset, PrecacheSize)
97 Возвращает false
```

<a id="sym-1176552"></a>

## FNameTableArchiveReader::Seek

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 100 · function

```
void FNameTableArchiveReader::Seek(int64 InPos)
```

AST · строки 100–106

```
102 Если (!IsError())
104   Вызывает ProxyAr->Seek(InPos)
```

<a id="sym-1176553"></a>

## FNameTableArchiveReader::Tell

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 108 · function

```
int64 FNameTableArchiveReader::Tell()
```

Возвращает результат ProxyAr->Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает ProxyAr->Tell()
```

<a id="sym-1176554"></a>

## FNameTableArchiveReader::TotalSize

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 113 · function

```
int64 FNameTableArchiveReader::TotalSize()
```

Возвращает результат ProxyAr->TotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает ProxyAr->TotalSize()
```

<a id="sym-1176555"></a>

## FNameTableArchiveReader::GetCustomVersions

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 118 · function

```
const FCustomVersionContainer & FNameTableArchiveReader::GetCustomVersions() const
```

Возвращает результат ProxyAr->GetCustomVersions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–121

```
120 Возвращает ProxyAr->GetCustomVersions()
```

<a id="sym-1176556"></a>

## FNameTableArchiveReader::SetCustomVersions

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 123 · function

```
void FNameTableArchiveReader::SetCustomVersions(const FCustomVersionContainer & NewVersions)
```

Передаёт управление ProxyAr->SetCustomVersions с аргументами NewVersions. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает ProxyAr->SetCustomVersions(NewVersions)
```

<a id="sym-1176557"></a>

## FNameTableArchiveReader::ResetCustomVersions

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 128 · function

```
void FNameTableArchiveReader::ResetCustomVersions()
```

Передаёт управление ProxyAr->ResetCustomVersions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает ProxyAr->ResetCustomVersions()
```

<a id="sym-1176558"></a>

## FNameTableArchiveReader::operator <<

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 133 · function

```
FArchive & FNameTableArchiveReader::operator <<(FName & OutName)
```

Границы Ctags · строки 133–159

```
135 Объявляет — int32 NameIndex;
136 Объявляет — FArchive& Ar = *this;
137 Операция — Ar << NameIndex
139 Если (NameMap.IsValidIndex(NameIndex))
141   Объявляет — FNameEntryId MappedName = NameMap[NameIndex];
143   Объявляет — int32 Number;
144   Операция — Ar << Number
146   Записывает в OutName значение FName::CreateFromDisplayId(MappedName, MappedName ? Number : 0)
148 Иначе
150   Вызывает UE_LOGF(LogAssetRegistry, Error, "Bad name index reading cache %i/%i", NameIndex, NameMap.Num())
152   Записывает в ProxyAr значение &GNameTableErrorArchive
153   Вызывает SetError()
155   Записывает в OutName значение FName()
158 Возвращает *this
```

<a id="sym-1176559"></a>

## FNameTableArchiveReader::SerializeTagsAndBundles

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 161 · function

```
void FNameTableArchiveReader::SerializeTagsAndBundles(FAssetData & Out)
```

AST · строки 161–166

```
163 Объявляет — FAssetDataTagMap Map;
164 Операция — *this << Map
165 Вызывает Out.SetTagsAndAssetBundles(MoveTemp(Map))
```

<a id="sym-1176560"></a>

## FNameTableArchiveReader::SerializeTagsAndBundlesOldVersion

Source/Runtime/AssetRegistry/Private/NameTableArchive.cpp, строка 168 · function

```
void FNameTableArchiveReader::SerializeTagsAndBundlesOldVersion(FAssetData & Out,int32 Version)
```

AST · строки 168–173

```
170 Объявляет — FAssetDataTagMap Map;
171 Операция — *this << Map
172 Вызывает Out.SetTagsAndAssetBundles(MoveTemp(Map))
```

<a id="sym-1176561"></a>

## FNameTableArchiveReader::FNameTableArchiveReader

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 20 · prototype

```
FNameTableArchiveReader::FNameTableArchiveReader(FArchive & WrappedArchive)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176548)

Комментарий исходника

```
Create a reader that wraps around an existing archive. Existing archive must support seek
```

<a id="sym-1176562"></a>

## FNameTableArchiveReader::Serialize

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 23 · prototype

```
void FNameTableArchiveReader::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176550)

Комментарий исходника

```
Farchive implementation to redirect requests to the wrapped archive
```

<a id="sym-1176563"></a>

## FNameTableArchiveReader::Precache

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 24 · prototype

```
bool FNameTableArchiveReader::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176551)

<a id="sym-1176564"></a>

## FNameTableArchiveReader::Seek

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 25 · prototype

```
void FNameTableArchiveReader::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176552)

<a id="sym-1176565"></a>

## FNameTableArchiveReader::Tell

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 26 · prototype

```
int64 FNameTableArchiveReader::Tell()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176553)

<a id="sym-1176566"></a>

## FNameTableArchiveReader::TotalSize

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 27 · prototype

```
int64 FNameTableArchiveReader::TotalSize()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176554)

<a id="sym-1176567"></a>

## FNameTableArchiveReader::GetCustomVersions

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 28 · prototype

```
const FCustomVersionContainer & FNameTableArchiveReader::GetCustomVersions() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176555)

<a id="sym-1176568"></a>

## FNameTableArchiveReader::SetCustomVersions

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 29 · prototype

```
void FNameTableArchiveReader::SetCustomVersions(const FCustomVersionContainer & NewVersions)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176556)

<a id="sym-1176569"></a>

## FNameTableArchiveReader::ResetCustomVersions

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 30 · prototype

```
void FNameTableArchiveReader::ResetCustomVersions()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176557)

<a id="sym-1176570"></a>

## FNameTableArchiveReader::operator <<

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 31 · prototype

```
FArchive & FNameTableArchiveReader::operator <<(FName & Name)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176558)

<a id="sym-1176571"></a>

## FNameTableArchiveReader::SerializeTagsAndBundles

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 33 · prototype

```
void FNameTableArchiveReader::SerializeTagsAndBundles(FAssetData & Out)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176559)

<a id="sym-1176572"></a>

## FNameTableArchiveReader::SerializeTagsAndBundlesOldVersion

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 34 · prototype

```
void FNameTableArchiveReader::SerializeTagsAndBundlesOldVersion(FAssetData & Out,int32 Version)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176560)

<a id="sym-1176573"></a>

## FNameTableArchiveReader::SerializeNameMap

Source/Runtime/AssetRegistry/Private/NameTableArchive.h, строка 38 · prototype

```
bool FNameTableArchiveReader::SerializeNameMap()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176549)

Комментарий исходника

```
Serializers for different package maps
```

<a id="sym-1176574"></a>

## FNonBufferingReadOnlyArchive::FNonBufferingReadOnlyArchive

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 12 · function

```
FNonBufferingReadOnlyArchive::FNonBufferingReadOnlyArchive(int64 InBufferSize,uint32 InFlags)
```

AST · строки 12–28

```
13 Инициализирует — : Filename() , Size(0) , Pos(0) , BufferBase(0) , Handle() , Flags(InFlags)
22 Записывает в BufferReadAlignment значение FPlatformMemory::GetConstants().BinnedPageSize
23 Вызывает check(FMath::IsPowerOfTwo(BufferReadAlignment))
24 Записывает в BufferSize значение FMath::Max(InBufferSize, BufferReadAlignment)
25 Вызывает check(FMath::IsPowerOfTwo(BufferSize))
26 Записывает в Buffer значение (uint8*) FPlatformMemory::BinnedAllocFromOS(BufferSize)
27 Вызывает check(Buffer)
```

<a id="sym-1176575"></a>

## FNonBufferingReadOnlyArchive::~FNonBufferingReadOnlyArchive

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 30 · function

```
FNonBufferingReadOnlyArchive::~FNonBufferingReadOnlyArchive()
```

AST · строки 30–34

```
32 Вызывает Close()
33 Вызывает FPlatformMemory::BinnedFreeToOS(Buffer, BufferSize)
```

<a id="sym-1176576"></a>

## FNonBufferingReadOnlyArchive::Seek

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 36 · function

```
void FNonBufferingReadOnlyArchive::Seek(int64 InPos)
```

AST · строки 36–44

```
38 Вызывает checkf(InPos >= 0, TEXT("Attempted to seek to a negative location (%lld/%lld), file: %s. The file is most likely corrupt."), InPos, Size, *Filename)
39 Вызывает checkf(InPos <= Size, TEXT("Attempted to seek past the end of file (%lld/%lld), file: %s. The file is most likely corrupt."), InPos, Size, *Filename)
43 Записывает в Pos значение InPos
```

<a id="sym-1176577"></a>

## FNonBufferingReadOnlyArchive::ReadLowLevel

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 46 · function

```
void FNonBufferingReadOnlyArchive::ReadLowLevel(uint8 * Dest,int64 CountToRead,int64 & OutBytesRead)
```

AST · строки 46–57

```
48 Объявляет — int64 StartPos = Handle->Tell();
49 Если (Handle->Read(Dest, CountToRead))
51   Записывает в OutBytesRead значение Handle->Tell() - StartPos
53 Иначе
55   Записывает в OutBytesRead значение 0
```

<a id="sym-1176578"></a>

## FNonBufferingReadOnlyArchive::SeekLowLevel

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 59 · function

```
bool FNonBufferingReadOnlyArchive::SeekLowLevel(int64 InPos)
```

Возвращает результат Handle->Seek с аргументами InPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Handle->Seek(InPos)
```

<a id="sym-1176579"></a>

## FNonBufferingReadOnlyArchive::OpenFileLowLevel

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 64 · function

```
void FNonBufferingReadOnlyArchive::OpenFileLowLevel(const TCHAR * InFilename)
```

AST · строки 64–78

```
66 Вызывает Close()
68 Объявляет — FFileOpenResult FileResult = FPlatformFileManager::Get().GetPlatformFile().OpenReadNoBuffering(InFilename, IPlatformFile::EOpenReadFlags::NoBuffering);
69 Если (!FileResult.HasError())
71   Записывает в Handle значение FileResult.StealValue()
73 Иначе
75   Вызывает UE_CLOGF(!IsSilent(), LogAssetRegistry, Warning, "OpenFile failed: File:%ls, Error:%ls", InFilename, *FileResult.StealError().GetMessage())
```

<a id="sym-1176580"></a>

## FNonBufferingReadOnlyArchive::CloseLowLevel

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 80 · function

```
void FNonBufferingReadOnlyArchive::CloseLowLevel()
```

Передаёт управление Handle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Handle.Reset()
```

<a id="sym-1176581"></a>

## FNonBufferingReadOnlyArchive::Close

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 85 · function

```
bool FNonBufferingReadOnlyArchive::Close()
```

AST · строки 85–89

```
87 Вызывает CloseLowLevel()
88 Возвращает !IsError()
```

<a id="sym-1176582"></a>

## FNonBufferingReadOnlyArchive::Precache

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 91 · function

```
bool FNonBufferingReadOnlyArchive::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

AST · строки 91–101

```
95 Если (PrecacheSize < 0)
97   Возвращает true
99 Вызывает InternalPrecache(PrecacheOffset, PrecacheSize)
100 Возвращает true
```

<a id="sym-1176583"></a>

## FNonBufferingReadOnlyArchive::OpenFile

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 103 · function

```
bool FNonBufferingReadOnlyArchive::OpenFile(const TCHAR * InFilename)
```

AST · строки 103–120

```
105 Вызывает OpenFileLowLevel(InFilename)
106 Если (!Handle.IsValid())
108   Возвращает false
110 Записывает в Size значение Handle->Size()
111 Записывает в Filename значение InFilename
112 Записывает в Pos значение 0
115 Записывает в BufferBase значение -(BufferSize + 1)
117 Вызывает this->SetIsLoading(true)
118 Вызывает this->SetIsPersistent(true)
119 Возвращает true
```

<a id="sym-1176584"></a>

## FNonBufferingReadOnlyArchive::InternalPrecache

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 122 · function

```
bool FNonBufferingReadOnlyArchive::InternalPrecache(int64 PrecacheOffset,int64 PrecacheSize)
```

AST · строки 122–165

```
124 Вызывает check(Buffer)
127 Если (Pos != PrecacheOffset)
130   Возвращает BufferBase <= PrecacheOffset && PrecacheOffset < BufferBase + BufferSize
133 Объявляет — bool bPosWithinBuffer = BufferBase <= Pos && Pos < BufferBase + BufferSize;
134 Объявляет — int64 ReadCount = BufferSize;
135 Если (bPosWithinBuffer)
138   Возвращает true
142 Записывает в BufferBase значение AlignDown(Pos, BufferReadAlignment)
143 Если (BufferBase + ReadCount < Pos)
145   Вызывает UE_CLOGF(!IsSilent(), LogAssetRegistry, Warning, "Buffer is not large enough to satisfy the requested read. BufferBase=%lld BufferSize=%lld BufferReadAlignment=%lld ReadCount=%lld Pos=%lld", BufferBase, BufferSize, BufferReadAlignment, ReadCount, Pos)
147   Возвращает false
150 Объявляет — int64 Count = 0;
151 Вызывает SeekLowLevel(BufferBase)
152 Вызывает ReadLowLevel(Buffer, ReadCount, Count)
154 Если (Count != ReadCount && Count != (Size - BufferBase))
156   Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
157   Объявляет — TCHAR ErrorBuffer[1024];
158   Вызывает UE_CLOGF(!IsSilent(), LogAssetRegistry, Warning, "ReadFile failed: Count=%lld Pos=%lld Size=%lld BufferBase=%lld ReadCount=%lld BufferReadAlignment=%lld LastError=%u: %ls", Count, Pos, Size, BufferBase, ReadCount, BufferReadAlignment, LastError, FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, LastError))
161   Возвращает BufferBase + Count >= Pos
164 Возвращает true
```

<a id="sym-1176585"></a>

## FNonBufferingReadOnlyArchive::Serialize

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.cpp, строка 167 · function

```
void FNonBufferingReadOnlyArchive::Serialize(void * V,int64 Length)
```

AST с фрагментами · строки 167–212

```
169 Если (Pos + Length > Size)
171   Вызывает SetError()
172   Вызывает UE_CLOG(!IsSilent(), LogAssetRegistry, Error, TEXT("Requested read of %" INT64_FMT " bytes when %" INT64_FMT " bytes remain (file=%s, size=%" INT64_FMT ")"), Length, Size - Pos, *Filename, Size)
173   Завершает вызов без значения
176 Объявляет — bool bReadUncached = false;
177 Объявляет — const bool bIsOutsideBufferWindow = (Pos < BufferBase) || (Pos >= (BufferBase + BufferSize));
178 Если (bIsOutsideBufferWindow)
180   Записывает в bReadUncached значение true
183 Цикл с условием — while (Length > 0)
185   Объявляет — int64 Copy = FMath::Min(Length, BufferBase + BufferSize - Pos);
186   Если (Copy <= 0 || bReadUncached)
188     Если (!InternalPrecache(Pos, MAX_int32))
190       Вызывает SetError()
191       Вызывает UE_CLOGF(!IsSilent(), LogAssetRegistry, Warning, "ReadFile failed during precaching for file %ls", *Filename)
192       Завершает вызов без значения
194     Записывает в bReadUncached значение false
195     Записывает в Copy значение FMath::Min(Length, BufferBase + BufferSize - Pos)
196     Если (Copy <= 0)
198       Вызывает SetError()
199       Вызывает UE_CLOGF(!IsSilent(), LogAssetRegistry, Error, "ReadFile beyond EOF %lld+%lld/%lld for file %ls", Pos, Length, Size, *Filename)
202     Если (IsError())
204       Завершает вызов без значения
207   Вызывает FMemory::Memcpy(V, Buffer + Pos - BufferBase, Copy)
208   Обновляет Pos операцией += с Copy
209   Обновляет Length операцией -= с Copy
210   Записывает в V значение (uint8*)V + Copy
```

<a id="sym-1176586"></a>

## FNonBufferingReadOnlyArchive::FNonBufferingReadOnlyArchive

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 20 · prototype

```
FNonBufferingReadOnlyArchive::FNonBufferingReadOnlyArchive(int64 InBufferSize=4096,uint32 InFlags=0)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176574)

<a id="sym-1176587"></a>

## FNonBufferingReadOnlyArchive::~FNonBufferingReadOnlyArchive

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 21 · prototype

```
FNonBufferingReadOnlyArchive::~FNonBufferingReadOnlyArchive()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176575)

<a id="sym-1176588"></a>

## FNonBufferingReadOnlyArchive::Seek

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 24 · prototype

```
void FNonBufferingReadOnlyArchive::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176576)

Комментарий исходника

```
FArchive API
```

<a id="sym-1176589"></a>

## FNonBufferingReadOnlyArchive::Tell

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 25 · function

```
int64 FNonBufferingReadOnlyArchive::Tell()
```

AST · строки 25–28

```
27 Возвращает Pos
```

<a id="sym-1176590"></a>

## FNonBufferingReadOnlyArchive::TotalSize

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 29 · function

```
int64 FNonBufferingReadOnlyArchive::TotalSize()
```

AST · строки 29–32

```
31 Возвращает Size
```

<a id="sym-1176591"></a>

## FNonBufferingReadOnlyArchive::Close

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 33 · prototype

```
bool FNonBufferingReadOnlyArchive::Close()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176581)

<a id="sym-1176592"></a>

## FNonBufferingReadOnlyArchive::Serialize

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 34 · prototype

```
void FNonBufferingReadOnlyArchive::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176585)

<a id="sym-1176593"></a>

## FNonBufferingReadOnlyArchive::GetArchiveName

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 35 · function

```
FString FNonBufferingReadOnlyArchive::GetArchiveName() const
```

AST · строки 35–38

```
37 Возвращает Filename
```

<a id="sym-1176594"></a>

## FNonBufferingReadOnlyArchive::Precache

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 39 · prototype

```
bool FNonBufferingReadOnlyArchive::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176582)

<a id="sym-1176595"></a>

## FNonBufferingReadOnlyArchive::OpenFile

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 43 · prototype

```
bool FNonBufferingReadOnlyArchive::OpenFile(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176583)

Комментарий исходника

```
Open a new file to read with this archive. Any existing open file is closed and the archive is reset.
```

<a id="sym-1176596"></a>

## FNonBufferingReadOnlyArchive::InternalPrecache

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 47 · prototype

```
bool FNonBufferingReadOnlyArchive::InternalPrecache(int64 PrecacheOffset,int64 PrecacheSize)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176584)

Комментарий исходника

```
Populates the internal buffer to read from during Serialize.
```

<a id="sym-1176597"></a>

## FNonBufferingReadOnlyArchive::SeekLowLevel

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 54 · prototype

```
bool FNonBufferingReadOnlyArchive::SeekLowLevel(int64 InPos)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176578)

Комментарий исходника

```
Platform specific seek
@param InPos - Offset from beginning of file to seek to
@return false on failure
```

<a id="sym-1176598"></a>

## FNonBufferingReadOnlyArchive::OpenFileLowLevel

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 57 · prototype

```
void FNonBufferingReadOnlyArchive::OpenFileLowLevel(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176579)

Комментарий исходника

```
Open the file handle
```

<a id="sym-1176599"></a>

## FNonBufferingReadOnlyArchive::CloseLowLevel

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 60 · prototype

```
void FNonBufferingReadOnlyArchive::CloseLowLevel()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176580)

Комментарий исходника

```
Close the file handle *
```

<a id="sym-1176600"></a>

## FNonBufferingReadOnlyArchive::ReadLowLevel

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 63 · prototype

```
void FNonBufferingReadOnlyArchive::ReadLowLevel(uint8 * Dest,int64 CountToRead,int64 & OutBytesRead)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176577)

Комментарий исходника

```
Platform specific read
```

<a id="sym-1176601"></a>

## FNonBufferingReadOnlyArchive::IsSilent

Source/Runtime/AssetRegistry/Private/NonBufferingReadOnlyArchive.h, строка 66 · function

```
bool FNonBufferingReadOnlyArchive::IsSilent() const
```

AST · строки 66–69

```
68 Возвращает !!(Flags & EFileRead::FILEREAD_Silent)
```

<a id="sym-1176602"></a>

## FPackageDependencyData::GetImportPackageName

Source/Runtime/AssetRegistry/Private/PackageDependencyData.cpp, строка 10 · function

```
FName FPackageDependencyData::GetImportPackageName(TConstArrayView<FObjectImport> ImportMap,int32 ImportIndex)
```

AST · строки 10–36

```
12 Цикл — for (int32 NumCycles = 0; NumCycles < ImportMap.Num(); ++NumCycles)
14   Если (!ImportMap.IsValidIndex(ImportIndex))
16     Возвращает NAME_None
18   Объявляет — const FObjectImport& Resource = ImportMap[ImportIndex];
20   Если (Resource.HasPackageName())
22     Возвращает Resource.GetPackageName()
25   Иначе
25     Если (Resource.OuterIndex.IsNull())
27       Возвращает Resource.ObjectName
29   Если (!Resource.OuterIndex.IsImport())
31     Возвращает NAME_None
33   Записывает в ImportIndex значение Resource.OuterIndex.ToImport()
35 Возвращает NAME_None
```

<a id="sym-1176603"></a>

## FSortPackageDependency::operator ()

Source/Runtime/AssetRegistry/Private/PackageDependencyData.cpp, строка 40 · function

```
bool FSortPackageDependency::operator ()(const FPackageDependencyData::FPackageDependency & A,const FPackageDependencyData::FPackageDependency & B) const
```

AST · строки 40–47

```
42 Если (int32 Comparison = A.PackageName.CompareIndexes(B.PackageName))
44   Возвращает Comparison < 0
46 Возвращает static_cast<uint8>(A.Property) < static_cast<uint8>(B.Property)
```

<a id="sym-1176604"></a>

## FPackageDependencyData::LoadDependenciesFromPackageHeader

Source/Runtime/AssetRegistry/Private/PackageDependencyData.cpp, строка 50 · function

```
void FPackageDependencyData::LoadDependenciesFromPackageHeader(FName SourcePackageName,TConstArrayView<FObjectImport> ImportMap,TArray<FName> & SoftPackageReferenceList,TMap<FPackageIndex,TArray<FName>> & SearchableNames,TBitArray<> & ImportUsedInGame,TBitArray<> & SoftPackageUsedInGame,TArray<TPair<FName,UE::AssetRegistry::EExtraDependencyFlags>> & ExtraPackageDependencies)
```

AST · строки 50–186

```
55 Объявляет — using namespace UE::AssetRegistry;
65 Объявляет — FStringView ExternalActorFolder(FPackagePath::GetExternalActorsFolderName());
66 Объявляет — TStringBuilder<FName::StringBufferSize> SourceStr(InPlace, SourcePackageName);
67 Объявляет — FStringView ExternalActorWorldRelPath;
68 Если (int32 FolderIndex = UE::String::FindFirst(SourceStr, ExternalActorFolder, ESearchCase::IgnoreCase); FolderIndex != INDEX_NONE)
71   Записывает в ExternalActorWorldRelPath значение SourceStr.ToView().RightChop(FolderIndex + ExternalActorFolder.Len())
73 Объявляет — auto IsWorldOfExternalActor = [ExternalActorWorldRelPath](FName DependencyPackageName) { TStringBuilder<256> TargetStr(InPlace, DependencyPackageName); FStringView TargetMountPoint = FPathViews::GetMountPointNameFromPath(TargetStr); FStringView TargetRelativePath = FStringView(TargetStr).RightChop(TargetMountPoint.Len() + 1); return (INDEX_NONE != UE::String::FindFirst(ExternalActorWorldRelPath, TargetRelativePath, ESearchCase::IgnoreCase)); };
82 Вызывает PackageDependencies.Reset(ImportMap.Num() + SoftPackageReferenceList.Num())
83 Вызывает check(ImportMap.Num() == ImportUsedInGame.Num())
84 Цикл — for (int32 ImportIdx = 0; ImportIdx < ImportMap.Num(); ++ImportIdx)
86   Объявляет — FName DependencyPackageName = GetImportPackageName(ImportMap, ImportIdx);
87   Объявляет — EDependencyProperty DependencyProperty = EDependencyProperty::Hard;
88   Объявляет — bool bUsedInGame = ImportUsedInGame[ImportIdx];
90   Если (!ExternalActorWorldRelPath.IsEmpty())
92     Обновляет bUsedInGame операцией &= с !IsWorldOfExternalActor(DependencyPackageName)
95   Обновляет DependencyProperty операцией |= с bUsedInGame ? EDependencyProperty::Game : EDependencyProperty::None
96   Вызывает PackageDependencies.Add({ DependencyPackageName, DependencyProperty })
100 Вызывает PackageDependencies.Sort(FSortPackageDependency())
102 Объявляет — int UniqueNum = Algo::Unique(PackageDependencies);
103 Вызывает PackageDependencies.SetNum(UniqueNum, EAllowShrinking::No)
105 Вызывает check(SoftPackageReferenceList.Num() == SoftPackageUsedInGame.Num())
106 Цикл — for (int32 SoftPackageIdx = 0; SoftPackageIdx < SoftPackageReferenceList.Num(); ++SoftPackageIdx)
108   Объявляет — FName DependencyPackageName = SoftPackageReferenceList[SoftPackageIdx];
109   Объявляет — FAssetIdentifier AssetId(DependencyPackageName);
110   Объявляет — EDependencyProperty DependencyProperty = EDependencyProperty::None;
112   Объявляет — bool bUsedInGame = SoftPackageUsedInGame[SoftPackageIdx];
113   Если (!ExternalActorWorldRelPath.IsEmpty())
115     Обновляет bUsedInGame операцией &= с !IsWorldOfExternalActor(DependencyPackageName)
118   Обновляет DependencyProperty операцией |= с (bUsedInGame ? EDependencyProperty::Game : EDependencyProperty::None)
121   Вызывает PackageDependencies.Add({ DependencyPackageName, DependencyProperty })
124 Перебор — for (const TPair<FName, EExtraDependencyFlags>& Pair : ExtraPackageDependencies)
126   Объявляет — FName DependencyPackageName = Pair.Key;
127   Объявляет — EDependencyProperty DependencyProperty = EDependencyProperty::None;
128   Обновляет DependencyProperty операцией |= с EnumHasAnyFlags(Pair.Value, EExtraDependencyFlags::Build) ? EDependencyProperty::Build : EDependencyProperty::None
131   Если (!ExternalActorWorldRelPath.IsEmpty())
133     Если (IsWorldOfExternalActor(DependencyPackageName))
135       Переходит к следующей итерации — continue;
140   Вызывает PackageDependencies.Add({ DependencyPackageName, DependencyProperty })
143 Вызывает SearchableNameDependencies.Reset(SearchableNames.Num())
144 Перебор — for (const TPair<FPackageIndex, TArray<FName>>& SearchableNameList : SearchableNames)
146   Объявляет — FName ObjectName;
147   Объявляет — FName DependencyPackageName;
150   Объявляет — FPackageIndex LinkerIndex = SearchableNameList.Key;
151   Если (LinkerIndex.IsExport())
154     Записывает в DependencyPackageName значение SourcePackageName
155     Записывает в ObjectName значение FName(*FPackageName::GetLongPackageAssetName(DependencyPackageName.ToString()))
157   Иначе
157     Если (LinkerIndex.IsImport())
159       Объявляет — int32 ImportIndex = LinkerIndex.ToImport();
160       Если (!ImportMap.IsValidIndex(ImportIndex))
162         Переходит к следующей итерации — continue;
164       Объявляет — const FObjectImport& Resource = ImportMap[ImportIndex];
165       Объявляет — FPackageIndex OuterLinkerIndex = Resource.OuterIndex;
166       Если (!OuterLinkerIndex.IsNull())
168         Записывает в ObjectName значение Resource.ObjectName
170       Записывает в DependencyPackageName значение GetImportPackageName(ImportMap, ImportIndex)
171       Если (DependencyPackageName.IsNone())
173         Переходит к следующей итерации — continue;
176     Иначе
178       Переходит к следующей итерации — continue;
181   Объявляет — FSearchableNamesDependency& Dependency = SearchableNameDependencies.Emplace_GetRef();
182   Записывает в Dependency.PackageName значение DependencyPackageName
183   Записывает в Dependency.ObjectName значение ObjectName
184   Записывает в Dependency.ValueNames значение SearchableNameList.Value
```

<a id="sym-1176605"></a>

## FPackageDependencyData::LoadDependenciesFromPackageHeader::__anon9d6b9aa00102

Source/Runtime/AssetRegistry/Private/PackageDependencyData.cpp, строка 74 · function

```
FPackageDependencyData::LoadDependenciesFromPackageHeader::__anon9d6b9aa00102(FName DependencyPackageName)
```

Лямбда AST · строки 74–80

```
73 Захват лямбды — [ExternalActorWorldRelPath]
75 Объявляет — TStringBuilder<256> TargetStr(InPlace, DependencyPackageName);
76 Объявляет — FStringView TargetMountPoint = FPathViews::GetMountPointNameFromPath(TargetStr);
77 Объявляет — FStringView TargetRelativePath = FStringView(TargetStr).RightChop(TargetMountPoint.Len() + 1);
78 Возвращает (INDEX_NONE != UE::String::FindFirst(ExternalActorWorldRelPath, TargetRelativePath, ESearchCase::IgnoreCase))
```

<a id="sym-1176606"></a>

## FPackageDependencyData::operator <<

Source/Runtime/AssetRegistry/Private/PackageDependencyData.h, строка 18 · function

```
FArchive & FPackageDependencyData::operator <<(FArchive & Ar,FPackageDependency & Dependency)
```

Границы Ctags · строки 18–25

```
20 Операция — Ar << Dependency.PackageName
21 Объявляет — uint8 PropertyAsInteger = static_cast<uint8>(Dependency.Property);
22 Операция — Ar << PropertyAsInteger
23 Записывает в Dependency.Property значение static_cast<UE::AssetRegistry::EDependencyProperty>(PropertyAsInteger)
24 Возвращает Ar
```

<a id="sym-1176607"></a>

## FPackageDependencyData::FPackageDependency::operator ==

Source/Runtime/AssetRegistry/Private/PackageDependencyData.h, строка 27 · function

```
bool FPackageDependencyData::FPackageDependency::operator ==(const FPackageDependency & Other) const
```

AST · строки 27–30

```
29 Возвращает PackageName == Other.PackageName && Property == Other.Property
```

<a id="sym-1176608"></a>

## FPackageDependencyData::operator <<

Source/Runtime/AssetRegistry/Private/PackageDependencyData.h, строка 37 · function

```
FArchive & FPackageDependencyData::operator <<(FArchive & Ar,FSearchableNamesDependency & Dependency)
```

Границы Ctags · строки 37–41

```
39 Операция — Ar << Dependency.PackageName << Dependency.ObjectName << Dependency.ValueNames
40 Возвращает Ar
```

<a id="sym-1176609"></a>

## FPackageDependencyData::SerializeForCache

Source/Runtime/AssetRegistry/Private/PackageDependencyData.h, строка 64 · function

```
void FPackageDependencyData::SerializeForCache(FArchive & Ar)
```

AST · строки 64–71

```
66 Операция — Ar << PackageName
67 Вызывает PackageData.SerializeForCache(Ar)
68 Операция — Ar << PackageDependencies
69 Операция — Ar << SearchableNameDependencies
70 Операция — Ar << DependsNodeReservations
```

<a id="sym-1176610"></a>

## FPackageDependencyData::LoadDependenciesFromPackageHeader

Source/Runtime/AssetRegistry/Private/PackageDependencyData.h, строка 73 · prototype

```
void FPackageDependencyData::LoadDependenciesFromPackageHeader(FName PackageName,TConstArrayView<FObjectImport> ImportMap,TArray<FName> & SoftPackageReferenceList,TMap<FPackageIndex,TArray<FName>> & SearchableNames,TBitArray<> & ImportUsedInGame,TBitArray<> & SoftPackageUsedInGame,TArray<TPair<FName,UE::AssetRegistry::EExtraDependencyFlags>> & ExtraPackageDependencies)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176604)

<a id="sym-1176611"></a>

## FPackageDependencyData::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/PackageDependencyData.h, строка 79 · function

```
SIZE_T FPackageDependencyData::GetAllocatedSize() const
```

AST · строки 79–85

```
81 Объявляет — SIZE_T Result = PackageDependencies.GetAllocatedSize();
82 Обновляет Result операцией += с SearchableNameDependencies.GetAllocatedSize()
83 Обновляет Result операцией += с PackageData.GetAllocatedSize()
84 Возвращает Result
```

<a id="sym-1176612"></a>

## FPackageDependencyData::GetImportPackageName

Source/Runtime/AssetRegistry/Private/PackageDependencyData.h, строка 88 · prototype

```
FName FPackageDependencyData::GetImportPackageName(TConstArrayView<FObjectImport> ImportMap,int32 ImportIndex)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176602)

<a id="sym-1176613"></a>

## LexToString

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 29 · function

```
const TCHAR * LexToString(FPackageReader::EOpenPackageResult Result)
```

AST · строки 29–44

```
31 Выбор ветви — switch(Result)
33   Ветка FPackageReader::EOpenPackageResult::Success
33     Возвращает TEXT("Success")
34   Ветка FPackageReader::EOpenPackageResult::NoLoader
34     Возвращает TEXT("NoLoader")
35   Ветка FPackageReader::EOpenPackageResult::MalformedTag
35     Возвращает TEXT("MalformedTag")
36   Ветка FPackageReader::EOpenPackageResult::VersionTooOld
36     Возвращает TEXT("VersionTooOld")
37   Ветка FPackageReader::EOpenPackageResult::VersionTooNew
37     Возвращает TEXT("VersionTooNew")
38   Ветка FPackageReader::EOpenPackageResult::CustomVersionMissing
38     Возвращает TEXT("CustomVersionMissing")
39   Ветка FPackageReader::EOpenPackageResult::CustomVersionInvalid
39     Возвращает TEXT("CustomVersionInvalid")
40   Ветка FPackageReader::EOpenPackageResult::Unversioned
40     Возвращает TEXT("Unversioned")
42 Вызывает checkf(false, TEXT("LexToString unimplemented for EOpenPackageResult %d"), (int32)Result)
43 Возвращает TEXT("UNKNOWN")
```

<a id="sym-1176614"></a>

## UE::Private::ApplyRelocationToTagsAndValues

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 48 · function

```
void UE::Private::ApplyRelocationToTagsAndValues(FAssetDataTagMap & TagsAndValues,UE::Package::Relocation::Private::FPackageRelocationContext RelocationArgs)
```

AST · строки 48–88

```
50 Объявляет — using namespace UE::Package::Relocation::Private;
51 Перебор — for (TPair<FName, FString>& Iter : TagsAndValues)
53   Объявляет — FString& Value = Iter.Value;
54   Если (Value.IsEmpty())
56     Переходит к следующей итерации — continue;
59   Если (FPackageName::IsValidObjectPath(Value))
61     Объявляет — FNameBuilder RelocatedPackageName;
62     Если (TryRelocateReference(RelocationArgs, Value, RelocatedPackageName) && RelocatedPackageName.Len() != 0)
65       Записывает в Value значение *RelocatedPackageName
68   Иначе
68     Если ( FStringView ClassName, ObjectPath; FPackageName::ParseExportTextPath(Value, &ClassName, &ObjectPath))
72       Объявляет — FNameBuilder RelocatedClassName;
73       Объявляет — const bool bHasNewClassName = TryRelocateReference(RelocationArgs, ClassName, RelocatedClassName) && RelocatedClassName.Len() != 0;
75       Объявляет — FNameBuilder RelocatedObjectName;
76       Объявляет — const bool bHasNewObjectName = TryRelocateReference(RelocationArgs, ObjectPath, RelocatedObjectName) && RelocatedObjectName.Len() != 0;
80       Объявляет — FString NewValue = FString::Format(TEXT("{0}'{1}'"), { bHasNewClassName ? *RelocatedClassName : ClassName, bHasNewObjectName ? *RelocatedObjectName : ObjectPath });
83       Записывает в Value значение MoveTemp(NewValue)
85       Вызывает ensure(FPackageName::ParseExportTextPath(Value, &ClassName, &ObjectPath))
```

<a id="sym-1176615"></a>

## FPackageReader::FPackageReader

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 91 · function

```
FPackageReader::FPackageReader()
```

AST · строки 91–95

```
93 Вызывает this->SetIsLoading(true)
94 Вызывает this->SetIsPersistent(true)
```

<a id="sym-1176616"></a>

## FPackageReader::~FPackageReader

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 97 · function

```
FPackageReader::~FPackageReader()
```

AST · строки 97–103

```
99 Если (Loader && bLoaderOwner)
101   Операция — delete Loader
```

<a id="sym-1176617"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 105 · function

```
bool FPackageReader::OpenPackageFile(FStringView InPackageFilename,EOpenPackageResult * OutErrorCode)
```

AST · строки 105–108

```
107 Возвращает OpenPackageFile(FStringView(), InPackageFilename, OutErrorCode)
```

<a id="sym-1176618"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 110 · function

```
bool FPackageReader::OpenPackageFile(FStringView InLongPackageName,FStringView InPackageFilename,EOpenPackageResult * OutErrorCode)
```

AST · строки 110–119

```
112 Вызывает check(!Loader)
113 Записывает в LongPackageName значение InLongPackageName
114 Записывает в PackageFilename значение InPackageFilename
115 Записывает в Loader значение IFileManager::Get().CreateFileReader(*PackageFilename)
116 Записывает в bLoaderOwner значение true
117 Объявляет — EOpenPackageResult Tmp = EOpenPackageResult::Success;
118 Возвращает OpenPackageFile(OutErrorCode ? *OutErrorCode : Tmp)
```

<a id="sym-1176619"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 121 · function

```
bool FPackageReader::OpenPackageFile(FArchive * InLoader,FStringView InLongPackageName,EOpenPackageResult * OutErrorCode)
```

AST · строки 121–130

```
123 Вызывает check(!Loader)
124 Записывает в Loader значение InLoader
125 Записывает в bLoaderOwner значение false
126 Записывает в LongPackageName значение InLongPackageName
127 Записывает в PackageFilename значение Loader->GetArchiveName()
128 Объявляет — EOpenPackageResult Tmp = EOpenPackageResult::Success;
129 Возвращает OpenPackageFile(OutErrorCode ? *OutErrorCode : Tmp)
```

<a id="sym-1176620"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 132 · function

```
bool FPackageReader::OpenPackageFile(TUniquePtr<FArchive> InLoader,EOpenPackageResult * OutErrorCode)
```

AST · строки 132–141

```
134 Вызывает check(!Loader)
135 Записывает в Loader значение InLoader.Release()
136 Записывает в bLoaderOwner значение true
137 Вызывает LongPackageName.Empty()
138 Записывает в PackageFilename значение Loader->GetArchiveName()
139 Объявляет — EOpenPackageResult Tmp = EOpenPackageResult::Success;
140 Возвращает OpenPackageFile(OutErrorCode ? *OutErrorCode : Tmp)
```

<a id="sym-1176621"></a>

## FPackageReader::OpenPackageFile

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 143 · function

```
bool FPackageReader::OpenPackageFile(EOpenPackageResult & OutErrorCode)
```

AST · строки 143–283

```
145 Записывает в OutErrorCode значение EOpenPackageResult::Success
146 Если ( Loader == nullptr )
149   Записывает в OutErrorCode значение EOpenPackageResult::NoLoader
150   Возвращает false
154 Операция — *this << PackageFileSummary
159 Если (PackageFileSummary.Tag != PACKAGE_FILE_TAG || IsError())
162   Вызывает UE_LOGF(LogAssetRegistry, Error, "Package is unloadable: %ls. Reason: Invalid value for PACKAGE_FILE_TAG at start of file.", *PackageFilename)
165   Записывает в OutErrorCode значение EOpenPackageResult::MalformedTag
166   Возвращает false
172 Если (!PackageFileSummary.IsFileVersionValid() && IsEnforcePackageCompatibleVersionCheck())
176   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package is unloadable: %ls. Reason: Package was saved unversioned and the current process does not support loading unversioned packages.", *PackageFilename)
179   Записывает в OutErrorCode значение EOpenPackageResult::Unversioned
180   Возвращает false
184 Если (PackageFileSummary.IsFileVersionTooOld() && IsEnforcePackageCompatibleVersionCheck())
188   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package is unloadable: %ls. Reason: Version is too old. Min Version: %i, Package Version: %i.", *PackageFilename, (int32)VER_UE4_OLDEST_LOADABLE_PACKAGE, PackageFileSummary.GetFileVersionUE().FileVersionUE4)
193   Записывает в OutErrorCode значение EOpenPackageResult::VersionTooOld
194   Возвращает false
198 Если (PackageFileSummary.IsFileVersionTooNew() && IsEnforcePackageCompatibleVersionCheck())
202   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package is unloadable: %ls. Reason: Version is too new. Engine Version: %i, Package Version: %i.", *PackageFilename, GPackageFileUEVersion.ToValue(), PackageFileSummary.GetFileVersionUE().ToValue())
206   Записывает в OutErrorCode значение EOpenPackageResult::VersionTooNew
207   Возвращает false
210 Если (PackageFileSummary.GetFileVersionLicenseeUE() > GPackageFileLicenseeUEVersion && IsEnforcePackageCompatibleVersionCheck())
214   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package is unloadable: %ls. Reason: LicenseeVersion is too new. Licensee Version: %i, Package Licensee Version: %i.", *PackageFilename, GPackageFileLicenseeUEVersion, PackageFileSummary.GetFileVersionLicenseeUE())
218   Записывает в OutErrorCode значение EOpenPackageResult::VersionTooNew
219   Возвращает false
223 Объявляет — TArray<FCustomVersionDifference> Diffs = FCurrentCustomVersions::Compare( PackageFileSummary.GetCustomVersionContainer().GetAllVersions(), *PackageFilename);
225 Перебор — for (FCustomVersionDifference Diff : Diffs)
227   Если (Diff.Type == ECustomVersionDifference::Missing)
229     Если (IsEnforcePackageCompatibleVersionCheck())
231       Записывает в OutErrorCode значение EOpenPackageResult::CustomVersionMissing
234   Иначе
234     Если (Diff.Type == ECustomVersionDifference::Invalid)
236       Если (IsEnforcePackageCompatibleVersionCheck())
238         Записывает в OutErrorCode значение EOpenPackageResult::CustomVersionInvalid
241     Иначе
241       Если (Diff.Type == ECustomVersionDifference::Newer)
243         Если (IsEnforcePackageCompatibleVersionCheck())
245           Объявляет — int32 PackageVersion = -1;
246           Объявляет — int32 HeadCodeVersion = -1;
247           Если (const FCustomVersion* PackagePtr = PackageFileSummary.GetCustomVersionContainer().GetVersion(Diff.Version->Key))
250             Записывает в PackageVersion значение PackagePtr->Version
252           Если (TOptional<FCustomVersion> CurrentPtr = FCurrentCustomVersions::Get(Diff.Version->Key))
254             Записывает в HeadCodeVersion значение CurrentPtr->Version
256           Вызывает UE_LOGF(LogAssetRegistry, Error, "Package is unloadable: %ls. Reason: Custom version is too new; the package has newer custom version of %ls: Package: %d, HeadCode: %d.", *PackageFilename, *Diff.Version->GetFriendlyName().ToString(), PackageVersion, HeadCodeVersion)
259           Записывает в OutErrorCode значение EOpenPackageResult::VersionTooNew
266 Вызывает SetUEVer(PackageFileSummary.GetFileVersionUE())
267 Вызывает SetLicenseeUEVer(PackageFileSummary.GetFileVersionLicenseeUE())
268 Вызывает SetEngineVer(PackageFileSummary.SavedByEngineVersion)
270 Объявляет — const FCustomVersionContainer& PackageFileSummaryVersions = PackageFileSummary.GetCustomVersionContainer();
271 Вызывает SetCustomVersions(PackageFileSummaryVersions)
273 Вызывает SetUseUnversionedPropertySerialization((PackageFileSummary.GetPackageFlags() & EPackageFlags::PKG_UnversionedProperties) != 0)
275 Записывает в PackageFileSize значение Loader->TotalSize()
277 Если (LongPackageName.IsEmpty())
279   Записывает в LongPackageName значение PackageFileSummary.PackageName
282 Возвращает OutErrorCode == EOpenPackageResult::Success
```

<a id="sym-1176622"></a>

## FPackageReader::TryGetLongPackageName

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 285 · function

```
bool FPackageReader::TryGetLongPackageName(FString & OutLongPackageName) const
```

AST · строки 285–296

```
287 Если (!LongPackageName.IsEmpty())
289   Записывает в OutLongPackageName значение LongPackageName
290   Возвращает true
292 Иначе
294   Возвращает FPackageName::TryConvertFilenameToLongPackageName(PackageFilename, OutLongPackageName)
```

<a id="sym-1176623"></a>

## FPackageReader::GetLongPackageName

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 298 · function

```
FString FPackageReader::GetLongPackageName() const
```

AST · строки 298–303

```
300 Объявляет — FString Result;
301 Вызывает verify(TryGetLongPackageName(Result))
302 Возвращает Result
```

<a id="sym-1176624"></a>

## FPackageReader::StartSerializeSection

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 305 · function

```
bool FPackageReader::StartSerializeSection(int64 Offset)
```

AST · строки 305–316

```
307 Вызывает check(Loader)
308 Если (Offset <= 0 || Offset > PackageFileSize)
310   Возвращает false
312 Вызывает ClearError()
313 Вызывает Loader->ClearError()
314 Вызывает Seek(Offset)
315 Возвращает !IsError()
```

<a id="sym-1176625"></a>

## FPackageReader::GetPackageFileSummary

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 330 · function

```
const FPackageFileSummary & FPackageReader::GetPackageFileSummary() const
```

Границы Ctags · строки 330–333

```
332 Возвращает PackageFileSummary
```

<a id="sym-1176626"></a>

## FPackageReader::GetNames

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 335 · function

```
bool FPackageReader::GetNames(TArray<FName> & OutNames)
```

AST · строки 335–343

```
337 Если (!SerializeNameMap())
339   Возвращает false
341 Записывает в OutNames значение NameMap
342 Возвращает true
```

<a id="sym-1176627"></a>

## FPackageReader::GetImports

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 345 · function

```
bool FPackageReader::GetImports(TArray<FObjectImport> & OutImportMap)
```

AST · строки 345–353

```
347 Если (!SerializeNameMap() || !SerializeImportMap())
349   Возвращает false
351 Записывает в OutImportMap значение ImportMap
352 Возвращает true
```

<a id="sym-1176628"></a>

## FPackageReader::GetExports

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 355 · function

```
bool FPackageReader::GetExports(TArray<FObjectExport> & OutExportMap)
```

AST · строки 355–363

```
357 Если (!SerializeNameMap() || !SerializeExportMap())
359   Возвращает false
361 Записывает в OutExportMap значение ExportMap
362 Возвращает true
```

<a id="sym-1176629"></a>

## FPackageReader::GetDependsMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 365 · function

```
bool FPackageReader::GetDependsMap(TArray<TArray<FPackageIndex>> & OutDependsMap)
```

AST · строки 365–373

```
367 Если (!SerializeDependsMap())
369   Возвращает false
371 Записывает в OutDependsMap значение DependsMap
372 Возвращает true
```

<a id="sym-1176630"></a>

## FPackageReader::GetSoftPackageReferenceList

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 375 · function

```
bool FPackageReader::GetSoftPackageReferenceList(TArray<FName> & OutSoftPackageReferenceList)
```

AST · строки 375–383

```
377 Если (!SerializeNameMap() || !SerializeSoftPackageReferenceList())
379   Возвращает false
381 Записывает в OutSoftPackageReferenceList значение SoftPackageReferenceList
382 Возвращает true
```

<a id="sym-1176631"></a>

## FPackageReader::GetSoftObjectPaths

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 385 · function

```
bool FPackageReader::GetSoftObjectPaths(TArray<FSoftObjectPath> & OutSoftObjectPaths)
```

AST · строки 385–393

```
387 Если (!SerializeNameMap() || !SerializeSoftObjectPathMap())
389   Возвращает false
391 Записывает в OutSoftObjectPaths значение SoftObjectPathMap
392 Возвращает true
```

<a id="sym-1176632"></a>

## FPackageReader::GetGatherableTextData

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 395 · function

```
bool FPackageReader::GetGatherableTextData(TArray<FGatherableTextData> & OutText)
```

AST · строки 395–403

```
397 Если (!SerializeGatherableTextDataMap())
399   Возвращает false
401 Записывает в OutText значение GatherableTextDataMap
402 Возвращает true
```

<a id="sym-1176633"></a>

## FPackageReader::GetThumbnails

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 405 · function

```
bool FPackageReader::GetThumbnails(TArray<FObjectFullNameAndThumbnail> & OutThumbnails)
```

AST · строки 405–414

```
407 Если (!SerializeThumbnailMap())
409   Возвращает false
412 Записывает в OutThumbnails значение ThumbnailMap
413 Возвращает true
```

<a id="sym-1176634"></a>

## FPackageReader::ReadEditorOnlyFlags

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 416 · function

```
bool FPackageReader::ReadEditorOnlyFlags(TBitArray<> & OutImportUsedInGame,TBitArray<> & OutSoftPackageUsedInGame)
```

AST · строки 416–427

```
418 Если (!SerializeNameMap() || !SerializeImportMap() || !SerializeSoftPackageReferenceList())
420   Возвращает false
422 Если (!SerializeEditorOnlyFlags(OutImportUsedInGame, OutSoftPackageUsedInGame))
424   Возвращает false
426 Возвращает true
```

<a id="sym-1176635"></a>

## FPackageReader::ReadImportedClasses

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 429 · function

```
bool FPackageReader::ReadImportedClasses(TArray<FName> & OutClassNames)
```

AST · строки 429–440

```
431 Если (!SerializeNameMap() || !SerializeImportMap())
433   Возвращает false
435 Если (!SerializeImportedClasses(ImportMap, OutClassNames))
437   Возвращает false
439 Возвращает true
```

<a id="sym-1176636"></a>

## FPackageReader::ReadImportTypeHierarchies

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 442 · function

```
bool FPackageReader::ReadImportTypeHierarchies(TMap<FSoftObjectPath,UE::Serialization::Private::FImportTypeHierarchy> & OutTypeHierarchies)
```

AST · строки 442–504

```
446 Если (!SerializeNameMap() || !SerializeImportMap())
448   Возвращает false
451 Если (!StartSerializeSection(PackageFileSummary.ImportTypeHierarchiesOffset))
453   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"ImportTypeHierarchies_BadOffset", "Package is unloadable: {FileName}. Reason: ImportTypeHierarchiesOffset {Offset} was invalid. ", ("FileName", PackageFilename), ("Offset", PackageFileSummary.ImportTypeHierarchiesOffset))
456   Возвращает false
459 Объявляет — int32 Count = 0;
460 Операция — *this << Count
461 Если (IsError())
463   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"ImportTypeHierarchies_CountSerializeFail", "Package is unloadable: {FileName}. Reason: Failed to serialize import type hierarchy count. ", ("FileName", PackageFilename))
466   Возвращает false
468 Если (Count != PackageFileSummary.ImportTypeHierarchiesCount)
470   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"ImportTypeHierarchies_CountMismatch", "Package is unloadable: {FileName}. Reason: ImportTypeHierarchiesCount {HeaderCount} did not match embedded count {EmbeddedCount}. ", ("FileName", PackageFilename), ("HeaderCount", PackageFileSummary.ImportTypeHierarchiesCount), ("EmbeddedCount", Count))
473   Возвращает false
476 Объявляет — bool bSuccess = true;
477 Цикл — for (int32 i=0; i < PackageFileSummary.ImportTypeHierarchiesCount; ++i)
479   Объявляет — TPair<FPackageIndex, UE::Serialization::Private::FImportTypeHierarchy> Pair;
480   Операция — *this << Pair
481   Если (IsError())
483     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"ImportTypeHierarchies_SerializeFail", "Package is unloadable: {FileName}. Reason: Failed to serialize import type hierarchy at index {Index}. ", ("FileName", PackageFilename), ("Index", i))
486     Возвращает false
489   Объявляет — TOptional<FSoftObjectPath> Path = LinkerIndexToSoftObjectPath(Pair.Key);
490   Если (Path.IsSet())
492     Вызывает OutTypeHierarchies.Add(Path.GetValue(), MoveTemp(Pair.Value))
494   Иначе
496     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"ImportTypeHierarchies_BadPath", "Package is unloadable: {FileName}. Reason: Package index {Index} could not be resolved to a path. ", ("FileName", PackageFilename), ("Index", Pair.Key.ForDebugging()))
499     Записывает в bSuccess значение false
503 Возвращает bSuccess
```

<a id="sym-1176637"></a>

## FPackageReader::ReadCellExports

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 506 · function

```
bool FPackageReader::ReadCellExports(TArray<FCellExport> & OutExports)
```

AST · строки 506–537

```
508 Если (PackageFileSummary.CellExportCount == 0)
510   Возвращает true
513 Если (!StartSerializeSection(PackageFileSummary.CellExportOffset))
515   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"CellExports_BadOffset", "Package is unloadable: {FileName}. Reason: CellExportOffset {Offset} was invalid. ", ("FileName", PackageFilename), ("Offset", PackageFileSummary.CellExportOffset))
518   Возвращает false
521 Вызывает OutExports.Reserve(PackageFileSummary.CellExportCount)
522 Цикл — for (int32 i=0; i < PackageFileSummary.CellExportCount; ++i)
524   Объявляет — FCellExport& Export = OutExports.Emplace_GetRef();
525   Операция — *this << Export
527   Если (IsError())
529     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"CellExport_SerializeFailed", "Package is unloadable: {FileName}. Reason: Failed to serialize cell export at index {Index}. ", ("FileName", PackageFilename), ("Index", i))
532     Возвращает false
536 Возвращает true
```

<a id="sym-1176638"></a>

## FPackageReader::ReadCellImports

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 539 · function

```
bool FPackageReader::ReadCellImports(TArray<FCellImport> & OutImports)
```

AST · строки 539–570

```
541 Если (PackageFileSummary.CellImportCount == 0)
543   Возвращает true
546 Если (!StartSerializeSection(PackageFileSummary.CellImportOffset))
548   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"CellImports_BadOffset", "Package is unloadable: {FileName}. Reason: CellImportOffset {Offset} was invalid. ", ("FileName", PackageFilename), ("Offset", PackageFileSummary.CellImportOffset))
551   Возвращает false
554 Вызывает OutImports.Reserve(PackageFileSummary.CellImportCount)
555 Цикл — for (int32 i=0; i < PackageFileSummary.CellImportCount; ++i)
557   Объявляет — FCellImport& Import = OutImports.Emplace_GetRef();
558   Операция — *this << Import
560   Если (IsError())
562     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"CellImport_SerializeFailed", "Package is unloadable: {FileName}. Reason: Failed to serialize cell import at index {Index}. ", ("FileName", PackageFilename), ("Index", i))
565     Возвращает false
569 Возвращает true
```

<a id="sym-1176639"></a>

## FPackageReader::ReadSearchableNames

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 572 · function

```
bool FPackageReader::ReadSearchableNames(TMap<FTopLevelAssetPath,TArray<FName>> & OutSearchableNames)
```

AST · строки 572–638

```
574 Если (!SerializeNameMap() || !SerializeImportMap() || !SerializeExportMap())
576   Возвращает false
579 Объявляет — FLinkerTables SearchableNames;
580 Если (!SerializeSearchableNamesMap(SearchableNames))
582   Возвращает false
585 Объявляет — bool bSuccess = true;
586 Перебор — for (const TPair<FPackageIndex, TArray<FName>>& Pair : SearchableNames.SearchableNamesMap)
588   Объявляет — FPackageIndex Index = Pair.Key;
589   Объявляет — TArray<FName> PathElements;
590   Цикл с условием — while (!Index.IsNull())
592     Объявляет — FObjectResource* Obj = nullptr;
593     Если (Index.IsImport() && ImportMap.IsValidIndex(Index.ToImport()))
595       Записывает в Obj значение &ImportMap[Index.ToImport()]
597     Иначе
597       Если (Index.IsExport() && ExportMap.IsValidIndex(Index.ToExport()))
599         Записывает в Obj значение &ExportMap[Index.ToExport()]
601     Если (Obj)
603       Вызывает PathElements.Add(Obj->ObjectName)
604       Записывает в Index значение Obj->OuterIndex
606     Иначе
608       Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"SearchableNamePathInvalid", "Package is unloadable: {FileName}. Reason: SearchableName path was not valid. Index: {Index} ", ("FileName", PackageFilename), ("Index", Pair.Key.ForDebugging()))
611       Записывает в bSuccess значение false
612       Выходит из ближайшего цикла или switch — break;
616   Если (!Index.IsNull())
620   Иначе
620     Если (PathElements.Num() == 2)
622       Вызывает OutSearchableNames.Add(FTopLevelAssetPath(PathElements[1], PathElements[0]), Pair.Value)
624     Иначе
624       Если (PathElements.Num() == 1)
626         Вызывает OutSearchableNames.Add(FTopLevelAssetPath(PathElements[0], FName()), Pair.Value)
628       Иначе
630         Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"SearchableNamePathTooLong", "Package is unloadable: {FileName}. Reason: SearchableName object was not a top level asset. Path: {Path} ", ("FileName", PackageFilename), ("Path", PathElements))
633         Записывает в bSuccess значение false
637 Возвращает bSuccess
```

<a id="sym-1176640"></a>

## FPackageReader::ReadWorldTileInfo

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 640 · function

```
bool FPackageReader::ReadWorldTileInfo(FWorldTileInfo & OutInfo)
```

AST · строки 640–665

```
642 Если (PackageFileSummary.WorldTileInfoDataOffset == 0)
644   Возвращает true
647 Если (!StartSerializeSection(PackageFileSummary.WorldTileInfoDataOffset))
649   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"WorldTileInfo_BadOffset", "Package is unloadable: {FileName}. Reason: WorldTileInfoDataOffset {Offset} was invalid. ", ("FileName", PackageFilename), ("Offset", PackageFileSummary.WorldTileInfoDataOffset))
652   Возвращает false
655 Операция — *this << OutInfo
656 Если (IsError())
658   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"WorldTileInfo_SerializeFail", "Package is unloadable: {FileName}. Reason: Failed to serialize WorldTileInfo. ", ("FileName", PackageFilename))
661   Возвращает false
664 Возвращает true
```

<a id="sym-1176641"></a>

## FPackageReader::ReadDataResourceMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 667 · function

```
bool FPackageReader::ReadDataResourceMap(TArray<TTuple<FSoftObjectPath,FObjectDataResource>> & OutDataResources)
```

AST · строки 667–713

```
671 Если (!SerializeNameMap() || !SerializeExportMap() || !SerializeImportMap())
673   Возвращает false
676 Если (!StartSerializeSection(PackageFileSummary.DataResourceOffset))
678   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"DataResourceMap_BadOffset", "Package is unloadable: {FileName}. Reason: DataResourceOffset {Offset} was invalid. ", ("FileName", PackageFilename), ("Offset", PackageFileSummary.DataResourceOffset))
681   Возвращает false
684 Объявляет — TArray<FObjectDataResource> DataResources;
685 Вызывает FObjectDataResource::Serialize(*this, DataResources)
686 Если (IsError())
688   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"DataResourceMap_SerializeFail", "Package is unloadable: {FileName}. Reason: Failed to serialize DataResourceMap. ", ("FileName", PackageFilename))
691   Возвращает false
694 Объявляет — bool bSuccess = true;
695 Цикл — for (int32 i=0; i < DataResources.Num(); ++i)
697   Объявляет — const FObjectDataResource& DataResource = DataResources[i];
698   Объявляет — TOptional<FSoftObjectPath> Path = LinkerIndexToSoftObjectPath(DataResource.OuterIndex);
699   Если (Path.IsSet())
701     Вызывает OutDataResources.Emplace(*Path, DataResource)
703   Иначе
705     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"DataResourceMap_BadObjectPath", "Package is unloadable: {FileName}. Reason: Failed to get object path for data resource {Index}. ", ("FileName", PackageFilename), ("Index", i))
708     Записывает в bSuccess значение false
712 Возвращает bSuccess
```

<a id="sym-1176642"></a>

## FPackageReader::ReadAssetRegistryData

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 715 · function

```
bool FPackageReader::ReadAssetRegistryData(TArray<FAssetData * > & AssetDataList,bool & bOutIsCookedWithoutAssetData)
```

AST · строки 715–771

```
717 Записывает в bOutIsCookedWithoutAssetData значение false
718 Если (!!(GetPackageFlags() & PKG_FilterEditorOnly))
720   Возвращает ReadAssetRegistryDataFromCookedPackage(AssetDataList, bOutIsCookedWithoutAssetData)
723 Если (!SerializeNameMap() || !SerializeImportMap() || !SerializeExportMap())
725   Возвращает false
728 Если (!StartSerializeSection(PackageFileSummary.AssetRegistryDataOffset))
730   Если (!ReadAssetDataFromThumbnailCache(AssetDataList))
733     Вызывает AssetDataList.Reset()
735   Возвращает true
739 Объявляет — FString PackageName;
740 Если (!TryGetLongPackageName(PackageName))
743   Возвращает false
746 Объявляет — using namespace UE::AssetRegistry;
748 Объявляет — EReadPackageDataMainErrorCode ErrorCode;
749 Если (!ReadPackageDataMain(*this, PackageName, PackageFileSummary, AssetRegistryDependencyDataOffset, AssetDataList, ErrorCode, &ImportMap, &ExportMap))
752   Выбор ветви — switch (ErrorCode)
754     Ветка EReadPackageDataMainErrorCode::InvalidObjectCount
755       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("EReadPackageDataMainErrorCode::InvalidObjectCount", PackageFilename)
756       Выходит из ближайшего цикла или switch — break;
757     Ветка EReadPackageDataMainErrorCode::InvalidTagCount
758       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("EReadPackageDataMainErrorCode::InvalidTagCount", PackageFilename)
759       Выходит из ближайшего цикла или switch — break;
760     Ветка EReadPackageDataMainErrorCode::InvalidTag
761       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("EReadPackageDataMainErrorCode::InvalidTag", PackageFilename)
762       Выходит из ближайшего цикла или switch — break;
763     Ветка default
764       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("EReadPackageDataMainErrorCode::Unknown", PackageFilename)
765       Выходит из ближайшего цикла или switch — break;
767   Возвращает false
770 Возвращает true
```

<a id="sym-1176643"></a>

## FPackageReader::ReadMetaData

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 774 · function

```
bool FPackageReader::ReadMetaData(FMetaData & OutMetaData)
```

AST · строки 774–837

```
776 Если (PackageFileSummary.MetaDataOffset == 0)
779   Возвращает true
782 Если (!SerializeNameMap() || !SerializeSoftObjectPathMap())
784   Возвращает false
787 Если (!StartSerializeSection(PackageFileSummary.MetaDataOffset))
789   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"MetaDataInvalidOffset", "Package is unloadable: {FileName}. Reason: Invalid metadata offset {Offset}", ("FileName", PackageFilename), ("Offset", PackageFileSummary.MetaDataOffset))
792   Возвращает false
795 Объявляет — int32 NumObjectMetaDataMap = 0;
796 Объявляет — int32 NumRootMetaDataMap = 0;
798 Операция — *this << NumObjectMetaDataMap
799 Операция — *this << NumRootMetaDataMap
800 Если (IsError())
802   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"MetaDataFailedToReadCounts", "Package is unloadable: {FileName}. Reason: Failed to read metadata counts", ("FileName", PackageFilename))
805   Возвращает false
808 Цикл — for (int32 i=0; i < NumObjectMetaDataMap; ++i)
810   Объявляет — TPair<FSoftObjectPath, TMap<FName, FString>> ObjectMetaData;
811   Операция — *this << ObjectMetaData
812   Если (IsError())
814     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"MetaDataFailedToReadObjectMetaData", "Package is unloadable: {FileName}. Reason: Failed to read object metadata. Index: {Index}", ("FileName", PackageFilename), ("Index", i))
817     Возвращает false
819   Вызывает OutMetaData.ObjectMetaDataMap.Add(ObjectMetaData.Key, ObjectMetaData.Value)
822 Цикл — for (int32 i=0; i < NumRootMetaDataMap; ++i)
824   Объявляет — TPair<FName, FString> RootMetaData;
825   Операция — *this << RootMetaData
826   Если (IsError())
828     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"MetaDataFailedToReadRootMetaData", "Package is unloadable: {FileName}. Reason: Failed to read root metadata. Index: {Index}", ("FileName", PackageFilename), ("Index", i))
831     Возвращает false
833   Вызывает OutMetaData.RootMetaDataMap.Add(RootMetaData.Key, RootMetaData.Value)
836 Возвращает true
```

<a id="sym-1176644"></a>

## FPackageReader::ReadLinkerObjects

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 840 · function

```
bool FPackageReader::ReadLinkerObjects(TMap<FSoftObjectPath,FObjectData> & OutExports,TMap<FSoftObjectPath,FObjectData> & OutImports,TMap<FName,bool> & OutSoftPackageReferences)
```

AST · строки 840–907

```
843 Если (!SerializeNameMap() || !SerializeImportMap() || !SerializeExportMap() || !SerializeSoftPackageReferenceList())
845   Возвращает false
847 Объявляет — TBitArray<> ImportUsedInGame;
848 Объявляет — TBitArray<> SoftPackageUsedInGame;
849 Если (!SerializeEditorOnlyFlags(ImportUsedInGame, SoftPackageUsedInGame))
851   Возвращает false
854 Объявляет — TArray<FSoftObjectPath> ExportsPaths;
855 Объявляет — TArray<FSoftObjectPath> ImportsPaths;
856 Объявляет — int32 NumExports = ExportMap.Num();
857 Объявляет — int32 NumImports = ImportMap.Num();
858 Объявляет — int32 NumSoftPackageReferences = SoftPackageReferenceList.Num();
859 Вызывает ConvertLinkerTableToPaths(FName(*GetLongPackageName()), ExportMap, ImportMap, ExportsPaths, ImportsPaths)
860 Объявляет — auto GetClassPath = [&ExportsPaths, &ImportsPaths](FPackageIndex ClassIndex) { if (ClassIndex.IsNull()) { return FSoftObjectPath(TEXT("/Script/CoreUObject.Class")); } else if (ClassIndex.IsExport()) { int32 ExportIndex = ClassIndex.ToExport(); return ExportIndex < ExportsPaths.Num() ? ExportsPaths[ExportIndex] : FSoftObjectPath(TEXT("/Script/Unknown.Unknown")); } else { int32 ImportIndex = ClassIndex.ToImport(); return ImportIndex < ImportsPaths.Num() ? ImportsPaths[ImportIndex] : FSoftObjectPath(TEXT("/Script/Unknown.Unknown")); } };
879 Вызывает OutExports.Reserve(NumExports)
880 Цикл — for (int32 Index = 0; Index < NumExports; ++Index)
882   Объявляет — FObjectData Data;
883   Записывает в Data.ClassPath значение GetClassPath(ExportMap[Index].ClassIndex)
884   Записывает в Data.bUsedInGame значение true
885   Вызывает OutExports.Add(ExportsPaths[Index], MoveTemp(Data))
887 Вызывает OutImports.Reserve(NumImports)
888 Цикл — for (int32 Index = 0; Index < NumImports; ++Index)
890   Объявляет — FObjectData Data;
891   Объявляет — const FObjectImport& Import = ImportMap[Index];
892   Записывает в Data.ClassPath значение FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(Import.ClassPackage, Import.ClassName))
893   Записывает в Data.bUsedInGame значение ImportUsedInGame[Index]
894   Вызывает OutImports.Add(ImportsPaths[Index], MoveTemp(Data))
896 Вызывает OutSoftPackageReferences.Reserve(NumSoftPackageReferences)
897 Цикл — for (int32 Index = 0; Index < NumSoftPackageReferences; ++Index)
899   Вызывает OutSoftPackageReferences.Add(SoftPackageReferenceList[Index], SoftPackageUsedInGame[Index])
902 Объявляет — auto SoftObjectPathLexicalLess = [](const FSoftObjectPath& A, const FSoftObjectPath& B) { return A.LexicalLess(B); };
903 Вызывает OutExports.KeySort(SoftObjectPathLexicalLess)
904 Вызывает OutImports.KeySort(SoftObjectPathLexicalLess)
905 Вызывает OutSoftPackageReferences.KeySort(FNameLexicalLess())
906 Возвращает true
```

<a id="sym-1176645"></a>

## FPackageReader::ReadLinkerObjects::__anon9f5b92ba0102

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 861 · function

```
FPackageReader::ReadLinkerObjects::__anon9f5b92ba0102(FPackageIndex ClassIndex)
```

Лямбда AST · строки 861–878

```
860 Захват лямбды — [&ExportsPaths, &ImportsPaths]
862 Если (ClassIndex.IsNull())
864   Возвращает FSoftObjectPath(TEXT("/Script/CoreUObject.Class"))
866 Иначе
866   Если (ClassIndex.IsExport())
868     Объявляет — int32 ExportIndex = ClassIndex.ToExport();
869     Возвращает ExportIndex < ExportsPaths.Num() ? ExportsPaths[ExportIndex] : FSoftObjectPath(TEXT("/Script/Unknown.Unknown"))
872   Иначе
874     Объявляет — int32 ImportIndex = ClassIndex.ToImport();
875     Возвращает ImportIndex < ImportsPaths.Num() ? ImportsPaths[ImportIndex] : FSoftObjectPath(TEXT("/Script/Unknown.Unknown"))
```

<a id="sym-1176646"></a>

## FPackageReader::ReadLinkerObjects::__anon9f5b92ba0202

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 902 · function

```
FPackageReader::ReadLinkerObjects::__anon9f5b92ba0202(const FSoftObjectPath& A, const FSoftObjectPath& B)
```

Лямбда AST · строки 902–902

```
902 Захват лямбды — []
902 Возвращает A.LexicalLess(B)
```

<a id="sym-1176647"></a>

## FPackageReader::SerializeAssetRegistryDependencyData

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 909 · function

```
bool FPackageReader::SerializeAssetRegistryDependencyData(TBitArray<> & OutImportUsedInGame,TBitArray<> & OutSoftPackageUsedInGame,TArray<TPair<FName,UE::AssetRegistry::EExtraDependencyFlags>> & OutExtraPackageDependencies)
```

AST · строки 909–932

```
913 Объявляет — UE::AssetRegistry::FReadPackageDataDependenciesArgs Args;
914 Записывает в Args.BinaryNameAwareArchive значение this
915 Записывает в Args.AssetRegistryDependencyDataOffset значение AssetRegistryDependencyDataOffset
916 Записывает в Args.NumImports значение ImportMap.Num()
917 Записывает в Args.NumSoftPackageReferences значение SoftPackageReferenceList.Num()
918 Записывает в Args.PackageVersion значение PackageFileSummary.GetFileVersionUE()
920 Вызывает ClearError()
921 Вызывает Loader->ClearError()
923 Если (!UE::AssetRegistry::ReadPackageDataDependencies(Args))
925   Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeAssetRegistryDependencyData", PackageFilename)
926   Возвращает false
928 Записывает в OutImportUsedInGame значение MoveTemp(Args.ImportUsedInGame)
929 Записывает в OutSoftPackageUsedInGame значение MoveTemp(Args.SoftPackageUsedInGame)
930 Записывает в OutExtraPackageDependencies значение MoveTemp(Args.ExtraPackageDependencies)
931 Возвращает true
```

<a id="sym-1176648"></a>

## FPackageReader::ReadPackageTrailer

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 934 · function

```
bool FPackageReader::ReadPackageTrailer(UE::FPackageTrailer & OutTrailer)
```

AST · строки 934–958

```
936 Если (PackageFileSummary.PayloadTocOffset == INDEX_NONE)
938   Возвращает true
941 Если (!StartSerializeSection(PackageFileSummary.PayloadTocOffset))
943   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"PackageTrailer_BadOffset", "Package is unloadable: {FileName}. Reason: Bad offset for PayloadTocOffset {Offset}. ", ("FileName", PackageFilename), ("Offset", PackageFileSummary.PayloadTocOffset))
946   Возвращает false
949 Если (!OutTrailer.TryLoad(*this))
951   Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"PackageTrailer_SerializeFail", "Package is unloadable: {FileName}. Reason: Failed to deserialize trailer. ", ("FileName", PackageFilename))
954   Возвращает false
957 Возвращает true
```

<a id="sym-1176649"></a>

## FPackageReader::SerializePackageTrailer

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 960 · function

```
bool FPackageReader::SerializePackageTrailer(FAssetPackageData & PackageData)
```

AST · строки 960–978

```
962 Если (!StartSerializeSection(PackageFileSummary.PayloadTocOffset))
964   Вызывает PackageData.SetHasVirtualizedPayloads(false)
965   Возвращает true
968 Объявляет — UE::FPackageTrailer Trailer;
969 Если (!Trailer.TryLoad(*this))
972   Вызывает PackageData.SetHasVirtualizedPayloads(false)
973   Возвращает true
976 Вызывает PackageData.SetHasVirtualizedPayloads(Trailer.GetNumPayloads(UE::EPayloadStorageType::Virtualized) > 0)
977 Возвращает true
```

<a id="sym-1176650"></a>

## FPackageReader::ApplyRelocationToImportMapAndSoftPackageReferenceList

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 980 · function

```
void FPackageReader::ApplyRelocationToImportMapAndSoftPackageReferenceList(FStringView LoadedPackageName,TArray<FName> & InOutSoftPackageReferenceList,TArray<TPair<FName,UE::AssetRegistry::EExtraDependencyFlags>> & InOutExtraPackageDependencies)
```

AST · строки 980–1004

```
984 Ветка препроцессора — #if WITH_EDITOR
985   Объявляет — UE::Package::Relocation::Private::FPackageRelocationContext RelocationArgs;
986   Если (UE::Package::Relocation::Private::ShouldApplyRelocation(PackageFileSummary, LoadedPackageName, RelocationArgs))
988     Вызывает UE_LOGF(LogPackageRelocation, Verbose, "Detected relocated package (%.*ls). The package was saved as (%ls).", LoadedPackageName.Len(), LoadedPackageName.GetData(), *PackageFileSummary.PackageName)
990     Вызывает UE::Package::Relocation::Private::ApplyRelocationToObjectImportMap(RelocationArgs, ImportMap)
991     Вызывает UE::Package::Relocation::Private::ApplyRelocationToNameArray(RelocationArgs, InOutSoftPackageReferenceList)
992     Перебор — for (TPair<FName, UE::AssetRegistry::EExtraDependencyFlags>& Pair : InOutExtraPackageDependencies)
994       Объявляет — FNameBuilder Package(Pair.Key);
995       Объявляет — FNameBuilder RelocatedPackageName;
996       Если (UE::Package::Relocation::Private::TryRelocateReference( RelocationArgs, Package.ToView(), RelocatedPackageName))
999         Записывает в Pair.Key значение *RelocatedPackageName
```

<a id="sym-1176651"></a>

## FPackageReader::ReadAssetDataFromThumbnailCache

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1006 · function

```
bool FPackageReader::ReadAssetDataFromThumbnailCache(TArray<FAssetData * > & AssetDataList)
```

AST · строки 1006–1036

```
1008 Если (!SerializeThumbnailMap())
1010   Возвращает false
1014 Перебор — for(const FObjectFullNameAndThumbnail& Thumbnail : ThumbnailMap)
1016   Объявляет — FString ClassName;
1017   Объявляет — FString PackageName;
1018   Объявляет — FString ObjectName;
1019   Объявляет — FString SubobjectName;
1020   Вызывает FPackageName::SplitFullObjectPath(Thumbnail.ObjectFullName.ToString(), ClassName, PackageName, ObjectName, SubobjectName)
1021   Объявляет — FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
1024   Вызывает AssetDataList.Add(new FAssetData( FName(PackageName), FName(PackagePath), FName(ObjectName), // AssetName FTopLevelAssetPath(ClassName), FAssetDataTagMap(), PackageFileSummary.ChunkIDs, PackageFileSummary.GetPackageFlags()) )
1035 Возвращает true
```

<a id="sym-1176652"></a>

## FPackageReader::ReadAssetRegistryDataFromCookedPackage

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1038 · function

```
bool FPackageReader::ReadAssetRegistryDataFromCookedPackage(TArray<FAssetData * > & AssetDataList,bool & bOutIsCookedWithoutAssetData)
```

AST · строки 1038–1093

```
1040 Объявляет — FString PackageName;
1041 Если (!TryGetLongPackageName(PackageName))
1043   Возвращает false
1046 Объявляет — bool bFoundAtLeastOneAsset = false;
1052 Если (UEVer() >= VER_UE4_COOKED_ASSETS_IN_EDITOR_SUPPORT)
1054   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
1056   Если (!SerializeNameMap() || !SerializeImportMap() || !SerializeExportMap())
1058     Возвращает false
1060   Перебор — for (const FObjectExport& Export : ExportMap)
1062     Если (Export.bIsAsset)
1065       Объявляет — FString ObjectClassName;
1066       Если (Export.ClassIndex.IsNull())
1068         Записывает в ObjectClassName значение UClass::StaticClass()->GetPathName()
1070       Иначе
1070         Если (Export.ClassIndex.IsExport())
1072           Объявляет — const FObjectExport& ClassExport = ExportMap[Export.ClassIndex.ToExport()];
1073           Записывает в ObjectClassName значение PackageName
1074           Обновляет ObjectClassName операцией += с '.'
1075           Вызывает ClassExport.ObjectName.AppendString(ObjectClassName)
1077         Иначе
1077           Если (Export.ClassIndex.IsImport())
1079             Объявляет — const FObjectImport& ClassImport = ImportMap[Export.ClassIndex.ToImport()];
1080             Объявляет — const FObjectImport& ClassPackageImport = ImportMap[ClassImport.OuterIndex.ToImport()];
1081             Вызывает ClassPackageImport.ObjectName.AppendString(ObjectClassName)
1082             Обновляет ObjectClassName операцией += с '.'
1083             Вызывает ClassImport.ObjectName.AppendString(ObjectClassName)
1086       Вызывает AssetDataList.Add(new FAssetData(FName(*PackageName), FName(*PackagePath), Export.ObjectName, FTopLevelAssetPath(ObjectClassName), FAssetDataTagMap(), TArray<int32>(), GetPackageFlags()))
1087       Записывает в bFoundAtLeastOneAsset значение true
1091 Записывает в bOutIsCookedWithoutAssetData значение !bFoundAtLeastOneAsset
1092 Возвращает true
```

<a id="sym-1176653"></a>

## FPackageReader::ReadDependencyData

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1095 · function

```
bool FPackageReader::ReadDependencyData(FPackageDependencyData & OutDependencyData,EReadOptions Options)
```

AST · строки 1095–1174

```
1097 Объявляет — FString PackageNameString;
1098 Если (!TryGetLongPackageName(PackageNameString))
1101   Возвращает false
1104 Записывает в OutDependencyData.PackageName значение FName(*PackageNameString)
1105 Если (!EnumHasAnyFlags(Options, EReadOptions::PackageData | EReadOptions::Dependencies))
1107   Возвращает true
1110 Если (!SerializeNameMap() || !SerializeImportMap())
1112   Возвращает false
1115 Если (EnumHasAnyFlags(Options, EReadOptions::PackageData))
1117   Записывает в OutDependencyData.bHasPackageData значение true
1118   Объявляет — FAssetPackageData& PackageData = OutDependencyData.PackageData;
1119   Записывает в PackageData.DiskSize значение PackageFileSize
1120   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1121     Вызывает PackageData.SetPackageSavedHash(PackageFileSummary.GetSavedHash())
1123   Вызывает PackageData.SetCustomVersions(PackageFileSummary.GetCustomVersionContainer().GetAllVersions())
1124   Записывает в PackageData.FileVersionUE значение PackageFileSummary.GetFileVersionUE()
1125   Записывает в PackageData.FileVersionLicenseeUE значение PackageFileSummary.GetFileVersionLicenseeUE()
1126   Вызывает PackageData.SetIsLicenseeVersion(PackageFileSummary.SavedByEngineVersion.IsLicenseeVersion())
1127   Записывает в PackageData.Extension значение FPackagePath::ParseExtension(PackageFilename)
1131   Вызывает PackageData.SetPackageLocation(FPackageName::EPackageLocationFilter( uint8(FPackageName::EPackageLocationFilter::FileSystem) | uint8(PackageData.GetPackageLocation())))
1134   Если (!SerializeImportedClasses(ImportMap, PackageData.ImportedClasses))
1136     Возвращает false
1138   Если (!SerializePackageTrailer(PackageData))
1140     Возвращает false
1144 Если (EnumHasAnyFlags(Options, EReadOptions::Dependencies))
1146   Записывает в OutDependencyData.bHasDependencyData значение true
1147   Если (!SerializeSoftPackageReferenceList())
1149     Возвращает false
1151   Объявляет — FLinkerTables SearchableNames;
1152   Если (!SerializeSearchableNamesMap(SearchableNames))
1154     Возвращает false
1157   Объявляет — TBitArray<> ImportUsedInGame;
1158   Объявляет — TBitArray<> SoftPackageUsedInGame;
1159   Объявляет — TArray<TPair<FName, UE::AssetRegistry::EExtraDependencyFlags>> ExtraPackageDependencies;
1160   Если (!SerializeAssetRegistryDependencyData(ImportUsedInGame, SoftPackageUsedInGame, ExtraPackageDependencies))
1162     Возвращает false
1165   Вызывает ApplyRelocationToImportMapAndSoftPackageReferenceList(PackageNameString, SoftPackageReferenceList, ExtraPackageDependencies)
1168   Вызывает OutDependencyData.LoadDependenciesFromPackageHeader(OutDependencyData.PackageName, ImportMap, SoftPackageReferenceList, SearchableNames.SearchableNamesMap, ImportUsedInGame, SoftPackageUsedInGame, ExtraPackageDependencies)
1173 Возвращает true
```

<a id="sym-1176654"></a>

## FPackageReader::SerializeNameMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1176 · function

```
bool FPackageReader::SerializeNameMap()
```

AST · строки 1176–1219

```
1178 Если (NameMap.Num() > 0)
1180   Возвращает true
1182 Если ( PackageFileSummary.NameCount > 0 )
1184   Если (!StartSerializeSection(PackageFileSummary.NameOffset))
1186     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning, "SerializeNameMapInvalidNameOffset", "Package is unloadable: {FileName}. Reason: Failed to seek to name table offset {NameOffset} in package of size {PackageSize}", ("FileName", PackageFilename), ("NameOffset", PackageFileSummary.NameOffset), ("PackageSize", PackageFileSize))
1189     Возвращает false
1192   Объявляет — const int MinSizePerNameEntry = 1;
1193   Если (PackageFileSize < Tell() + PackageFileSummary.NameCount * MinSizePerNameEntry)
1195     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning, "SerializeNameMapInvalidNameCount", "Package is unloadable: {FileName}. Reason: Name table count {NameCount} in package of size {PackageSize} at name offset {NameOffset}", ("FileName", PackageFilename), ("NameCount", PackageFileSummary.NameCount), ("NameOffset", PackageFileSummary.NameOffset), ("PackageSize", PackageFileSize))
1198     Возвращает false
1201   Цикл — for ( int32 NameMapIdx = 0; NameMapIdx < PackageFileSummary.NameCount; ++NameMapIdx )
1204     Объявляет — FNameEntrySerialized NameEntry(ENAME_LinkerConstructor);
1205     Операция — *this << NameEntry
1206     Если (IsError())
1208       Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning, "SerializeNameMapInvalidName", "Package is unloadable: {FileName}. Reason: Invalid name at index {NameIndex}", ("FileName", PackageFilename), ("NameIndex", NameMapIdx))
1211       Вызывает NameMap.Reset()
1212       Возвращает false
1214     Вызывает NameMap.Add(FName(NameEntry))
1218 Возвращает true
```

<a id="sym-1176655"></a>

## FPackageReader::SerializeImportMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1221 · function

```
bool FPackageReader::SerializeImportMap()
```

AST · строки 1221–1256

```
1223 Если (ImportMap.Num() > 0)
1225   Возвращает true
1228 Если ( PackageFileSummary.ImportCount > 0 )
1230   Если (!StartSerializeSection(PackageFileSummary.ImportOffset))
1232     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeImportMapInvalidImportOffset", PackageFilename)
1233     Возвращает false
1236   Объявляет — const int MinSizePerImport = 1;
1237   Если (PackageFileSize < Tell() + PackageFileSummary.ImportCount * MinSizePerImport)
1239     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeImportMapInvalidImportCount", PackageFilename)
1240     Возвращает false
1242   Вызывает ImportMap.Reserve(PackageFileSummary.ImportCount)
1243   Цикл — for ( int32 ImportMapIdx = 0; ImportMapIdx < PackageFileSummary.ImportCount; ++ImportMapIdx )
1245     Операция — *this << ImportMap.Emplace_GetRef()
1246     Если (IsError())
1248       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeImportMapInvalidImport", PackageFilename)
1249       Вызывает ImportMap.Reset()
1250       Возвращает false
1255 Возвращает true
```

<a id="sym-1176656"></a>

## FPackageReader::SerializeImportedClasses

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1261 · function

```
bool FPackageReader::SerializeImportedClasses(const TArray<FObjectImport> & InImportMap,TArray<FName> & OutClassNames)
```

AST · строки 1261–1373

```
1263 Вызывает OutClassNames.Reset()
1265 Объявляет — TSet<int32> ClassImportIndices;
1267 Если (PackageFileSummary.ExportCount > 0)
1269   Если (!StartSerializeSection(PackageFileSummary.ExportOffset))
1271     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeExportMapInvalidExportOffset", PackageFilename)
1272     Возвращает false
1275   Объявляет — const int MinSizePerExport = 1;
1276   Если (PackageFileSize < Tell() + PackageFileSummary.ExportCount * MinSizePerExport)
1278     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeExportMapInvalidExportCount", PackageFilename)
1279     Возвращает false
1281   Объявляет — FObjectExport ExportBuffer;
1282   Цикл — for (int32 ExportMapIdx = 0; ExportMapIdx < PackageFileSummary.ExportCount; ++ExportMapIdx)
1284     Операция — *this << ExportBuffer
1285     Если (IsError())
1287       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeExportMapInvalidExport", PackageFilename)
1288       Возвращает false
1290     Если (ExportBuffer.ClassIndex.IsImport())
1292       Вызывает ClassImportIndices.Add(ExportBuffer.ClassIndex.ToImport())
1303 Цикл — for (int32 ImportIndex = 0; ImportIndex < InImportMap.Num(); ++ImportIndex)
1305   Объявляет — const FObjectImport& ObjectImport = InImportMap[ImportIndex];
1306   Если (ObjectImport.ClassPackage == CoreUObjectPackageName && ObjectImport.ClassName == ScriptStructName)
1308     Вызывает ClassImportIndices.Add(ImportIndex)
1312 Объявляет — TArray<FName, TInlineAllocator<5>> ParentChain;
1313 Объявляет — FNameBuilder ClassObjectPath;
1314 Перебор — for (int32 ClassImportIndex : ClassImportIndices)
1316   Вызывает ParentChain.Reset()
1317   Вызывает ClassObjectPath.Reset()
1318   Если (!InImportMap.IsValidIndex(ClassImportIndex))
1320     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeImportedClassesInvalidClassIndex", PackageFilename)
1321     Возвращает false
1323   Объявляет — bool bParentChainComplete = false;
1324   Объявляет — int32 CurrentParentIndex = ClassImportIndex;
1325   Цикл — for (;;)
1327     Объявляет — const FObjectImport& ObjectImport = InImportMap[CurrentParentIndex];
1328     Вызывает ParentChain.Add(ObjectImport.ObjectName)
1329     Если (ObjectImport.OuterIndex.IsImport())
1331       Записывает в CurrentParentIndex значение ObjectImport.OuterIndex.ToImport()
1332       Если (!InImportMap.IsValidIndex(CurrentParentIndex))
1334         Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeImportedClassesInvalidImportInParentChain", PackageFilename)
1336         Возвращает false
1339     Иначе
1339       Если (ObjectImport.OuterIndex.IsNull())
1341         Записывает в bParentChainComplete значение true
1342         Выходит из ближайшего цикла или switch — break;
1344       Иначе
1346         Вызывает check(ObjectImport.OuterIndex.IsExport())
1350         Выходит из ближайшего цикла или switch — break;
1354   Если (bParentChainComplete)
1356     Объявляет — int32 NumTokens = ParentChain.Num();
1357     Вызывает check(NumTokens >= 1)
1358     Объявляет — const TCHAR Delimiters[] = { TEXT('.'), SUBOBJECT_DELIMITER_CHAR, TEXT('.') };
1359     Объявляет — int32 DelimiterIndex = 0;
1360     Вызывает ParentChain[NumTokens - 1].AppendString(ClassObjectPath)
1361     Цикл — for (int32 TokenIndex = NumTokens - 2; TokenIndex >= 0; --TokenIndex)
1363       Операция — ClassObjectPath << Delimiters[DelimiterIndex]
1364       Записывает в DelimiterIndex значение FMath::Min(DelimiterIndex+1, static_cast<int32>(UE_ARRAY_COUNT(Delimiters))-1)
1365       Вызывает ParentChain[TokenIndex].AppendString(ClassObjectPath)
1367     Вызывает OutClassNames.Emplace(ClassObjectPath)
1371 Вызывает OutClassNames.Sort(FNameLexicalLess())
1372 Возвращает true
```

<a id="sym-1176657"></a>

## FPackageReader::SerializeExportMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1375 · function

```
bool FPackageReader::SerializeExportMap()
```

AST · строки 1375–1410

```
1377 Если (ExportMap.Num() > 0)
1379   Возвращает true
1382 Если (PackageFileSummary.ExportCount > 0)
1384   Если (!StartSerializeSection(PackageFileSummary.ExportOffset))
1386     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeExportMapInvalidExportOffset", PackageFilename)
1387     Возвращает false
1390   Объявляет — const int MinSizePerExport = 1;
1391   Если (PackageFileSize < Tell() + PackageFileSummary.ExportCount * MinSizePerExport)
1393     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeExportMapInvalidExportCount", PackageFilename)
1394     Возвращает false
1396   Вызывает ExportMap.Reserve(PackageFileSummary.ExportCount)
1397   Цикл — for (int32 ExportMapIdx = 0; ExportMapIdx < PackageFileSummary.ExportCount; ++ExportMapIdx)
1399     Операция — *this << ExportMap.Emplace_GetRef()
1400     Если (IsError())
1402       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeExportMapInvalidExport", PackageFilename)
1403       Вызывает ExportMap.Reset()
1404       Возвращает false
1409 Возвращает true
```

<a id="sym-1176658"></a>

## FPackageReader::SerializeDependsMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1412 · function

```
bool FPackageReader::SerializeDependsMap()
```

AST · строки 1412–1447

```
1414 Если (DependsMap.Num() > 0)
1416   Возвращает true
1419 Если (PackageFileSummary.DependsOffset > 0 && PackageFileSummary.ExportCount > 0)
1421   Если (!StartSerializeSection(PackageFileSummary.DependsOffset))
1423     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeDependsMapInvalidOffset", PackageFilename)
1424     Возвращает false
1427   Объявляет — const int MinSizePerExport = 1;
1428   Если (PackageFileSize < Tell() + PackageFileSummary.ExportCount * MinSizePerExport)
1430     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeDependsMapInvalidExportCount", PackageFilename)
1431     Возвращает false
1433   Вызывает DependsMap.Reserve(PackageFileSummary.ExportCount)
1434   Цикл — for (int32 DependsMapIdx = 0; DependsMapIdx < PackageFileSummary.ExportCount; ++DependsMapIdx)
1436     Операция — *this << DependsMap.Emplace_GetRef()
1437     Если (IsError())
1439       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeDependsMapInvalidEntry", PackageFilename)
1440       Вызывает DependsMap.Reset()
1441       Возвращает false
1446 Возвращает true
```

<a id="sym-1176659"></a>

## FPackageReader::SerializeSoftPackageReferenceList

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1449 · function

```
bool FPackageReader::SerializeSoftPackageReferenceList()
```

AST · строки 1449–1516

```
1451 Если (SoftPackageReferenceList.Num() > 0)
1453   Возвращает true
1456 Если (UEVer() >= VER_UE4_ADD_STRING_ASSET_REFERENCES_MAP && PackageFileSummary.SoftPackageReferencesOffset > 0 && PackageFileSummary.SoftPackageReferencesCount > 0)
1458   Если (!StartSerializeSection(PackageFileSummary.SoftPackageReferencesOffset))
1460     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSoftPackageReferenceListInvalidReferencesOffset", PackageFilename)
1461     Возвращает false
1464   Объявляет — const int MinSizePerSoftPackageReference = 1;
1465   Если (PackageFileSize < Tell() + PackageFileSummary.SoftPackageReferencesCount * MinSizePerSoftPackageReference)
1467     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSoftPackageReferenceListInvalidReferencesCount", PackageFilename)
1468     Возвращает false
1471   Вызывает SoftPackageReferenceList.Reserve(PackageFileSummary.SoftPackageReferencesCount)
1472   Если (UEVer() < VER_UE4_ADDED_SOFT_OBJECT_PATH)
1474     Цикл — for (int32 ReferenceIdx = 0; ReferenceIdx < PackageFileSummary.SoftPackageReferencesCount; ++ReferenceIdx)
1476       Объявляет — FString PackageName;
1477       Операция — *this << PackageName
1478       Если (IsError())
1480         Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSoftPackageReferenceListInvalidReferencePreSoftObjectPath", PackageFilename)
1481         Вызывает SoftPackageReferenceList.Reset()
1482         Возвращает false
1485       Если (UEVer() < VER_UE4_KEEP_ONLY_PACKAGE_NAMES_IN_STRING_ASSET_REFERENCES_MAP)
1487         Записывает в PackageName значение FPackageName::GetNormalizedObjectPath(PackageName)
1488         Если (!PackageName.IsEmpty())
1490           Записывает в PackageName значение FPackageName::ObjectPathToPackageName(PackageName)
1494       Вызывает SoftPackageReferenceList.Add(FName(*PackageName))
1497   Иначе
1499     Цикл — for (int32 ReferenceIdx = 0; ReferenceIdx < PackageFileSummary.SoftPackageReferencesCount; ++ReferenceIdx)
1501       Объявляет — FName PackageName;
1502       Операция — *this << PackageName
1503       Если (IsError())
1505         Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSoftPackageReferenceListInvalidReference", PackageFilename)
1506         Вызывает SoftPackageReferenceList.Reset()
1507         Возвращает false
1510       Вызывает SoftPackageReferenceList.Add(PackageName)
1515 Возвращает true
```

<a id="sym-1176660"></a>

## FPackageReader::SerializeSoftObjectPathMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1518 · function

```
bool FPackageReader::SerializeSoftObjectPathMap()
```

AST · строки 1518–1570

```
1520 Если (SoftObjectPathMap.Num() > 0)
1522   Возвращает true
1525 Если (PackageFileSummary.SoftObjectPathsOffset > 0 && PackageFileSummary.SoftObjectPathsCount > 0)
1527   Если (!StartSerializeSection(PackageFileSummary.SoftObjectPathsOffset))
1529     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSoftObjectPathMapListInvalidOffset", PackageFilename)
1530     Возвращает false
1533   Объявляет — int32 MinSizePerSoftObjectPath = 0;
1534   Если (UEVer() < VER_UE4_ADDED_SOFT_OBJECT_PATH)
1536     Записывает в MinSizePerSoftObjectPath значение 8
1538   Иначе
1538     Если (UEVer() < EUnrealEngineObjectUE5Version::FSOFTOBJECTPATH_REMOVE_ASSET_PATH_FNAMES)
1540       Записывает в MinSizePerSoftObjectPath значение 8 + 8
1542     Иначе
1544       Записывает в MinSizePerSoftObjectPath значение 8 + 8 + 8
1547   Если (PackageFileSize < Tell() + PackageFileSummary.SoftObjectPathsCount * MinSizePerSoftObjectPath)
1549     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSoftObjectPathMapInvalidCount", PackageFilename)
1550     Возвращает false
1553   Вызывает SoftObjectPathMap.Reserve(PackageFileSummary.SoftObjectPathsCount)
1554   Цикл — for (int32 PathIdx = 0; PathIdx < PackageFileSummary.SoftObjectPathsCount; ++PathIdx)
1556     Объявляет — FSoftObjectPath Path;
1557     Вызывает Path.SerializePath(*this)
1558     Если (IsError())
1560       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSoftObjectPathMapInvalidPath", PackageFilename)
1561       Вызывает SoftObjectPathMap.Reset()
1562       Возвращает false
1565     Вызывает SoftObjectPathMap.Add(Path)
1569 Возвращает true
```

<a id="sym-1176661"></a>

## FPackageReader::SerializeGatherableTextDataMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1572 · function

```
bool FPackageReader::SerializeGatherableTextDataMap()
```

AST · строки 1572–1610

```
1574 Если (GatherableTextDataMap.Num() > 0)
1576   Возвращает true
1579 Если (PackageFileSummary.GatherableTextDataCount > 0 && PackageFileSummary.GatherableTextDataOffset > 0)
1581   Если (!StartSerializeSection(PackageFileSummary.GatherableTextDataOffset))
1583     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeGatherableTextDataMapInvalidOffset", PackageFilename)
1584     Возвращает false
1587   Объявляет — int32 MinSizePerText = 8 + 8 + 4;
1588   Если (PackageFileSize < Tell() + PackageFileSummary.GatherableTextDataCount * MinSizePerText)
1590     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeGatherableTextDataMapInvalidCount", PackageFilename)
1591     Возвращает false
1594   Вызывает GatherableTextDataMap.Reset(PackageFileSummary.GatherableTextDataCount)
1595   Цикл — for (int32 Index = 0; Index < PackageFileSummary.GatherableTextDataCount; ++Index)
1597     Объявляет — FGatherableTextData Data;
1598     Операция — *this << Data
1599     Если (IsError())
1601       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeGatherableTextDataMapInvalidEntry", PackageFilename)
1602       Вызывает GatherableTextDataMap.Reset()
1603       Возвращает false
1605     Вызывает GatherableTextDataMap.Emplace(MoveTemp(Data))
1609 Возвращает true
```

<a id="sym-1176662"></a>

## FPackageReader::SerializeThumbnailMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1612 · function

```
bool FPackageReader::SerializeThumbnailMap()
```

AST · строки 1612–1673

```
1614 Если (ThumbnailMap.Num() > 0)
1616   Возвращает true
1619 Если (PackageFileSummary.ThumbnailTableOffset > 0)
1621   Если (!StartSerializeSection(PackageFileSummary.ThumbnailTableOffset))
1623     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeThumbnailMapInvalidOffset", PackageFilename)
1624     Возвращает false
1627   Объявляет — FString PackageName;
1628   Если (!TryGetLongPackageName(PackageName))
1630     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeThumbnailMapNoPackageName", PackageFilename)
1631     Возвращает false
1634   Объявляет — int32 NumThumbnails = 0;
1635   Операция — *this << NumThumbnails
1636   Если (IsError() || NumThumbnails < 0)
1638     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeThumbnailMapInvalidCount", PackageFilename)
1639     Возвращает false
1642   Объявляет — int32 MinSizePerThumbnail = 8 + 8 + 4;
1643   Если (PackageFileSize < Tell() + PackageFileSummary.GatherableTextDataCount * MinSizePerThumbnail)
1645     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeThumbnailMapInvalidCount", PackageFilename)
1646     Возвращает false
1648   Вызывает ThumbnailMap.Reset(NumThumbnails)
1650   Цикл — for (int32 Index=0; Index < NumThumbnails; ++Index)
1652     Объявляет — FString ObjectClassName;
1653     Операция — *this << ObjectClassName
1654     Объявляет — FString ObjectPathWithoutPackageName;
1655     Операция — *this << ObjectPathWithoutPackageName
1656     Объявляет — int32 Offset = 0;
1657     Операция — *this << Offset
1659     Если (IsError())
1661       Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeThumbnailMapInvalidEntry", PackageFilename)
1662       Возвращает false
1665     Объявляет — FObjectFullNameAndThumbnail Thumbnail;
1666     Записывает в Thumbnail.ObjectFullName значение FName(WriteToString<FName::StringBufferSize>(ObjectClassName, TEXT(" "), PackageName, TEXT("."), ObjectPathWithoutPackageName))
1667     Записывает в Thumbnail.FileOffset значение Offset
1668     Вызывает ThumbnailMap.Emplace(MoveTemp(Thumbnail))
1672 Возвращает true
```

<a id="sym-1176663"></a>

## FPackageReader::SerializeEditorOnlyFlags

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1675 · function

```
bool FPackageReader::SerializeEditorOnlyFlags(TBitArray<> & OutImportUsedInGame,TBitArray<> & OutSoftPackageUsedInGame)
```

AST · строки 1675–1719

```
1677 Если (AssetRegistryDependencyDataOffset == INDEX_NONE && !(PackageFileSummary.GetPackageFlags() & PKG_FilterEditorOnly) && StartSerializeSection(PackageFileSummary.AssetRegistryDataOffset))
1681   Объявляет — UE::AssetRegistry::FDeserializePackageData DeserializePackageData;
1682   Объявляет — UE::AssetRegistry::EReadPackageDataMainErrorCode Error;
1683   Если (!DeserializePackageData.DoSerialize(*this, PackageFileSummary, Error))
1685     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("EReadPackageDataMainErrorCode::InvalidTagCount", PackageFilename)
1686     Возвращает false
1688   Записывает в AssetRegistryDependencyDataOffset значение DeserializePackageData.DependencyDataOffset
1691 Если (AssetRegistryDependencyDataOffset == INDEX_NONE)
1695   Вызывает OutImportUsedInGame.Init(true, ImportMap.Num())
1696   Вызывает OutSoftPackageUsedInGame.Init(true, SoftPackageReferenceList.Num())
1697   Возвращает true
1700 Вызывает ClearError()
1701 Вызывает Loader->ClearError()
1703 Объявляет — UE::AssetRegistry::FReadPackageDataDependenciesArgs Args;
1704 Записывает в Args.BinaryNameAwareArchive значение this
1705 Записывает в Args.AssetRegistryDependencyDataOffset значение AssetRegistryDependencyDataOffset
1706 Записывает в Args.NumImports значение ImportMap.Num()
1707 Записывает в Args.NumSoftPackageReferences значение SoftPackageReferenceList.Num()
1708 Записывает в Args.PackageVersion значение PackageFileSummary.GetFileVersionUE()
1710 Если (!UE::AssetRegistry::ReadPackageDataDependencies(Args))
1712   Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeAssetRegistryDependencyData", PackageFilename)
1713   Возвращает false
1715 Записывает в OutImportUsedInGame значение MoveTemp(Args.ImportUsedInGame)
1716 Записывает в OutSoftPackageUsedInGame значение MoveTemp(Args.SoftPackageUsedInGame)
1718 Возвращает true
```

<a id="sym-1176664"></a>

## FPackageReader::SerializeSearchableNamesMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1721 · function

```
bool FPackageReader::SerializeSearchableNamesMap(FLinkerTables & OutSearchableNames)
```

AST · строки 1721–1740

```
1723 Если (UEVer() >= VER_UE4_ADDED_SEARCHABLE_NAMES && PackageFileSummary.SearchableNamesOffset > 0)
1725   Если (!StartSerializeSection(PackageFileSummary.SearchableNamesOffset))
1727     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSearchableNamesMapInvalidOffset", PackageFilename)
1728     Возвращает false
1731   Вызывает OutSearchableNames.SerializeSearchableNamesMap(*this)
1732   Если (IsError())
1734     Вызывает UE_PACKAGEREADER_CORRUPTPACKAGE_WARNING("SerializeSearchableNamesMapInvalidSearchableNamesMap", PackageFilename)
1735     Возвращает false
1739 Возвращает true
```

<a id="sym-1176665"></a>

## FPackageReader::Serialize

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1742 · function

```
void FPackageReader::Serialize(void * V,int64 Length)
```

AST · строки 1742–1750

```
1744 Вызывает check(Loader)
1745 Вызывает Loader->Serialize( V, Length )
1746 Если (Loader->IsError())
1748   Вызывает SetError()
```

<a id="sym-1176666"></a>

## FPackageReader::Precache

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1752 · function

```
bool FPackageReader::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

AST · строки 1752–1756

```
1754 Вызывает check(Loader)
1755 Возвращает Loader->Precache( PrecacheOffset, PrecacheSize )
```

<a id="sym-1176667"></a>

## FPackageReader::Seek

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1758 · function

```
void FPackageReader::Seek(int64 InPos)
```

AST · строки 1758–1766

```
1760 Вызывает check(Loader)
1761 Вызывает Loader->Seek( InPos )
1762 Если (Loader->IsError())
1764   Вызывает SetError()
```

<a id="sym-1176668"></a>

## FPackageReader::Tell

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1768 · function

```
int64 FPackageReader::Tell()
```

AST · строки 1768–1772

```
1770 Вызывает check(Loader)
1771 Возвращает Loader->Tell()
```

<a id="sym-1176669"></a>

## FPackageReader::TotalSize

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1774 · function

```
int64 FPackageReader::TotalSize()
```

AST · строки 1774–1778

```
1776 Вызывает check(Loader)
1777 Возвращает Loader->TotalSize()
```

<a id="sym-1176670"></a>

## FPackageReader::GetPackageFlags

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1780 · function

```
uint32 FPackageReader::GetPackageFlags() const
```

Возвращает результат PackageFileSummary.GetPackageFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1780–1783

```
1782 Возвращает PackageFileSummary.GetPackageFlags()
```

<a id="sym-1176671"></a>

## FPackageReader::operator <<

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1785 · function

```
FArchive & FPackageReader::operator <<(FName & Name)
```

Границы Ctags · строки 1785–1816

```
1787 Объявляет — int32 NameIndex;
1788 Объявляет — FArchive& Ar = *this;
1789 Операция — Ar << NameIndex
1791 Если ( !NameMap.IsValidIndex(NameIndex) )
1793   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package is unloadable: %ls. Reason: Bad name index %i/%i when reading package.", *PackageFilename, NameIndex, NameMap.Num() )
1796   Вызывает SetError()
1797   Возвращает *this
1801 Если (NameMap[NameIndex] == NAME_None)
1803   Объявляет — int32 TempNumber;
1804   Операция — Ar << TempNumber
1805   Записывает в Name значение NAME_None
1807 Иначе
1809   Объявляет — int32 Number;
1810   Операция — Ar << Number
1812   Записывает в Name значение FName(NameMap[NameIndex], Number)
1815 Возвращает *this
```

<a id="sym-1176672"></a>

## FPackageReader::operator <<

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1819 · function

```
FArchive & FPackageReader::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 1819–1851

```
1821 Объявляет — FArchive& Ar = *this;
1825 Если (SoftObjectPathMap.Num() > 0)
1827   Объявляет — int32 SoftObjectPathIndex = INDEX_NONE;
1828   Операция — Ar << SoftObjectPathIndex
1829   Если (SoftObjectPathMap.IsValidIndex(SoftObjectPathIndex))
1831     Записывает в Value значение SoftObjectPathMap[SoftObjectPathIndex]
1833     Ветка препроцессора — #if WITH_EDITOR
1834       Вызывает Value.PostLoadPath(this)
1837   Иначе
1839     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"SoftObjectPathInvalidIndex", "Package is unloadable: {FileName}. Reason: Bad soft object path index. Index: {Index}/{Count}", ("FileName", PackageFilename), ("Index", SoftObjectPathIndex), ("Count", SoftObjectPathMap.Num()))
1842     Записывает в Value значение FSoftObjectPath()
1843     Вызывает SetError()
1846 Иначе
1848   Вызывает FArchiveUObject::operator<<(Value)
1850 Возвращает Ar
```

<a id="sym-1176673"></a>

## FPackageReader::ConvertLinkerTableToPaths

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1853 · function

```
void FPackageReader::ConvertLinkerTableToPaths(FName InPackageName,TArray<FObjectExport> & InExportMap,TArray<FObjectImport> & InImportMap,TArray<FSoftObjectPath> & OutExports,TArray<FSoftObjectPath> & OutImports)
```

AST с фрагментами · строки 1853–1957

```
1856 Объявляет — TMap<FPackageIndex, FSoftObjectPath> ObjectForIndex;
1857 Объявляет — TFunction<FSoftObjectPath& (FPackageIndex Index)> GetSoftObjectPath;
1858 Объявляет — FSoftObjectPath EmptySoftObjectPath;
1859 Объявляет — int32 Counter = 0;
1860 Объявляет — int32 NumExports = InExportMap.Num();
1861 Объявляет — int32 NumImports = InImportMap.Num();
1862 Объявляет — int32 NumObjects = NumExports + NumImports;
1864 Вызывает ObjectForIndex.Reserve(NumObjects)
1865 Записывает в GetSoftObjectPath значение [&InImportMap, &InExportMap, &ObjectForIndex, &GetSoftObjectPath, &EmptySoftObjectPath, &Counter, NumObjects, InPackageName] (FPackageIndex Index) -> FSoftObjectPath& { if (++Counter > (NumObjects + 1) * 2) { // Recursive overflow should be impossible because every call fills in a new element of the table check(false); } ON_SCOPE_EXIT { --Counter; }; if (Index.IsNull()) { return EmptySoftObjectPath; } FSoftObjectPath* Existing = ObjectForIndex.Find(Index); if (Existing) { return *Existing; } FPackageIndex ParentIndex; FName ObjectName; if (Index.IsExport()) { int32 ExportIndex = Index.ToExport(); if (ExportIndex < InExportMap.Num()) { FObjectExport& Export = InExportMap[ExportIndex]; ParentIndex = Export.OuterIndex; ObjectName = Export.ObjectName; } } else { int32 ImportIndex = Index.ToImport(); if (ImportIndex < InImportMap.Num()) { FObjectImport& Import = InImportMap[ImportIndex]; ParentIndex = Import.OuterIndex; ObjectName = Import.ObjectName; } } FSoftObjectPath Result; if (!ObjectName.IsNone()) { FSoftObjectPath& ParentPath = GetSoftObjectPath(ParentIndex); if (ParentPath.IsNull()) { if (Index.IsExport()) { Result = FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath( InPackageName, ObjectName)); } else { Result = FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(ObjectName, NAME_None)); } } else if (ParentPath.GetAssetFName().IsNone()) { Result = FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(ParentPath.GetLongPackageFName(), ObjectName)); } else if (ParentPath.GetSubPathString().IsEmpty()) { Result = FSoftObjectPath::ConstructFromAssetPathAndSubpath( FTopLevelAssetPath(ParentPath.GetLongPackageFName(), ParentPath.GetAssetFName()), ObjectName.ToString()); } else { Result = FSoftObjectPath::ConstructFromAssetPathAndSubpath( FTopLevelAssetPath(ParentPath.GetLongPackageFName(), ParentPath.GetAssetFName()), ParentPath.GetSubPathString() + TEXT(".") + ObjectName.ToString()); } } // Note we have to look up the Element again in ObjectForIndex. We can not cache a FindOrAdd Result for Index // because we have potentially modified ObjectForIndex by calling GetSoftObjectPath(ParentIndex). return ObjectForIndex.Add(Index, Result); }
1947 Вызывает OutExports.Reset(NumExports)
1948 Цикл — for (int32 ExportIndex = 0; ExportIndex < NumExports; ++ExportIndex)
1950   Вызывает OutExports.Add(GetSoftObjectPath(FPackageIndex::FromExport(ExportIndex)))
1952 Вызывает OutImports.Reset(NumImports)
1953 Цикл — for (int32 ImportIndex = 0; ImportIndex < NumImports; ++ImportIndex)
1955   Вызывает OutImports.Add(GetSoftObjectPath(FPackageIndex::FromImport(ImportIndex)))
```

<a id="sym-1176674"></a>

## FPackageReader::ConvertLinkerTableToPaths::__anon9f5b92ba0302

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1868 · function

```
FSoftObjectPath & FPackageReader::ConvertLinkerTableToPaths::__anon9f5b92ba0302(FPackageIndex Index)
```

Лямбда AST с фрагментами · строки 1868–1946

```
1865 Захват лямбды — [&InImportMap, &InExportMap, &ObjectForIndex, &GetSoftObjectPath, &EmptySoftObjectPath, &Counter, NumObjects, InPackageName]
1869 Если (++Counter > (NumObjects + 1) * 2)
1872   Вызывает check(false)
1874 Операция — ON_SCOPE_EXIT { --Counter; }
1878 Если (Index.IsNull())
1880   Возвращает EmptySoftObjectPath
1882 Объявляет — FSoftObjectPath* Existing = ObjectForIndex.Find(Index);
1883 Если (Existing)
1885   Возвращает *Existing
1888 Объявляет — FPackageIndex ParentIndex;
1889 Объявляет — FName ObjectName;
1890 Если (Index.IsExport())
1892   Объявляет — int32 ExportIndex = Index.ToExport();
1893   Если (ExportIndex < InExportMap.Num())
1895     Объявляет — FObjectExport& Export = InExportMap[ExportIndex];
1896     Записывает в ParentIndex значение Export.OuterIndex
1897     Записывает в ObjectName значение Export.ObjectName
1900 Иначе
1902   Объявляет — int32 ImportIndex = Index.ToImport();
1903   Если (ImportIndex < InImportMap.Num())
1905     Объявляет — FObjectImport& Import = InImportMap[ImportIndex];
1906     Записывает в ParentIndex значение Import.OuterIndex
1907     Записывает в ObjectName значение Import.ObjectName
1910 Объявляет — FSoftObjectPath Result;
1911 Если (!ObjectName.IsNone())
1913   Объявляет — FSoftObjectPath& ParentPath = GetSoftObjectPath(ParentIndex);
1914   Если (ParentPath.IsNull())
1916     Если (Index.IsExport())
1918       Записывает в Result значение FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath( InPackageName, ObjectName))
1920     Иначе
1922       Записывает в Result значение FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(ObjectName, NAME_None))
1925   Иначе
1925     Если (ParentPath.GetAssetFName().IsNone())
1927       Записывает в Result значение FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(ParentPath.GetLongPackageFName(), ObjectName))
1929     Иначе
1929       Если (ParentPath.GetSubPathString().IsEmpty())
1931         Записывает в Result значение FSoftObjectPath::ConstructFromAssetPathAndSubpath( FTopLevelAssetPath(ParentPath.GetLongPackageFName(), ParentPath.GetAssetFName()), ObjectName.ToString())
1935       Иначе
1937         Записывает в Result значение FSoftObjectPath::ConstructFromAssetPathAndSubpath( FTopLevelAssetPath(ParentPath.GetLongPackageFName(), ParentPath.GetAssetFName()), ParentPath.GetSubPathString() + TEXT(".") + ObjectName.ToString())
1945 Возвращает ObjectForIndex.Add(Index, Result)
```

<a id="sym-1176675"></a>

## UE::AssetRegistry::FNameMapAwareArchive::FNameMapAwareArchive

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1968 · function

```
UE::AssetRegistry::FNameMapAwareArchive::FNameMapAwareArchive(FArchive & Inner)
```

AST · строки 1968–1970

```
1969 Инициализирует — : FArchiveProxy(Inner)
1970 Пустое тело функции.
```

<a id="sym-1176676"></a>

## UE::AssetRegistry::FNameMapAwareArchive::operator <<

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1972 · function

```
FArchive & UE::AssetRegistry::FNameMapAwareArchive::operator <<(FName & Name)
```

Границы Ctags · строки 1972–1995

```
1974 Объявляет — FArchive& Ar = *this;
1975 Объявляет — int32 NameIndex;
1976 Операция — Ar << NameIndex
1977 Объявляет — int32 Number = 0;
1978 Операция — Ar << Number
1980 Если (NameMap.IsValidIndex(NameIndex))
1983   Объявляет — FNameEntryId MappedName = NameMap[NameIndex];
1986   Записывает в Name значение FName::CreateFromDisplayId(MappedName, Number)
1988 Иначе
1990   Записывает в Name значение FName()
1991   Вызывает SetCriticalError()
1994 Возвращает *this
```

<a id="sym-1176677"></a>

## UE::AssetRegistry::FNameMapAwareArchive::SerializeNameMap

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 1997 · function

```
void UE::AssetRegistry::FNameMapAwareArchive::SerializeNameMap(const FPackageFileSummary & PackageFileSummary)
```

AST · строки 1997–2007

```
1999 Вызывает Seek(PackageFileSummary.NameOffset)
2000 Вызывает NameMap.Reserve(PackageFileSummary.NameCount)
2001 Объявляет — FNameEntrySerialized NameEntry(ENAME_LinkerConstructor);
2002 Цикл — for (int32 Idx = NameMap.Num(); Idx < PackageFileSummary.NameCount; ++Idx)
2004   Операция — *this << NameEntry
2005   Вызывает NameMap.Emplace(FName(NameEntry).GetDisplayIndex())
```

<a id="sym-1176678"></a>

## UE::AssetRegistry::ReconstructFullClassPath

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 2009 · function

```
FString UE::AssetRegistry::ReconstructFullClassPath(FArchive & BinaryArchive,const FString & PackageName,const FPackageFileSummary & PackageFileSummary,const FString & AssetClassName,const TArray<FObjectImport> * InImports=nullptr,const TArray<FObjectExport> * InExports=nullptr)
```

AST · строки 2009–2077

```
2012 Объявляет — FName ClassFName(*AssetClassName);
2013 Объявляет — FLinkerTables LinkerTables;
2014 Если (!InImports || !InExports)
2016   Объявляет — FNameMapAwareArchive NameMapArchive(BinaryArchive);
2017   Вызывает NameMapArchive.SerializeNameMap(PackageFileSummary)
2020   Если (!InImports)
2022     Вызывает BinaryArchive.Seek(PackageFileSummary.ImportOffset)
2023     Цикл — for (int32 ImportMapIndex = 0; ImportMapIndex < PackageFileSummary.ImportCount; ++ImportMapIndex)
2025       Операция — NameMapArchive << LinkerTables.ImportMap.Emplace_GetRef()
2028   Если (!InExports)
2030     Вызывает BinaryArchive.Seek(PackageFileSummary.ExportOffset)
2031     Цикл — for (int32 ExportMapIndex = 0; ExportMapIndex < PackageFileSummary.ExportCount; ++ExportMapIndex)
2033       Операция — NameMapArchive << LinkerTables.ExportMap.Emplace_GetRef()
2037 Если (InImports)
2039   Записывает в LinkerTables.ImportMap значение *InImports
2041 Если (InExports)
2043   Записывает в LinkerTables.ExportMap значение *InExports
2046 Объявляет — FString ClassPathName;
2049 Перебор — for (const FObjectExport& Export : LinkerTables.ExportMap)
2051   Если (Export.ClassIndex.IsImport())
2053     Если (LinkerTables.ImportMap[Export.ClassIndex.ToImport()].ObjectName == ClassFName)
2055       Записывает в ClassPathName значение LinkerTables.GetImportPathName(Export.ClassIndex.ToImport())
2056       Выходит из ближайшего цикла или switch — break;
2059   Иначе
2059     Если (Export.ClassIndex.IsExport())
2061       Если (LinkerTables.ExportMap[Export.ClassIndex.ToExport()].ObjectName == ClassFName)
2063         Записывает в ClassPathName значение LinkerTables.GetExportPathName(PackageName, Export.ClassIndex.ToExport())
2064         Выходит из ближайшего цикла или switch — break;
2068 Если (ClassPathName.IsEmpty())
2070   Вызывает UE_LOGF(LogAssetRegistry, Error, "Failed to find an import or export matching asset class short name \"%ls\".", *AssetClassName)
2072   Записывает в ClassPathName значение AssetClassName
2076 Возвращает ClassPathName
```

<a id="sym-1176679"></a>

## UE::AssetRegistry::FDeserializePackageData::DoSerialize

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 2079 · function

```
bool UE::AssetRegistry::FDeserializePackageData::DoSerialize(FArchive & BinaryArchive,const FPackageFileSummary & PackageFileSummary,EReadPackageDataMainErrorCode & OutError)
```

AST · строки 2079–2106

```
2082 Объявляет — const bool bPreDependencyFormat = PackageFileSummary.GetFileVersionUE() < VER_UE4_ASSETREGISTRY_DEPENDENCYFLAGS || !!(PackageFileSummary.GetPackageFlags() & PKG_FilterEditorOnly);
2085 Если (bPreDependencyFormat)
2087   Записывает в DependencyDataOffset значение INDEX_NONE
2089 Иначе
2091   Операция — BinaryArchive << DependencyDataOffset
2095 Записывает в ObjectCount значение 0
2096 Операция — BinaryArchive << ObjectCount
2097 Объявляет — const int64 PackageFileSize = BinaryArchive.TotalSize();
2098 Объявляет — const int32 MinBytesPerObject = 1;
2099 Если (BinaryArchive.IsError() || ObjectCount < 0 || PackageFileSize < BinaryArchive.Tell() + ObjectCount * MinBytesPerObject)
2101   Записывает в OutError значение EReadPackageDataMainErrorCode::InvalidObjectCount
2102   Возвращает false
2105 Возвращает true
```

<a id="sym-1176680"></a>

## UE::AssetRegistry::FDeserializeObjectPackageData::DoSerialize

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 2108 · function

```
bool UE::AssetRegistry::FDeserializeObjectPackageData::DoSerialize(FArchive & BinaryArchive,EReadPackageDataMainErrorCode & OutError)
```

AST · строки 2108–2124

```
2110 Объявляет — const int32 MinBytesPerTag = 1;
2111 Объявляет — const int64 PackageFileSize = BinaryArchive.TotalSize();
2113 Операция — BinaryArchive << ObjectPath
2114 Операция — BinaryArchive << ObjectClassName
2116 Операция — BinaryArchive << TagCount
2117 Если (BinaryArchive.IsError() || TagCount < 0 || PackageFileSize < BinaryArchive.Tell() + TagCount * MinBytesPerTag)
2119   Записывает в OutError значение EReadPackageDataMainErrorCode::InvalidTagCount
2120   Возвращает false
2123 Возвращает true
```

<a id="sym-1176681"></a>

## UE::AssetRegistry::FDeserializeTagData::DoSerialize

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 2126 · function

```
bool UE::AssetRegistry::FDeserializeTagData::DoSerialize(FArchive & BinaryArchive,EReadPackageDataMainErrorCode & OutError)
```

AST · строки 2126–2137

```
2128 Операция — BinaryArchive << Key
2129 Операция — BinaryArchive << Value
2130 Если (BinaryArchive.IsError())
2132   Записывает в OutError значение EReadPackageDataMainErrorCode::InvalidTag
2133   Возвращает false
2136 Возвращает true
```

<a id="sym-1176682"></a>

## UE::AssetRegistry::ReadPackageDataMain

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 2140 · function

```
bool UE::AssetRegistry::ReadPackageDataMain(FArchive & BinaryArchive,const FString & PackageName,const FPackageFileSummary & PackageFileSummary,int64 & OutDependencyDataOffset,TArray<FAssetData * > & OutAssetDataList,EReadPackageDataMainErrorCode & OutError,const TArray<FObjectImport> * InImports,const TArray<FObjectExport> * InExports)
```

AST · строки 2140–2254

```
2143 Записывает в OutError значение EReadPackageDataMainErrorCode::Unknown
2145 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
2146 Объявляет — const int64 PackageFileSize = BinaryArchive.TotalSize();
2147 Объявляет — const bool bIsMapPackage = (PackageFileSummary.GetPackageFlags() & PKG_ContainsMap) != 0;
2149 Объявляет — FDeserializePackageData DeserializePackageData;
2150 Если (!DeserializePackageData.DoSerialize(BinaryArchive, PackageFileSummary, OutError))
2152   Возвращает false
2155 Записывает в OutDependencyDataOffset значение DeserializePackageData.DependencyDataOffset
2158 Объявляет — UE::Package::Relocation::Private::FPackageRelocationContext RelocationArgs;
2159 Объявляет — const bool bIsRelocated = UE::Package::Relocation::Private::ShouldApplyRelocation(PackageFileSummary, PackageName, RelocationArgs);
2163 Если (bIsMapPackage)
2165   Объявляет — const bool bLegacyPackage = PackageFileSummary.GetFileVersionUE() < VER_UE4_PUBLIC_WORLDS;
2166   Объявляет — const bool bNoMapAsset = (DeserializePackageData.ObjectCount == 0);
2167   Если (bLegacyPackage || bNoMapAsset)
2169     Объявляет — FString AssetName = FPackageName::GetLongPackageAssetName(PackageName);
2170     Вызывает OutAssetDataList.Add(new FAssetData(FName(*PackageName), FName(*PackagePath), FName(*AssetName), FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("World")), FAssetDataTagMap(), PackageFileSummary.ChunkIDs, PackageFileSummary.GetPackageFlags()))
2175 Цикл — for (int32 ObjectIdx = 0; ObjectIdx < DeserializePackageData.ObjectCount; ++ObjectIdx)
2177   Объявляет — FDeserializeObjectPackageData ObjectPackageData;
2178   Если (!ObjectPackageData.DoSerialize(BinaryArchive, OutError))
2180     Возвращает false
2183   Объявляет — FAssetDataTagMap TagsAndValues;
2184   Вызывает TagsAndValues.Reserve(ObjectPackageData.TagCount)
2186   Цикл — for (int32 TagIdx = 0; TagIdx < ObjectPackageData.TagCount; ++TagIdx)
2188     Объявляет — FDeserializeTagData TagData;
2189     Если (!TagData.DoSerialize(BinaryArchive, OutError))
2191       Возвращает false
2194     Если (!TagData.Key.IsEmpty() && !TagData.Value.IsEmpty())
2196       Вызывает TagsAndValues.Add(FName(*TagData.Key), TagData.Value)
2200   Если (bIsRelocated)
2202     Вызывает UE::Private::ApplyRelocationToTagsAndValues(TagsAndValues, RelocationArgs)
2207   Если (bIsMapPackage && PackageFileSummary.GetFileVersionUE() < VER_UE4_PUBLIC_WORLDS)
2209     Если (ObjectPackageData.ObjectPath != FPackageName::GetLongPackageAssetName(PackageName))
2211       Переходит к следующей итерации — continue;
2216   Объявляет — const bool bFullObjectPath = ObjectPackageData.ObjectPath.StartsWith(TEXT("/"), ESearchCase::CaseSensitive);
2219   Если (!bFullObjectPath)
2224     Если (ObjectPackageData.ObjectPath.Contains(TEXT("."), ESearchCase::CaseSensitive))
2226       Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package is loadable but its AssetRegistry data is corrupt: %ls. Reason: Cannot make FAssetData for sub object %ls.", *PackageName, *ObjectPackageData.ObjectPath)
2229       Переходит к следующей итерации — continue;
2231     Записывает в ObjectPackageData.ObjectPath значение PackageName + TEXT(".") + ObjectPackageData.ObjectPath
2234   Иначе
2234     Если (PackageFileSummary.GetFileVersionUE() < VER_UE4_NON_OUTER_PACKAGE_IMPORT)
2236       Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package is loadable but has invalid data; resave the package! Package: %ls. Reason: Export %ls is invalid.", *PackageName, *ObjectPackageData.ObjectPath)
2239       Переходит к следующей итерации — continue;
2243   Если (!ObjectPackageData.ObjectClassName.IsEmpty() && FPackageName::IsShortPackageName(ObjectPackageData.ObjectClassName))
2245     Объявляет — int64 CurrentPos = BinaryArchive.Tell();
2246     Записывает в ObjectPackageData.ObjectClassName значение ReconstructFullClassPath(BinaryArchive, PackageName, PackageFileSummary, ObjectPackageData.ObjectClassName, InImports, InExports)
2248     Вызывает BinaryArchive.Seek(CurrentPos)
2250   Вызывает OutAssetDataList.Add(new FAssetData(PackageName, ObjectPackageData.ObjectPath, FTopLevelAssetPath(ObjectPackageData.ObjectClassName), MoveTemp(TagsAndValues), PackageFileSummary.ChunkIDs, PackageFileSummary.GetPackageFlags()))
2253 Возвращает true
```

<a id="sym-1176683"></a>

## UE::AssetRegistry::ReadPackageDataDependencies

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 2257 · function

```
bool UE::AssetRegistry::ReadPackageDataDependencies(FReadPackageDataDependenciesArgs & Args)
```

AST · строки 2257–2300

```
2261 Если (Args.AssetRegistryDependencyDataOffset == INDEX_NONE)
2264   Вызывает Args.ImportUsedInGame.Init(true, Args.NumImports)
2265   Вызывает Args.SoftPackageUsedInGame.Init(true, Args.NumSoftPackageReferences)
2266   Вызывает Args.ExtraPackageDependencies.Empty()
2267   Записывает в Args.AssetRegistryDependencyDataSize значение 0
2268   Возвращает true
2271 Объявляет — FArchive& Ar = *Args.BinaryNameAwareArchive;
2272 Вызывает Ar.Seek(Args.AssetRegistryDependencyDataOffset)
2273 Если (Ar.IsError())
2275   Возвращает false
2278 Операция — Ar << Args.ImportUsedInGame
2279 Операция — Ar << Args.SoftPackageUsedInGame
2280 Если (Args.PackageVersion >= EUnrealEngineObjectUE5Version::ASSETREGISTRY_PACKAGEBUILDDEPENDENCIES)
2284   Объявляет — TArray<TPair<FName, uint32>>& ExtraPackageDependenciesAsIntegers = reinterpret_cast<TArray<TPair<FName, uint32>>&>(Args.ExtraPackageDependencies);
2286   Операция — Ar << ExtraPackageDependenciesAsIntegers
2288 Иначе
2290   Вызывает Args.ExtraPackageDependencies.Empty()
2292 Если (Args.ImportUsedInGame.Num() != Args.NumImports || Args.SoftPackageUsedInGame.Num() != Args.NumSoftPackageReferences)
2295   Возвращает false
2298 Записывает в Args.AssetRegistryDependencyDataSize значение Ar.Tell() - Args.AssetRegistryDependencyDataOffset
2299 Возвращает !Ar.IsError()
```

<a id="sym-1176684"></a>

## FPackageReader::LinkerIndexToSoftObjectPath

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 2303 · function

```
TOptional<FSoftObjectPath> FPackageReader::LinkerIndexToSoftObjectPath(FPackageIndex Index)
```

AST · строки 2303–2394

```
2305 Если (Index.IsNull())
2307   Возвращает FSoftObjectPath()
2311 Объявляет — TArray<FName, TInlineAllocator<8>> PathElements;
2313 Объявляет — auto GetObjectResource = [this](FPackageIndex I) -> FObjectResource* { if (I.IsImport()) { if (ImportMap.IsValidIndex(I.ToImport())) { return &ImportMap[I.ToImport()]; } } else { if (ExportMap.IsValidIndex(I.ToExport())) { return &ExportMap[I.ToExport()]; } } UE_LOGFMT_LOC(LogAssetRegistry, Warning,"ConstructObjectPath_PackageIndexOutOfRange", "Package is unloadable: {FileName}. Reason: Bad object index {Index}. ", ("FileName", PackageFilename), ("Index", I.ForDebugging())); return nullptr; };
2336 Объявляет — FPackageIndex P1 = Index;
2337 Объявляет — FPackageIndex P2 = Index;
2338 Цикл с условием — while (!P1.IsNull())
2340   Объявляет — FObjectResource* Obj = GetObjectResource(P1);
2341   Если (!Obj)
2343     Возвращает {}
2345   Вызывает PathElements.Add(Obj->ObjectName)
2346   Записывает в P1 значение Obj->OuterIndex
2347   Если (P1.IsNull())
2350     Выходит из ближайшего цикла или switch — break;
2354   Цикл — for (int32 i=0; i <2; ++i)
2356     Если (!P2.IsNull())
2358       Объявляет — FObjectResource* Obj2 = GetObjectResource(P2);
2359       Если (!ensureMsgf(Obj2, TEXT("Unexpected null object resource traversing object path")))
2361         Возвращает {}
2363       Записывает в P2 значение Obj2->OuterIndex
2368   Если (P1 == P2)
2370     Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"PackageIndexOuterLoop", "Package is unloadable: {FileName}. Reason: Loop detected in outer chain of object index {Index}. ", ("FileName", PackageFilename), ("Index", Index.ForDebugging()))
2373     Возвращает {}
2378 Вызывает Algo::Reverse(PathElements)
2379 Если (PathElements.Num() == 2)
2381   Возвращает FSoftObjectPath(FTopLevelAssetPath(PathElements[0], PathElements[1]))
2383 Иначе
2383   Если (PathElements.Num() == 1)
2385     Возвращает FSoftObjectPath(FTopLevelAssetPath(PathElements[0], FName()))
2387   Иначе
2390     Объявляет — TStringBuilder<512> Builder;
2391     Вызывает Builder.Join(PathElements, '.')
2392     Возвращает FSoftObjectPath(Builder.ToView())
```

<a id="sym-1176685"></a>

## FPackageReader::LinkerIndexToSoftObjectPath::__anon9f5b92ba0402

Source/Runtime/AssetRegistry/Private/PackageReader.cpp, строка 2314 · function

```
FObjectResource * FPackageReader::LinkerIndexToSoftObjectPath::__anon9f5b92ba0402(FPackageIndex I)
```

Лямбда AST · строки 2314–2333

```
2313 Захват лямбды — [this]
2315 Если (I.IsImport())
2317   Если (ImportMap.IsValidIndex(I.ToImport()))
2319     Возвращает &ImportMap[I.ToImport()]
2322 Иначе
2324   Если (ExportMap.IsValidIndex(I.ToExport()))
2326     Возвращает &ExportMap[I.ToExport()]
2329 Вызывает UE_LOGFMT_LOC(LogAssetRegistry, Warning,"ConstructObjectPath_PackageIndexOutOfRange", "Package is unloadable: {FileName}. Reason: Bad object index {Index}. ", ("FileName", PackageFilename), ("Index", I.ForDebugging()))
2332 Возвращает nullptr
```

<a id="sym-1176686"></a>

## FPathTree::FPathTree

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 9 · function

```
FPathTree::FPathTree()
```

AST · строки 9–15

```
12 Объявляет — static const FName PathRoot = "/";
14 Вызывает ParentPathToChildPaths.FindOrAdd(PathRoot, {})
```

<a id="sym-1176687"></a>

## FPathTree::EnsureAdditionalCapacity

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 17 · function

```
void FPathTree::EnsureAdditionalCapacity(int32 NumNewPaths)
```

AST · строки 17–21

```
19 Вызывает ParentPathToChildPaths.Reserve(ParentPathToChildPaths.Num() + NumNewPaths)
20 Вызывает ChildPathToParentPath.Reserve(ChildPathToParentPath.Num() + NumNewPaths)
```

<a id="sym-1176688"></a>

## FPathTree::CachePath

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 23 · function

```
bool FPathTree::CachePath(FName InPath,TFunctionRef<void (FName)> OnPathAdded)
```

AST · строки 23–84

```
25 Если (InPath.IsNone())
27   Возвращает false
30 Если (ParentPathToChildPaths.Contains(InPath))
33   Возвращает false
36 Объявляет — TStringBuilder<FName::StringBufferSize> PathBuffer(InPlace, InPath);
37 Объявляет — FStringView PathView = PathBuffer.ToView();
38 Вызывает check(PathView.Len() >= 2)
39 Вызывает check(PathView [0] == '/')
40 Вызывает check(PathView[PathView.Len() - 1] != '/')
42 Объявляет — static const FName Root("/");
44 Объявляет — TArray<FName, TInlineAllocator<16>> NewPaths;
45 Вызывает NewPaths.Add(InPath)
46 Вызывает ParentPathToChildPaths.FindOrAdd(InPath, {})
47 Объявляет — FName LastPath = InPath;
50 Вызывает FPathViews::IterateAncestors(PathView, [this, &NewPaths, &LastPath, PathView](FStringView InAncestor) { if (InAncestor == PathView) { // Initial input path was already handled return true; } FName ParentPath = InAncestor.IsEmpty() ? Root : FName(InAncestor); ChildPathToParentPath.FindOrAdd(LastPath, ParentPath); uint32 Hash = GetTypeHash(ParentPath); TSet<FName>* Children = ParentPathToChildPaths.FindByHash(Hash, ParentPath); if (Children) { // Parent path already existed in tree, no need to continue looking at parents Children->Add(LastPath); return false; } else { ParentPathToChildPaths.AddByHash(Hash, ParentPath).Add(LastPath); NewPaths.Add(ParentPath); LastPath = ParentPath; return true; } })
78 Перебор — for (FName NewPath : ReverseIterate(NewPaths))
80   Вызывает OnPathAdded(NewPath)
83 Возвращает true
```

<a id="sym-1176689"></a>

## FPathTree::CachePath::__anon497109580102

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 50 · function

```
FPathTree::CachePath::__anon497109580102(FStringView InAncestor)
```

Лямбда AST · строки 50–75

```
50 Захват лямбды — [this, &NewPaths, &LastPath, PathView]
51 Если (InAncestor == PathView)
54   Возвращает true
57 Объявляет — FName ParentPath = InAncestor.IsEmpty() ? Root : FName(InAncestor);
58 Вызывает ChildPathToParentPath.FindOrAdd(LastPath, ParentPath)
60 Объявляет — uint32 Hash = GetTypeHash(ParentPath);
61 Объявляет — TSet<FName>* Children = ParentPathToChildPaths.FindByHash(Hash, ParentPath);
62 Если (Children)
65   Вызывает Children->Add(LastPath)
66   Возвращает false
68 Иначе
70   Вызывает ParentPathToChildPaths.AddByHash(Hash, ParentPath).Add(LastPath)
71   Вызывает NewPaths.Add(ParentPath)
72   Записывает в LastPath значение ParentPath
73   Возвращает true
```

<a id="sym-1176690"></a>

## FPathTree::RemovePath

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 86 · function

```
bool FPathTree::RemovePath(FName Path,TFunctionRef<void (FName)> OnPathRemoved)
```

AST · строки 86–134

```
88 Если (Path.IsNone())
90   Возвращает false
93 Объявляет — TSet<FName>* Children = ParentPathToChildPaths.Find(Path);
94 Если (!Children)
96   Объявляет — TStringBuilder<FName::StringBufferSize> PathString(InPlace, Path);
97   Вызывает checkf(!PathString.ToView().EndsWith(TEXT("/")), TEXT("Path tree arguments should not have trailing slashes: %s"), *PathString)
98   Возвращает false
102 Объявляет — TSet<FName> SubPathsToRemove;
103 Вызывает GetSubPaths(Path, SubPathsToRemove, /*bRecurse=*/true)
106 Вызывает SubPathsToRemove.Sort([](FName SubPathOne, FName SubPathTwo) { return SubPathOne.Compare(SubPathTwo) > 0; })
112 Перебор — for (const FName& SubPathToRemove : SubPathsToRemove)
114   Вызывает ParentPathToChildPaths.Remove(SubPathToRemove)
115   Вызывает ChildPathToParentPath.Remove(SubPathToRemove)
116   Вызывает OnPathRemoved(SubPathToRemove)
121 Объявляет — const FName* ParentPathPtr = ChildPathToParentPath.Find(Path);
122 Если (ParentPathPtr)
124   Объявляет — TSet<FName>* ChildPaths = ParentPathToChildPaths.Find(*ParentPathPtr);
125   Вызывает ChildPaths->Remove(Path)
129 Вызывает ParentPathToChildPaths.Remove(Path)
130 Вызывает ChildPathToParentPath.Remove(Path)
131 Вызывает OnPathRemoved(Path)
133 Возвращает true
```

<a id="sym-1176691"></a>

## FPathTree::RemovePath::__anon497109580202

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 107 · function

```
FPathTree::RemovePath::__anon497109580202(FName SubPathOne, FName SubPathTwo)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает SubPathOne.Compare(SubPathTwo) > 0
```

<a id="sym-1176692"></a>

## FPathTree::PathExists

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 136 · function

```
bool FPathTree::PathExists(FName Path) const
```

AST · строки 136–159

```
138 Если (Path.IsNone())
140   Возвращает false
143 Объявляет — const TSet<FName>* ChildPathsPtr = ParentPathToChildPaths.Find(Path);
144 Если (!ChildPathsPtr)
148   Объявляет — FString PathStr = Path.ToString();
149   Если (PathStr[PathStr.Len() - 1] == '/')
151     Вызывает PathStr.RemoveAt(PathStr.Len() - 1, EAllowShrinking::No)
152     Записывает в Path значение *PathStr
154     Записывает в ChildPathsPtr значение ParentPathToChildPaths.Find(Path)
158 Возвращает ChildPathsPtr != nullptr
```

<a id="sym-1176693"></a>

## FPathTree::GetAllPaths

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 161 · function

```
bool FPathTree::GetAllPaths(TSet<FName> & OutPaths) const
```

AST · строки 161–170

```
163 Вызывает OutPaths.Reset()
164 Вызывает EnumerateAllPaths([&OutPaths](FName Path) { OutPaths.Emplace(Path); return true; })
169 Возвращает OutPaths.Num() > 0
```

<a id="sym-1176694"></a>

## FPathTree::GetAllPaths::__anon497109580302

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 165 · function

```
FPathTree::GetAllPaths::__anon497109580302(FName Path)
```

Лямбда AST · строки 165–168

```
164 Захват лямбды — [&OutPaths]
166 Вызывает OutPaths.Emplace(Path)
167 Возвращает true
```

<a id="sym-1176695"></a>

## FPathTree::EnumerateAllPaths

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 172 · function

```
void FPathTree::EnumerateAllPaths(TFunctionRef<bool (FName)> Callback) const
```

AST · строки 172–181

```
174 Перебор — for (const auto& PathPair : ParentPathToChildPaths)
176   Если (!Callback(PathPair.Key))
178     Завершает вызов без значения
```

<a id="sym-1176696"></a>

## FPathTree::GetSubPaths

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 183 · function

```
bool FPathTree::GetSubPaths(FName BasePath,TSet<FName> & OutPaths,bool bRecurse) const
```

AST · строки 183–191

```
185 Объявляет — const int32 OutPathsOriginalNum = OutPaths.Num();
186 Возвращает EnumerateSubPaths(BasePath, [&OutPaths](FName Path) { OutPaths.Emplace(Path); return true; }, bRecurse) && OutPaths.Num() > OutPathsOriginalNum
```

<a id="sym-1176697"></a>

## FPathTree::GetSubPaths::__anon497109580402

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 187 · function

```
FPathTree::GetSubPaths::__anon497109580402(FName Path)
```

Лямбда AST · строки 187–190

```
186 Захват лямбды — [&OutPaths]
188 Вызывает OutPaths.Emplace(Path)
189 Возвращает true
```

<a id="sym-1176698"></a>

## FPathTree::NormalizePackagePath

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 193 · function

```
FName FPathTree::NormalizePackagePath(FName In)
```

AST · строки 193–202

```
195 Объявляет — FNameBuilder InStr(In);
196 Если (InStr.Len() == 0 || InStr.LastChar() != TEXT('/'))
198   Возвращает In
200 Вызывает InStr.RemoveSuffix(1)
201 Возвращает FName(InStr)
```

<a id="sym-1176699"></a>

## FPathTree::EnumerateSubPaths

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 204 · function

```
bool FPathTree::EnumerateSubPaths(FName BasePath,TFunctionRef<bool (FName)> Callback,bool bRecurse) const
```

AST · строки 204–247

```
206 Если (BasePath.IsNone())
208   Возвращает false
211 Объявляет — const TSet<FName>* ChildPathsPtr = ParentPathToChildPaths.Find(BasePath);
212 Если (!ChildPathsPtr)
216   Объявляет — FName NormalizedBasePath = NormalizePackagePath(BasePath);
217   Если (NormalizedBasePath != BasePath)
219     Записывает в ChildPathsPtr значение ParentPathToChildPaths.Find(NormalizedBasePath)
220     Если (!ChildPathsPtr)
222       Возвращает false
225   Иначе
227     Возвращает false
231 Перебор — for (const FName& ChildPath : *ChildPathsPtr)
233   Вызывает checkf(ParentPathToChildPaths.Find(ChildPath) != nullptr, TEXT("PathTree integrity failure, expected to contain %s"), *WriteToString<FName::StringBufferSize>(ChildPath))
235   Если (!Callback(ChildPath))
237     Возвращает true
240   Если (bRecurse)
242     Вызывает EnumerateSubPaths(ChildPath, Callback, /*bRecurse=*/true)
246 Возвращает true
```

<a id="sym-1176700"></a>

## FPathTree::Shrink

Source/Runtime/AssetRegistry/Private/PathTree.cpp, строка 249 · function

```
void FPathTree::Shrink()
```

AST · строки 249–253

```
251 Вызывает ParentPathToChildPaths.Shrink()
252 Вызывает ChildPathToParentPath.Shrink()
```

<a id="sym-1176701"></a>

## TPropertyCombinationSet::TPropertyCombinationSet

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 40 · function

```
TPropertyCombinationSet::TPropertyCombinationSet()
```

AST · строки 40–45

```
42 Вызывает Construct()
43 Вызывает FMemory::Memset(Storage, 0)
44 Вызывает AddNoCheck(0)
```

<a id="sym-1176702"></a>

## TPropertyCombinationSet::TPropertyCombinationSet

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 47 · function

```
TPropertyCombinationSet::TPropertyCombinationSet(const TPropertyCombinationSet<BitWidth> & Other)
```

AST · строки 47–51

```
49 Вызывает Construct()
50 Вызывает FMemory::Memcpy(Storage, Other.Storage, sizeof(Storage))
```

<a id="sym-1176703"></a>

## TPropertyCombinationSet::TPropertyCombinationSet

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 53 · function

```
TPropertyCombinationSet::TPropertyCombinationSet(const TBitArray<> & ArchivedBits,uint32 BitOffset=0)
```

AST · строки 53–57

```
55 Вызывает Construct()
56 Вызывает Load(ArchivedBits, BitOffset)
```

<a id="sym-1176704"></a>

## TPropertyCombinationSet::Load

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 59 · function

```
void TPropertyCombinationSet::Load(const TBitArray<> & ArchiveBits,uint32 BitOffset)
```

Передаёт управление ArchiveBits.GetRange с аргументами BitOffset, StorageBitCount, Storage. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ArchiveBits.GetRange(BitOffset, StorageBitCount, Storage)
```

<a id="sym-1176705"></a>

## TPropertyCombinationSet::Save

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 64 · function

```
void TPropertyCombinationSet::Save(TBitArray<> & ArchiveBits,uint32 BitOffset) const
```

Передаёт управление ArchiveBits.SetRangeFromRange с аргументами BitOffset, StorageBitCount, Storage. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает ArchiveBits.SetRangeFromRange(BitOffset, StorageBitCount, Storage)
```

<a id="sym-1176706"></a>

## TPropertyCombinationSet::Load

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 69 · function

```
void TPropertyCombinationSet::Load(const uint32 * ArchiveBits)
```

AST · строки 69–72

```
71 Вызывает FMemory::Memcpy(Storage, ArchiveBits, sizeof(Storage))
```

<a id="sym-1176707"></a>

## TPropertyCombinationSet::Save

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 74 · function

```
void TPropertyCombinationSet::Save(uint32 * ArchiveBits) const
```

AST · строки 74–77

```
76 Вызывает FMemory::Memcpy(ArchiveBits, Storage, sizeof(Storage))
```

<a id="sym-1176708"></a>

## TPropertyCombinationSet::Add

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 82 · function

```
void TPropertyCombinationSet::Add(uint32 PropertyCombination)
```

AST · строки 82–91

```
84 Вызывает check(PropertyCombination <= MaxValue)
85 Если (IsRedundantPropertyCombinationNoCheck(PropertyCombination))
87   Завершает вызов без значения
89 Вызывает AddNoCheck(PropertyCombination)
90 Вызывает RemoveRedundantPropertyCombinationsNoCheck(PropertyCombination)
```

<a id="sym-1176709"></a>

## TPropertyCombinationSet::AddRange

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 93 · function

```
void TPropertyCombinationSet::AddRange(TPropertyCombinationSet<BitWidth> & Other)
```

AST · строки 93–99

```
95 Перебор — for (uint32 Value : Other)
97   Вызывает Add(Value)
```

<a id="sym-1176710"></a>

## TPropertyCombinationSet::Contains

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 101 · function

```
bool TPropertyCombinationSet::Contains(uint32 Value) const
```

AST · строки 101–105

```
103 Вызывает check(Value <= MaxValue)
104 Возвращает ContainsNoCheck(Value)
```

<a id="sym-1176711"></a>

## TPropertyCombinationSet::operator ==

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 107 · function

```
bool TPropertyCombinationSet::operator ==(const TPropertyCombinationSet<BitWidth> & Other) const
```

AST · строки 107–118

```
110 Цикл — for (int n = 0; n < StorageWordCount; ++n)
112   Если (Storage[n] != Other.Storage[n])
114     Возвращает false
117 Возвращает true
```

<a id="sym-1176712"></a>

## TPropertyCombinationSet::FIterator::operator ++

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 123 · function

```
FIterator & TPropertyCombinationSet::FIterator::operator ++()
```

Границы Ctags · строки 123–132

```
125 Операция — ++Value
126 Объявляет — uint32 Max = StorageBitCount;
127 Цикл с условием — while (Value < Max && !Array.ContainsNoCheck(Value))
129   Операция — ++Value
131 Возвращает *this
```

<a id="sym-1176713"></a>

## TPropertyCombinationSet::FIterator::operator *

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 133 · function

```
uint32 TPropertyCombinationSet::FIterator::operator *()
```

AST · строки 133–133

```
133 Возвращает Value
```

<a id="sym-1176714"></a>

## TPropertyCombinationSet::FIterator::operator !=

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 134 · function

```
bool TPropertyCombinationSet::FIterator::operator !=(const FIterator & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 134–134

```
134 Возвращает Value != Other.Value
```

<a id="sym-1176715"></a>

## TPropertyCombinationSet::FIterator::FIterator

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 138 · function

```
TPropertyCombinationSet::FIterator::FIterator(TPropertyCombinationSet & InArray,uint32 OneBeforeStart=(uint32)-1)
```

AST · строки 138–143

```
139 Инициализирует — : Array(InArray) , Value(OneBeforeStart)
142 Операция — ++(*this)
```

<a id="sym-1176716"></a>

## TPropertyCombinationSet::begin

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 149 · function

```
FIterator TPropertyCombinationSet::begin()
```

Возвращает результат FIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает FIterator(*this)
```

<a id="sym-1176717"></a>

## TPropertyCombinationSet::end

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 153 · function

```
FIterator TPropertyCombinationSet::end()
```

Возвращает результат FIterator с аргументами *this, MaxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает FIterator(*this, MaxValue)
```

<a id="sym-1176718"></a>

## TPropertyCombinationSet::Construct

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 159 · function

```
void TPropertyCombinationSet::Construct()
```

AST · строки 159–164

```
163 Операция — static_assert(BitWidth < sizeof(uint32) * 8, "TPropertyCombinationSet cannot be used with BitWidths >= 32.");
```

<a id="sym-1176719"></a>

## TPropertyCombinationSet::AddNoCheck

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 166 · function

```
void TPropertyCombinationSet::AddNoCheck(uint32 Value)
```

AST · строки 166–169

```
168 Обновляет Storage[Value / NumBitsPerDWORD] операцией |= с (1 << (Value & (NumBitsPerDWORD - 1)))
```

<a id="sym-1176720"></a>

## TPropertyCombinationSet::RemoveNoCheck

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 171 · function

```
void TPropertyCombinationSet::RemoveNoCheck(uint32 Value)
```

AST · строки 171–174

```
173 Обновляет Storage[Value / NumBitsPerDWORD] операцией &= с ~((1 << (Value & (NumBitsPerDWORD - 1))))
```

<a id="sym-1176721"></a>

## TPropertyCombinationSet::ContainsNoCheck

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 176 · function

```
bool TPropertyCombinationSet::ContainsNoCheck(uint32 Value) const
```

AST · строки 176–179

```
178 Возвращает (Storage[Value / NumBitsPerDWORD] & (1 << (Value & (NumBitsPerDWORD - 1)))) != 0
```

<a id="sym-1176722"></a>

## TPropertyCombinationSet::IsRedundantPropertyCombinationNoCheck

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 181 · function

```
bool TPropertyCombinationSet::IsRedundantPropertyCombinationNoCheck(uint32 PropertyCombination) const
```

Возвращает результат IsRedundantPropertyCombinationRecursive с аргументами PropertyCombination, 0x1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает IsRedundantPropertyCombinationRecursive(PropertyCombination, 0x1)
```

<a id="sym-1176723"></a>

## TPropertyCombinationSet::IsRedundantPropertyCombinationRecursive

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 186 · function

```
bool TPropertyCombinationSet::IsRedundantPropertyCombinationRecursive(uint32 PropertyCombination,uint32 StartBit) const
```

AST · строки 186–204

```
188 Если (ContainsNoCheck(PropertyCombination))
190   Возвращает true
193 Цикл — for (uint32 Bit = StartBit; Bit < StorageBitCount; Bit <<= 1)
195   Если (!(PropertyCombination & Bit))
197     Если (IsRedundantPropertyCombinationRecursive(PropertyCombination | Bit, StartBit << 1))
199       Возвращает true
203 Возвращает false
```

<a id="sym-1176724"></a>

## TPropertyCombinationSet::RemoveRedundantPropertyCombinationsNoCheck

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 206 · function

```
void TPropertyCombinationSet::RemoveRedundantPropertyCombinationsNoCheck(uint32 PropertyCombination)
```

Передаёт управление RemoveRedundantPropertyCombinationsRecursive с аргументами PropertyCombination, 0x1. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает RemoveRedundantPropertyCombinationsRecursive(PropertyCombination, 0x1)
```

<a id="sym-1176725"></a>

## TPropertyCombinationSet::RemoveRedundantPropertyCombinationsRecursive

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 211 · function

```
void TPropertyCombinationSet::RemoveRedundantPropertyCombinationsRecursive(uint32 PropertyCombination,uint32 StartBit)
```

AST · строки 211–222

```
213 Цикл — for (uint32 Bit = StartBit; Bit < StorageBitCount; Bit <<= 1)
215   Если (PropertyCombination & Bit)
217     Объявляет — uint32 CombinationToRemove = PropertyCombination & ~Bit;
218     Вызывает RemoveNoCheck(CombinationToRemove)
219     Вызывает RemoveRedundantPropertyCombinationsRecursive(CombinationToRemove, Bit << 1)
```

<a id="sym-1176726"></a>

## TPropertyCombinationSet::TPropertyCombinationSet

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 244 · function

```
TPropertyCombinationSet::TPropertyCombinationSet()
```

Выполняет присваивание Storage из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–247

```
246 Записывает в Storage значение 0
```

<a id="sym-1176727"></a>

## TPropertyCombinationSet::TPropertyCombinationSet

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 249 · function

```
TPropertyCombinationSet::TPropertyCombinationSet(const TPropertyCombinationSet<1> & Other)
```

Выполняет присваивание Storage из Other.Storage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в Storage значение Other.Storage
```

<a id="sym-1176728"></a>

## TPropertyCombinationSet::TPropertyCombinationSet

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 254 · function

```
TPropertyCombinationSet::TPropertyCombinationSet(const TBitArray<> & ArchivedBits,uint32 BitOffset=0)
```

Передаёт управление Load с аргументами ArchivedBits, BitOffset. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает Load(ArchivedBits, BitOffset)
```

<a id="sym-1176729"></a>

## TPropertyCombinationSet::Load

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 259 · function

```
void TPropertyCombinationSet::Load(const TBitArray<> & ArchiveBits,uint32 BitOffset)
```

Передаёт управление ArchiveBits.GetRange с аргументами BitOffset, StorageBitCount, &Storage. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает ArchiveBits.GetRange(BitOffset, StorageBitCount, &Storage)
```

<a id="sym-1176730"></a>

## TPropertyCombinationSet::Save

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 264 · function

```
void TPropertyCombinationSet::Save(TBitArray<> & ArchiveBits,uint32 BitOffset) const
```

Передаёт управление ArchiveBits.SetRangeFromRange с аргументами BitOffset, StorageBitCount, &Storage. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает ArchiveBits.SetRangeFromRange(BitOffset, StorageBitCount, &Storage)
```

<a id="sym-1176731"></a>

## TPropertyCombinationSet::Load

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 269 · function

```
void TPropertyCombinationSet::Load(const uint32 * ArchiveBits)
```

AST · строки 269–272

```
271 Записывает в Storage значение ArchiveBits[0]
```

<a id="sym-1176732"></a>

## TPropertyCombinationSet::Save

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 274 · function

```
void TPropertyCombinationSet::Save(uint32 * ArchiveBits) const
```

AST · строки 274–277

```
276 Записывает в ArchiveBits[0] значение Storage
```

<a id="sym-1176733"></a>

## TPropertyCombinationSet::Add

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 279 · function

```
void TPropertyCombinationSet::Add(uint32 PropertyCombination)
```

AST · строки 279–283

```
281 Вызывает check(PropertyCombination <= MaxValue)
282 Записывает в Storage значение Storage | (PropertyCombination != 0)
```

<a id="sym-1176734"></a>

## TPropertyCombinationSet::AddRange

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 285 · function

```
void TPropertyCombinationSet::AddRange(TPropertyCombinationSet<1> & Other)
```

AST · строки 285–288

```
287 Записывает в Storage значение Storage | Other.Storage
```

<a id="sym-1176735"></a>

## TPropertyCombinationSet::Contains

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 290 · function

```
bool TPropertyCombinationSet::Contains(uint32 Value) const
```

AST · строки 290–294

```
292 Вызывает check(Value <= MaxValue)
293 Возвращает Value == Storage
```

<a id="sym-1176736"></a>

## TPropertyCombinationSet::operator ==

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 296 · function

```
bool TPropertyCombinationSet::operator ==(const TPropertyCombinationSet<1> & Other) const
```

Результат определяет оператор == для левого операнда Storage и правого операнда Other.Storage.

AST · строки 296–299

```
298 Возвращает Storage == Other.Storage
```

<a id="sym-1176737"></a>

## TPropertyCombinationSet::FIterator::operator ++

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 304 · function

```
FIterator & TPropertyCombinationSet::FIterator::operator ++()
```

Границы Ctags · строки 304–308

```
306 Операция — ++Index
307 Возвращает *this
```

<a id="sym-1176738"></a>

## TPropertyCombinationSet::FIterator::operator *

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 309 · function

```
uint32 TPropertyCombinationSet::FIterator::operator *()
```

AST · строки 309–309

```
309 Возвращает Array.Storage
```

<a id="sym-1176739"></a>

## TPropertyCombinationSet::FIterator::operator !=

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 310 · function

```
bool TPropertyCombinationSet::FIterator::operator !=(const FIterator & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 310–310

```
310 Возвращает Index != Other.Index
```

<a id="sym-1176740"></a>

## TPropertyCombinationSet::FIterator::FIterator

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 314 · function

```
TPropertyCombinationSet::FIterator::FIterator(TPropertyCombinationSet & InArray,int32 InIndex)
```

AST · строки 314–318

```
315 Инициализирует — : Array(InArray) , Index(InIndex)
317 Пустое тело функции.
```

<a id="sym-1176741"></a>

## TPropertyCombinationSet::begin

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 324 · function

```
FIterator TPropertyCombinationSet::begin()
```

Возвращает результат FIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает FIterator(*this, 0)
```

<a id="sym-1176742"></a>

## TPropertyCombinationSet::end

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 328 · function

```
FIterator TPropertyCombinationSet::end()
```

Возвращает результат FIterator с аргументами *this, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает FIterator(*this, 1)
```

<a id="sym-1176743"></a>

## TPropertyCombinationSetHardcoded::TPropertyCombinationSetHardcoded

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 351 · function

```
TPropertyCombinationSetHardcoded::TPropertyCombinationSetHardcoded()
```

Выполняет присваивание Storage из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–354

```
353 Записывает в Storage значение 0
```

<a id="sym-1176744"></a>

## TPropertyCombinationSetHardcoded::TPropertyCombinationSetHardcoded

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 356 · function

```
TPropertyCombinationSetHardcoded::TPropertyCombinationSetHardcoded(const TPropertyCombinationSetHardcoded<PackerClass> & Other)
```

Выполняет присваивание Storage из Other.Storage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–359

```
358 Записывает в Storage значение Other.Storage
```

<a id="sym-1176745"></a>

## TPropertyCombinationSetHardcoded::TPropertyCombinationSetHardcoded

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 361 · function

```
TPropertyCombinationSetHardcoded::TPropertyCombinationSetHardcoded(const TBitArray<> & ArchivedBits,uint32 BitOffset=0)
```

AST · строки 361–365

```
363 Записывает в Storage значение 0
364 Вызывает Load(ArchivedBits, BitOffset)
```

<a id="sym-1176746"></a>

## TPropertyCombinationSetHardcoded::Load

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 367 · function

```
void TPropertyCombinationSetHardcoded::Load(const TBitArray<> & ArchiveBits,uint32 BitOffset)
```

Передаёт управление ArchiveBits.GetRange с аргументами BitOffset, StorageBitCount, &Storage. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает ArchiveBits.GetRange(BitOffset, StorageBitCount, &Storage)
```

<a id="sym-1176747"></a>

## TPropertyCombinationSetHardcoded::Save

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 372 · function

```
void TPropertyCombinationSetHardcoded::Save(TBitArray<> & ArchiveBits,uint32 BitOffset) const
```

Передаёт управление ArchiveBits.SetRangeFromRange с аргументами BitOffset, StorageBitCount, &Storage. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает ArchiveBits.SetRangeFromRange(BitOffset, StorageBitCount, &Storage)
```

<a id="sym-1176748"></a>

## TPropertyCombinationSetHardcoded::Load

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 377 · function

```
void TPropertyCombinationSetHardcoded::Load(const uint32 * ArchiveBits)
```

AST · строки 377–380

```
379 Записывает в Storage значение ArchiveBits[0]
```

<a id="sym-1176749"></a>

## TPropertyCombinationSetHardcoded::Save

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 382 · function

```
void TPropertyCombinationSetHardcoded::Save(uint32 * ArchiveBits) const
```

AST · строки 382–385

```
384 Записывает в ArchiveBits[0] значение Storage
```

<a id="sym-1176750"></a>

## TPropertyCombinationSetHardcoded::Add

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 387 · function

```
void TPropertyCombinationSetHardcoded::Add(uint32 PropertyCombination)
```

AST · строки 387–400

```
389 Вызывает check(PropertyCombination <= MaxValue)
390 Объявляет — const uint32* OldValues;
391 Объявляет — int OldNum;
392 Вызывает PackerClass::Unpack(Storage, OldValues, OldNum)
394 Объявляет — uint32 NewValues[ArrayMax];
395 Объявляет — int NewNum;
396 Если (AddNonRedundant(OldValues, OldNum, PropertyCombination, NewValues, NewNum))
398   Записывает в Storage значение PackerClass::Pack(NewValues, NewNum)
```

<a id="sym-1176751"></a>

## TPropertyCombinationSetHardcoded::AddRange

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 402 · function

```
void TPropertyCombinationSetHardcoded::AddRange(TPropertyCombinationSetHardcoded<PackerClass> & Other)
```

AST · строки 402–428

```
404 Объявляет — const uint32* ExistingValues;
405 Объявляет — int ExistingNum;
406 Вызывает PackerClass::Unpack(Storage, ExistingValues, ExistingNum)
408 Объявляет — const uint32* AddingValues;
409 Объявляет — int AddingNum;
410 Вызывает PackerClass::Unpack(Other.Storage, AddingValues, AddingNum)
412 Объявляет — uint32 BufferValues1[ArrayMax];
413 Объявляет — uint32 BufferValues2[ArrayMax];
414 Объявляет — const uint32* OldValues = ExistingValues;
415 Объявляет — int OldNum = ExistingNum;
416 Объявляет — uint32* NewValues = BufferValues1;
417 Объявляет — int NewNum;
418 Перебор — for (uint32 AddingValue : TArrayView<const uint32>(AddingValues, AddingNum))
420   Если (AddNonRedundant(OldValues, OldNum, AddingValue, NewValues, NewNum))
422     Записывает в OldValues значение NewValues
423     Записывает в OldNum значение NewNum
424     Записывает в NewValues значение OldValues == BufferValues1 ? BufferValues2 : BufferValues1
427 Записывает в Storage значение PackerClass::Pack(OldValues, OldNum)
```

<a id="sym-1176752"></a>

## TPropertyCombinationSetHardcoded::Contains

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 430 · function

```
bool TPropertyCombinationSetHardcoded::Contains(uint32 Value) const
```

AST · строки 430–444

```
432 Вызывает check(Value <= MaxValue)
433 Объявляет — const uint32* Values;
434 Объявляет — int Num;
435 Вызывает PackerClass::Unpack(Storage, Values, Num)
436 Перебор — for (uint32 Existing : TArrayView<const uint32>(Values, Num))
438   Если (Existing == Value)
440     Возвращает true
443 Возвращает false
```

<a id="sym-1176753"></a>

## TPropertyCombinationSetHardcoded::operator ==

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 446 · function

```
bool TPropertyCombinationSetHardcoded::operator ==(const TPropertyCombinationSetHardcoded<PackerClass> & Other) const
```

Результат определяет оператор == для левого операнда Storage и правого операнда Other.Storage.

AST · строки 446–449

```
448 Возвращает Storage == Other.Storage
```

<a id="sym-1176754"></a>

## TPropertyCombinationSetHardcoded::FIterator::operator ++

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 454 · function

```
FIterator & TPropertyCombinationSetHardcoded::FIterator::operator ++()
```

Границы Ctags · строки 454–458

```
456 Операция — ++Index
457 Возвращает *this
```

<a id="sym-1176755"></a>

## TPropertyCombinationSetHardcoded::FIterator::operator *

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 459 · function

```
uint32 TPropertyCombinationSetHardcoded::FIterator::operator *()
```

Возвращает результат индексирования Values значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

AST · строки 459–462

```
461 Возвращает Values[Index]
```

<a id="sym-1176756"></a>

## TPropertyCombinationSetHardcoded::FIterator::operator !=

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 463 · function

```
bool TPropertyCombinationSetHardcoded::FIterator::operator !=(const FIterator & Other) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Other.Index.

AST · строки 463–463

```
463 Возвращает Index != Other.Index
```

<a id="sym-1176757"></a>

## TPropertyCombinationSetHardcoded::FIterator::FIterator

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 467 · prototype

```
TPropertyCombinationSetHardcoded::FIterator::FIterator()
```

Явное объявление · строки 467–467

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1176758"></a>

## TPropertyCombinationSetHardcoded::begin

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 474 · function

```
FIterator TPropertyCombinationSetHardcoded::begin()
```

AST · строки 474–480

```
476 Объявляет — FIterator It;
477 Вызывает PackerClass::Unpack(Storage, It.Values, It.Num)
478 Записывает в It.Index значение 0
479 Возвращает It
```

<a id="sym-1176759"></a>

## TPropertyCombinationSetHardcoded::end

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 481 · function

```
FIterator TPropertyCombinationSetHardcoded::end()
```

AST · строки 481–487

```
483 Объявляет — FIterator It;
484 Вызывает PackerClass::Unpack(Storage, It.Values, It.Num)
485 Записывает в It.Index значение It.Num
486 Возвращает It
```

<a id="sym-1176760"></a>

## TPropertyCombinationSetHardcoded::AddNonRedundant

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 492 · function

```
bool TPropertyCombinationSetHardcoded::AddNonRedundant(const uint32 * OldValues,const int OldNum,const uint32 AddingValue,uint32 * NewValues,int & NewNum)
```

AST · строки 492–524

```
494 Объявляет — bool bAdded = false;
495 Записывает в NewNum значение 0
496 Перебор — for (const uint32 OldValue : TArrayView<const uint32>(OldValues, OldNum))
498   Объявляет — const uint32 Overlap = OldValue & AddingValue;
499   Если (Overlap == AddingValue)
502     Возвращает false
504   Если (OldValue > AddingValue && !bAdded)
506     Вызывает check(NewNum < ArrayMax)
507     Записывает в NewValues[NewNum++] значение AddingValue
508     Записывает в bAdded значение true
510   Если (Overlap != OldValue)
512     Вызывает check(NewNum < ArrayMax)
513     Записывает в NewValues[NewNum++] значение OldValue
516 Если (!bAdded)
518   Вызывает check(NewNum < ArrayMax)
519   Записывает в NewValues[NewNum++] значение AddingValue
521 Вызывает check(1 <= NewNum && NewNum <= ArrayMax)
522 Вызывает check(Algo::IsSorted(TArrayView<uint32>(NewValues, NewNum)))
523 Возвращает true
```

<a id="sym-1176761"></a>

## FPropertyCombinationPack2::Unpack

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 543 · function

```
void FPropertyCombinationPack2::Unpack(const uint32 Compressed,const uint32 * & OutValues,int & OutNum)
```

AST · строки 543–558

```
545 Если (Compressed <= MaxValue)
547   Объявляет — static uint32 Values[] = { 0,1,2,3 };
548   Записывает в OutValues значение &Values[Compressed]
549   Записывает в OutNum значение 1
551 Иначе
553   Вызывает check(Compressed == 4)
554   Объявляет — static uint32 Values[] = { 1,2 };
555   Записывает в OutValues значение Values
556   Записывает в OutNum значение 2
```

<a id="sym-1176762"></a>

## FPropertyCombinationPack2::Pack

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 560 · function

```
uint32 FPropertyCombinationPack2::Pack(const uint32 * Values,const int Num)
```

AST · строки 560–573

```
562 Если (Num == 1)
564   Вызывает check(Values[0] <= MaxValue)
565   Возвращает Values[0]
567 Иначе
569   Вызывает check(Num == 2)
570   Вызывает check(Values[0] == 1 && Values[1] == 2)
571   Возвращает 4
```

<a id="sym-1176763"></a>

## FPropertyCombinationPack3::Unpack

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 612 · function

```
void FPropertyCombinationPack3::Unpack(const uint32 Compressed,const uint32 * & OutValues,int & OutNum)
```

AST · строки 612–718

```
626 Если (Compressed < 8)
628   Объявляет — static uint32 Values[] = { 0,1,2,3,4,5,6,7 };
629   Записывает в OutValues значение &Values[Compressed]
630   Записывает в OutNum значение 1
632 Иначе
634   Выбор ветви — switch (Compressed)
636     Ветка 8
638       Объявляет — static uint32 Values[] = { 1,2 };
639       Записывает в OutValues значение Values
640       Записывает в OutNum значение 2
641       Выходит из ближайшего цикла или switch — break;
643     Ветка 9
645       Объявляет — static uint32 Values[] = { 1,4 };
646       Записывает в OutValues значение Values
647       Записывает в OutNum значение 2
648       Выходит из ближайшего цикла или switch — break;
650     Ветка 10
652       Объявляет — static uint32 Values[] = { 1,6 };
653       Записывает в OutValues значение Values
654       Записывает в OutNum значение 2
655       Выходит из ближайшего цикла или switch — break;
657     Ветка 11
659       Объявляет — static uint32 Values[] = { 2,4 };
660       Записывает в OutValues значение Values
661       Записывает в OutNum значение 2
662       Выходит из ближайшего цикла или switch — break;
664     Ветка 12
666       Объявляет — static uint32 Values[] = { 2,5 };
667       Записывает в OutValues значение Values
668       Записывает в OutNum значение 2
669       Выходит из ближайшего цикла или switch — break;
671     Ветка 13
673       Объявляет — static uint32 Values[] = { 3,4 };
674       Записывает в OutValues значение Values
675       Записывает в OutNum значение 2
676       Выходит из ближайшего цикла или switch — break;
678     Ветка 14
680       Объявляет — static uint32 Values[] = { 3,5 };
681       Записывает в OutValues значение Values
682       Записывает в OutNum значение 2
683       Выходит из ближайшего цикла или switch — break;
685     Ветка 15
687       Объявляет — static uint32 Values[] = { 3,6 };
688       Записывает в OutValues значение Values
689       Записывает в OutNum значение 2
690       Выходит из ближайшего цикла или switch — break;
692     Ветка 16
694       Объявляет — static uint32 Values[] = { 5,6 };
695       Записывает в OutValues значение Values
696       Записывает в OutNum значение 2
697       Выходит из ближайшего цикла или switch — break;
699     Ветка 17
701       Объявляет — static uint32 Values[] = { 1,2,4 };
702       Записывает в OutValues значение Values
703       Записывает в OutNum значение 3
704       Выходит из ближайшего цикла или switch — break;
706     Ветка 18
708       Объявляет — static uint32 Values[] = { 3,5,6 };
709       Записывает в OutValues значение Values
710       Записывает в OutNum значение 3
711       Выходит из ближайшего цикла или switch — break;
713     Ветка default
714       Вызывает check(false)
715       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1176764"></a>

## FPropertyCombinationPack3::Pack

Source/Runtime/AssetRegistry/Private/PropertyCombinationSet.h, строка 720 · function

```
uint32 FPropertyCombinationPack3::Pack(const uint32 * Values,const int Num)
```

AST · строки 720–759

```
722 Если (Num == 1)
724   Вызывает check(Values[0] <= MaxValue)
725   Возвращает Values[0]
727 Иначе
727   Если (Num == 2)
729     Выбор ветви — switch (Values[0])
731       Ветка 1
732         Вызывает check(Values[1] == 2 || Values[1] == 4 || Values[1] == 6)
733         Возвращает 8 + (Values[1] - 2) / 2
734       Ветка 2
735         Вызывает check(Values[1] == 4 || Values[1] == 5)
736         Возвращает 11 + Values[1] - 4
737       Ветка 3
738         Вызывает check(Values[1] == 4 || Values[1] == 5 || Values[1] == 6)
739         Возвращает 13 + Values[1] - 4
740       Ветка default
741         Вызывает check(Values[0] == 5 && Values[1] == 6)
742         Возвращает 16
745   Иначе
747     Вызывает check(Num == 3)
748     Если (Values[0] == 1)
750       Вызывает check(Values[1] == 2 && Values[2] == 4)
751       Возвращает 17
753     Иначе
755       Вызывает check(Values[0] == 3 && Values[1] == 5 && Values[2] == 6)
756       Возвращает 18
```

<a id="sym-1176765"></a>

## FPropertyCombinationSetTest::FPropertyCombinationSetTest

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 12 · function

```
FPropertyCombinationSetTest::FPropertyCombinationSetTest(const FString & InName,const bool bInComplexTask)
```

AST · строки 12–15

```
13 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
14 Пустое тело функции.
```

<a id="sym-1176766"></a>

## FPropertyCombinationSetTest::TestHardcodedSet

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 20 · function

```
void FPropertyCombinationSetTest::TestHardcodedSet()
```

AST · строки 20–227

```
24 Объявляет — TPropertyCombinationSet<BitWidth> Set;
25 Вызывает TestTrue(TEXT("Hardcoded Constructor stores value 0"), Set.Contains(0))
26 Цикл — for (int n = 1; n <= TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
28   Вызывает TestFalse(TEXT("Hardcoded Constructor is empty other than 0"), Set.Contains(n))
31 Цикл — for (uint32 PackedValue = 0; PackedValue < TPropertyCombinationSet<BitWidth>::NumPackedValues; ++PackedValue)
33   Объявляет — TPropertyCombinationSet<BitWidth> HackConstructedSet;
34   Записывает в HackConstructedSet.Storage значение PackedValue
35   Объявляет — TPropertyCombinationSet<BitWidth> CopyConstructed(HackConstructedSet);
36   Цикл — for (int n = 0; n <= TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
38     Вызывает TestEqual(TEXT("Hardcoded CopyConstructor matches"), CopyConstructed.Contains(n), HackConstructedSet.Contains(n))
45 Цикл — for (uint32 StartOffset = 0; StartOffset < NumBitsPerDWORD; ++StartOffset)
47   Цикл — for (uint32 PackedValue = 0; PackedValue < TPropertyCombinationSet<BitWidth>::NumPackedValues; ++PackedValue)
49     Объявляет — TPropertyCombinationSet<BitWidth> HackConstructedSet;
50     Записывает в HackConstructedSet.Storage значение PackedValue
51     Объявляет — TBitArray<> Archive;
52     Вызывает Archive.Add(true, StartOffset + TPropertyCombinationSet<BitWidth>::StorageBitCount)
53     Вызывает HackConstructedSet.Save(Archive, StartOffset)
54     Объявляет — TPropertyCombinationSet<BitWidth> SerializedSet;
55     Вызывает SerializedSet.Load(Archive, StartOffset)
56     Цикл — for (int n = 0; n <= TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
58       Вызывает TestEqual(TEXT("Hardcoded Load from archive bits"), SerializedSet.Contains(n), HackConstructedSet.Contains(n))
67 Цикл — for (uint32 PackedValue = 0; PackedValue < TPropertyCombinationSet<BitWidth>::NumPackedValues; ++PackedValue)
69   Объявляет — TPropertyCombinationSet<BitWidth> HackConstructedSet;
70   Записывает в HackConstructedSet.Storage значение PackedValue
71   Объявляет — uint32 ArchiveBits[1];
72   Вызывает HackConstructedSet.Save(ArchiveBits)
73   Объявляет — TPropertyCombinationSet<BitWidth> SerializedSet;
74   Вызывает SerializedSet.Load(ArchiveBits)
75   Цикл — for (int n = 0; n <= TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
77     Вызывает TestEqual(TEXT("Hardcoded Load from archive bits"), SerializedSet.Contains(n), HackConstructedSet.Contains(n))
82 Объявляет — auto IsRedundantChild = [](uint32 Child, uint32 Parent) { return (bool)((Parent != Child) & ((Parent & Child) == Child)); };
87 Объявляет — auto Choose = [](int n, int k) { int Numerator = 1; int Denominator = 1; while (k >= 1) { int NextNumerator = Numerator * n; check(NextNumerator > Numerator); // watch out for overflow Numerator = NextNumerator; Denominator *= k; --n; --k; } return Numerator / Denominator; };
105 Объявляет — int MaxNonRedundant = Choose(BitWidth, BitWidth / 2);
106 Объявляет — int TupleWidth = MaxNonRedundant + 1;
107 Объявляет — constexpr int MaxValue = TPropertyCombinationSet<BitWidth>::MaxValue;
108 Объявляет — constexpr int MaxBufferLength = 10;
109 Вызывает check(MaxBufferLength >= MaxNonRedundant + 1)
110 Объявляет — uint32 AddValues[MaxBufferLength];
111 Записывает в AddValues[0] значение 0
112 Объявляет — int NumValues = 1;
114 Объявляет — auto Pop = [&NumValues, &AddValues]() { --NumValues; if (NumValues > 0) { ++AddValues[NumValues - 1]; } };
122 Объявляет — auto Push = [&NumValues, &AddValues, TupleWidth]() { if (NumValues < TupleWidth) { AddValues[NumValues] = 0; } ++NumValues; };
130 Цикл с условием — while (NumValues > 0)
132   Если (NumValues == TupleWidth)
139     Объявляет — uint32 ExistingValues[MaxBufferLength];
140     Объявляет — TPropertyCombinationSet<BitWidth> Set;
141     Объявляет — int NumExisting = 0;
142     Записывает в ExistingValues[NumExisting++] значение 0
143     Цикл — for (int AddIndex = 0; AddIndex < NumValues; ++AddIndex)
145       Объявляет — uint32 AddValue = AddValues[AddIndex];
146       Вызывает Set.Add(AddValue)
147       Объявляет — bool bAddedIsRedundant = false;
148       Объявляет — bool bAddedAlreadyExists = false;
149       Цикл — for (int ExistingIndex = 0; ExistingIndex < NumExisting; )
151         Объявляет — uint32 ExistingValue = ExistingValues[ExistingIndex];
152         Записывает в bAddedAlreadyExists значение bAddedAlreadyExists | (AddValue == ExistingValue)
153         Записывает в bAddedIsRedundant значение bAddedIsRedundant | IsRedundantChild(AddValue, ExistingValue)
154         Объявляет — bool bExistingIsRedundant = IsRedundantChild(ExistingValue, AddValue);
155         Если (bExistingIsRedundant)
157           Цикл — for (int ShiftIndex = ExistingIndex; ShiftIndex < NumExisting - 1; ++ShiftIndex)
159             Записывает в ExistingValues[ShiftIndex] значение ExistingValues[ShiftIndex + 1]
161           Операция — --NumExisting
162           Вызывает TestFalse(TEXT("Hardcoded Add correctly removed existing redundant"), Set.Contains(ExistingValue))
164         Иначе
166           Вызывает TestTrue(TEXT("Hardcoded Add correctly kept existing non-redundant"), Set.Contains(ExistingValue))
167           Операция — ++ExistingIndex
170       Если (bAddedIsRedundant)
172         Вызывает TestFalse(TEXT("Hardcoded Add correctly did not add redundant"), Set.Contains(AddValue))
174       Иначе
174         Если (bAddedAlreadyExists)
178         Иначе
180           Вызывает TestTrue(TEXT("Hardcoded Add correctly added non-redundant"), Set.Contains(AddValue))
181           Вызывает check(NumExisting < MaxNonRedundant)
182           Записывает в ExistingValues[NumExisting++] значение AddValue
185     Вызывает TestTrue(TEXT("Hardcoded MaxNonRedundant is correct - trying to add more than MaxNonRedundant results in one of them being redundant"), NumExisting <= MaxNonRedundant)
189     Вызывает Algo::Sort(TArrayView<uint32>(ExistingValues, NumExisting))
190     Объявляет — int IterationIndex = 0;
191     Перебор — for (uint32 Value : Set)
193       Вызывает TestTrue(TEXT("Hardcoded Iteration lists the existing non-redundant values in order"), IterationIndex < NumExisting&& Value == ExistingValues[IterationIndex])
194       Операция — ++IterationIndex
198     Цикл — for (int FirstNum = 0; FirstNum < TupleWidth; ++FirstNum)
200       Объявляет — TPropertyCombinationSet<BitWidth> Set1;
201       Объявляет — TPropertyCombinationSet<BitWidth> Set2;
202       Цикл — for (int Index = 0; Index < FirstNum; ++Index)
204         Вызывает Set1.Add(AddValues[Index])
206       Цикл — for (int Index = FirstNum; Index < TupleWidth; ++Index)
208         Вызывает Set2.Add(AddValues[Index])
210       Вызывает Set1.AddRange(Set2)
211       Вызывает TestTrue(TEXT("Hardcoded AddRange results in same set as adding all values to a single set"), Set1 == Set)
215     Вызывает Pop()
217   Иначе
217     Если (AddValues[NumValues - 1] <= MaxValue)
219       Вызывает Push()
221     Иначе
223       Вызывает Pop()
```

<a id="sym-1176767"></a>

## FPropertyCombinationSetTest::TestHardcodedSet::__anon284a361f0102

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 83 · function

```
FPropertyCombinationSetTest::TestHardcodedSet::__anon284a361f0102(uint32 Child, uint32 Parent)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает (bool)((Parent != Child) & ((Parent & Child) == Child))
```

<a id="sym-1176768"></a>

## FPropertyCombinationSetTest::TestHardcodedSet::__anon284a361f0202

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 88 · function

```
FPropertyCombinationSetTest::TestHardcodedSet::__anon284a361f0202(int n, int k)
```

Лямбда AST · строки 88–101

```
87 Захват лямбды — []
89 Объявляет — int Numerator = 1;
90 Объявляет — int Denominator = 1;
91 Цикл с условием — while (k >= 1)
93   Объявляет — int NextNumerator = Numerator * n;
94   Вызывает check(NextNumerator > Numerator)
95   Записывает в Numerator значение NextNumerator
96   Обновляет Denominator операцией *= с k
97   Операция — --n
98   Операция — --k
100 Возвращает Numerator / Denominator
```

<a id="sym-1176769"></a>

## FPropertyCombinationSetTest::TestHardcodedSet::__anon284a361f0302

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 115 · function

```
FPropertyCombinationSetTest::TestHardcodedSet::__anon284a361f0302()
```

Лямбда AST · строки 115–121

```
114 Захват лямбды — [&NumValues, &AddValues]
116 Операция — --NumValues
117 Если (NumValues > 0)
119   Операция — ++AddValues[NumValues - 1]
```

<a id="sym-1176770"></a>

## FPropertyCombinationSetTest::TestHardcodedSet::__anon284a361f0402

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 123 · function

```
FPropertyCombinationSetTest::TestHardcodedSet::__anon284a361f0402()
```

Лямбда AST · строки 123–129

```
122 Захват лямбды — [&NumValues, &AddValues, TupleWidth]
124 Если (NumValues < TupleWidth)
126   Записывает в AddValues[NumValues] значение 0
128 Операция — ++NumValues
```

<a id="sym-1176771"></a>

## FPropertyCombinationSetTest::TestGenericSet

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 230 · function

```
void FPropertyCombinationSetTest::TestGenericSet()
```

AST · строки 230–422

```
234 Объявляет — TPropertyCombinationSet<BitWidth> Set;
235 Вызывает TestTrue(TEXT("Constructor stores value 0"), Set.Contains(0))
236 Цикл — for (int n = 1; n <= TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
238   Вызывает TestFalse(TEXT("Generic Constructor is empty other than 0"), Set.Contains(n))
241 Цикл — for (int AddValue = 0; AddValue <= TPropertyCombinationSet<BitWidth>::MaxValue; ++AddValue)
243   Объявляет — TPropertyCombinationSet<BitWidth> HackConstructedSet;
244   Вызывает HackConstructedSet.Add(AddValue)
245   Объявляет — TPropertyCombinationSet<BitWidth> CopyConstructed(HackConstructedSet);
246   Цикл — for (int n = 0; n <= TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
248     Вызывает TestEqual(TEXT("Generic CopyConstructor matches"), CopyConstructed.Contains(n), HackConstructedSet.Contains(n))
255 Цикл — for (uint32 StartOffset = 0; StartOffset < NumBitsPerDWORD; ++StartOffset)
257   Объявляет — uint32 EndBitValue = 1 << TPropertyCombinationSet<BitWidth>::StorageBitCount;
258   Цикл — for (uint32 SetInt = 1; SetInt < EndBitValue; ++SetInt)
260     Объявляет — TBitArray<> Archive;
261     Вызывает Archive.Add(true, StartOffset)
262     Вызывает Archive.AddRange(&SetInt, TPropertyCombinationSet<BitWidth>::StorageBitCount, 0)
263     Объявляет — TPropertyCombinationSet<BitWidth> SerializedSet;
264     Вызывает SerializedSet.Load(Archive, StartOffset)
265     Цикл — for (int n = 0; n <= TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
267       Вызывает TestEqual(TEXT("Generic Load from archive bits"), SerializedSet.Contains(n), (SetInt & (1 << n)) != 0)
275 Цикл — for (uint32 StartOffset = 0; StartOffset < NumBitsPerDWORD; ++StartOffset)
277   Объявляет — uint32 EndBitValue = 1 << TPropertyCombinationSet<BitWidth>::StorageBitCount;
278   Цикл — for (uint32 SetInt = 1; SetInt < EndBitValue; ++SetInt)
280     Объявляет — TBitArray<> Archive;
281     Вызывает Archive.Add(true, StartOffset)
282     Вызывает Archive.AddRange(&SetInt, TPropertyCombinationSet<BitWidth>::StorageBitCount, 0)
283     Объявляет — TPropertyCombinationSet<BitWidth> SerializedSet;
284     Вызывает SerializedSet.Load(Archive, StartOffset)
285     Объявляет — TBitArray<> SavedArchiveZeroes;
286     Объявляет — TBitArray<> SavedArchiveOnes;
287     Вызывает SavedArchiveZeroes.Add(true, StartOffset)
288     Вызывает SavedArchiveZeroes.Add(false, TPropertyCombinationSet<BitWidth>::StorageBitCount)
289     Вызывает SavedArchiveOnes.Add(true, StartOffset)
290     Вызывает SavedArchiveOnes.Add(true, TPropertyCombinationSet<BitWidth>::StorageBitCount)
292     Вызывает SerializedSet.Save(SavedArchiveZeroes, StartOffset)
293     Вызывает SerializedSet.Save(SavedArchiveOnes, StartOffset)
294     Вызывает TestTrue(TEXT("Generic Save to archive bits"), SavedArchiveZeroes == Archive && SavedArchiveOnes == Archive)
301 Объявляет — uint32 StartOffset = 0;
302 Объявляет — uint32 EndBitValue = 1 << TPropertyCombinationSet<BitWidth>::StorageBitCount;
303 Цикл — for (uint32 SetInt = 1; SetInt < EndBitValue; ++SetInt)
305   Объявляет — TBitArray<> Archive;
306   Вызывает Archive.Add(true, StartOffset)
307   Вызывает Archive.AddRange(&SetInt, TPropertyCombinationSet<BitWidth>::StorageBitCount, 0)
308   Объявляет — uint32 Bits[10];
309   Вызывает Archive.GetRange(0, StartOffset + TPropertyCombinationSet<BitWidth>::StorageBitCount, Bits, 0)
310   Объявляет — TPropertyCombinationSet<BitWidth> SerializedSet;
311   Вызывает SerializedSet.Load(Bits)
312   Цикл — for (int n = 0; n <= TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
314     Вызывает TestEqual(TEXT("Generic Load from uint32* bits"), SerializedSet.Contains(n), (SetInt & (1 << n)) != 0)
321 Объявляет — uint32 StartOffset = 0;
322 Объявляет — uint32 EndBitValue = 1 << TPropertyCombinationSet<BitWidth>::StorageBitCount;
323 Цикл — for (uint32 SetInt = 1; SetInt < EndBitValue; ++SetInt)
325   Объявляет — TBitArray<> Archive;
326   Вызывает Archive.Add(true, StartOffset)
327   Вызывает Archive.AddRange(&SetInt, TPropertyCombinationSet<BitWidth>::StorageBitCount, 0)
328   Объявляет — TPropertyCombinationSet<BitWidth> SerializedSet;
329   Вызывает SerializedSet.Load(Archive, StartOffset)
331   Объявляет — TBitArray<> SavedArchiveZeroes;
332   Объявляет — TBitArray<> SavedArchiveOnes;
333   Вызывает SavedArchiveZeroes.Add(true, StartOffset)
334   Вызывает SavedArchiveZeroes.Add(false, TPropertyCombinationSet<BitWidth>::StorageBitCount)
335   Вызывает SavedArchiveOnes.Add(true, StartOffset)
336   Вызывает SavedArchiveOnes.Add(true, TPropertyCombinationSet<BitWidth>::StorageBitCount)
337   Объявляет — uint32 BitsZeroes[10];
338   Объявляет — uint32 BitsOnes[10];
339   Вызывает SavedArchiveZeroes.GetRange(0, StartOffset + TPropertyCombinationSet<BitWidth>::StorageBitCount, BitsZeroes, 0)
340   Вызывает SavedArchiveOnes.GetRange(0, StartOffset + TPropertyCombinationSet<BitWidth>::StorageBitCount, BitsOnes, 0)
342   Вызывает SerializedSet.Save(BitsZeroes)
343   Вызывает SerializedSet.Save(BitsOnes)
344   Вызывает SavedArchiveZeroes.SetRangeFromRange(0, StartOffset + TPropertyCombinationSet<BitWidth>::StorageBitCount, BitsZeroes, 0)
345   Вызывает SavedArchiveOnes.SetRangeFromRange(0, StartOffset + TPropertyCombinationSet<BitWidth>::StorageBitCount, BitsOnes, 0)
346   Вызывает TestTrue(TEXT("Generic Save to uint32* bits"), SavedArchiveZeroes == Archive && SavedArchiveOnes == Archive)
350 Объявляет — auto IsRedundantChild = [](uint32 Child, uint32 Parent) { return (bool)((Parent != Child) & ((Parent & Child) == Child)); };
357 Цикл — for (int FirstIndex = 0; FirstIndex <= TPropertyCombinationSet<BitWidth>::MaxValue; ++FirstIndex)
359   Цикл — for (int SecondIndex = 0; SecondIndex <= TPropertyCombinationSet<BitWidth>::MaxValue; ++SecondIndex)
361     Объявляет — TPropertyCombinationSet<BitWidth> Set;
362     Вызывает Set.Add(FirstIndex)
363     Вызывает Set.Add(SecondIndex)
364     Объявляет — uint32 Existing[2];
365     Объявляет — int NumExisting = 0;
366     Если (FirstIndex == SecondIndex || !IsRedundantChild(FirstIndex, SecondIndex))
368       Вызывает TestTrue(TEXT("Generic Add - Contains FirstIndex"), Set.Contains(FirstIndex))
369       Записывает в Existing[NumExisting++] значение FirstIndex
371     Иначе
373       Вызывает TestFalse(TEXT("Generic Add - Not Contains FirstIndex"), Set.Contains(FirstIndex))
375     Если (FirstIndex == SecondIndex || !IsRedundantChild(SecondIndex, FirstIndex))
377       Вызывает TestTrue(TEXT("Generic Add - Contains SecondIndex"), Set.Contains(SecondIndex))
378       Если (FirstIndex != SecondIndex)
380         Записывает в Existing[NumExisting++] значение SecondIndex
383     Иначе
385       Вызывает TestFalse(TEXT("Generic Add - Not Contains SecondIndex"), Set.Contains(SecondIndex))
387     Цикл — for (int n = 0; n < TPropertyCombinationSet<BitWidth>::MaxValue; ++n)
389       Если (n != FirstIndex && n != SecondIndex)
391         Вызывает TestFalse(TEXT("Generic Add - doesn't contain any others"), Set.Contains(n))
394     Вызывает Algo::Sort(TArrayView<uint32>(Existing, NumExisting))
395     Объявляет — int IterationIndex = 0;
396     Перебор — for (uint32 Value : Set)
398       Вызывает TestEqual(TEXT("Generic Iterate"), Value, Existing[IterationIndex++])
401     Цикл — for (int SplitIndex = 0; SplitIndex < 2; ++SplitIndex)
403       Объявляет — TPropertyCombinationSet<BitWidth> Set1;
404       Объявляет — TPropertyCombinationSet<BitWidth> Set2;
405       Объявляет — bool bFirst = true;
406       Цикл — for (int n = 0; n < SplitIndex; ++n) //-V1008
408         Вызывает Set1.Add(bFirst ? FirstIndex : SecondIndex)
409         Записывает в bFirst значение false
411       Цикл — for (int n = SplitIndex; n < 2; ++n)
413         Вызывает Set2.Add(bFirst ? FirstIndex : SecondIndex)
414         Записывает в bFirst значение false
416       Вызывает Set1.AddRange(Set2)
417       Вызывает TestTrue(TEXT("Generic AddRange results in same set as adding all values to a single set"), Set1 == Set)
```

<a id="sym-1176772"></a>

## FPropertyCombinationSetTest::TestGenericSet::__anon284a361f0502

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 351 · function

```
FPropertyCombinationSetTest::TestGenericSet::__anon284a361f0502(uint32 Child, uint32 Parent)
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — []
352 Возвращает (bool)((Parent != Child) & ((Parent & Child) == Child))
```

<a id="sym-1176773"></a>

## FPropertyCombinationSetTest::TestAll

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 424 · function

```
bool FPropertyCombinationSetTest::TestAll()
```

AST · строки 424–432

```
426 Вызывает TestHardcodedSet<1>()
427 Вызывает TestHardcodedSet<2>()
428 Вызывает TestHardcodedSet<3>()
429 Вызывает TestGenericSet<4>()
431 Возвращает true
```

<a id="sym-1176774"></a>

## FPropertyCombinationSetTestSubClass::RunTest

Source/Runtime/AssetRegistry/Private/PropertyCombinationSetTest.cpp, строка 437 · function

```
bool FPropertyCombinationSetTestSubClass::RunTest(const FString & Parameters)
```

Возвращает результат TestAll без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает TestAll()
```

<a id="sym-1176775"></a>

## TSetKeyFuncs::TSetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 50 · prototype

```
TSetKeyFuncs::TSetKeyFuncs(KeyFuncsType KeyFuncs,int32 ExpectedNumElements=0)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176807)

<a id="sym-1176776"></a>

## TSetKeyFuncs::TSetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 51 · prototype

```
TSetKeyFuncs::TSetKeyFuncs(const TSetKeyFuncs<ElementType,KeyFuncsType> & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176777"></a>

## TSetKeyFuncs::TSetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 52 · prototype

```
TSetKeyFuncs::TSetKeyFuncs(TSetKeyFuncs<ElementType,KeyFuncsType> && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176778"></a>

## TSetKeyFuncs::operator =

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 53 · prototype

```
TSetKeyFuncs & TSetKeyFuncs::operator =(const TSetKeyFuncs<ElementType,KeyFuncsType> & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176779"></a>

## TSetKeyFuncs::operator =

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 54 · prototype

```
TSetKeyFuncs & TSetKeyFuncs::operator =(TSetKeyFuncs<ElementType,KeyFuncsType> && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176780"></a>

## TSetKeyFuncs::~TSetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 55 · prototype

```
TSetKeyFuncs::~TSetKeyFuncs()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176812)

<a id="sym-1176781"></a>

## TSetKeyFuncs::SetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 57 · prototype

```
void TSetKeyFuncs::SetKeyFuncs(KeyFuncsType KeyFuncs)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176813)

<a id="sym-1176782"></a>

## TSetKeyFuncs::Reset

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 59 · prototype

```
void TSetKeyFuncs::Reset()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176814)

<a id="sym-1176783"></a>

## TSetKeyFuncs::Empty

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 60 · prototype

```
void TSetKeyFuncs::Empty(int32 ExpectedNumElements=0)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176815)

<a id="sym-1176784"></a>

## TSetKeyFuncs::Reserve

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 61 · prototype

```
void TSetKeyFuncs::Reserve(int32 ExpectedNumElements)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176816)

<a id="sym-1176785"></a>

## TSetKeyFuncs::ResizeToTargetSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 66 · prototype

```
void TSetKeyFuncs::ResizeToTargetSize()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176817)

Комментарий исходника

```
Shrinks or grows the container to be equal in size to our target hardcoded loadfactor
(HashSize == NumValues/TargetLoadFactor).
```

<a id="sym-1176786"></a>

## TSetKeyFuncs::Num

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 68 · prototype

```
int32 TSetKeyFuncs::Num() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176818)

<a id="sym-1176787"></a>

## TSetKeyFuncs::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 69 · prototype

```
SIZE_T TSetKeyFuncs::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176819)

<a id="sym-1176788"></a>

## TSetKeyFuncs::GetStats

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 70 · prototype

```
FSetKeyFuncsStats TSetKeyFuncs::GetStats() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176820)

<a id="sym-1176789"></a>

## TSetKeyFuncs::Find

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 73 · prototype

```
const ElementType * TSetKeyFuncs::Find(const CompareType & Key) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176821)

<a id="sym-1176790"></a>

## TSetKeyFuncs::FindByHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 75 · prototype

```
const ElementType * TSetKeyFuncs::FindByHash(uint32 TypeHash,const CompareType & Key) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176822)

<a id="sym-1176791"></a>

## TSetKeyFuncs::Add

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 77 · prototype

```
void TSetKeyFuncs::Add(ElementType Value,bool * bAlreadyExists=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176823)

<a id="sym-1176792"></a>

## TSetKeyFuncs::AddByHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 78 · prototype

```
void TSetKeyFuncs::AddByHash(uint32 TypeHash,ElementType Value,bool * bAlreadyExists=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176824)

<a id="sym-1176793"></a>

## TSetKeyFuncs::Remove

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 79 · prototype

```
int32 TSetKeyFuncs::Remove(const ElementType & Value)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176826)

<a id="sym-1176794"></a>

## TSetKeyFuncs::RemoveByHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 80 · prototype

```
int32 TSetKeyFuncs::RemoveByHash(uint32 TypeHash,const ElementType & Value)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176827)

<a id="sym-1176795"></a>

## TSetKeyFuncs::FIterator::FIterator

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 86 · prototype

```
TSetKeyFuncs::FIterator::FIterator(const TSetKeyFuncs<ElementType,KeyFuncsType> & InOwner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176796"></a>

## TSetKeyFuncs::FIterator::operator *

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 87 · prototype

```
const ElementType & TSetKeyFuncs::FIterator::operator *() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176834)

<a id="sym-1176797"></a>

## TSetKeyFuncs::FIterator::operator ++

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 88 · prototype

```
FIterator & TSetKeyFuncs::FIterator::operator ++()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176835)

<a id="sym-1176798"></a>

## TSetKeyFuncs::FIterator::operator !=

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 89 · prototype

```
bool TSetKeyFuncs::FIterator::operator !=(FIterationSentinel) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176836)

<a id="sym-1176799"></a>

## begin

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 103 · function

```
FIterator begin(const TSetKeyFuncs<ElementType,KeyFuncsType> & Set)
```

Возвращает результат FIterator с аргументами Set. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FIterator(Set)
```

<a id="sym-1176800"></a>

## end

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 107 · function

```
FIterationSentinel end(const TSetKeyFuncs<ElementType,KeyFuncsType> & Set)
```

Возвращает результат FIterationSentinel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает FIterationSentinel()
```

<a id="sym-1176801"></a>

## TSetKeyFuncs::AddByHashNoReallocate

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 112 · prototype

```
void TSetKeyFuncs::AddByHashNoReallocate(uint32 TypeHash,ElementType && Value,bool * bAlreadyExists)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176825)

<a id="sym-1176802"></a>

## TSetKeyFuncs::Reallocate

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 113 · prototype

```
void TSetKeyFuncs::Reallocate(uint32 NewHashSize)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176828)

<a id="sym-1176803"></a>

## TSetKeyFuncs::GetTargetHashSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 114 · prototype

```
uint32 TSetKeyFuncs::GetTargetHashSize() const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176829)

<a id="sym-1176804"></a>

## TSetKeyFuncs::GetTargetHashSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 115 · prototype

```
uint32 TSetKeyFuncs::GetTargetHashSize(uint32 TargetNumValues) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176830)

<a id="sym-1176805"></a>

## TSetKeyFuncs::HashSpaceToBucketSpace

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 120 · prototype

```
uint32 TSetKeyFuncs::HashSpaceToBucketSpace(uint32 HashKey) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176831)

Комментарий исходника

```
Convert an integer from GetTypeHash(), or from arithmetic on a Bucket index,
by modulus into the [0, HashSize) range of bucket indices.
```

<a id="sym-1176806"></a>

## TSetKeyFuncs::DestructHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 121 · prototype

```
void TSetKeyFuncs::DestructHash()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176832)

<a id="sym-1176807"></a>

## TSetKeyFuncs::TSetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 150 · function

```
TSetKeyFuncs::TSetKeyFuncs(KeyFuncsType InKeyFuncs,int32 ExpectedNumElements)
```

AST · строки 150–154

```
151 Инициализирует — : KeyFuncs(MoveTemp(InKeyFuncs))
153 Вызывает Empty(ExpectedNumElements)
```

<a id="sym-1176808"></a>

## TSetKeyFuncs::TSetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 157 · function

```
TSetKeyFuncs::TSetKeyFuncs(const TSetKeyFuncs & Other)
```

AST · строки 157–160

```
159 Записывает в *this значение Other
```

<a id="sym-1176809"></a>

## TSetKeyFuncs::TSetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 163 · function

```
TSetKeyFuncs::TSetKeyFuncs(TSetKeyFuncs && Other)
```

AST · строки 163–166

```
165 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1176810"></a>

## TSetKeyFuncs::operator =

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 170 · function

```
TSetKeyFuncs<ElementType,KeyFuncsType> & TSetKeyFuncs::operator =(const TSetKeyFuncs<ElementType,KeyFuncsType> & Other)
```

AST · строки 170–191

```
172 Если (this == &Other)
174   Возвращает *this
176 Вызывает DestructHash()
178 Записывает в KeyFuncs значение Other.KeyFuncs
179 Записывает в HashSize значение Other.HashSize
180 Записывает в NumValues значение Other.NumValues
182 Если (HashSize > 0)
184   Записывает в Hash значение reinterpret_cast<ElementType*>(FMemory::Malloc(sizeof(ElementType) * HashSize, alignof(ElementType)))
185   Цикл — for (uint32 Bucket = 0; Bucket < HashSize; ++Bucket)
187     Операция — new (&Hash[Bucket]) ElementType(Other.Hash[Bucket])
190 Возвращает *this
```

<a id="sym-1176811"></a>

## TSetKeyFuncs::operator =

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 195 · function

```
TSetKeyFuncs<ElementType,KeyFuncsType> & TSetKeyFuncs::operator =(TSetKeyFuncs && Other)
```

AST · строки 195–212

```
197 Если (this == &Other)
199   Возвращает *this
201 Вызывает DestructHash()
203 Записывает в KeyFuncs значение MoveTemp(Other.KeyFuncs)
204 Записывает в Hash значение Other.Hash
205 Записывает в HashSize значение Other.HashSize
206 Записывает в NumValues значение Other.NumValues
208 Записывает в Other.Hash значение nullptr
209 Записывает в Other.HashSize значение 0
210 Записывает в Other.NumValues значение 0
211 Возвращает *this
```

<a id="sym-1176812"></a>

## TSetKeyFuncs::~TSetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 215 · function

```
TSetKeyFuncs::~TSetKeyFuncs()
```

Передаёт управление DestructHash без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает DestructHash()
```

<a id="sym-1176813"></a>

## TSetKeyFuncs::SetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 221 · function

```
void TSetKeyFuncs::SetKeyFuncs(KeyFuncsType InKeyFuncs)
```

AST · строки 221–227

```
225 Вызывает KeyFuncs.~KeyFuncsType()
226 Операция — new (&KeyFuncs) KeyFuncsType(MoveTemp(InKeyFuncs))
```

<a id="sym-1176814"></a>

## TSetKeyFuncs::Reset

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 230 · function

```
void TSetKeyFuncs::Reset()
```

AST · строки 230–242

```
232 Записывает в NumValues значение 0
233 Если (HashSize > 0)
235   Объявляет — ElementType InvalidValue = KeyFuncs.GetInvalidElement();
236   Цикл — for (uint32 Bucket = 0; Bucket < HashSize; ++Bucket)
238     Вызывает Hash[Bucket].~ElementType()
239     Операция — new (&Hash[Bucket]) ElementType(InvalidValue)
```

<a id="sym-1176815"></a>

## TSetKeyFuncs::Empty

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 245 · function

```
void TSetKeyFuncs::Empty(int32 ExpectedNumElements)
```

AST · строки 245–260

```
247 Вызывает DestructHash()
248 Записывает в HashSize значение GetTargetHashSize(static_cast<uint32>(FMath::Max(0,ExpectedNumElements)))
249 Записывает в NumValues значение 0
251 Если (HashSize > 0)
253   Объявляет — ElementType InvalidValue = KeyFuncs.GetInvalidElement();
254   Записывает в Hash значение reinterpret_cast<ElementType*>(FMemory::Malloc(sizeof(ElementType) * HashSize, alignof(ElementType)))
255   Цикл — for (uint32 Bucket = 0; Bucket < HashSize; ++Bucket)
257     Операция — new (&Hash[Bucket]) ElementType(InvalidValue)
```

<a id="sym-1176816"></a>

## TSetKeyFuncs::Reserve

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 263 · function

```
void TSetKeyFuncs::Reserve(int32 ExpectedNumElements)
```

AST · строки 263–270

```
265 Объявляет — uint32 NewHashSize = GetTargetHashSize(static_cast<uint32>(FMath::Max(0, ExpectedNumElements)));
266 Если (NewHashSize > HashSize)
268   Вызывает Reallocate(NewHashSize)
```

<a id="sym-1176817"></a>

## TSetKeyFuncs::ResizeToTargetSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 273 · function

```
void TSetKeyFuncs::ResizeToTargetSize()
```

AST · строки 273–280

```
275 Объявляет — uint32 TargetHashSize = GetTargetHashSize();
276 Если (TargetHashSize != HashSize)
278   Вызывает Reallocate(TargetHashSize)
```

<a id="sym-1176818"></a>

## TSetKeyFuncs::Num

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 283 · function

```
int32 TSetKeyFuncs::Num() const
```

AST · строки 283–286

```
285 Возвращает IntCastChecked<int32>(NumValues)
```

<a id="sym-1176819"></a>

## TSetKeyFuncs::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 289 · function

```
SIZE_T TSetKeyFuncs::GetAllocatedSize() const
```

AST · строки 289–292

```
291 Возвращает sizeof(ElementType) * HashSize
```

<a id="sym-1176820"></a>

## TSetKeyFuncs::GetStats

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 296 · function

```
FSetKeyFuncsStats TSetKeyFuncs::GetStats() const
```

AST · строки 296–383

```
298 Объявляет — FSetKeyFuncsStats Result;
299 Если (NumValues == 0)
301   Записывает в Result.AverageSearch значение 0.f
302   Записывает в Result.LongestSearch значение 0
303   Возвращает Result
305 Вызывает check(HashSize > 0 && Hash != nullptr)
309 Объявляет — uint32 EnumerateStart = 0;
310 Объявляет — uint32 CollisionChainCount = 0;
311 Если (!KeyFuncs.IsInvalid(Hash[EnumerateStart]))
313   Записывает в EnumerateStart значение HashSize - 1
314   Операция — ++CollisionChainCount
315   Цикл — for (; CollisionChainCount < HashSize; ++CollisionChainCount)
317     Если (KeyFuncs.IsInvalid(Hash[EnumerateStart]))
319       Записывает в EnumerateStart значение HashSpaceToBucketSpace(EnumerateStart + 1)
320       Выходит из ближайшего цикла или switch — break;
322     Записывает в EnumerateStart значение HashSpaceToBucketSpace(EnumerateStart - 1)
327 Вызывает check(CollisionChainCount < HashSize)
329 Записывает в Result.LongestSearch значение 0
330 Объявляет — uint64 SumOfSearches = 0;
331 Объявляет — bool bFirstLoop = true;
332 Объявляет — uint32 CollisionChainStart;
333 Цикл — for (CollisionChainStart = EnumerateStart; CollisionChainStart != EnumerateStart || bFirstLoop; )
337   Если (KeyFuncs.IsInvalid(Hash[CollisionChainStart]))
339     Записывает в CollisionChainStart значение HashSpaceToBucketSpace(CollisionChainStart + 1)
340     Записывает в bFirstLoop значение false
341     Переходит к следующей итерации — continue;
344   Объявляет — uint32 Bucket;
345   Цикл — for (Bucket = CollisionChainStart; Bucket != EnumerateStart || bFirstLoop; Bucket = HashSpaceToBucketSpace(Bucket + 1), bFirstLoop = false)
349     Объявляет — const ElementType& Element = Hash[Bucket];
350     Если (KeyFuncs.IsInvalid(Element))
352       Выходит из ближайшего цикла или switch — break;
354     Объявляет — uint32 RealBucket = HashSpaceToBucketSpace(KeyFuncs.GetTypeHash(Element));
357     Объявляет — int32 SearchLength = 0;
358     Если (CollisionChainStart <= Bucket)
360       Вызывает check(CollisionChainStart <= RealBucket && RealBucket <= Bucket)
361       Записывает в SearchLength значение static_cast<int32>(Bucket - RealBucket + 1)
363     Иначе
365       Вызывает check(CollisionChainStart <= RealBucket || RealBucket <= Bucket)
366       Если (RealBucket <= Bucket)
368         Записывает в SearchLength значение static_cast<int32>(Bucket - RealBucket + 1)
370       Иначе
372         Записывает в SearchLength значение static_cast<int32>((HashSize - RealBucket) + Bucket + 1)
375     Записывает в Result.LongestSearch значение FMath::Max(Result.LongestSearch, SearchLength)
376     Обновляет SumOfSearches операцией += с SearchLength
378   Записывает в CollisionChainStart значение Bucket
381 Записывает в Result.AverageSearch значение static_cast<float>(SumOfSearches) / static_cast<float>(NumValues)
382 Возвращает Result
```

<a id="sym-1176821"></a>

## TSetKeyFuncs::Find

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 387 · function

```
const ElementType * TSetKeyFuncs::Find(const CompareType & Key) const
```

AST · строки 387–390

```
389 Возвращает FindByHash(KeyFuncs.GetTypeHash(Key), Key)
```

<a id="sym-1176822"></a>

## TSetKeyFuncs::FindByHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 394 · function

```
const ElementType * TSetKeyFuncs::FindByHash(uint32 TypeHash,const CompareType & Key) const
```

AST · строки 394–418

```
396 Если (Hash == nullptr)
398   Возвращает nullptr
400 Объявляет — uint32 Bucket = HashSpaceToBucketSpace(TypeHash);
401 Объявляет — uint32 CollisionCount;
402 Цикл — for (CollisionCount = 0; CollisionCount < HashSize; ++CollisionCount)
404   Объявляет — const ElementType& Element = Hash[Bucket];
405   Если (KeyFuncs.IsInvalid(Element))
407     Выходит из ближайшего цикла или switch — break;
409   Если (KeyFuncs.Matches(Element, Key))
411     Возвращает &Element
413   Записывает в Bucket значение HashSpaceToBucketSpace(Bucket + 1)
416 Вызывает check(CollisionCount < HashSize)
417 Возвращает nullptr
```

<a id="sym-1176823"></a>

## TSetKeyFuncs::Add

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 421 · function

```
void TSetKeyFuncs::Add(ElementType Value,bool * bAlreadyExists)
```

AST · строки 421–424

```
423 Вызывает AddByHash(KeyFuncs.GetTypeHash(Value), MoveTemp(Value), bAlreadyExists)
```

<a id="sym-1176824"></a>

## TSetKeyFuncs::AddByHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 427 · function

```
void TSetKeyFuncs::AddByHash(uint32 TypeHash,ElementType Value,bool * bAlreadyExists)
```

AST · строки 427–447

```
429 Если (KeyFuncs.IsInvalid(Value))
431   Вызывает checkf(false, TEXT("Add called with invalid element."))
432   Завершает вызов без значения
434 Если (HashSize == 0)
436   Вызывает Empty(InitialAllocationSize)
438 Вызывает check(Hash != nullptr && HashSize > 0)
440 Вызывает AddByHashNoReallocate(TypeHash, MoveTemp(Value), bAlreadyExists)
442 Объявляет — float LoadFactor = static_cast<float>(NumValues) / static_cast<float>(HashSize);
443 Если (LoadFactor > MaxLoadFactorDuringAdd)
445   Вызывает Reallocate(GetTargetHashSize())
```

<a id="sym-1176825"></a>

## TSetKeyFuncs::AddByHashNoReallocate

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 450 · function

```
void TSetKeyFuncs::AddByHashNoReallocate(uint32 TypeHash,ElementType && Value,bool * bAlreadyExists)
```

AST · строки 450–482

```
452 Объявляет — uint32 CollisionChainCount = 0;
453 Объявляет — uint32 Bucket = HashSpaceToBucketSpace(TypeHash);
454 Цикл — for (CollisionChainCount = 0; CollisionChainCount < HashSize; ++CollisionChainCount)
456   Объявляет — const ElementType& ExistingElement = Hash[Bucket];
457   Если (KeyFuncs.IsInvalid(ExistingElement))
459     Выходит из ближайшего цикла или switch — break;
461   Иначе
461     Если (KeyFuncs.Matches(ExistingElement, Value))
464       Если (bAlreadyExists)
466         Записывает в *bAlreadyExists значение true
467         Завершает вызов без значения
470   Записывает в Bucket значение HashSpaceToBucketSpace(Bucket + 1)
474 Вызывает check(CollisionChainCount < HashSize)
475 Вызывает Hash[Bucket].~ElementType()
476 Операция — new (&Hash[Bucket]) ElementType(MoveTemp(Value))
477 Операция — ++NumValues
478 Если (bAlreadyExists)
480   Записывает в *bAlreadyExists значение false
```

<a id="sym-1176826"></a>

## TSetKeyFuncs::Remove

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 485 · function

```
int32 TSetKeyFuncs::Remove(const ElementType & Value)
```

AST · строки 485–488

```
487 Возвращает RemoveByHash(KeyFuncs.GetTypeHash(Value), Value)
```

<a id="sym-1176827"></a>

## TSetKeyFuncs::RemoveByHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 491 · function

```
int32 TSetKeyFuncs::RemoveByHash(uint32 TypeHash,const ElementType & Value)
```

AST · строки 491–591

```
493 Если (KeyFuncs.IsInvalid(Value))
495   Вызывает checkf(false, TEXT("Remove called with invalid element."))
496   Возвращает 0
498 Если (NumValues == 0)
500   Возвращает 0
502 Вызывает check(HashSize != 0 && Hash != nullptr)
504 Объявляет — uint32 CollisionChainCount;
505 Объявляет — uint32 Bucket = HashSpaceToBucketSpace(TypeHash);
506 Цикл — for (CollisionChainCount = 0; CollisionChainCount < HashSize; ++CollisionChainCount)
508   Объявляет — const ElementType& ExistingElement = Hash[Bucket];
509   Если (KeyFuncs.IsInvalid(ExistingElement))
512     Возвращает 0
514   Иначе
514     Если (KeyFuncs.Matches(ExistingElement, Value))
516       Выходит из ближайшего цикла или switch — break;
518   Записывает в Bucket значение HashSpaceToBucketSpace(Bucket + 1)
521 Вызывает check(CollisionChainCount < HashSize)
525 Объявляет — uint32 HoleIndex = Bucket;
526 Объявляет — uint32 CurrentBucket = HashSpaceToBucketSpace(HoleIndex + 1);
527 Цикл — for (CollisionChainCount = 0; CollisionChainCount < HashSize; ++CollisionChainCount)
529   Объявляет — ElementType& ExistingElement = Hash[CurrentBucket];
530   Если (KeyFuncs.IsInvalid(ExistingElement))
536     Выходит из ближайшего цикла или switch — break;
538   Объявляет — uint32 RealBucket = HashSpaceToBucketSpace(KeyFuncs.GetTypeHash(ExistingElement));
547   Объявляет — bool bPatchTheHole = false;
548   Если (RealBucket == CurrentBucket)
552   Иначе
552     Если (RealBucket < CurrentBucket)
559       Записывает в bPatchTheHole значение RealBucket <= HoleIndex && HoleIndex < CurrentBucket
561     Иначе
568       Записывает в bPatchTheHole значение HoleIndex < CurrentBucket || RealBucket <= HoleIndex
571   Если (bPatchTheHole)
575     Вызывает Hash[HoleIndex].~ElementType()
576     Операция — new (&Hash[HoleIndex]) ElementType(MoveTemp(ExistingElement))
577     Записывает в HoleIndex значение CurrentBucket
580   Записывает в CurrentBucket значение HashSpaceToBucketSpace(CurrentBucket + 1)
583 Вызывает check(CollisionChainCount < HashSize)
586 Вызывает Hash[HoleIndex].~ElementType()
587 Операция — new (&Hash[HoleIndex]) ElementType(KeyFuncs.GetInvalidElement())
588 Операция — --NumValues
590 Возвращает 1
```

<a id="sym-1176828"></a>

## TSetKeyFuncs::Reallocate

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 594 · function

```
void TSetKeyFuncs::Reallocate(uint32 NewHashSize)
```

AST · строки 594–630

```
596 Вызывает check(NumValues == 0 || NewHashSize > NumValues)
598 Если (NewHashSize == 0)
600   Вызывает Empty()
602 Иначе
604   Объявляет — ElementType* OldHash = Hash;
605   Объявляет — uint32 OldHashSize = HashSize;
606   Объявляет — uint32 OldNumValues = NumValues;
608   Записывает в HashSize значение NewHashSize
609   Объявляет — ElementType InvalidValue = KeyFuncs.GetInvalidElement();
610   Записывает в Hash значение reinterpret_cast<ElementType*>(FMemory::Malloc(sizeof(ElementType) * HashSize, alignof(ElementType)))
611   Цикл — for (uint32 Bucket = 0; Bucket < HashSize; ++Bucket)
613     Операция — new (&Hash[Bucket]) ElementType(InvalidValue)
616   Записывает в NumValues значение 0
617   Цикл — for (uint32 OldBucket = 0; OldBucket < OldHashSize; ++OldBucket)
619     Объявляет — ElementType& OldElement = OldHash[OldBucket];
620     Если (!KeyFuncs.IsInvalid(OldElement))
622       Объявляет — uint32 OldTypeHash = KeyFuncs.GetTypeHash(OldElement);
623       Вызывает AddByHashNoReallocate(OldTypeHash, MoveTemp(OldElement), nullptr)
625     Вызывает OldElement.~ElementType()
627   Вызывает FMemory::Free(OldHash)
628   Вызывает check(NumValues == OldNumValues)
```

<a id="sym-1176829"></a>

## TSetKeyFuncs::GetTargetHashSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 633 · function

```
uint32 TSetKeyFuncs::GetTargetHashSize() const
```

Возвращает результат GetTargetHashSize с аргументами NumValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–636

```
635 Возвращает GetTargetHashSize(NumValues)
```

<a id="sym-1176830"></a>

## TSetKeyFuncs::GetTargetHashSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 639 · function

```
uint32 TSetKeyFuncs::GetTargetHashSize(uint32 TargetNumValues) const
```

AST · строки 639–649

```
641 Если (TargetNumValues == 0)
643   Возвращает 0
645 Объявляет — uint32 TargetHashSize = static_cast<uint32>(FMath::CeilToInt32( static_cast<float>(TargetNumValues) / static_cast<float>(TargetLoadFactor)));
647 Записывает в TargetHashSize значение FMath::Max(TargetHashSize, MinimumNonZeroSize)
648 Возвращает TargetHashSize
```

<a id="sym-1176831"></a>

## TSetKeyFuncs::HashSpaceToBucketSpace

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 652 · function

```
uint32 TSetKeyFuncs::HashSpaceToBucketSpace(uint32 HashKey) const
```

AST · строки 652–655

```
654 Возвращает HashSize != 0 ? (HashKey % HashSize) : 0
```

<a id="sym-1176832"></a>

## TSetKeyFuncs::DestructHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 658 · function

```
void TSetKeyFuncs::DestructHash()
```

AST · строки 658–669

```
660 Если (Hash)
662   Цикл — for (uint32 Bucket = 0; Bucket < HashSize; ++Bucket)
664     Вызывает Hash[Bucket].~ElementType()
666   Вызывает FMemory::Free(Hash)
667   Записывает в Hash значение nullptr
```

<a id="sym-1176833"></a>

## TSetKeyFuncs::FIterator::FIterator

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 672 · function

```
TSetKeyFuncs::FIterator::FIterator(const TSetKeyFuncs & InOwner)
```

Границы Ctags с фрагментами · строки 672–680

```
676 Если (Owner.HashSize > 0 && Owner.KeyFuncs.IsInvalid(Owner.Hash[Bucket]))
678   Вызывает this->operator++()
```

<a id="sym-1176834"></a>

## TSetKeyFuncs::FIterator::operator *

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 683 · function

```
const ElementType & TSetKeyFuncs::FIterator::operator *() const
```

Возвращает результат индексирования Owner.Hash значением Bucket. Проверка допустимости индекса внутри оператора [] зависит от типа Owner.Hash.

Границы Ctags · строки 683–686

```
685 Возвращает Owner.Hash[Bucket]
```

<a id="sym-1176835"></a>

## TSetKeyFuncs::FIterator::operator ++

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 690 · function

```
TSetKeyFuncs<ElementType,KeyFuncsType>::FIterator & TSetKeyFuncs::FIterator::operator ++()
```

Границы Ctags · строки 690–698

```
692 Операция — ++Bucket
693 Цикл с условием — while (Bucket < Owner.HashSize && Owner.KeyFuncs.IsInvalid(Owner.Hash[Bucket]))
695   Операция — ++Bucket
697 Возвращает *this
```

<a id="sym-1176836"></a>

## TSetKeyFuncs::FIterator::operator !=

Source/Runtime/AssetRegistry/Private/SetKeyFuncs.h, строка 701 · function

```
bool TSetKeyFuncs::FIterator::operator !=(FIterationSentinel) const
```

Результат определяет оператор < для левого операнда Bucket и правого операнда Owner.HashSize.

Границы Ctags · строки 701–704

```
703 Возвращает Bucket < Owner.HashSize
```

<a id="sym-1176837"></a>

## FKeyFuncs1::GetInvalidElement

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 25 · function

```
uint32 FKeyFuncs1::GetInvalidElement()
```

AST · строки 25–28

```
27 Возвращает (uint32)-1
```

<a id="sym-1176838"></a>

## FKeyFuncs1::IsInvalid

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 29 · function

```
bool FKeyFuncs1::IsInvalid(uint32 Value)
```

AST · строки 29–32

```
31 Возвращает Value == (uint32)-1
```

<a id="sym-1176839"></a>

## FKeyFuncs1::GetTypeHash

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 33 · function

```
uint32 FKeyFuncs1::GetTypeHash(uint32 Value)
```

AST · строки 33–45

```
35 Если (Value < Data->EndValue)
37   Объявляет — uint32 TypeHash = Data->TypeHashes[Value];
38   Если (TypeHash != (uint32)-1)
40     Возвращает TypeHash
43 Вызывает FAIL_CHECK(FString::Printf(TEXT("GetTypeHash was unexpectedly called on unknown value %u."), Value))
44 Возвращает (uint32)-1
```

<a id="sym-1176840"></a>

## FKeyFuncs1::Matches

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 46 · function

```
bool FKeyFuncs1::Matches(uint32 A,uint32 B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 46–49

```
48 Возвращает A == B
```

<a id="sym-1176841"></a>

## Set

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 54 · prototype

```
TSetKeyFuncs<uint32,FKeyFuncs1> Set(FKeyFuncs1{ &Data })
```

Реализация для этой записи пока не установлена.

<a id="sym-1176842"></a>

## __anon4a3caecf0102

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 57 · function

```
__anon4a3caecf0102()
```

Лямбда AST · строки 57–113

```
56 Захват лямбды — [&Data, &Set]
58 Цикл — for (uint32 VFind = 0; VFind < Data.EndValue; ++VFind)
60   Если (Data.TypeHashes[VFind] == (uint32)-1)
62     Переходит к следующей итерации — continue;
64   Объявляет — const uint32* ExistingValue = Set.Find(VFind);
65   Если (ExistingValue != nullptr != Data.ValueInSet[VFind])
67     Если (Data.ValueInSet[VFind])
69       Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected in-set value %u was unexpectedly not found."), VFind))
71     Иначе
73       Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected not-in-set value %u was unexpectedly found."), VFind))
76   Иначе
76     Если (ExistingValue && *ExistingValue != VFind)
78       Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected value %u returned invalid result %u."), VFind, *ExistingValue))
83 Цикл — for (uint32 VIter = 0; VIter < Data.EndValue; ++VIter)
85   Записывает в Data.ValueInSetCopiedFromSet[VIter] значение false
87 Перебор — for (uint32 VIter : Set)
89   Если (Data.ValueInSetCopiedFromSet[VIter])
91     Вызывает FAIL_CHECK(FString::Printf(TEXT("Value %u unexpectedly encountered twice in Set iterator."), VIter))
93   Записывает в Data.ValueInSetCopiedFromSet[VIter] значение true
95 Цикл — for (uint32 VIter = 0; VIter < Data.EndValue; ++VIter)
97   Если (Data.ValueInSet[VIter] != Data.ValueInSetCopiedFromSet[VIter])
99     Если (Data.ValueInSet[VIter])
101       Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected in-set value %u was unexpectedly not found in the Set iterator."), VIter))
103     Иначе
105       Вызывает FAIL_CHECK(FString::Printf(TEXT("Expected not-in-set value %u was unexpectedly found in the Set iterator."), VIter))
109 Если (Set.Num() != Data.NumInSet)
111   Вызывает FAIL_CHECK(FString::Printf(TEXT("Set Num(%d) != expected num(%d)."), Set.Num(), Data.NumInSet))
```

<a id="sym-1176843"></a>

## Add

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 120 · prototype

```
Data.ValueInSet. Add(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176844"></a>

## Add

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 126 · prototype

```
Data.ValuesA. Add(V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176845"></a>

## Add

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 132 · prototype

```
Data.ValuesB. Add(V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176846"></a>

## Reset

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 143 · prototype

```
Data.RemainingValues. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1176847"></a>

## Empty

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 162 · prototype

```
Set. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1176848"></a>

## Add

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 169 · prototype

```
Set. Add(V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176849"></a>

## ValidateExpectedSetContents

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 172 · prototype

```
ValidateExpectedSetContents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1176850"></a>

## ResizeToTargetSize

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 180 · prototype

```
Set. ResizeToTargetSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1176851"></a>

## MovedSet

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 184 · prototype

```
TSetKeyFuncs<uint32,FKeyFuncs1> MovedSet(MoveTemp (Set))
```

Реализация для этой записи пока не установлена.

<a id="sym-1176852"></a>

## CopySet

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 190 · prototype

```
TSetKeyFuncs<uint32,FKeyFuncs1> CopySet(Set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176853"></a>

## SetKeyFuncs

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 191 · prototype

```
CopySet. SetKeyFuncs(FKeyFuncs1{ &Data })
```

Реализация для этой записи пока не установлена.

<a id="sym-1176854"></a>

## Empty

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 192 · prototype

```
Set. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1176855"></a>

## Add

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 200 · prototype

```
Set. Add(V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176856"></a>

## ValidateExpectedSetContents

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 203 · prototype

```
ValidateExpectedSetContents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1176857"></a>

## RemoveAtSwap

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 212 · prototype

```
Data.RemainingValues. RemoveAtSwap(RemoveIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176858"></a>

## Remove

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 215 · prototype

```
Set. Remove(RemoveValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176859"></a>

## ValidateExpectedSetContents

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 216 · prototype

```
ValidateExpectedSetContents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1176860"></a>

## Add

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 221 · prototype

```
Set. Add(V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1176861"></a>

## ValidateExpectedSetContents

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 224 · prototype

```
ValidateExpectedSetContents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1176862"></a>

## EmptySet

Source/Runtime/AssetRegistry/Private/SetKeyFuncsTest.cpp, строка 233 · prototype

```
TSetKeyFuncs<uint32,FKeyFuncs1> EmptySet(FKeyFuncs1{ &Data })
```

Реализация для этой записи пока не установлена.

<a id="sym-1176863"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogVersePathRegistry)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1176864"></a>

## __anonfb6065da0102

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 24 · function

```
__anonfb6065da0102(const TArray<FString>& Args)
```

Лямбда AST · строки 24–68

```
23 Захват лямбды — []
25 Объявляет — UE::VersePathRegistry::FVersePathRegistry& Registry = UE::VersePathRegistry::FVersePathRegistry::Get();
26 Объявляет — const bool bPrintChildren = Args.ContainsByPredicate([](const FString& Elem) { return Elem.StartsWith(TEXT("-children"), ESearchCase::IgnoreCase); });
30 Объявляет — const bool bPrintToFile = Args.ContainsByPredicate([](const FString& Elem) { return Elem.StartsWith(TEXT("-file"), ESearchCase::IgnoreCase); });
35 Объявляет — const int32 OptionCount = bPrintChildren + bPrintToFile;
36 Если (Args.Num() > (OptionCount + 1 /*Path Argument*/))
38   Вызывает UE_LOGF(LogVersePathRegistry, Error, "Too many arguments passed. Expected: '[<Path>] [-children] [-file]'")
39   Завершает вызов без значения
42 Объявляет — FString Path;
43 Если (Args.Num() != OptionCount)
46   Записывает в Path значение Args[0]
49 Если (!Path.IsEmpty() && Path[0] != TEXT('/'))
51   Вызывает UE_LOGF(LogVersePathRegistry, Error, "The first argument must be the verse path to dump, which should always start with a '/'.")
52   Завершает вызов без значения
55 Объявляет — TUniquePtr<FArchive> Ar = nullptr;
56 Если (bPrintToFile)
58   Объявляет — FString OutputPath = FPaths::ProjectLogDir() / FString::Printf(TEXT("VersePathRegistry_%s.txt"), *FDateTime::Now().ToString());
59   Вызывает Ar.Reset(IFileManager::Get().CreateFileWriter(*OutputPath))
60   Если (!Ar)
62     Вызывает UE_LOGF(LogVersePathRegistry, Error, "Failed to create file %ls", *OutputPath)
63     Завершает вызов без значения
65   Вызывает UE_LOGF(LogVersePathRegistry, Display, "Writing output to %ls", *OutputPath)
67 Вызывает Registry.Dump(Path, bPrintChildren, MoveTemp(Ar))
```

<a id="sym-1176865"></a>

## __anonfb6065da0102::__anonfb6065da0202

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 27 · function

```
__anonfb6065da0102::__anonfb6065da0202(const FString& Elem)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Возвращает Elem.StartsWith(TEXT("-children"), ESearchCase::IgnoreCase)
```

<a id="sym-1176866"></a>

## __anonfb6065da0102::__anonfb6065da0302

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 31 · function

```
__anonfb6065da0102::__anonfb6065da0302(const FString& Elem)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — []
32 Возвращает Elem.StartsWith(TEXT("-file"), ESearchCase::IgnoreCase)
```

<a id="sym-1176867"></a>

## __anonfb6065da0402

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 76 · function

```
__anonfb6065da0402(const TArray<FString>& Args)
```

Лямбда AST · строки 76–113

```
75 Захват лямбды — []
77 Объявляет — using namespace UE::VersePathRegistry;
79 Если (Args.Num() < 2)
81   Вызывает UE_LOGF(LogVersePathRegistry, Error, "Two path arguments are expected to VersePathRegistry.CanAccess: <ContextPath> <TargetPath>")
82   Завершает вызов без значения
84 Объявляет — const FString& ContextPath = Args[0];
85 Объявляет — const FString& TargetPath = Args[1];
86 Объявляет — FVersePathRegistry& Registry = FVersePathRegistry::Get();
88 Если (Registry.FindPath(ContextPath).IsNull())
90   Вызывает UE_LOGFMT(LogVersePathRegistry, Error, "ContextPath path {ContextPath} isn't registered.", *ContextPath)
91   Завершает вызов без значения
93 Объявляет — FPathData TargetData;
94 Если (!Registry.TryGetPathData(TargetPath, TargetData))
96   Вызывает UE_LOGFMT(LogVersePathRegistry, Error, "TargetPath path {TargetPath} isn't registered.", *TargetPath)
97   Завершает вызов без значения
100 Объявляет — TStringBuilder<256> Builder;
101 Вызывает Builder.Appendf(TEXT("CanRead: %s"), (Registry.CanRead(ContextPath, TargetPath) ? TEXT("true") : TEXT("false")))
103 Если (TargetData.Kind == EPathKind::Data)
105   Вызывает Builder.Appendf(TEXT(", CanWrite: %s"), (Registry.CanWrite(ContextPath, TargetPath) ? TEXT("true") : TEXT("false")))
107 Иначе
107   Если (TargetData.Kind == EPathKind::Class)
109     Вызывает Builder.Appendf(TEXT(", CanConstruct: %s"), (Registry.CanConstruct(ContextPath, TargetPath) ? TEXT("true") : TEXT("false")))
112 Вызывает UE_LOGFMT(LogVersePathRegistry, Display, "{Builder}", Builder.ToString())
```

<a id="sym-1176868"></a>

## UE::VersePathRegistry::LexToString

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 119 · function

```
const TCHAR * UE::VersePathRegistry::LexToString(EAccess Access)
```

AST · строки 119–132

```
121 Операция — static_assert((int32)EAccess::Count == 6, "Missing handling of an EAccess value");
122 Выбор ветви — switch (Access)
124   Ветка EAccess::EpicInternal
124     Возвращает TEXT("EpicInternal")
125   Ветка EAccess::Scoped
125     Возвращает TEXT("Scoped")
126   Ветка EAccess::Private
126     Возвращает TEXT("Private")
127   Ветка EAccess::Protected
127     Возвращает TEXT("Protected")
128   Ветка EAccess::Internal
128     Возвращает TEXT("Internal")
129   Ветка EAccess::Public
129     Возвращает TEXT("Public")
131 Возвращает TEXT("<Invalid>")
```

<a id="sym-1176869"></a>

## UE::VersePathRegistry::LexToString

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 134 · function

```
const TCHAR * UE::VersePathRegistry::LexToString(EPathKind Kind)
```

AST · строки 134–148

```
136 Операция — static_assert((int32)EPathKind::Count == 7, "Missing handling of an EPathKind value");
137 Выбор ветви — switch (Kind)
139   Ветка EPathKind::Unknown
139     Возвращает TEXT("Unknown")
140   Ветка EPathKind::Module
140     Возвращает TEXT("Module")
141   Ветка EPathKind::Interface
141     Возвращает TEXT("Interface")
142   Ветка EPathKind::Class
142     Возвращает TEXT("Class")
143   Ветка EPathKind::Function
143     Возвращает TEXT("Function")
144   Ветка EPathKind::Data
144     Возвращает TEXT("Data")
145   Ветка EPathKind::Alias
145     Возвращает TEXT("Alias")
147 Возвращает TEXT("<Invalid>")
```

<a id="sym-1176870"></a>

## UE::VersePathRegistry::LexToString

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 150 · function

```
const TCHAR * UE::VersePathRegistry::LexToString(EFlags Flags)
```

AST · строки 150–160

```
152 Операция — static_assert((int32)EFlags::Count == 3, "Missing handling of an EFlags value");
153 Выбор ветви — switch (Flags)
155   Ветка EFlags::None
155     Возвращает TEXT("None")
156   Ветка EFlags::Var
156     Возвращает TEXT("Var")
157   Ветка EFlags::Abstract
157     Возвращает TEXT("Abstract")
159 Возвращает TEXT("<Invalid>")
```

<a id="sym-1176871"></a>

## UE::VersePathRegistry::FVersePathRegistry::Get

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 162 · function

```
FVersePathRegistry & UE::VersePathRegistry::FVersePathRegistry::Get()
```

Границы Ctags · строки 162–166

```
164 Объявляет — static FVersePathRegistry Singleton;
165 Возвращает Singleton
```

<a id="sym-1176872"></a>

## UE::VersePathRegistry::FVersePathRegistry::FVersePathRegistry

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 168 · function

```
UE::VersePathRegistry::FVersePathRegistry::FVersePathRegistry()
```

Передаёт управление AllocateHandleNoLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–172

```
171 Вызывает AllocateHandleNoLock()
```

<a id="sym-1176873"></a>

## UE::VersePathRegistry::FVersePathRegistry::~FVersePathRegistry

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 174 · function

```
UE::VersePathRegistry::FVersePathRegistry::~FVersePathRegistry()
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-1176874"></a>

## UE::VersePathRegistry::FVersePathRegistry::TryGetContextAndTargetIndicesNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 178 · function

```
const bool UE::VersePathRegistry::FVersePathRegistry::TryGetContextAndTargetIndicesNoLock(const FStringView ContextVersePath,const FStringView TargetVersePath,uint32 & OutContextIndex,uint32 & OutTargetIndex) const
```

AST · строки 178–213

```
182 Объявляет — TStringBuilder<256> ContextBuilder;
183 Вызывает NormalizeVersePath(ContextBuilder, ContextVersePath)
184 Объявляет — const FStringView NormalizedContextVersePath = ContextBuilder.ToView();
185 Объявляет — const uint32 ContextHash = GetTypeHash(NormalizedContextVersePath);
187 Объявляет — TStringBuilder<256> TargetBuilder;
188 Вызывает NormalizeVersePath(TargetBuilder, TargetVersePath)
189 Объявляет — const FStringView NormalizedTargetVersePath = TargetBuilder.ToView();
190 Объявляет — const uint32 TargetHash = GetTypeHash(NormalizedTargetVersePath);
192 Объявляет — const uint32* ContextIndex = PathToPathDataIndex.FindByHash(ContextHash, NormalizedContextVersePath);
193 Объявляет — const uint32* TargetIndex = PathToPathDataIndex.FindByHash(TargetHash, NormalizedTargetVersePath);
194 Если (!ContextIndex)
196   Вызывает UE_LOGFMT(LogVersePathRegistry, Warning, "Context path {VersePath} does not exist in the Verse Path Registry.", ContextVersePath)
197   Возвращает false
199 Если (!TargetIndex)
206   Вызывает UE_LOGFMT(LogVersePathRegistry, Warning, "Target path {VersePath} does not exist in the Verse Path Registry.", TargetVersePath)
207   Возвращает false
210 Записывает в OutContextIndex значение *ContextIndex
211 Записывает в OutTargetIndex значение *TargetIndex
212 Возвращает true
```

<a id="sym-1176875"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanConstruct

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 215 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::CanConstruct(const FStringView ContextVersePath,const FStringView TargetVersePath) const
```

AST · строки 215–225

```
217 Объявляет — uint32 ContextIndex;
218 Объявляет — uint32 TargetIndex;
219 Объявляет — UE::TReadScopeLock _(Lock);
220 Если (!TryGetContextAndTargetIndicesNoLock(ContextVersePath, TargetVersePath, ContextIndex, TargetIndex))
222   Возвращает false
224 Возвращает CanAccessNoLock(ContextIndex, TargetIndex, EAccessType::Construct)
```

<a id="sym-1176876"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanConstruct

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 227 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::CanConstruct(const FPathHandle ContextHandle,const FPathHandle TargetHandle) const
```

AST · строки 227–235

```
229 Объявляет — UE::TReadScopeLock _(Lock);
230 Если (!IsValidHandleNoLock(ContextHandle) || !IsValidHandleNoLock(TargetHandle))
232   Возвращает false
234 Возвращает CanAccessNoLock(ContextHandle.Index, TargetHandle.Index, EAccessType::Construct)
```

<a id="sym-1176877"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanWrite

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 237 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::CanWrite(const FStringView ContextVersePath,const FStringView TargetVersePath) const
```

AST · строки 237–247

```
239 Объявляет — uint32 ContextIndex;
240 Объявляет — uint32 TargetIndex;
241 Объявляет — UE::TReadScopeLock _(Lock);
242 Если (!TryGetContextAndTargetIndicesNoLock(ContextVersePath, TargetVersePath, ContextIndex, TargetIndex))
244   Возвращает false
246 Возвращает CanAccessNoLock(ContextIndex, TargetIndex, EAccessType::Write)
```

<a id="sym-1176878"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanWrite

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 249 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::CanWrite(const FPathHandle ContextHandle,const FPathHandle TargetHandle) const
```

AST · строки 249–257

```
251 Объявляет — UE::TReadScopeLock _(Lock);
252 Если (!IsValidHandleNoLock(ContextHandle) || !IsValidHandleNoLock(TargetHandle))
254   Возвращает false
256 Возвращает CanAccessNoLock(ContextHandle.Index, TargetHandle.Index, EAccessType::Write)
```

<a id="sym-1176879"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanRead

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 259 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::CanRead(const FStringView ContextVersePath,const FStringView TargetVersePath) const
```

AST · строки 259–269

```
261 Объявляет — uint32 ContextIndex;
262 Объявляет — uint32 TargetIndex;
263 Объявляет — UE::TReadScopeLock _(Lock);
264 Если (!TryGetContextAndTargetIndicesNoLock(ContextVersePath, TargetVersePath, ContextIndex, TargetIndex))
266   Возвращает false
268 Возвращает CanAccessNoLock(ContextIndex, TargetIndex, EAccessType::Read)
```

<a id="sym-1176880"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanRead

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 271 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::CanRead(const FPathHandle ContextHandle,const FPathHandle TargetHandle) const
```

AST · строки 271–279

```
273 Объявляет — UE::TReadScopeLock _(Lock);
274 Если (!IsValidHandleNoLock(ContextHandle) || !IsValidHandleNoLock(TargetHandle))
276   Возвращает false
278 Возвращает CanAccessNoLock(ContextHandle.Index, TargetHandle.Index, EAccessType::Read)
```

<a id="sym-1176881"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanAccessNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 281 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::CanAccessNoLock(const uint32 ContextIndex,const uint32 TargetIndex,EAccessType AccessType) const
```

AST · строки 281–461

```
283 Вызывает check(ContextIndex < (uint32)PathDatas.Num())
284 Вызывает check(TargetIndex < (uint32)PathDatas.Num())
285 Объявляет — const FPathData& TargetData = PathDatas[TargetIndex];
287 Если (AccessType == EAccessType::Construct)
290   Если (TargetData.Kind != EPathKind::Class)
292     Возвращает false
295   Если (TargetData.IsAbstract())
297     Возвращает false
300 Иначе
300   Если (AccessType == EAccessType::Write && !TargetData.IsVar())
303     Возвращает false
306 Объявляет — const auto GetAccessLevel = [this](EAccessType AccessType, const FPathData& PathData, const TArray<FPathHandle>*& OutScopeAccessPaths) { EAccess AccessLevel; if (AccessType == EAccessType::Construct && PathData.Kind == EPathKind::Class) { AccessLevel = PathData.ConstructorAccess; OutScopeAccessPaths = &PathData.ConstructorScopeAccessPaths; } else if (PathData.IsVar() && AccessType == EAccessType::Write) { check(PathData.Kind == EPathKind::Data); AccessLevel = PathData.WriteAccess; OutScopeAccessPaths = &PathData.WriteScopeAccessPaths; } else { AccessLevel = PathData.ReadAccess; OutScopeAccessPaths = &PathData.ReadScopeAccessPaths; } return AccessLevel; };
328 Объявляет — const TArray<FPathHandle>* ScopeAccessPaths = nullptr;
329 Объявляет — const EAccess AccessLevel = GetAccessLevel(AccessType, TargetData, ScopeAccessPaths);
332 Выбор ветви — switch (AccessLevel)
334   Ветка EAccess::Public
338     Возвращает true
340   Ветка EAccess::Scoped
341   Ветка EAccess::Internal
344     Объявляет — const uint32 ReferenceSiteModuleIndex = GetModuleNoLock(ContextIndex);
345     Объявляет — const FPathData& ReferenceSiteModule = PathDatas[ReferenceSiteModuleIndex];
350     Объявляет — const uint32 TargetModuleIndex = GetModuleNoLock(TargetIndex);
351     Объявляет — const FPathData& TargetModule = PathDatas[TargetModuleIndex];
352     Если (IsModuleSameOrChildOfNoLock(ReferenceSiteModuleIndex, TargetModuleIndex))
354       Возвращает true
357     Объявляет — auto HasScopedAccess = [this, ReferenceSiteModuleIndex](const EAccess AccessLevel, const TArray<FPathHandle>* ScopeAccessPaths) { if (AccessLevel != EAccess::Scoped) { return false; } check(ScopeAccessPaths); FPathData Scope; for (const FPathHandle& ScopePath : *ScopeAccessPaths) { // The registry should know about any internal paths it contains checkf(IsValidHandleNoLock(ScopePath), TEXT("The verse path registry should know about all internal paths")); if (IsModuleSameOrChildOfNoLock(ReferenceSiteModuleIndex, ScopePath.Index)) { return true; } } return false; };
378     Если (HasScopedAccess(AccessLevel, ScopeAccessPaths))
380       Возвращает true
386     Объявляет — FPathHandle ParentHandle = TargetData.Parent;
387     Цикл с условием — while (IsValidHandleNoLock(ParentHandle))
389       Объявляет — const FPathData& ParentData = PathDatas[ParentHandle.Index];
390       Объявляет — const TArray<FPathHandle>* ParentScopeAccessPaths = nullptr;
391       Объявляет — const EAccess ParentAccessLevel = GetAccessLevel(AccessType, ParentData, ParentScopeAccessPaths);
392       Если (HasScopedAccess(ParentAccessLevel, ParentScopeAccessPaths))
394         Возвращает true
396       Записывает в ParentHandle значение ParentData.Parent
398     Возвращает false
400   Ветка EAccess::Protected
402     Объявляет — const uint32 ContextClassOrInterfaceIndex = GetScopeClassOrInterfaceNoLock(ContextIndex);
403     Если (!ContextClassOrInterfaceIndex)
405       Возвращает false
407     Объявляет — const uint32 TargetLogicalScopeIndex = GetLogicalScopeNoLock(TargetIndex);
408     Объявляет — const uint32 TargetClassOrInterfaceIndex = GetScopeClassOrInterfaceNoLock(TargetLogicalScopeIndex);
409     Если (!TargetClassOrInterfaceIndex)
411       Возвращает false
414     Объявляет — const FPathData& ContextClassOrInterfaceData = PathDatas[ContextClassOrInterfaceIndex];
415     Если (ContextClassOrInterfaceData.Kind == EPathKind::Class)
417       Объявляет — const FPathData& TargetClassOrInterfaceData = PathDatas[TargetClassOrInterfaceIndex];
418       Если (TargetClassOrInterfaceData.Kind == EPathKind::Class)
420         Возвращает IsClassNoLock(ContextClassOrInterfaceIndex, TargetClassOrInterfaceIndex)
422       Если (TargetClassOrInterfaceData.Kind == EPathKind::Interface)
424         Возвращает IsInterfaceImplementorNoLock(ContextClassOrInterfaceIndex, TargetClassOrInterfaceIndex)
427     Иначе
427       Если (ContextClassOrInterfaceData.Kind == EPathKind::Interface)
429         Объявляет — const FPathData& TargetClassOrInterfaceData = PathDatas[TargetClassOrInterfaceIndex];
430         Если (TargetClassOrInterfaceData.Kind == EPathKind::Interface)
432           Возвращает IsInterfaceNoLock(ContextClassOrInterfaceIndex, TargetClassOrInterfaceIndex)
435     Возвращает false
437   Ветка EAccess::Private
439     Объявляет — const uint32 ContextClassOrInterfaceIndex = GetScopeClassOrInterfaceNoLock(ContextIndex);
440     Если (!ContextClassOrInterfaceIndex)
442       Возвращает false
444     Объявляет — const uint32 TargetLogicalScopeIndex = GetLogicalScopeNoLock(TargetIndex);
445     Объявляет — const uint32 TargetClassOrInterfaceIndex = GetScopeClassOrInterfaceNoLock(TargetLogicalScopeIndex);
446     Если (!TargetClassOrInterfaceIndex)
448       Возвращает false
451     Возвращает ContextClassOrInterfaceIndex == TargetClassOrInterfaceIndex
453   Ветка EAccess::EpicInternal
456     Возвращает false
460 Возвращает false
```

<a id="sym-1176882"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanAccessNoLock::__anonfb6065da0502

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 307 · function

```
UE::VersePathRegistry::FVersePathRegistry::CanAccessNoLock::__anonfb6065da0502(EAccessType AccessType, const FPathData& PathData, const TArray<FPathHandle>*& OutScopeAccessPaths)
```

Лямбда AST · строки 307–326

```
306 Захват лямбды — [this]
308 Объявляет — EAccess AccessLevel;
309 Если (AccessType == EAccessType::Construct && PathData.Kind == EPathKind::Class)
311   Записывает в AccessLevel значение PathData.ConstructorAccess
312   Записывает в OutScopeAccessPaths значение &PathData.ConstructorScopeAccessPaths
314 Иначе
314   Если (PathData.IsVar() && AccessType == EAccessType::Write)
316     Вызывает check(PathData.Kind == EPathKind::Data)
317     Записывает в AccessLevel значение PathData.WriteAccess
318     Записывает в OutScopeAccessPaths значение &PathData.WriteScopeAccessPaths
320   Иначе
322     Записывает в AccessLevel значение PathData.ReadAccess
323     Записывает в OutScopeAccessPaths значение &PathData.ReadScopeAccessPaths
325 Возвращает AccessLevel
```

<a id="sym-1176883"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanAccessNoLock::__anonfb6065da0602

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 358 · function

```
UE::VersePathRegistry::FVersePathRegistry::CanAccessNoLock::__anonfb6065da0602(const EAccess AccessLevel, const TArray<FPathHandle>* ScopeAccessPaths)
```

Лямбда AST · строки 358–375

```
357 Захват лямбды — [this, ReferenceSiteModuleIndex]
359 Если (AccessLevel != EAccess::Scoped)
361   Возвращает false
363 Вызывает check(ScopeAccessPaths)
364 Объявляет — FPathData Scope;
365 Перебор — for (const FPathHandle& ScopePath : *ScopeAccessPaths)
368   Вызывает checkf(IsValidHandleNoLock(ScopePath), TEXT("The verse path registry should know about all internal paths"))
369   Если (IsModuleSameOrChildOfNoLock(ReferenceSiteModuleIndex, ScopePath.Index))
371     Возвращает true
374 Возвращает false
```

<a id="sym-1176884"></a>

## UE::VersePathRegistry::FVersePathRegistry::GetModuleNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 463 · function

```
uint32 UE::VersePathRegistry::FVersePathRegistry::GetModuleNoLock(const uint32 Index) const
```

AST · строки 463–478

```
465 Объявляет — FPathData PathData = PathDatas[Index];
466 Объявляет — FPathHandle ModuleHandle = { Index, 0 };
467 Цикл с условием — while (PathData.Kind != EPathKind::Module)
469   Записывает в ModuleHandle значение PathData.Parent
470   Если (!IsValidHandleNoLock(ModuleHandle))
472     Выходит из ближайшего цикла или switch — break;
474   Записывает в PathData значение PathDatas[ModuleHandle.Index]
476 Вызывает check(PathData.Kind == EPathKind::Module)
477 Возвращает ModuleHandle.Index
```

<a id="sym-1176885"></a>

## UE::VersePathRegistry::FVersePathRegistry::GetScopeClassOrInterfaceNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 480 · function

```
uint32 UE::VersePathRegistry::FVersePathRegistry::GetScopeClassOrInterfaceNoLock(const uint32 Index) const
```

AST · строки 480–495

```
482 Объявляет — FPathData PathData = PathDatas[Index];
483 Объявляет — FPathHandle ModuleHandle = { Index, 0 };
484 Цикл с условием — while (PathData.Kind != EPathKind::Class && PathData.Kind != EPathKind::Interface)
486   Записывает в ModuleHandle значение PathData.Parent
487   Если (!IsValidHandleNoLock(ModuleHandle))
489     Выходит из ближайшего цикла или switch — break;
491   Записывает в PathData значение PathDatas[ModuleHandle.Index]
493 Вызывает check(ModuleHandle.IsNull() || PathData.Kind == EPathKind::Class || PathData.Kind == EPathKind::Interface)
494 Возвращает ModuleHandle.Index
```

<a id="sym-1176886"></a>

## UE::VersePathRegistry::FVersePathRegistry::GetLogicalScopeNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 497 · function

```
uint32 UE::VersePathRegistry::FVersePathRegistry::GetLogicalScopeNoLock(const uint32 Index) const
```

AST · строки 497–506

```
499 Объявляет — const FPathData& PathData = PathDatas[Index];
501 Если (PathData.Kind == EPathKind::Data || PathData.Kind == EPathKind::Alias)
503   Возвращает PathData.Parent.Index
505 Возвращает Index
```

<a id="sym-1176887"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsClassNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 508 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::IsClassNoLock(uint32 ContextIndex,uint32 TargetIndex) const
```

AST · строки 508–532

```
510 Объявляет — TArray<uint32, TInlineAllocator<16>> SeenClassIndices;
511 Объявляет — uint32 RelatedClass = ContextIndex;
513 Тело цикла — do
515   Если (SeenClassIndices.Contains(RelatedClass))
517     Возвращает false
519   Вызывает SeenClassIndices.Push(RelatedClass)
521   Если (RelatedClass == TargetIndex)
523     Возвращает true
526   Объявляет — const FPathData& RelatedClassData = PathDatas[RelatedClass];
527   Вызывает check(RelatedClassData.Kind == EPathKind::Class)
528   Записывает в RelatedClass значение RelatedClassData.ClassSuper.Index
513 Условие продолжения — (RelatedClass)
531 Возвращает false
```

<a id="sym-1176888"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsInterfaceNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 534 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::IsInterfaceNoLock(uint32 ContextIndex,uint32 TargetIndex) const
```

AST · строки 534–549

```
536 Если (ContextIndex == TargetIndex)
538   Возвращает true
540 Объявляет — const FPathData& ContextData = PathDatas[ContextIndex];
541 Перебор — for (const FPathHandle SuperInterface : ContextData.Interfaces)
543   Если (IsInterfaceNoLock(SuperInterface.Index, TargetIndex))
545     Возвращает true
548 Возвращает false
```

<a id="sym-1176889"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsInterfaceImplementorNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 551 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::IsInterfaceImplementorNoLock(uint32 ContextIndex,uint32 TargetIndex) const
```

AST · строки 551–566

```
553 Объявляет — const FPathData& ContextData = PathDatas[ContextIndex];
554 Перебор — for (const FPathHandle SuperInterface : ContextData.Interfaces)
556   Если (IsInterfaceNoLock(SuperInterface.Index, TargetIndex))
558     Возвращает true
561 Если (!ContextData.ClassSuper.IsNull())
563   Возвращает IsInterfaceImplementorNoLock(ContextData.ClassSuper.Index, TargetIndex)
565 Возвращает false
```

<a id="sym-1176890"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsModuleSameOrChildOfNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 568 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::IsModuleSameOrChildOfNoLock(const uint32 ContextIndex,const uint32 TargetIndex) const
```

AST · строки 568–582

```
570 Объявляет — uint32 ContextParentIndex = ContextIndex;
571 Тело цикла — do
573   Если (TargetIndex == ContextParentIndex)
575     Возвращает true
577   Вызывает check(ContextParentIndex < (uint32)PathDatas.Num())
578   Объявляет — const FPathData& ContextParentData = PathDatas[ContextParentIndex];
579   Записывает в ContextParentIndex значение ContextParentData.Parent.Index
571 Условие продолжения — (ContextParentIndex)
581 Возвращает false
```

<a id="sym-1176891"></a>

## UE::VersePathRegistry::FVersePathRegistry::NormalizeVersePath

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 585 · function

```
void UE::VersePathRegistry::FVersePathRegistry::NormalizeVersePath(TStringBuilderBase<CharType> & Builder,const FStringView VersePath) const
```

Передаёт управление Builder.Append с аргументами VersePath. Сам вызов записан как отдельная инструкция.

AST · строки 585–589

```
588 Вызывает Builder.Append(VersePath)
```

<a id="sym-1176892"></a>

## UE::VersePathRegistry::FVersePathRegistry::FindOrAddPath

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 591 · function

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::FindOrAddPath(const FStringView VersePath,bool * bAlreadyExisted)
```

AST · строки 591–636

```
596 Объявляет — TStringBuilder<256> Builder;
597 Вызывает NormalizeVersePath(Builder, VersePath)
598 Объявляет — const FStringView NormalizedVersePath = Builder.ToView();
599 Объявляет — const uint32 Hash = GetTypeHash(NormalizedVersePath);
601 Объявляет — const auto FindByHash = [this](const uint32 Hash, const FStringView VersePath, bool* bAlreadyExisted) -> FPathHandle { const uint32* Index = PathToPathDataIndex.FindByHash(Hash, VersePath); if (bAlreadyExisted) { *bAlreadyExisted = !!Index; } if (Index) { return { *Index, PathDatas[*Index].Generation }; } return FPathHandle::Null; };
617 Объявляет — UE::TReadScopeLock _(Lock);
618 Объявляет — const FPathHandle Handle = FindByHash(Hash, NormalizedVersePath, bAlreadyExisted);
619 Если (!Handle.IsNull())
621   Возвращает Handle
626 Объявляет — UE::TWriteScopeLock _(Lock);
627 Объявляет — FPathHandle Handle = FindByHash(Hash, NormalizedVersePath, bAlreadyExisted);
628 Если (!Handle.IsNull())
630   Возвращает Handle
632 Записывает в Handle значение AllocateHandleNoLock()
633 Вызывает check(Handle.Index)
634 Вызывает PathToPathDataIndex.EmplaceByHash(Hash, NormalizedVersePath, Handle.Index)
635 Возвращает Handle
```

<a id="sym-1176893"></a>

## UE::VersePathRegistry::FVersePathRegistry::FindOrAddPath::__anonfb6065da0702

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 602 · function

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::FindOrAddPath::__anonfb6065da0702(const uint32 Hash, const FStringView VersePath, bool* bAlreadyExisted)
```

Лямбда AST · строки 602–614

```
601 Захват лямбды — [this]
603 Объявляет — const uint32* Index = PathToPathDataIndex.FindByHash(Hash, VersePath);
604 Если (bAlreadyExisted)
606   Записывает в *bAlreadyExisted значение !!Index
609 Если (Index)
611   Возвращает { *Index, PathDatas[*Index].Generation }
613 Возвращает FPathHandle::Null
```

<a id="sym-1176894"></a>

## UE::VersePathRegistry::FVersePathRegistry::TryGetPathData

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 638 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::TryGetPathData(const FStringView VersePath,FPathData & OutPathData) const
```

AST · строки 638–653

```
640 Объявляет — TStringBuilder<256> Builder;
641 Вызывает NormalizeVersePath(Builder, VersePath)
642 Объявляет — const FStringView NormalizedVersePath = Builder.ToView();
643 Объявляет — const uint32 Hash = GetTypeHash(NormalizedVersePath);
645 Объявляет — UE::TReadScopeLock _(Lock);
646 Объявляет — const uint32* Index = PathToPathDataIndex.FindByHash(Hash, NormalizedVersePath);
647 Если (!Index)
649   Возвращает false
651 Записывает в OutPathData значение PathDatas[*Index]
652 Возвращает true
```

<a id="sym-1176895"></a>

## UE::VersePathRegistry::FVersePathRegistry::TryGetPathData

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 655 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::TryGetPathData(const FPathHandle Handle,FPathData & OutPathData) const
```

AST · строки 655–665

```
657 Если (!IsValidHandleNoLock(Handle))
659   Возвращает false
662 Объявляет — UE::TReadScopeLock _(Lock);
663 Записывает в OutPathData значение PathDatas[Handle.Index]
664 Возвращает true
```

<a id="sym-1176896"></a>

## UE::VersePathRegistry::FVersePathRegistry::FindPath

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 667 · function

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::FindPath(const FStringView VersePath) const
```

AST · строки 667–675

```
669 Объявляет — TStringBuilder<256> Builder;
670 Вызывает NormalizeVersePath(Builder, VersePath)
671 Объявляет — const FStringView NormalizedVersePath = Builder.ToView();
673 Объявляет — UE::TReadScopeLock _(Lock);
674 Возвращает FindPathNoLock(NormalizedVersePath)
```

<a id="sym-1176897"></a>

## UE::VersePathRegistry::FVersePathRegistry::FixupAddedPathInternalReferencesNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 676 · function

```
void UE::VersePathRegistry::FVersePathRegistry::FixupAddedPathInternalReferencesNoLock(const FRegistryBuilder & Builder,FPathHandle AddedHandle)
```

AST · строки 676–767

```
678 Объявляет — FPathData& PathDataToFixup = PathDatas[AddedHandle.Index];
679 Объявляет — const FRegistryBuilder::FPathDesc& PathDesc = Builder.FindChecked(PathDataToFixup.Path);
681 Если (!PathDesc.Parent.IsEmpty())
683   Записывает в PathDataToFixup.Parent значение FindPathNoLock(PathDesc.Parent)
684   Если (PathDataToFixup.Parent.IsNull())
686     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Verse path '%ls' has Parent path '%ls' that is not registered. Nulling out.", *PathDesc.Path, *PathDesc.Parent)
689   Иначе
693     Вызывает ParentToChildren.FindOrAdd(PathDataToFixup.Parent.Index).Add(AddedHandle.Index)
697 Записывает в PathDataToFixup.ClassSuper значение FindPathNoLock(PathDesc.ClassSuper)
698 Если (PathDataToFixup.ClassSuper.IsNull() && !PathDesc.ClassSuper.IsEmpty())
700   Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Verse path '%ls' has ClassSuper path '%ls' that is not registered. Nulling out.", *PathDesc.Path, *PathDesc.ClassSuper)
704 Вызывает PathDataToFixup.Interfaces.Reset()
705 Перебор — for (const FString& Path : PathDesc.Interfaces)
707   Объявляет — FPathHandle Handle = FindPathNoLock(Path);
708   Если (Handle.IsNull())
710     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Verse path '%ls' has Interface path '%ls' that is not registered. Nulling out.", *PathDesc.Path, *Path)
713   Иначе
715     Вызывает PathDataToFixup.Interfaces.Add(Handle)
718 Вызывает PathDataToFixup.Interfaces.Shrink()
720 Вызывает PathDataToFixup.ReadScopeAccessPaths.Reset()
721 Перебор — for (const FString& Path : PathDesc.ReadScopeAccessPaths)
723   Объявляет — FPathHandle Handle = FindPathNoLock(Path);
724   Если (Handle.IsNull())
726     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Verse path '%ls' has ReadScopeAccess path '%ls' that is not registered. Nulling out.", *PathDesc.Path, *Path)
729   Иначе
731     Вызывает PathDataToFixup.ReadScopeAccessPaths.Add(Handle)
734 Вызывает PathDataToFixup.ReadScopeAccessPaths.Shrink()
736 Вызывает PathDataToFixup.WriteScopeAccessPaths.Reset()
737 Перебор — for (const FString& Path : PathDesc.WriteScopeAccessPaths)
739   Объявляет — FPathHandle Handle = FindPathNoLock(Path);
740   Если (Handle.IsNull())
742     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Verse path '%ls' has WriteScopeAccess path '%ls' that is not registered. Nulling out.", *PathDesc.Path, *Path)
745   Иначе
747     Вызывает PathDataToFixup.WriteScopeAccessPaths.Add(Handle)
750 Вызывает PathDataToFixup.WriteScopeAccessPaths.Shrink()
752 Вызывает PathDataToFixup.ConstructorScopeAccessPaths.Reset()
753 Перебор — for (const FString& Path : PathDesc.ConstructorScopeAccessPaths)
755   Объявляет — FPathHandle Handle = FindPathNoLock(Path);
756   Если (Handle.IsNull())
758     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Verse path '%ls' has ConstructorScopeAccess path '%ls' that is not registered. Nulling out.", *PathDesc.Path, *Path)
761   Иначе
763     Вызывает PathDataToFixup.ConstructorScopeAccessPaths.Add(Handle)
766 Вызывает PathDataToFixup.ConstructorScopeAccessPaths.Shrink()
```

<a id="sym-1176898"></a>

## UE::VersePathRegistry::FVersePathRegistry::FixupInternalReferencesNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 769 · function

```
void UE::VersePathRegistry::FVersePathRegistry::FixupInternalReferencesNoLock(const uint32 IndexToFixup,const TMap<FPathHandle,FPathHandle> & UpdatedHandles)
```

AST · строки 769–791

```
771 Объявляет — FPathData& PathDataToFixup = PathDatas[IndexToFixup];
772 Записывает в PathDataToFixup.Parent значение UpdatedHandles.FindRef(PathDataToFixup.Parent, PathDataToFixup.Parent)
773 Записывает в PathDataToFixup.ClassSuper значение UpdatedHandles.FindRef(PathDataToFixup.ClassSuper, PathDataToFixup.ClassSuper)
775 Перебор — for (FPathHandle& Handle : PathDataToFixup.Interfaces)
777   Записывает в Handle значение UpdatedHandles.FindRef(Handle, Handle)
779 Перебор — for (FPathHandle& Handle : PathDataToFixup.ReadScopeAccessPaths)
781   Записывает в Handle значение UpdatedHandles.FindRef(Handle, Handle)
783 Перебор — for (FPathHandle& Handle : PathDataToFixup.WriteScopeAccessPaths)
785   Записывает в Handle значение UpdatedHandles.FindRef(Handle, Handle)
787 Перебор — for (FPathHandle& Handle : PathDataToFixup.ConstructorScopeAccessPaths)
789   Записывает в Handle значение UpdatedHandles.FindRef(Handle, Handle)
```

<a id="sym-1176899"></a>

## UE::VersePathRegistry::FVersePathRegistry::RemoveSubtreeNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 793 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::RemoveSubtreeNoLock(const uint32 Parent,TMap<FString,TPair<FPathHandle,FPathHandle>> & PathToUpdatedHandles,TMap<FPathHandle,FString> & RemovedHandlesToPath)
```

AST · строки 793–856

```
796 Объявляет — bool bRemovePath = true;
797 Объявляет — FPathData& ParentData = PathDatas[Parent];
798 Объявляет — FString& ParentPath = ParentData.Path;
799 Объявляет — const bool bPathIsBeingUpdated = PathToUpdatedHandles.Contains(ParentPath);
802 Если (ParentData.Kind == EPathKind::Module)
804   Если (bPathIsBeingUpdated)
806     Записывает в bRemovePath значение false
808   Иначе
811     Если (int32* RefCount = ModuleToRefCount.Find(ParentData.Path))
813       Если (--(*RefCount) == 0)
815         Вызывает ModuleToRefCount.Remove(ParentData.Path)
817       Иначе
819         Записывает в bRemovePath значение false
825 Если (!bRemovePath)
827   Возвращает false
830 Вызывает PathToPathDataIndex.Remove(ParentPath)
831 Если (!bPathIsBeingUpdated)
833   Объявляет — const FPathHandle ParentHandle = { Parent, PathDatas[Parent].Generation };
834   Объявляет — const uint32 Hash = GetTypeHash(ParentHandle);
835   Если (!RemovedHandlesToPath.ContainsByHash(Hash, ParentHandle))
837     Вызывает RemovedHandlesToPath.AddByHash(Hash, ParentHandle, MoveTemp(ParentPath))
840 Вызывает FreeHandleNoLock(Parent)
843 Объявляет — TSet<uint32> ChildrenToRemove;
844 Если (!ParentToChildren.RemoveAndCopyValue(Parent, ChildrenToRemove))
846   Возвращает bRemovePath
849 Вызывает RemovedHandlesToPath.Reserve(RemovedHandlesToPath.Num() + ChildrenToRemove.Num())
850 Перебор — for (const uint32 Child : ChildrenToRemove)
852   Вызывает RemoveSubtreeNoLock(Child, PathToUpdatedHandles, RemovedHandlesToPath)
855 Возвращает bRemovePath
```

<a id="sym-1176900"></a>

## UE::VersePathRegistry::FVersePathRegistry::AddSubtreeNoLock

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 858 · function

```
uint32 UE::VersePathRegistry::FVersePathRegistry::AddSubtreeNoLock(const FRegistryBuilder & Builder,const FSetElementId BuilderParentId,TMap<FString,TPair<FPathHandle,FPathHandle>> & PathToUpdatedHandles,TArray<FPathHandle> & AddedHandles)
```

AST · строки 858–944

```
861 Объявляет — const FRegistryBuilder::FPathDesc& SrcParentData = Builder.PathDescs.Get(BuilderParentId);
862 Объявляет — TPair<FPathHandle, FPathHandle>* UpdatePair = PathToUpdatedHandles.Find(SrcParentData.Path);
863 Объявляет — const bool bPathIsBeingUpdated = !!UpdatePair;
869 Объявляет — bool bAddPath = true;
870 Если (SrcParentData.Kind == EPathKind::Module)
872   Если (bPathIsBeingUpdated)
874     Записывает в bAddPath значение false
876   Иначе
878     Объявляет — int32& RefCount = ModuleToRefCount.FindOrAdd(SrcParentData.Path);
879     Если (RefCount++ != 0)
881       Записывает в bAddPath значение false
886 Объявляет — FPathHandle DestParentHandle;
887 Если (bPathIsBeingUpdated)
889   Вызывает check(UpdatePair)
890   Если (bAddPath)
892     Записывает в DestParentHandle значение AllocateHandleNoLock()
893     Записывает в UpdatePair->Value значение DestParentHandle
895   Иначе
897     Записывает в DestParentHandle значение UpdatePair->Key
898     Вызывает PathToUpdatedHandles.Remove(SrcParentData.Path)
901 Иначе
903   Записывает в DestParentHandle значение AllocateHandleNoLock()
904   Вызывает AddedHandles.Add(DestParentHandle)
907 Объявляет — const uint32 DestParentIndex = DestParentHandle.Index;
908 Если (bAddPath)
912   Объявляет — FPathData& DestParentData = PathDatas[DestParentIndex];
913   Записывает в DestParentData.Path значение SrcParentData.Path
914   Записывает в DestParentData.Kind значение SrcParentData.Kind
915   Записывает в DestParentData.ReadAccess значение SrcParentData.ReadAccess
916   Записывает в DestParentData.WriteAccess значение SrcParentData.WriteAccess
917   Записывает в DestParentData.ConstructorAccess значение SrcParentData.ConstructorAccess
918   Записывает в DestParentData.Flags значение SrcParentData.Flags
923   Записывает в DestParentData.Parent значение SrcParentData.Parent.IsEmpty() ? FPathHandle::Null : FPathHandle{0, 1}
925   Вызывает PathToPathDataIndex.Add(SrcParentData.Path, DestParentIndex)
928 Объявляет — const TSet<FSetElementId, FRegistryBuilder::FSetElementIdFuncs>* ChildrenToAdd = Builder.ParentToChildren.Find(BuilderParentId);
929 Если (ChildrenToAdd)
931   Объявляет — TSet<uint32> DestChildren;
932   Вызывает DestChildren.Reserve(ChildrenToAdd->Num())
933   Вызывает AddedHandles.Reserve(AddedHandles.Num() + ChildrenToAdd->Num())
935   Перебор — for (const FSetElementId SrcChildId : *ChildrenToAdd)
937     Объявляет — const uint32 DestChildIndex = AddSubtreeNoLock(Builder, SrcChildId, PathToUpdatedHandles, AddedHandles);
938     Вызывает DestChildren.Add(DestChildIndex)
940   Объявляет — TSet<uint32>& ExistingDestChildren = ParentToChildren.FindOrAdd(DestParentIndex);
941   Вызывает ExistingDestChildren.Append(MoveTemp(DestChildren))
943 Возвращает DestParentIndex
```

<a id="sym-1176901"></a>

## UE::VersePathRegistry::FVersePathRegistry::CollectPackageRoots

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 946 · function

```
void UE::VersePathRegistry::FVersePathRegistry::CollectPackageRoots(const FRegistryBuilder & Builder,TSet<uint32> & OutPackageRoots)
```

AST · строки 946–989

```
948 Вызывает check(!Builder.bRebuildHierarchy)
949 Вызывает OutPackageRoots.Reset()
950 Объявляет — TArray<FSetElementId, TInlineAllocator<64>> Stack;
951 Перебор — for (const FSetElementId Root : Builder.Roots)
953   Вызывает Stack.Push(Root)
956 Цикл с условием — while (Stack.Num() > 0)
958   Объявляет — const FSetElementId ParentBuilderId = Stack.Pop();
959   Вызывает check(Builder.PathDescs.IsValidId(ParentBuilderId))
961   Объявляет — const FRegistryBuilder::FPathDesc& ParentDesc = Builder.PathDescs.Get(ParentBuilderId);
964   Вызывает check(ParentDesc.Kind == EPathKind::Module)
966   Объявляет — FPathHandle ParentHandle = FindPathNoLock(ParentDesc.Path);
967   Вызывает check(!ParentHandle.IsNull())
968   Вызывает OutPackageRoots.Add(ParentHandle.Index)
970   Если (const TSet<FSetElementId, FRegistryBuilder::FSetElementIdFuncs>* Children = Builder.ParentToChildren.Find(ParentBuilderId))
972     Перебор — for (FSetElementId ChildBuilderId : *Children)
974       Объявляет — const FRegistryBuilder::FPathDesc& ChildDesc = Builder.PathDescs.Get(ChildBuilderId);
975       Если (ChildDesc.Kind == EPathKind::Module)
977         Вызывает Stack.Push(ChildBuilderId)
979       Иначе
981         Объявляет — FPathHandle ChildHandle = FindPathNoLock(ChildDesc.Path);
982         Вызывает check(!ChildHandle.IsNull())
983         Вызывает OutPackageRoots.Add(ChildHandle.Index)
988 Вызывает OutPackageRoots.Shrink()
```

<a id="sym-1176902"></a>

## UE::VersePathRegistry::FVersePathRegistry::Append

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 991 · function

```
void UE::VersePathRegistry::FVersePathRegistry::Append(FRegistryBuilder & Builder,FRegistryEvents * OutEvents)
```

AST · строки 991–1152

```
993 Если (!Builder.Num())
995   Завершает вызов без значения
998 Объявляет — FRegistryEvents LocalEvents;
999 Объявляет — FRegistryEvents* Events = OutEvents ? OutEvents : &LocalEvents;
1001 Объявляет — TArray<FPathHandle> AddedHandles;
1002 Объявляет — TMap<FPathHandle, FString> RemovedHandlesToPath;
1003 Объявляет — TMap<FPathHandle, FPathHandle> UpdatedHandles;
1005 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVersePathRegistry::Append)
1006 Вызывает Builder.BuildHierarchy()
1008 Объявляет — UE::TWriteScopeLock _(Lock);
1009 Объявляет — TMap<FString, TPair<FPathHandle, FPathHandle>> PathToUpdatedHandles;
1010 Вызывает AddedHandles.Reserve(Builder.Roots.Num())
1013 Объявляет — int32 NumNewPaths = 0;
1014 Перебор — for (const FRegistryBuilder::FPathDesc& PathDesc : Builder.PathDescs)
1016   Объявляет — const uint32* Index = PathToPathDataIndex.Find(PathDesc.Path);
1017   Обновляет NumNewPaths операцией += с (Index == nullptr)
1018   Если (Index)
1022     Объявляет — TPair<FPathHandle, FPathHandle> UpdatePair;
1023     Записывает в UpdatePair.Key значение { *Index, PathDatas[*Index].Generation }
1024     Вызывает PathToUpdatedHandles.Add(PathDesc.Path, MoveTemp(UpdatePair))
1029 Объявляет — TSet<uint32> EmptyPackageRoots;
1030 Объявляет — TSet<uint32>* PackageRoots = &EmptyPackageRoots;
1031 Если (!Builder.GetPackageName().IsEmpty())
1033   Записывает в PackageRoots значение &PackageToRoots.FindOrAdd(Builder.GetPackageName())
1034   Перебор — for (const uint32 RootIndex : *PackageRoots)
1037     Объявляет — const FPathData& Data = PathDatas[RootIndex];
1038     Объявляет — const uint32 ParentIndex = Data.Parent.Index;
1039     Если (RemoveSubtreeNoLock(RootIndex, PathToUpdatedHandles, RemovedHandlesToPath))
1041       Вызывает Roots.Remove(RootIndex)
1045       Если (TSet<uint32>* Children = ParentToChildren.Find(ParentIndex))
1047         Вызывает Children->Remove(RootIndex)
1055 Перебор — for (const FSetElementId BuilderRootId : Builder.Roots)
1057   Объявляет — const FRegistryBuilder::FPathDesc& BuilderRoot = Builder.PathDescs.Get(BuilderRootId);
1058   Если (const uint32* pIndex = PathToPathDataIndex.Find(BuilderRoot.Path))
1061     Объявляет — const uint32 RootIndexToRemove = *pIndex;
1065     Если (PackageRoots->Contains(RootIndexToRemove))
1067       Переходит к следующей итерации — continue;
1071     Если (RemoveSubtreeNoLock(RootIndexToRemove, PathToUpdatedHandles, RemovedHandlesToPath))
1073       Вызывает Roots.Remove(RootIndexToRemove)
1079 Вызывает PathToPathDataIndex.Reserve(PathToPathDataIndex.Num() + NumNewPaths)
1080 Вызывает PathDatas.Reserve(PathDatas.Num() + NumNewPaths)
1081 Перебор — for (const FSetElementId BuilderRootId : Builder.Roots)
1084   Объявляет — const uint32 NewRootIndex = AddSubtreeNoLock(Builder, BuilderRootId, PathToUpdatedHandles, AddedHandles);
1088   Если (PathDatas[NewRootIndex].Parent.IsNull())
1090     Вызывает Roots.Add(NewRootIndex)
1094 Если (PackageRoots != &EmptyPackageRoots)
1097   Вызывает CollectPackageRoots(Builder, *PackageRoots)
1100 Вызывает UpdatedHandles.Reserve(PathToUpdatedHandles.Num())
1101 Перебор — for (const TPair<FString, TPair<FPathHandle, FPathHandle>>& Pair : PathToUpdatedHandles)
1103   Объявляет — const TPair<FPathHandle, FPathHandle>& OldToNewHandles = Pair.Value;
1104   Вызывает UpdatedHandles.Add(OldToNewHandles.Key, OldToNewHandles.Value)
1108 Перебор — for (FPathHandle AddedHandle : AddedHandles)
1110   Вызывает FixupAddedPathInternalReferencesNoLock(Builder, AddedHandle)
1112 Перебор — for (const TPair<FPathHandle, FPathHandle>& Pair : UpdatedHandles)
1114   Объявляет — FPathHandle AddedHandle = Pair.Value;
1115   Вызывает FixupAddedPathInternalReferencesNoLock(Builder, AddedHandle)
1122 Объявляет — const int32 MaxSizeForSingleThreadedFixup = 1024;
1123 Объявляет — EParallelForFlags PFFlags = PathToPathDataIndex.GetMaxIndex() < MaxSizeForSingleThreadedFixup ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None;
1125 Вызывает ParallelFor(TEXT("FVersePathRegistry_FixupInternalReferences_PF"), PathToPathDataIndex.GetMaxIndex(), 1, [this, &UpdatedHandles](int32 Index) { FSetElementId Id = FSetElementId::FromInteger(Index); if (!PathToPathDataIndex.IsValidId(Id)) { return; } TPair<FString, uint32>& Pair = PathToPathDataIndex.Get(Id); const uint32 PathDataIndex = Pair.Value; FixupInternalReferencesNoLock(PathDataIndex, UpdatedHandles); }, PFFlags)
1139 Вызывает ShrinkNoLock()
1142 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVersePathRegistry::Append_Broadcast)
1143 Объявляет — UE::TReadScopeLock _(Lock);
1144 Записывает в Events->RemovedPaths значение MoveTemp(RemovedHandlesToPath)
1145 Записывает в Events->AddedPaths значение MoveTemp(AddedHandles)
1146 Записывает в Events->UpdatedPaths значение MoveTemp(UpdatedHandles)
1148 Если (Events->Num())
1150   Вызывает OnRegistryUpdatedEvent.Broadcast(*Events)
```

<a id="sym-1176903"></a>

## UE::VersePathRegistry::FVersePathRegistry::Append::__anonfb6065da0802

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1127 · function

```
UE::VersePathRegistry::FVersePathRegistry::Append::__anonfb6065da0802(int32 Index)
```

Лямбда AST · строки 1127–1137

```
1126 Захват лямбды — [this, &UpdatedHandles]
1128 Объявляет — FSetElementId Id = FSetElementId::FromInteger(Index);
1129 Если (!PathToPathDataIndex.IsValidId(Id))
1131   Завершает вызов без значения
1134 Объявляет — TPair<FString, uint32>& Pair = PathToPathDataIndex.Get(Id);
1135 Объявляет — const uint32 PathDataIndex = Pair.Value;
1136 Вызывает FixupInternalReferencesNoLock(PathDataIndex, UpdatedHandles)
```

<a id="sym-1176904"></a>

## UE::VersePathRegistry::FVersePathRegistry::ForEachPath

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1154 · function

```
void UE::VersePathRegistry::FVersePathRegistry::ForEachPath(TFunctionRef<void (FPathHandle,const FPathData &)> Visitor) const
```

AST · строки 1154–1163

```
1156 Объявляет — UE::TReadScopeLock _(Lock);
1157 Перебор — for (const TPair<FString, uint32>& Pair : PathToPathDataIndex)
1159   Объявляет — const uint32 Index = Pair.Value;
1160   Объявляет — const FPathData& Data = PathDatas[Index];
1161   Вызывает Visitor(FPathHandle{ Index, Data.Generation }, Data)
```

<a id="sym-1176905"></a>

## UE::VersePathRegistry::FVersePathRegistry::Dump

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1165 · function

```
void UE::VersePathRegistry::FVersePathRegistry::Dump(const FStringView DumpPath,bool bPrintChildren,TUniquePtr<FArchive> Ar) const
```

AST · строки 1165–1368

```
1167 Объявляет — TStringBuilder<1024> Builder;
1168 Вызывает Builder.AppendChar(TEXT('\n'))
1170 Объявляет — auto AppendFlags = [](TStringBuilderBase<TCHAR>& Builder, EFlags Flags) { Builder.Append(TEXT("Flags: ")); if (Flags == EFlags::None) { Builder.Append(LexToString(Flags)); return; } uint8 ToPrint = 1; do { if ((uint8)Flags & ToPrint) { Builder.Appendf(TEXT("%s|"), LexToString((EFlags)ToPrint)); } ToPrint <<= 1; } while ((uint8)Flags >= ToPrint); Builder.RemoveSuffix(1); };
1190 Объявляет — auto AppendAccess = [this](TStringBuilderBase<TCHAR>& Builder, const FPathData& PathData) { if (PathData.ReadAccess != EAccess::Scoped) { Builder.Appendf(TEXT("ReadAccess: %s"), LexToString(PathData.ReadAccess)); } else { Builder.Append(TEXT("ScopeReadAccess: [")); for (const FPathHandle ScopeHandle : PathData.ReadScopeAccessPaths) { const FPathData& ScopeData = PathDatas[ScopeHandle.Index]; Builder.Appendf(TEXT("%s, "), *ScopeData.Path); } Builder.RemoveSuffix(2); Builder.Append(TEXT("]")); } if (PathData.IsVar()) { Builder.Append(TEXT(", ")); if (PathData.WriteAccess != EAccess::Scoped) { Builder.Appendf(TEXT("WriteAccess: %s"), LexToString(PathData.WriteAccess)); } else { Builder.Append(TEXT("ScopeWriteAccess: [")); for (const FPathHandle ScopeHandle : PathData.WriteScopeAccessPaths) { const FPathData& ScopeData = PathDatas[ScopeHandle.Index]; Builder.Appendf(TEXT("%s, "), *ScopeData.Path); } Builder.RemoveSuffix(2); Builder.Append(TEXT("]")); } } else if (PathData.Kind == EPathKind::Class) { Builder.Append(TEXT(", ")); if (PathData.ConstructorAccess != EAccess::Scoped) { Builder.Appendf(TEXT("ConstructorAccess: %s"), LexToString(PathData.ConstructorAccess)); } else { Builder.Append(TEXT("ScopeConstructorAccess: [")); for (const FPathHandle ScopeHandle : PathData.ConstructorScopeAccessPaths) { const FPathData& ScopeData = PathDatas[ScopeHandle.Index]; Builder.Appendf(TEXT("%s, "), *ScopeData.Path); } Builder.RemoveSuffix(2); Builder.Append(TEXT("]")); } } };
1248 Объявляет — auto AppendPathData = [this, &AppendAccess, &AppendFlags](TStringBuilderBase<TCHAR>& Builder, const FPathData& PathData) { Builder.Appendf(TEXT("%ls"), *PathData.Path); Builder.Appendf(TEXT(" (Kind: %s"), LexToString(PathData.Kind)); Builder.Append(TEXT(", ")); AppendFlags(Builder, PathData.Flags); Builder.Append(TEXT(", ")); AppendAccess(Builder, PathData); Builder.Append(TEXT(")")); if (!PathData.Parent.IsNull()) { const FPathData& ParentData = PathDatas[PathData.Parent.Index]; Builder.Appendf(TEXT(" - Parent: %s"), *ParentData.Path); } if (PathData.Kind == EPathKind::Class || PathData.Kind == EPathKind::Interface) { if (!PathData.ClassSuper.IsNull()) { check(PathData.Kind == EPathKind::Class); const FPathData& SuperData = PathDatas[PathData.ClassSuper.Index]; Builder.Appendf(TEXT(" - SuperClass: %s"), *SuperData.Path); } if (PathData.Interfaces.Num()) { Builder.Append(TEXT(" - Interfaces: [")); for (FPathHandle InterfaceHandle : PathData.Interfaces) { const FPathData& InterfaceData = PathDatas[InterfaceHandle.Index]; check(!InterfaceData.Path.IsEmpty()); Builder.Appendf(TEXT("%s, "), *InterfaceData.Path); } Builder.RemoveSuffix(2); Builder.Append(TEXT("]")); } } Builder.Append(TEXT("\n")); };
1290 Объявляет — auto DumpChildren = [this, &AppendPathData](TStringBuilderBase<TCHAR>& Builder, uint32 Root, int32 Indent, auto&& DumpChildren) -> void { for (int32 i = 0; i < Indent; ++i) { Builder.AppendChar(TEXT('\t')); } const FPathData& PathData = PathDatas[Root]; AppendPathData(Builder, PathData); if (const TSet<uint32>* Children = ParentToChildren.Find(Root)) { // Sort children for more deterministic output TArray<uint32> SortedChildren; for (const int32 Index : *Children) { SortedChildren.Add(Index); } SortedChildren.Sort([this](const int32& Lhs, const int32& Rhs) { return PathDatas[Lhs].Path < PathDatas[Rhs].Path; }); for (const uint32 Child : SortedChildren) { Indent++; DumpChildren(Builder, Child, Indent, DumpChildren); Indent--; } } };
1323 Объявляет — UE::TReadScopeLock _(Lock);
1324 Если (DumpPath.IsEmpty())
1327   Объявляет — TArray<uint32> SortedRoots;
1328   Перебор — for (const int32 Index : Roots)
1330     Вызывает SortedRoots.Add(Index)
1332   Вызывает SortedRoots.Sort([this](const int32& Lhs, const int32& Rhs) { return PathDatas[Lhs].Path < PathDatas[Rhs].Path; })
1337   Перебор — for (uint32 Root : SortedRoots)
1339     Вызывает DumpChildren(Builder, Root, 0, DumpChildren)
1342 Иначе
1344   Объявляет — FPathHandle PathHandle = FindPathNoLock(DumpPath);
1345   Если (PathHandle.IsNull())
1347     Вызывает UE_LOGFMT(LogVersePathRegistry, Error, "Path '{DumpPath}' is not in the registry.", DumpPath)
1349   Иначе
1349     Если (bPrintChildren)
1351       Вызывает DumpChildren(Builder, PathHandle.Index, 0, DumpChildren)
1353     Иначе
1355       Объявляет — const FPathData& PathData = PathDatas[PathHandle.Index];
1356       Вызывает AppendPathData(Builder, PathData)
1360 Если (Ar)
1362   Вызывает Ar->Logf(TEXT("%s"), Builder.ToString())
1364 Иначе
1366   Вызывает UE_LOGF(LogVersePathRegistry, Display, "\n\n%ls", Builder.ToString())
```

<a id="sym-1176906"></a>

## UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0902

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1171 · function

```
UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0902(TStringBuilderBase<TCHAR>& Builder, EFlags Flags)
```

Лямбда AST · строки 1171–1189

```
1170 Захват лямбды — []
1172 Вызывает Builder.Append(TEXT("Flags: "))
1173 Если (Flags == EFlags::None)
1175   Вызывает Builder.Append(LexToString(Flags))
1176   Завершает вызов без значения
1179 Объявляет — uint8 ToPrint = 1;
1180 Тело цикла — do
1182   Если ((uint8)Flags & ToPrint)
1184     Вызывает Builder.Appendf(TEXT("%s|"), LexToString((EFlags)ToPrint))
1186   Обновляет ToPrint операцией <<= с 1
1180 Условие продолжения — ((uint8)Flags >= ToPrint)
1188 Вызывает Builder.RemoveSuffix(1)
```

<a id="sym-1176907"></a>

## UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0a02

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1191 · function

```
UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0a02(TStringBuilderBase<TCHAR>& Builder, const FPathData& PathData)
```

Лямбда AST · строки 1191–1246

```
1190 Захват лямбды — [this]
1192 Если (PathData.ReadAccess != EAccess::Scoped)
1194   Вызывает Builder.Appendf(TEXT("ReadAccess: %s"), LexToString(PathData.ReadAccess))
1196 Иначе
1198   Вызывает Builder.Append(TEXT("ScopeReadAccess: ["))
1199   Перебор — for (const FPathHandle ScopeHandle : PathData.ReadScopeAccessPaths)
1201     Объявляет — const FPathData& ScopeData = PathDatas[ScopeHandle.Index];
1202     Вызывает Builder.Appendf(TEXT("%s, "), *ScopeData.Path)
1204   Вызывает Builder.RemoveSuffix(2)
1205   Вызывает Builder.Append(TEXT("]"))
1208 Если (PathData.IsVar())
1210   Вызывает Builder.Append(TEXT(", "))
1211   Если (PathData.WriteAccess != EAccess::Scoped)
1213     Вызывает Builder.Appendf(TEXT("WriteAccess: %s"), LexToString(PathData.WriteAccess))
1215   Иначе
1217     Вызывает Builder.Append(TEXT("ScopeWriteAccess: ["))
1218     Перебор — for (const FPathHandle ScopeHandle : PathData.WriteScopeAccessPaths)
1220       Объявляет — const FPathData& ScopeData = PathDatas[ScopeHandle.Index];
1221       Вызывает Builder.Appendf(TEXT("%s, "), *ScopeData.Path)
1223     Вызывает Builder.RemoveSuffix(2)
1224     Вызывает Builder.Append(TEXT("]"))
1227 Иначе
1227   Если (PathData.Kind == EPathKind::Class)
1229     Вызывает Builder.Append(TEXT(", "))
1230     Если (PathData.ConstructorAccess != EAccess::Scoped)
1232       Вызывает Builder.Appendf(TEXT("ConstructorAccess: %s"), LexToString(PathData.ConstructorAccess))
1234     Иначе
1236       Вызывает Builder.Append(TEXT("ScopeConstructorAccess: ["))
1237       Перебор — for (const FPathHandle ScopeHandle : PathData.ConstructorScopeAccessPaths)
1239         Объявляет — const FPathData& ScopeData = PathDatas[ScopeHandle.Index];
1240         Вызывает Builder.Appendf(TEXT("%s, "), *ScopeData.Path)
1242       Вызывает Builder.RemoveSuffix(2)
1243       Вызывает Builder.Append(TEXT("]"))
```

<a id="sym-1176908"></a>

## UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0b02

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1249 · function

```
UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0b02(TStringBuilderBase<TCHAR>& Builder, const FPathData& PathData)
```

Лямбда AST · строки 1249–1288

```
1248 Захват лямбды — [this, &AppendAccess, &AppendFlags]
1250 Вызывает Builder.Appendf(TEXT("%ls"), *PathData.Path)
1251 Вызывает Builder.Appendf(TEXT(" (Kind: %s"), LexToString(PathData.Kind))
1252 Вызывает Builder.Append(TEXT(", "))
1253 Вызывает AppendFlags(Builder, PathData.Flags)
1254 Вызывает Builder.Append(TEXT(", "))
1255 Вызывает AppendAccess(Builder, PathData)
1256 Вызывает Builder.Append(TEXT(")"))
1258 Если (!PathData.Parent.IsNull())
1260   Объявляет — const FPathData& ParentData = PathDatas[PathData.Parent.Index];
1261   Вызывает Builder.Appendf(TEXT(" - Parent: %s"), *ParentData.Path)
1264 Если (PathData.Kind == EPathKind::Class || PathData.Kind == EPathKind::Interface)
1266   Если (!PathData.ClassSuper.IsNull())
1268     Вызывает check(PathData.Kind == EPathKind::Class)
1269     Объявляет — const FPathData& SuperData = PathDatas[PathData.ClassSuper.Index];
1270     Вызывает Builder.Appendf(TEXT(" - SuperClass: %s"), *SuperData.Path)
1273   Если (PathData.Interfaces.Num())
1275     Вызывает Builder.Append(TEXT(" - Interfaces: ["))
1276     Перебор — for (FPathHandle InterfaceHandle : PathData.Interfaces)
1278       Объявляет — const FPathData& InterfaceData = PathDatas[InterfaceHandle.Index];
1279       Вызывает check(!InterfaceData.Path.IsEmpty())
1280       Вызывает Builder.Appendf(TEXT("%s, "), *InterfaceData.Path)
1282     Вызывает Builder.RemoveSuffix(2)
1283     Вызывает Builder.Append(TEXT("]"))
1287 Вызывает Builder.Append(TEXT("\n"))
```

<a id="sym-1176909"></a>

## UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0c02

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1291 · function

```
void UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0c02(TStringBuilderBase<TCHAR>& Builder, uint32 Root, int32 Indent, auto&& DumpChildren)
```

Лямбда AST · строки 1291–1320

```
1290 Захват лямбды — [this, &AppendPathData]
1292 Цикл — for (int32 i = 0; i < Indent; ++i)
1294   Вызывает Builder.AppendChar(TEXT('\t'))
1296 Объявляет — const FPathData& PathData = PathDatas[Root];
1297 Вызывает AppendPathData(Builder, PathData)
1299 Если (const TSet<uint32>* Children = ParentToChildren.Find(Root))
1302   Объявляет — TArray<uint32> SortedChildren;
1303   Перебор — for (const int32 Index : *Children)
1305     Вызывает SortedChildren.Add(Index)
1307   Вызывает SortedChildren.Sort([this](const int32& Lhs, const int32& Rhs) { return PathDatas[Lhs].Path < PathDatas[Rhs].Path; })
1313   Перебор — for (const uint32 Child : SortedChildren)
1315     Операция — Indent++
1316     Вызывает DumpChildren(Builder, Child, Indent, DumpChildren)
1317     Операция — Indent--
```

<a id="sym-1176910"></a>

## UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0c02::__anonfb6065da0d02

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1308 · function

```
UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0c02::__anonfb6065da0d02(const int32& Lhs, const int32& Rhs)
```

Лямбда AST · строки 1308–1310

```
1307 Захват лямбды — [this]
1309 Возвращает PathDatas[Lhs].Path < PathDatas[Rhs].Path
```

<a id="sym-1176911"></a>

## UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0e02

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1333 · function

```
UE::VersePathRegistry::FVersePathRegistry::Dump::__anonfb6065da0e02(const int32& Lhs, const int32& Rhs)
```

Лямбда AST · строки 1333–1335

```
1332 Захват лямбды — [this]
1334 Возвращает PathDatas[Lhs].Path < PathDatas[Rhs].Path
```

<a id="sym-1176912"></a>

## UE::VersePathRegistry::FVersePathRegistry::Empty

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1370 · function

```
void UE::VersePathRegistry::FVersePathRegistry::Empty()
```

AST · строки 1370–1383

```
1372 Объявляет — UE::TWriteScopeLock _(Lock);
1373 Вызывает PathDatas.Empty()
1374 Вызывает PathToPathDataIndex.Empty()
1375 Вызывает FreeList.Empty()
1376 Вызывает Roots.Empty()
1377 Вызывает ParentToChildren.Empty()
1378 Вызывает ModuleToRefCount.Empty()
1379 Вызывает PackageToRoots.Empty()
1382 Вызывает AllocateHandleNoLock()
```

<a id="sym-1176913"></a>

## UE::VersePathRegistry::FRegistryEvents::Num

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1389 · function

```
int32 UE::VersePathRegistry::FRegistryEvents::Num() const
```

AST · строки 1389–1392

```
1391 Возвращает RemovedPaths.Num() + AddedPaths.Num() + UpdatedPaths.Num()
```

<a id="sym-1176914"></a>

## UE::VersePathRegistry::FRegistryEvents::Reset

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1394 · function

```
void UE::VersePathRegistry::FRegistryEvents::Reset()
```

AST · строки 1394–1399

```
1396 Вызывает RemovedPaths.Empty()
1397 Вызывает AddedPaths.Empty()
1398 Вызывает UpdatedPaths.Empty()
```

<a id="sym-1176915"></a>

## UE::VersePathRegistry::FRegistryBuilder::FRegistryBuilder

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1405 · function

```
UE::VersePathRegistry::FRegistryBuilder::FRegistryBuilder(const FStringView InPackageName)
```

AST · строки 1405–1408

```
1406 Инициализирует — : PackageName(InPackageName)
1407 Пустое тело функции.
```

<a id="sym-1176916"></a>

## UE::VersePathRegistry::FRegistryBuilder::ValidatePath

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1410 · function

```
bool UE::VersePathRegistry::FRegistryBuilder::ValidatePath(const FPathDesc & PathDesc)
```

AST · строки 1410–1574

```
1412 Объявляет — constexpr auto VerifyPath = [](const FString& Path) { if (Path.IsEmpty() || // We allow decorated names starting with '(' for functions until // Verse has a proper fix for identifying overloaded functions (Path[0] != TEXT('/') && Path[0] != TEXT('('))) { return false; } return true; };
1424 Если (!VerifyPath(PathDesc.Path))
1426   Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register invalid Verse path '%ls'", *PathDesc.Path)
1427   Возвращает false
1430 Если (!PathDesc.Parent.IsEmpty())
1432   Если (!VerifyPath(PathDesc.Parent))
1434     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls' with invalid Parent Verse path '%ls'", *PathDesc.Path, *PathDesc.Parent)
1436     Возвращает false
1440 Если (PathDesc.Kind == EPathKind::Unknown || ((uint8)PathDesc.Kind >= (uint8)EPathKind::Count))
1442   Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse Path '%ls' with invalid EPathKind '%ls'", *PathDesc.Path, LexToString(PathDesc.Kind))
1444   Возвращает false
1447 Если (!PathDesc.ClassSuper.IsEmpty())
1449   Если (PathDesc.Kind != EPathKind::Class)
1451     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls' as EPathKind '%ls' with ClassSuper '%ls'. Only EPathKind::Class may have a ClassSuper", *PathDesc.Path, LexToString(PathDesc.Kind), *PathDesc.ClassSuper)
1454     Возвращает false
1457   Если (!VerifyPath(PathDesc.ClassSuper))
1459     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls' with invalid ClassSuper Verse path '%ls'", *PathDesc.Path, *PathDesc.ClassSuper)
1461     Возвращает false
1465 Если (!PathDesc.Interfaces.IsEmpty())
1467   Если (PathDesc.Kind != EPathKind::Class && PathDesc.Kind != EPathKind::Interface)
1469     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls'. This path has Interfaces defined and thus must be a Class or Interface but is EPathKind '%ls'", *PathDesc.Path, LexToString(PathDesc.Kind))
1472     Возвращает false
1475   Перебор — for (const FString& InterfacePath : PathDesc.Interfaces)
1477     Если (!VerifyPath(InterfacePath))
1479       Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls' with invalid Interface Verse path '%ls'", *PathDesc.Path, *InterfacePath)
1481       Возвращает false
1486 Перебор — for (const FString& ScopeAccessPath : PathDesc.ReadScopeAccessPaths)
1488   Если (!VerifyPath(ScopeAccessPath))
1490     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls' with invalid ReadScopeAccess Verse path '%ls'", *PathDesc.Path, *ScopeAccessPath)
1492     Возвращает false
1496   Если (const FPathDesc* ScopeAccessDesc = PathDescs.Find(ScopeAccessPath))
1498     Если (ScopeAccessDesc->Kind != EPathKind::Module)
1500       Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls'. ReadScopeAccess Verse path '%ls' should be a Module but is instead a %ls ", *PathDesc.Path, *ScopeAccessPath, LexToString(ScopeAccessDesc->Kind))
1503       Возвращает false
1507 Если (!PathDesc.WriteScopeAccessPaths.IsEmpty())
1509   Если (PathDesc.Kind != EPathKind::Data || !EnumHasAnyFlags(PathDesc.Flags, EFlags::Var))
1511     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls'. Paths with WriteScopeAccessPaths must be EPathKind Data and be flagged as Var. EPathKind=%ls, Flags=%02x", *PathDesc.Path, LexToString(PathDesc.Kind), (uint8)PathDesc.Flags)
1514     Возвращает false
1517   Перебор — for (const FString& ScopeAccessPath : PathDesc.WriteScopeAccessPaths)
1519     Если (!VerifyPath(ScopeAccessPath))
1521       Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls' with invalid WriteScopeAccess Verse path '%ls'", *PathDesc.Path, *ScopeAccessPath)
1523       Возвращает false
1527     Если (const FPathDesc* ScopeAccessDesc = PathDescs.Find(ScopeAccessPath))
1529       Если (ScopeAccessDesc->Kind != EPathKind::Module)
1531         Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls'. WriteScopeAccess Verse path '%ls' should be a Module but is instead a %ls ", *PathDesc.Path, *ScopeAccessPath, LexToString(ScopeAccessDesc->Kind))
1534         Возвращает false
1539 Если (!PathDesc.ConstructorScopeAccessPaths.IsEmpty())
1542   Если (PathDesc.Kind != EPathKind::Function && PathDesc.Kind != EPathKind::Class)
1544     Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls'. Paths with ConstructorScopeAccessPaths must be either Class or Function but is EPathKind '%ls'", *PathDesc.Path, LexToString(PathDesc.Kind))
1547     Возвращает false
1550   Перебор — for (const FString& ScopeAccessPath : PathDesc.ConstructorScopeAccessPaths)
1552     Если (!VerifyPath(ScopeAccessPath))
1554       Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls' with invalid ConstructorScopeAccess Verse path '%ls'", *PathDesc.Path, *ScopeAccessPath)
1556       Возвращает false
1560     Если (const FPathDesc* ScopeAccessDesc = PathDescs.Find(ScopeAccessPath))
1562       Если (ScopeAccessDesc->Kind != EPathKind::Module)
1564         Вызывает UE_LOGF(LogVersePathRegistry, Warning, "Failed to register Verse path '%ls'. ConstructorScopeAccess Verse path '%ls' should be a Module but is instead a %ls ", *PathDesc.Path, *ScopeAccessPath, LexToString(ScopeAccessDesc->Kind))
1567         Возвращает false
1573 Возвращает true
```

<a id="sym-1176917"></a>

## UE::VersePathRegistry::FRegistryBuilder::ValidatePath::__anonfb6065da0f02

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1413 · function

```
UE::VersePathRegistry::FRegistryBuilder::ValidatePath::__anonfb6065da0f02(const FString& Path)
```

Лямбда AST · строки 1413–1422

```
1412 Захват лямбды — []
1414 Если (Path.IsEmpty() || // We allow decorated names starting with '(' for functions until // Verse has a proper fix for identifying overloaded functions (Path[0] != TEXT('/') && Path[0] != TEXT('(')))
1419   Возвращает false
1421 Возвращает true
```

<a id="sym-1176918"></a>

## UE::VersePathRegistry::FRegistryBuilder::BuildHierarchy

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1576 · function

```
void UE::VersePathRegistry::FRegistryBuilder::BuildHierarchy()
```

AST · строки 1576–1606

```
1578 Если (!bRebuildHierarchy)
1580   Завершает вызов без значения
1583 Вызывает Roots.Empty()
1584 Вызывает ParentToChildren.Empty()
1585 Цикл — for (TSet<FPathDesc, FPathDescKeyFuncs>::TConstIterator It = PathDescs.CreateConstIterator(); It; ++It)
1587   Объявляет — const FSetElementId Id = It.GetId();
1588   Объявляет — const FPathDesc& PathDesc = *It;
1589   Объявляет — const FSetElementId ParentId = PathDescs.FindId(PathDesc.Parent);
1590   Если (!ParentId.IsValidId())
1592     Вызывает Roots.Add(Id)
1594   Иначе
1596     Объявляет — const uint32 Hash = GetTypeHash(ParentId.AsInteger());
1597     Объявляет — TSet<FSetElementId, FSetElementIdFuncs>* Children = ParentToChildren.FindByHash(Hash, ParentId);
1598     Если (!Children)
1600       Записывает в Children значение &ParentToChildren.AddByHash(Hash, ParentId)
1602     Вызывает Children->Add(Id)
1605 Записывает в bRebuildHierarchy значение false
```

<a id="sym-1176919"></a>

## UE::VersePathRegistry::FRegistryBuilder::RegisterPath

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistry.cpp, строка 1608 · function

```
bool UE::VersePathRegistry::FRegistryBuilder::RegisterPath(const FPathDesc & PathDesc)
```

AST · строки 1608–1620

```
1611 Ветка препроцессора — #if WITH_EDITOR
1612   Если (!ValidatePath(PathDesc))
1614     Возвращает false
1617 Записывает в bRebuildHierarchy значение true
1618 Вызывает PathDescs.Add(PathDesc)
1619 Возвращает true
```

<a id="sym-1176920"></a>

## FVersePathRegistryTestsBase::FVersePathRegistryTestsBase

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 19 · function

```
FVersePathRegistryTestsBase::FVersePathRegistryTestsBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 19–22

```
20 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
21 Пустое тело функции.
```

<a id="sym-1176921"></a>

## FVersePathRegistryTestsBase::AddError

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 25 · function

```
void FVersePathRegistryTestsBase::AddError(const FString & InError,int32 StackOffset)
```

Передаёт управление FAutomationTestBase::AddError с аргументами InError, StackOffset. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FAutomationTestBase::AddError(InError, StackOffset)
```

<a id="sym-1176922"></a>

## FVersePathRegistryTestsBase::VerifyAppendEvents

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 30 · prototype

```
void FVersePathRegistryTestsBase::VerifyAppendEvents(const UE::VersePathRegistry::FVersePathRegistry & Registry,const UE::VersePathRegistry::FRegistryEvents & Events,const TArrayView<const FStringView> PathsToAdd,const TArrayView<const FStringView> PathsToRemove={},const TArrayView<const FStringView> PathsToUpdate={},const TArrayView<UE::VersePathRegistry::FPathHandle> PathHandlesToRemove={},const TArrayView<UE::VersePathRegistry::FPathHandle> PathHandlesToUpdate={})
```

[Разбор связанной реализации](symbols-1177.md#sym-1176925)

<a id="sym-1176923"></a>

## FVersePathRegistryTestsBase::RunBuilderTests

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 34 · prototype

```
void FVersePathRegistryTestsBase::RunBuilderTests()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176926)

<a id="sym-1176924"></a>

## FVersePathRegistryTestsBase::RunAccessibilityTests

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 35 · prototype

```
void FVersePathRegistryTestsBase::RunAccessibilityTests()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176928)

<a id="sym-1176925"></a>

## FVersePathRegistryTestsBase::VerifyAppendEvents

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 38 · function

```
void FVersePathRegistryTestsBase::VerifyAppendEvents(const UE::VersePathRegistry::FVersePathRegistry & Registry,const UE::VersePathRegistry::FRegistryEvents & Events,const TArrayView<const FStringView> PathsToAdd,const TArrayView<const FStringView> PathsToRemove,const TArrayView<const FStringView> PathsToUpdate,const TArrayView<UE::VersePathRegistry::FPathHandle> PathHandlesToRemove,const TArrayView<UE::VersePathRegistry::FPathHandle> PathHandlesToUpdate)
```

AST · строки 38–85

```
42 Объявляет — using namespace UE::VersePathRegistry;
44 Если (TestEqual(TEXT("Expected added path events"), Events.AddedPaths.Num(), PathsToAdd.Num()))
46   Перебор — for (FPathHandle AddedPathHandle : Events.AddedPaths)
48     Объявляет — FPathData AddedPath;
49     Вызывает TestTrue(TEXT("Added handles should be valid"), Registry.IsValidHandle(AddedPathHandle))
50     Вызывает TestTrue(TEXT("Expect to be able to find added path data by event path handle"), Registry.TryGetPathData(AddedPathHandle, AddedPath))
51     Вызывает TestTrue(TEXT("Expect added path data to match something that was added via builder"), PathsToAdd.Contains(AddedPath.Path))
55 Если (TestEqual(TEXT("Expected removed path events"), Events.RemovedPaths.Num(), PathsToRemove.Num()))
57   Перебор — for (const TPair<FPathHandle, FString>& Pair : Events.RemovedPaths)
59     Объявляет — const FPathHandle RemovedPathHandle = Pair.Key;
60     Объявляет — const FString RemovedPath = Pair.Value;
61     Объявляет — FPathData RemovedPathData;
62     Вызывает TestTrue(TEXT("Expected to be able to find removed handle from registry"), PathHandlesToRemove.Contains(RemovedPathHandle))
63     Вызывает TestFalse(TEXT("Removed handles should not be valid"), Registry.IsValidHandle(RemovedPathHandle))
64     Вызывает TestFalse(TEXT("Expect to not be able to find a removed path data by event path handle"), Registry.TryGetPathData(RemovedPathHandle, RemovedPathData))
65     Вызывает TestEqual(TEXT("Expect to not be able to find a removed path by event path"), Registry.FindPath(RemovedPath), FPathHandle::Null)
69 Если (TestEqual(TEXT("Expected updated path events"), Events.UpdatedPaths.Num(), PathsToUpdate.Num()))
71   Перебор — for (TPair<FPathHandle, FPathHandle> UpdatedPathPair : Events.UpdatedPaths)
73     Объявляет — FPathData UpdatedPath;
74     Объявляет — const FPathHandle OldHandle = UpdatedPathPair.Key;
75     Вызывает TestTrue(TEXT("Expected to be able to find old updated handle from registry"), PathHandlesToUpdate.Contains(OldHandle))
76     Вызывает TestFalse(TEXT("Old updated handles should not be valid"), Registry.IsValidHandle(OldHandle))
77     Вызывает TestFalse(TEXT("Expect to not be able to find a an old updated path data by event path handle"), Registry.TryGetPathData(OldHandle, UpdatedPath))
79     Объявляет — const FPathHandle NewHandle = UpdatedPathPair.Value;
80     Вызывает TestTrue(TEXT("New updated handles should be valid"), Registry.IsValidHandle(NewHandle))
81     Вызывает TestTrue(TEXT("Expect to be able to find added path data by event path handle"), Registry.TryGetPathData(NewHandle, UpdatedPath))
82     Вызывает TestTrue(TEXT("Expect added path data to match something that was added via builder"), PathsToUpdate.Contains(UpdatedPath.Path))
```

<a id="sym-1176926"></a>

## FVersePathRegistryTestsBase::RunBuilderTests

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 87 · function

```
void FVersePathRegistryTestsBase::RunBuilderTests()
```

AST · строки 87–331

```
89 Объявляет — using namespace UE::VersePathRegistry;
91 Объявляет — auto VerifyBuilderPathsAreRegistered = [this](const FVersePathRegistry& Registry, const FRegistryBuilder& RegistryBuilder) { for (const FRegistryBuilder::FPathDesc& Desc : RegistryBuilder.PathDescs) { FPathData PathData; TestTrue(TEXT("Expected to find registered path data"), Registry.TryGetPathData(Desc.Path, PathData)); TestEqual(TEXT("Expected paths to match"), PathData.Path, Desc.Path); TestEqual(TEXT("Expected Kinds to match"), PathData.Kind, Desc.Kind); if (TestEqual(TEXT("Expected Parents to match"), PathData.Parent.IsNull(), Desc.Parent.IsEmpty()) && !Desc.Parent.IsEmpty()) { FPathData ParentPathData; TestTrue(TEXT("Expected to find registered parent data"), Registry.TryGetPathData(Desc.Parent, ParentPathData)); TestEqual(TEXT("Expected Parent paths to match"), ParentPathData.Path, Desc.Parent); } } };
110 Объявляет — const TCHAR* PackageA_ClassPath = TEXT("/Verse.org/Class");
111 Объявляет — const TCHAR* PackageA_ClassDataPath = TEXT("/Verse.org/Class/Data");
112 Объявляет — const TCHAR* PackageA_ClassFunctionPath = TEXT("/Verse.org/Class/Function");
113 Объявляет — const TCHAR* PackageA_ModulePath = TEXT("/Verse.org/Module");
114 Объявляет — const TCHAR* PackageA_ModuleFunctionPath = TEXT("/Verse.org/Module/Function");
120 Объявляет — const TCHAR* SharedRootModulePath = TEXT("/Verse.org");
121 Объявляет — const TCHAR* SharedModulePath = TEXT("/Verse.org/SharedModule");
123 Объявляет — const TCHAR* PackageA_SharedModuleSubModulePath = TEXT("/Verse.org/SharedModule/PackageASubModule");
124 Объявляет — const TCHAR* PackageA_SharedModuleSubModuleClassPath = TEXT("/Verse.org/SharedModule/PackageASubModule/Class");
125 Объявляет — const TCHAR* PackageA_SharedModuleFunctionPath = TEXT("/Verse.org/SharedModule/PackageAFunction");
126 Объявляет — const TCHAR* PackageA_SharedModuleClassPath = TEXT("/Verse.org/SharedModule/PackageAClass");
127 Объявляет — const TCHAR* PackageA_SharedModuleClassDataPath = TEXT("/Verse.org/SharedModule/PackageAClass/Data");
129 Объявляет — FRegistryBuilder PackageABuilder(TEXT("PackageA"));
131 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = SharedRootModulePath, .Parent = {}, .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }))
133 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_ClassPath, .Parent = SharedRootModulePath, .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }))
135 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_ClassDataPath, .Parent = PackageA_ClassPath, .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }))
137 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_ClassFunctionPath, .Parent = PackageA_ClassPath, .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }))
140 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_ModulePath, .Parent = SharedRootModulePath, .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }))
142 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_ModuleFunctionPath, .Parent = PackageA_ModulePath, .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }))
145 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = SharedModulePath, .Parent = SharedRootModulePath, .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }))
147 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_SharedModuleSubModulePath, .Parent = SharedModulePath, .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }))
149 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_SharedModuleSubModuleClassPath, .Parent = PackageA_SharedModuleSubModulePath, .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }))
152 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_SharedModuleFunctionPath, .Parent = SharedModulePath, .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }))
154 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_SharedModuleClassPath, .Parent = SharedModulePath, .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }))
156 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageABuilder.RegisterPath( { .Path = PackageA_SharedModuleClassDataPath, .Parent = PackageA_SharedModuleClassPath, .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }))
160 Объявляет — const TCHAR* PackageB_ClassPath = TEXT("/Verse.org/ClassB");
161 Объявляет — const TCHAR* PackageB_ClassDataPath = TEXT("/Verse.org/ClassB/Data");
162 Объявляет — const TCHAR* PackageB_ClassFunctionPath = TEXT("/Verse.org/ClassB/Function");
163 Объявляет — const TCHAR* PackageB_ModulePath = TEXT("/Verse.org/ModuleB");
164 Объявляет — const TCHAR* PackageB_ModuleFunctionPath = TEXT("/Verse.org/ModuleB/Function");
166 Объявляет — const TCHAR* PackageB_SharedModuleSubModulePath = TEXT("/Verse.org/SharedModule/PackageBSubModule");
167 Объявляет — const TCHAR* PackageB_SharedModuleSubModuleClassPath = TEXT("/Verse.org/SharedModule/PackageBSubModule/Class");
168 Объявляет — const TCHAR* PackageB_SharedModuleFunctionPath = TEXT("/Verse.org/SharedModule/PackageBFunction");
169 Объявляет — const TCHAR* PackageB_SharedModuleClassPath = TEXT("/Verse.org/SharedModule/PackageBClass");
170 Объявляет — const TCHAR* PackageB_SharedModuleClassDataPath = TEXT("/Verse.org/SharedModule/PackageBClass/Data");
172 Объявляет — FRegistryBuilder PackageBBuilder(TEXT("PackageB"));
174 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = SharedRootModulePath, .Parent = {}, .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }))
176 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_ClassPath, .Parent = SharedRootModulePath, .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }))
178 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_ClassDataPath, .Parent = PackageB_ClassPath, .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }))
180 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_ClassFunctionPath, .Parent = PackageB_ClassPath, .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }))
183 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_ModulePath, .Parent = SharedRootModulePath, .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }))
185 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_ModuleFunctionPath, .Parent = PackageB_ModulePath, .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }))
188 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = SharedModulePath, .Parent = SharedRootModulePath, .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }))
190 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_SharedModuleSubModulePath, .Parent = SharedModulePath, .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }))
192 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_SharedModuleSubModuleClassPath, .Parent = PackageB_SharedModuleSubModulePath, .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }))
195 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_SharedModuleFunctionPath, .Parent = SharedModulePath, .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }))
197 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_SharedModuleClassPath, .Parent = SharedModulePath, .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }))
199 Вызывает TestTrue(TEXT("Expect path registration to succeed"), PackageBBuilder.RegisterPath( { .Path = PackageB_SharedModuleClassDataPath, .Parent = PackageB_SharedModuleClassPath, .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }))
204 Объявляет — FRegistryEvents Events;
205 Объявляет — FVersePathRegistry Registry;
207 Вызывает Registry.Append(PackageABuilder, &Events)
208 Вызывает VerifyBuilderPathsAreRegistered(Registry, PackageABuilder)
210 Объявляет — TArray<const FStringView> ExpectedAddedPackages = { PackageA_ClassPath, PackageA_ClassDataPath, PackageA_ClassFunctionPath, PackageA_ModulePath, PackageA_ModuleFunctionPath, SharedRootModulePath, SharedModulePath, PackageA_SharedModuleSubModulePath, PackageA_SharedModuleSubModuleClassPath, PackageA_SharedModuleFunctionPath, PackageA_SharedModuleClassPath, PackageA_SharedModuleClassDataPath };
218 Вызывает VerifyAppendEvents(Registry, Events, ExpectedAddedPackages)
221 Вызывает Registry.Append(PackageABuilder, &Events)
222 Вызывает VerifyBuilderPathsAreRegistered(Registry, PackageABuilder)
223 Вызывает TestEqual(TEXT("Expected to have the exact same number of paths registered as the builder."), Registry.Num(), PackageABuilder.Num())
229 Объявляет — FRegistryEvents Events;
230 Объявляет — FVersePathRegistry RegistryAThenB;
232 Вызывает RegistryAThenB.Append(PackageABuilder, &Events)
233 Вызывает VerifyBuilderPathsAreRegistered(RegistryAThenB, PackageABuilder)
235 Объявляет — TArray<const FStringView> ExpectedAddedPackages = { PackageA_ClassPath, PackageA_ClassDataPath, PackageA_ClassFunctionPath, PackageA_ModulePath, PackageA_ModuleFunctionPath, SharedRootModulePath, SharedModulePath, PackageA_SharedModuleSubModulePath, PackageA_SharedModuleSubModuleClassPath, PackageA_SharedModuleFunctionPath, PackageA_SharedModuleClassPath, PackageA_SharedModuleClassDataPath };
243 Вызывает VerifyAppendEvents(RegistryAThenB, Events, ExpectedAddedPackages)
246 Вызывает RegistryAThenB.Append(PackageBBuilder, &Events)
247 Вызывает VerifyBuilderPathsAreRegistered(RegistryAThenB, PackageBBuilder)
248 Объявляет — TArray<const FStringView> ExpectedAddedPackages = { PackageB_ClassPath, PackageB_ClassDataPath, PackageB_ClassFunctionPath, PackageB_ModulePath, PackageB_ModuleFunctionPath, // SharedRootModulePath, SharedModulePath, <-- Should already have been registered PackageB_SharedModuleSubModulePath, PackageB_SharedModuleSubModuleClassPath, PackageB_SharedModuleFunctionPath, PackageB_SharedModuleClassPath, PackageB_SharedModuleClassDataPath };
256 Объявляет — TArray<const FStringView> ExpectedRemovedPackages = { };
257 Объявляет — TArray<const FStringView> ExpectedUpdatedPackages = { };
258 Вызывает VerifyAppendEvents(RegistryAThenB, Events, ExpectedAddedPackages, ExpectedRemovedPackages, ExpectedUpdatedPackages)
261 Вызывает VerifyBuilderPathsAreRegistered(RegistryAThenB, PackageABuilder)
264 Объявляет — FVersePathRegistry RegistryBThenA;
266 Вызывает RegistryBThenA.Append(PackageBBuilder, &Events)
267 Вызывает VerifyBuilderPathsAreRegistered(RegistryBThenA, PackageBBuilder)
269 Объявляет — TArray<const FStringView> ExpectedAddedPackages = { PackageB_ClassPath, PackageB_ClassDataPath, PackageB_ClassFunctionPath, PackageB_ModulePath, PackageB_ModuleFunctionPath, SharedRootModulePath, SharedModulePath, PackageB_SharedModuleSubModulePath, PackageB_SharedModuleSubModuleClassPath, PackageB_SharedModuleFunctionPath, PackageB_SharedModuleClassPath, PackageB_SharedModuleClassDataPath };
277 Вызывает VerifyAppendEvents(RegistryBThenA, Events, ExpectedAddedPackages)
280 Вызывает RegistryBThenA.Append(PackageABuilder, &Events)
281 Вызывает VerifyBuilderPathsAreRegistered(RegistryBThenA, PackageABuilder)
282 Объявляет — TArray<const FStringView> ExpectedAddedPackages = { PackageA_ClassPath, PackageA_ClassDataPath, PackageA_ClassFunctionPath, PackageA_ModulePath, PackageA_ModuleFunctionPath, // SharedRootModulePath, SharedModulePath, <-- Should already have been registered PackageA_SharedModuleSubModulePath, PackageA_SharedModuleSubModuleClassPath, PackageA_SharedModuleFunctionPath, PackageA_SharedModuleClassPath, PackageA_SharedModuleClassDataPath };
290 Объявляет — TArray<const FStringView> ExpectedRemovedPackages = { };
291 Объявляет — TArray<const FStringView> ExpectedUpdatedPackages = { };
292 Вызывает VerifyAppendEvents(RegistryBThenA, Events, ExpectedAddedPackages, ExpectedRemovedPackages, ExpectedUpdatedPackages)
295 Вызывает VerifyBuilderPathsAreRegistered(RegistryBThenA, PackageBBuilder)
298 Если (TestEqual(TEXT("The order of appends should not affect the final path count"), RegistryAThenB.Num(), RegistryBThenA.Num()))
300   Перебор — for (const TPair<FString, uint32>& Pair : RegistryAThenB.PathToPathDataIndex)
302     Объявляет — const FString& PathA = Pair.Key;
303     Объявляет — const FPathData& PathDataA = RegistryAThenB.PathDatas[Pair.Value];
305     Объявляет — FPathData PathDataB;
306     Если (TestTrue(TEXT("Expected to find registered path data"), RegistryBThenA.TryGetPathData(PathA, PathDataB)))
308       Вызывает TestEqual(TEXT("Expected Path to match"), PathDataA.Path, PathDataB.Path)
309       Вызывает TestEqual(TEXT("Expected Kind to match"), PathDataA.Kind, PathDataB.Kind)
310       Вызывает TestEqual(TEXT("Expected ReadAccess to match"), PathDataA.ReadAccess, PathDataB.ReadAccess)
311       Вызывает TestEqual(TEXT("Expected WriteAccess to match"), PathDataA.WriteAccess, PathDataB.WriteAccess)
312       Вызывает TestEqual(TEXT("Expected ConstructorAccess to match"), PathDataA.ConstructorAccess, PathDataB.ConstructorAccess)
314       Если (TestEqual(TEXT("Expected Parent nullness to match"), PathDataA.Parent.IsNull(), PathDataB.Parent.IsNull()) && !PathDataA.Parent.IsNull())
316         Объявляет — FPathData ParentDataA;
317         Вызывает TestTrue(TEXT("Expected to find registered parent path data"), RegistryAThenB.TryGetPathData(PathDataA.Parent, ParentDataA))
318         Объявляет — FPathData ParentDataB;
319         Вызывает TestTrue(TEXT("Expected to find registered parent path data"), RegistryBThenA.TryGetPathData(PathDataB.Parent, ParentDataB))
320         Вызывает TestEqual(TEXT("Expected Path to match"), ParentDataA.Path, ParentDataB.Path)
321         Вызывает TestEqual(TEXT("Expected Kind to match"), ParentDataA.Kind, ParentDataB.Kind)
322         Вызывает TestEqual(TEXT("Expected ReadAccess to match"), ParentDataA.ReadAccess, ParentDataB.ReadAccess)
323         Вызывает TestEqual(TEXT("Expected WriteAccess to match"), ParentDataA.WriteAccess, ParentDataB.WriteAccess)
324         Вызывает TestEqual(TEXT("Expected ConstructorAccess to match"), ParentDataA.ConstructorAccess, ParentDataB.ConstructorAccess)
325         Вызывает TestEqual(TEXT("Expected Parent to match"), ParentDataA.Parent.IsNull(), ParentDataB.Parent.IsNull())
```

<a id="sym-1176927"></a>

## FVersePathRegistryTestsBase::RunBuilderTests::__anonc867d62d0102

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 92 · function

```
FVersePathRegistryTestsBase::RunBuilderTests::__anonc867d62d0102(const FVersePathRegistry& Registry, const FRegistryBuilder& RegistryBuilder)
```

Лямбда AST · строки 92–107

```
91 Захват лямбды — [this]
93 Перебор — for (const FRegistryBuilder::FPathDesc& Desc : RegistryBuilder.PathDescs)
95   Объявляет — FPathData PathData;
96   Вызывает TestTrue(TEXT("Expected to find registered path data"), Registry.TryGetPathData(Desc.Path, PathData))
97   Вызывает TestEqual(TEXT("Expected paths to match"), PathData.Path, Desc.Path)
98   Вызывает TestEqual(TEXT("Expected Kinds to match"), PathData.Kind, Desc.Kind)
100   Если (TestEqual(TEXT("Expected Parents to match"), PathData.Parent.IsNull(), Desc.Parent.IsEmpty()) && !Desc.Parent.IsEmpty())
102     Объявляет — FPathData ParentPathData;
103     Вызывает TestTrue(TEXT("Expected to find registered parent data"), Registry.TryGetPathData(Desc.Parent, ParentPathData))
104     Вызывает TestEqual(TEXT("Expected Parent paths to match"), ParentPathData.Path, Desc.Parent)
```

<a id="sym-1176928"></a>

## FVersePathRegistryTestsBase::RunAccessibilityTests

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 333 · function

```
void FVersePathRegistryTestsBase::RunAccessibilityTests()
```

AST · строки 333–1014

```
335 Объявляет — using namespace UE::VersePathRegistry;
336 Операция — struct FAccessibilityTestCase { struct FTest { FString Context; FString Target; TOptional<bool> bCanRead; TOptional<bool> bCanWrite; TOptional<bool> bCanConstruct; }; TArray<FRegistryBuilder::FPathDesc> RegisteredPaths; TArray<FTest> Tests; }
350 Объявляет — TArray<FAccessibilityTestCase> TestCases = { { .RegisteredPaths = { /* A := class: myMember<public>:int B := class: myFunction(param:A):int= param.myMember */ { .Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, { .Path = TEXT("/Verse.org/A"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, { .Path = TEXT("/Verse.org/A/myMember"), .Parent = TEXT("/Verse.org/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Public }, { .Path = TEXT("/Verse.org/B"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, { .Path = TEXT("/Verse.org/B/myFunction"), .Parent = TEXT("/Verse.org/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { { .Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = true }, { .Context = TEXT("/Verse.org/B/myFunction"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = true }, } }, { .RegisteredPaths = { /* A := class: myMember<private>:int = 7 B := class(A): myFunction():int= myMember1 */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/A/myMember"), .Parent = TEXT("/Verse.org/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Private }, {.Path = TEXT("/Verse.org/B"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal, .ClassSuper = TEXT("/Verse.org/A"), }, {.Path = TEXT("/Verse.org/B/myFunction"), .Parent = TEXT("/Verse.org/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/myFunction"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = false }, } }, { .RegisteredPaths = { /* A := class: myMember<private>:int = 7 B := class(A): myFunction():int= myMember */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/A/myMember"), .Parent = TEXT("/Verse.org/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Private }, {.Path = TEXT("/Verse.org/B"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal, .ClassSuper = TEXT("/Verse.org/A"), }, {.Path = TEXT("/Verse.org/B/myFunction"), .Parent = TEXT("/Verse.org/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/myFunction"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = false }, } }, { .RegisteredPaths = { /* A := class: myFunction<private>():int= 5 B := class(A): myFunction():int= myFunction() */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/A/myFunction"), .Parent = TEXT("/Verse.org/A"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Private }, {.Path = TEXT("/Verse.org/B"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal, .ClassSuper = TEXT("/Verse.org/A"), }, {.Path = TEXT("/Verse.org/B/myFunction"), .Parent = TEXT("/Verse.org/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/myFunction"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/myFunction"), .Target = TEXT("/Verse.org/A/myFunction"), .bCanRead = false }, } }, { .RegisteredPaths = { /* A := class: myMember<protected>:int = 7 B := class(A): myFunction():int= myMember */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/A/myMember"), .Parent = TEXT("/Verse.org/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Protected }, {.Path = TEXT("/Verse.org/B"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal, .ClassSuper = TEXT("/Verse.org/A"), }, {.Path = TEXT("/Verse.org/B/myFunction"), .Parent = TEXT("/Verse.org/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/myFunction"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = true }, } }, { .RegisteredPaths = { /* A := class: myMember<protected>:int = 8 B := class: myFunction(param:A):int= param.myMember */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, { .Path = TEXT("/Verse.org/A"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, { .Path = TEXT("/Verse.org/A/myMember"), .Parent = TEXT("/Verse.org/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Protected }, { .Path = TEXT("/Verse.org/B"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, { .Path = TEXT("/Verse.org/B/myFunction"), .Parent = TEXT("/Verse.org/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { { .Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = true }, { .Context = TEXT("/Verse.org/B/myFunction"), .Target = TEXT("/Verse.org/A/myMember"), .bCanRead = false }, } }, { .RegisteredPaths = { /* vmodule(X): snippet: A := class: # default access := internal myMember:int B := class: myFunction(a:A):int= a.myMember */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/X"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal, }, {.Path = TEXT("/Verse.org/X/A"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal}, {.Path = TEXT("/Verse.org/X/A/myMember"), .Parent = TEXT("/Verse.org/X/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/B"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal, }, {.Path = TEXT("/Verse.org/X/B/myFunction"), .Parent = TEXT("/Verse.org/X/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/X/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/X/B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/X/A"), .Target = TEXT("/Verse.org/X/A/myMember"), .bCanRead = true }, {.Context = TEXT("/Verse.org/X/B/myFunction"), .Target = TEXT("/Verse.org/X/A/myMember"), .bCanRead = true }, } }, { .RegisteredPaths = { /* vmodule(X): snippet: A<public> := class: # default access := internal myMember:int vmodule(Y): snippet: using{X} B := class: myFunction(a:A):int= a.myMember */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/X"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A/myMember"), .Parent = TEXT("/Verse.org/X/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y/B"), .Parent = TEXT("/Verse.org/Y"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y/B/myFunction"), .Parent = TEXT("/Verse.org/Y/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/X/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/Y"), .Target = TEXT("/Verse.org/Y/B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/Y/B/myFunction"), .Target = TEXT("/Verse.org/X/A/myMember"), .bCanRead = false }, } }, { .RegisteredPaths = { /* vmodule(X): snippet: A := class: # default access := internal myFunction():int= 5 B := class(A): myOtherFunction():int= myFunction() */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/X"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A/myFunction"), .Parent = TEXT("/Verse.org/X/A"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/B"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal, .ClassSuper = TEXT("/Verse.org/X/A") }, {.Path = TEXT("/Verse.org/X/B/myOtherFunction"), .Parent = TEXT("/Verse.org/X/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/X/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/X/B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/X/B/myOtherFunction"), .Target = TEXT("/Verse.org/X/A/myFunction"), .bCanRead = true }, } }, // Scoped tests { .RegisteredPaths = { /* A<public> := module: class_in_A<public> := class: myB<private>:B.class_in_B = B.class_in_B{} B<public> := module: class_in_B<scoped{A}> := class: */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A/class_in_A"), .Parent = TEXT("/Verse.org/A"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A/class_in_A/myB"), .Parent = TEXT("/Verse.org/A/class_in_A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Private }, {.Path = TEXT("/Verse.org/B"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/B/class_in_B"), .Parent = TEXT("/Verse.org/B"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Scoped, .ReadScopeAccessPaths = {TEXT("/Verse.org/A")}}, }, .Tests = { {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A"), .Target = TEXT("/Verse.org/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A/myB"), .Target = TEXT("/Verse.org/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/class_in_A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A"), .Target = TEXT("/Verse.org/A/class_in_A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A/myB"), .Target = TEXT("/Verse.org/A/class_in_A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/class_in_A/myB"), .bCanRead = false }, {.Context = TEXT("/Verse.org/A/class_in_A"), .Target = TEXT("/Verse.org/A/class_in_A/myB"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A/myB"), .Target = TEXT("/Verse.org/A/class_in_A/myB"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B"), .Target = TEXT("/Verse.org/B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/class_in_B"), .Target = TEXT("/Verse.org/B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B"), .Target = TEXT("/Verse.org/B/class_in_B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/class_in_B"), .Target = TEXT("/Verse.org/B/class_in_B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/class_in_B"), .Target = TEXT("/Verse.org/A/class_in_A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A"), .Target = TEXT("/Verse.org/B/class_in_B"), .bCanRead = true }, // Only true because of scoping } }, { .RegisteredPaths = { /* A<public> := module: class_in_A<public> := class: myB<private>:B.class_in_B = B.class_in_B{} B<public> := module: class_in_B := class: */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A/class_in_A"), .Parent = TEXT("/Verse.org/A"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/A/class_in_A/myB"), .Parent = TEXT("/Verse.org/A/class_in_A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Private }, {.Path = TEXT("/Verse.org/B"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/B/class_in_B"), .Parent = TEXT("/Verse.org/B"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A"), .Target = TEXT("/Verse.org/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A/myB"), .Target = TEXT("/Verse.org/A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/class_in_A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A"), .Target = TEXT("/Verse.org/A/class_in_A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A/myB"), .Target = TEXT("/Verse.org/A/class_in_A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A"), .Target = TEXT("/Verse.org/A/class_in_A/myB"), .bCanRead = false }, {.Context = TEXT("/Verse.org/A/class_in_A"), .Target = TEXT("/Verse.org/A/class_in_A/myB"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A/myB"), .Target = TEXT("/Verse.org/A/class_in_A/myB"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B"), .Target = TEXT("/Verse.org/B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/class_in_B"), .Target = TEXT("/Verse.org/B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B"), .Target = TEXT("/Verse.org/B/class_in_B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/class_in_B"), .Target = TEXT("/Verse.org/B/class_in_B"), .bCanRead = true }, {.Context = TEXT("/Verse.org/B/class_in_B"), .Target = TEXT("/Verse.org/A/class_in_A"), .bCanRead = true }, {.Context = TEXT("/Verse.org/A/class_in_A"), .Target = TEXT("/Verse.org/B/class_in_B"), .bCanRead = false }, // Now false as class_in_b is internal } }, // var tests { .RegisteredPaths = { /* Module<public> := module: A<public> := class: var<public> IntArray<public>:[]int = array{1,2,3} foo():void = X := A { } set X.IntArray = array{1,2,3} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A/IntArray"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Public, .WriteAccess = EAccess::Public, .Flags = EFlags::Var }, {.Path = TEXT("/Verse.org/Module/foo"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/Module/foo"), .Target = TEXT("/Verse.org/Module/A/IntArray"), .bCanRead = true, .bCanWrite = true }, } }, { .RegisteredPaths = { // Pretty sure the error verse provides is somewhat confused but really it's complaining about the write access being insufficient
				/*
					Module<public> := module:
						A<public> := class:
							var<private> IntArray<public>:[]int = array{1,2,3}
						foo():void =
							X := A { }
							set X.IntArray = array{1,2,3} # V3509: This assignment expects a value of type false, but the assigned value is an incompatible value of type []type{_X:int where 1 <= _X, _X <= 3}.
				*/
				{.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public  },
				{.Path = TEXT("/Verse.org/Module"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public },
				{.Path = TEXT("/Verse.org/Module/A"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public },
				{.Path = TEXT("/Verse.org/Module/A/IntArray"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Public, .WriteAccess = EAccess::Private, .Flags = EFlags::Var },
				{.Path = TEXT("/Verse.org/Module/foo"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal },
			},
			.Tests =
			{
				{.Context = TEXT("/Verse.org/Module/foo"), .Target = TEXT("/Verse.org/Module/A/IntArray"), .bCanRead = true, .bCanWrite = false },
			}
		},
		{
			.RegisteredPaths =
			{
				/*
					Module<public> := module:
						A<public> := class:
							var<public> IntArray<private>:[]int = array{1,2,3}  
						foo():void =
							X := A { }
							set X.IntArray = array{1,2,3} # V3593: Invalid access of private data 
				*/
				{.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public  },
				{.Path = TEXT("/Verse.org/Module"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public },
				{.Path = TEXT("/Verse.org/Module/A"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public },
				{.Path = TEXT("/Verse.org/Module/A/IntArray"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Private, .WriteAccess = EAccess::Public, .Flags = EFlags::Var },
				{.Path = TEXT("/Verse.org/Module/foo"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal },
			},
			.Tests =
			{
				// Invalid (Won't compile / Registry Asserts). Write cannot be more visible than Read //{.Context = TEXT("/Verse.org/Module/foo"), .Target = TEXT("/Verse.org/Module/A/IntArray"), .bCanRead = false, .bCanWrite = false }, } }, { .RegisteredPaths = { /* Module<public> := module: A<public> := class: var<public> IntArray<internal>:[]int = array{1,2,3} foo():void = X := A { } set X.IntArray = array{1,2,3} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A/IntArray"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal, .WriteAccess = EAccess::Public, .Flags = EFlags::Var }, {.Path = TEXT("/Verse.org/Module/foo"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/Module/foo"), .Target = TEXT("/Verse.org/Module/A/IntArray"), .bCanRead = true, .bCanWrite = true }, } }, { .RegisteredPaths = { /* Module<public> := module: A<public> := class: var<public> IntArray<private>:[]int = array{1,2,3} foo():void = set A{}.IntArray = array{1,2,3} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A/IntArray"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Private, .WriteAccess = EAccess::Public, .Flags = EFlags::Var }, {.Path = TEXT("/Verse.org/Module/A/foo"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/Module/A/foo"), .Target = TEXT("/Verse.org/Module/A/IntArray"), .bCanRead = true, .bCanWrite = true }, } }, { .RegisteredPaths = { /* Module<public> := module: A<public> := class: var<protected> IntArray<internal>:[]int = array{1,2,3} foo():void = set A{}.IntArray = array{1,2,3} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A/IntArray"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal, .WriteAccess = EAccess::Protected, .Flags = EFlags::Var }, {.Path = TEXT("/Verse.org/Module/foo"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/Module/foo"), .Target = TEXT("/Verse.org/Module/A/IntArray"), .bCanRead = true, .bCanWrite = false }, } }, { .RegisteredPaths = { /* Module<public> := module: A<public> := class: var<protected> IntArray<internal>:[]int = array{1,2,3} foo():void = set A{}.IntArray = array{1,2,3} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A/IntArray"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal, .WriteAccess = EAccess::Protected, .Flags = EFlags::Var }, {.Path = TEXT("/Verse.org/Module/A/foo"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/Module/A/foo"), .Target = TEXT("/Verse.org/Module/A/IntArray"), .bCanRead = true, .bCanWrite = true }, } }, { .RegisteredPaths = { /* Module<public> := module: A<public> := class: var<protected> IntArray<internal>:[]int = array{1,2,3} B<public> := class(A): foo():void = set A{}.IntArray = array{1,2,3} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/Module/A/IntArray"), .Parent = TEXT("/Verse.org/Module/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal, .WriteAccess = EAccess::Protected, .Flags = EFlags::Var }, {.Path = TEXT("/Verse.org/Module/B"), .Parent = TEXT("/Verse.org/Module"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal, .ClassSuper = TEXT("/Verse.org/Module/A") }, {.Path = TEXT("/Verse.org/Module/B/foo"), .Parent = TEXT("/Verse.org/Module/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/Module/B/foo"), .Target = TEXT("/Verse.org/Module/A/IntArray"), .bCanRead = true, .bCanWrite = true }, } }, { .RegisteredPaths = { /* ModuleA<public> := module: A<public> := class: var<internal> IntArray<public>:[]int = array{1,2,3} ModuleB<public> := module: foo():void = set ModuleA.A{}.IntArray = array{1,2,3} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/ModuleA"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/ModuleA/A"), .Parent = TEXT("/Verse.org/ModuleA"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/ModuleA/A/IntArray"), .Parent = TEXT("/Verse.org/ModuleA/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Public, .WriteAccess = EAccess::Internal, .Flags = EFlags::Var }, {.Path = TEXT("/Verse.org/ModuleB"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/ModuleB/foo"), .Parent = TEXT("/Verse.org/ModuleB"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/ModuleB/foo"), .Target = TEXT("/Verse.org/ModuleA/A/IntArray"), .bCanRead = true, .bCanWrite = false }, } }, { .RegisteredPaths = { /* ModuleA<public> := module: A<public> := class: var<public> IntArray<internal>:[]int = array{1,2,3} # Invalid. Write cannot be more visible than Read ModuleB<public> := module: foo():void = set ModuleA.A{}.IntArray = array{1,2,3} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/ModuleA"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/ModuleA/A"), .Parent = TEXT("/Verse.org/ModuleA"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/ModuleA/A/IntArray"), .Parent = TEXT("/Verse.org/ModuleA/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal, .WriteAccess = EAccess::Public, .Flags = EFlags::Var }, {.Path = TEXT("/Verse.org/ModuleB"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/ModuleB/foo"), .Parent = TEXT("/Verse.org/ModuleB"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { // Invalid (Won't compile / Registry Asserts). Write cannot be more visible than Read //{.Context = TEXT("/Verse.org/ModuleB/foo"), .Target = TEXT("/Verse.org/ModuleA/A/IntArray"), .bCanRead = false, .bCanWrite = false }, } }, // constructability { .RegisteredPaths = { /* X := module: A<public> := class<public>: myMember<internal>:int=0 Y := module: B := class: myFunction(a:X.A):void= X.A{} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/X"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public, .ConstructorAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/X/A/myMember"), .Parent = TEXT("/Verse.org/X/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y/B"), .Parent = TEXT("/Verse.org/Y"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y/B/myFunction"), .Parent = TEXT("/Verse.org/Y/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = true }, {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/Y/B"), .bCanConstruct = false }, // Normal accessibility rules {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/Y"), .bCanConstruct = false }, // Nonsensical {.Context = TEXT("/Verse.org/X/A/myMember"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = true }, // Nonsensical. True because they share the same scope. Should we error users who give bad input? {.Context = TEXT("/Verse.org/Y/B"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = true }, {.Context = TEXT("/Verse.org/Y/B/myFunction"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = true }, } }, { .RegisteredPaths = { /* X := module: A<public> := class<internal>: myMember<internal>:int=0 Y := module: B := class: myFunction(a:X.A):void= X.A{} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/X"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public, .ConstructorAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A/myMember"), .Parent = TEXT("/Verse.org/X/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y/B"), .Parent = TEXT("/Verse.org/Y"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y/B/myFunction"), .Parent = TEXT("/Verse.org/Y/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = true }, {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/Y/B"), .bCanConstruct = false }, // Normal accessibility rules {.Context = TEXT("/Verse.org/Y/B"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = false }, {.Context = TEXT("/Verse.org/Y/B/myFunction"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = false }, } }, { .RegisteredPaths = { /* X := module: A<public> := class<scoped{Y}>: myMember<internal>:int=0 Y := module: B := class: myFunction(a:X.A):void= X.A{} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/X"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public, .ConstructorAccess = EAccess::Scoped, .ConstructorScopeAccessPaths = {TEXT("/Verse.org/Y")}}, {.Path = TEXT("/Verse.org/X/A/myMember"), .Parent = TEXT("/Verse.org/X/A"), .Kind = EPathKind::Data, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y/B"), .Parent = TEXT("/Verse.org/Y"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/Y/B/myFunction"), .Parent = TEXT("/Verse.org/Y/B"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = true }, {.Context = TEXT("/Verse.org/X"), .Target = TEXT("/Verse.org/Y/B"), .bCanConstruct = false }, // Normal accessibility rules {.Context = TEXT("/Verse.org/Y/B"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = true }, // Scoped {.Context = TEXT("/Verse.org/Y/B/myFunction"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = true }, // Scoped } }, { .RegisteredPaths = { /* X := module: A<public> := class<abstract>: myFunction():void= A{} */ {.Path = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Public }, {.Path = TEXT("/Verse.org/X"), .Parent = TEXT("/Verse.org"), .Kind = EPathKind::Module, .ReadAccess = EAccess::Internal }, {.Path = TEXT("/Verse.org/X/A"), .Parent = TEXT("/Verse.org/X"), .Kind = EPathKind::Class, .ReadAccess = EAccess::Public, .Flags = EFlags::Abstract }, {.Path = TEXT("/Verse.org/X/myFunction"), .Parent = TEXT("/Verse.org/X/A"), .Kind = EPathKind::Function, .ReadAccess = EAccess::Internal }, }, .Tests = { {.Context = TEXT("/Verse.org/X/myFunction"), .Target = TEXT("/Verse.org/X/A"), .bCanConstruct = false }, // Abstract } }, };
980 Перебор — for (FAccessibilityTestCase& TestCase : TestCases)
982   Объявляет — FVersePathRegistry Registry;
985   Объявляет — FRegistryBuilder RegistryBuilder(TEXT("AccessibilityTestPackage"));
986   Перебор — for (const FRegistryBuilder::FPathDesc& PathDesc : TestCase.RegisteredPaths)
988     Вызывает check(RegistryBuilder.RegisterPath(PathDesc))
991   Вызывает Registry.Append(RegistryBuilder)
994   Перебор — for (const FAccessibilityTestCase::FTest& Test : TestCase.Tests)
996     Если (Test.bCanWrite.IsSet())
998       Объявляет — bool bActualResult = Registry.CanWrite(Test.Context, Test.Target);
999       Вызывает TestTrue(FString::Printf(TEXT("%s %s be writable from %s"), *Test.Target, (*Test.bCanWrite ? TEXT("should") : TEXT("should not")), *Test.Context), bActualResult == *Test.bCanWrite)
1001     Если (Test.bCanRead.IsSet())
1003       Объявляет — bool bActualResult = Registry.CanRead(Test.Context, Test.Target);
1004       Вызывает TestTrue(FString::Printf(TEXT("%s %s be readable from %s"), *Test.Target, (*Test.bCanRead ? TEXT("should") : TEXT("should not")), *Test.Context), bActualResult == *Test.bCanRead)
1006     Если (Test.bCanConstruct.IsSet())
1008       Объявляет — bool bActualResult = Registry.CanConstruct(Test.Context, Test.Target);
1009       Вызывает TestTrue(FString::Printf(TEXT("%s %s be constructable from %s"), *Test.Target, (*Test.bCanConstruct ? TEXT("should") : TEXT("should not")), *Test.Context), bActualResult == *Test.bCanConstruct)
```

<a id="sym-1176929"></a>

## FVersePathRegistryBuilderTests::RunTest

Source/Runtime/AssetRegistry/Private/Verse/VersePathRegistryTests.cpp, строка 1018 · function

```
bool FVersePathRegistryBuilderTests::RunTest(const FString & Parameters)
```

AST · строки 1018–1024

```
1020 Вызывает RunBuilderTests()
1021 Вызывает RunAccessibilityTests()
1023 Возвращает true
```

<a id="sym-1176930"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 62 · prototype

```
UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey(const FAssetData * InAssetData)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177028)

<a id="sym-1176931"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 63 · prototype

```
UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177029)

<a id="sym-1176932"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 64 · prototype

```
UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey(FTopLevelAssetPath InAssetPath)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177030)

<a id="sym-1176933"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 65 · prototype

```
UE::AssetRegistry::Private::FCachedAssetKey::FCachedAssetKey(const FSoftObjectPath & InObjectPath)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177031)

<a id="sym-1176934"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::ToString

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 67 · prototype

```
FString UE::AssetRegistry::Private::FCachedAssetKey::ToString() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177032)

<a id="sym-1176935"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::Compare

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 68 · prototype

```
int32 UE::AssetRegistry::Private::FCachedAssetKey::Compare(const FCachedAssetKey & Other) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177033)

<a id="sym-1176936"></a>

## UE::AssetRegistry::Private::FCachedAssetKey::AppendString

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 69 · prototype

```
void UE::AssetRegistry::Private::FCachedAssetKey::AppendString(FStringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177034)

<a id="sym-1176937"></a>

## UE::AssetRegistry::Private::operator <<

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 75 · prototype

```
FStringBuilderBase & UE::AssetRegistry::Private::operator <<(FStringBuilderBase & Builder,const FCachedAssetKey & Key)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177035)

<a id="sym-1176938"></a>

## UE::AssetRegistry::Private::operator ==

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 76 · prototype

```
bool UE::AssetRegistry::Private::operator ==(const FCachedAssetKey & A,const FCachedAssetKey & B)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177036)

<a id="sym-1176939"></a>

## UE::AssetRegistry::Private::operator !=

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 77 · prototype

```
bool UE::AssetRegistry::Private::operator !=(const FCachedAssetKey & A,const FCachedAssetKey & B)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177037)

<a id="sym-1176940"></a>

## UE::AssetRegistry::Private::GetTypeHash

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 78 · prototype

```
uint32 UE::AssetRegistry::Private::GetTypeHash(const FCachedAssetKey & A)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177038)

<a id="sym-1176941"></a>

## UE::AssetRegistry::Private::FCachedAssetKeyFuncs::GetSetKey

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 91 · function

```
KeyInitType UE::AssetRegistry::Private::FCachedAssetKeyFuncs::GetSetKey(const FAssetData * Element)
```

Возвращает результат FCachedAssetKey с аргументами *Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает FCachedAssetKey(*Element)
```

<a id="sym-1176942"></a>

## UE::AssetRegistry::Private::FCachedAssetKeyFuncs::Matches

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 96 · function

```
bool UE::AssetRegistry::Private::FCachedAssetKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 96–99

```
98 Возвращает A == B
```

<a id="sym-1176943"></a>

## UE::AssetRegistry::Private::FCachedAssetKeyFuncs::GetKeyHash

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 101 · function

```
uint32 UE::AssetRegistry::Private::FCachedAssetKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает GetTypeHash(Key)
```

<a id="sym-1176944"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FAssetDataMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 136 · prototype

```
UE::AssetRegistry::Private::FAssetDataMap::FAssetDataMap()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175087)

<a id="sym-1176945"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FAssetDataMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 137 · prototype

```
UE::AssetRegistry::Private::FAssetDataMap::FAssetDataMap(FAssetDataMap && Other)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175088)

<a id="sym-1176946"></a>

## UE::AssetRegistry::Private::FAssetDataMap::operator =

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 138 · prototype

```
FAssetDataMap & UE::AssetRegistry::Private::FAssetDataMap::operator =(FAssetDataMap && Other)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175089)

<a id="sym-1176947"></a>

## UE::AssetRegistry::Private::FAssetDataMap::~FAssetDataMap

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 139 · prototype

```
UE::AssetRegistry::Private::FAssetDataMap::~FAssetDataMap()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175090)

<a id="sym-1176948"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Empty

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 141 · prototype

```
void UE::AssetRegistry::Private::FAssetDataMap::Empty(int32 ReservedSize=0)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175091)

<a id="sym-1176949"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Shrink

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 142 · prototype

```
void UE::AssetRegistry::Private::FAssetDataMap::Shrink()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175095)

<a id="sym-1176950"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Add

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 143 · prototype

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetDataMap::Add(FAssetData * AssetData,bool * bAlreadyInSet=nullptr)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175092)

<a id="sym-1176951"></a>

## UE::AssetRegistry::Private::FAssetDataMap::AddKeyLookup

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 148 · prototype

```
void UE::AssetRegistry::Private::FAssetDataMap::AddKeyLookup(FAssetData * AssetData,FAssetDataPtrIndex AssetIndex,bool * bAlreadyInSet=nullptr)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175093)

Комментарий исходника

```
Add the given AssetIndex to AssetByObjectName, when it is already in the AssetDatas array.
Used for updates of the AssetData that change its name but not its pointer.
```

<a id="sym-1176952"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Remove

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 149 · prototype

```
int32 UE::AssetRegistry::Private::FAssetDataMap::Remove(const FCachedAssetKey & Key)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175094)

<a id="sym-1176953"></a>

## UE::AssetRegistry::Private::FAssetDataMap::RemoveOnlyKeyLookup

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 154 · prototype

```
int32 UE::AssetRegistry::Private::FAssetDataMap::RemoveOnlyKeyLookup(const FCachedAssetKey & Key)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175096)

Комментарий исходника

```
Remove the AssetData* with the given key from AssetByObjectName, but keep it in the AssetDatas array.
Used for updates of the AssetData that change its name but not its pointer.
```

<a id="sym-1176954"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Num

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 156 · prototype

```
int32 UE::AssetRegistry::Private::FAssetDataMap::Num() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175097)

<a id="sym-1176955"></a>

## UE::AssetRegistry::Private::FAssetDataMap::GetAllocatedSize

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 157 · prototype

```
SIZE_T UE::AssetRegistry::Private::FAssetDataMap::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175098)

<a id="sym-1176956"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Array

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 158 · prototype

```
TArray<FAssetData * > UE::AssetRegistry::Private::FAssetDataMap::Array() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175099)

<a id="sym-1176957"></a>

## UE::AssetRegistry::Private::FAssetDataMap::GetMaxIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 159 · prototype

```
int32 UE::AssetRegistry::Private::FAssetDataMap::GetMaxIndex() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175100)

<a id="sym-1176958"></a>

## UE::AssetRegistry::Private::FAssetDataMap::IsValidId

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 160 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataMap::IsValidId(FSetElementId SetId) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175101)

<a id="sym-1176959"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Get

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 161 · prototype

```
FAssetData * UE::AssetRegistry::Private::FAssetDataMap::Get(FSetElementId SetId) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175102)

<a id="sym-1176960"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Contains

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 163 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataMap::Contains(const FCachedAssetKey & Key) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175103)

<a id="sym-1176961"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Find

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 164 · prototype

```
FAssetData * const * UE::AssetRegistry::Private::FAssetDataMap::Find(const FCachedAssetKey & Key) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175104)

<a id="sym-1176962"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FindId

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 165 · prototype

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetDataMap::FindId(const FCachedAssetKey & Key) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175105)

<a id="sym-1176963"></a>

## UE::AssetRegistry::Private::FAssetDataMap::operator []

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 166 · prototype

```
FAssetData * UE::AssetRegistry::Private::FAssetDataMap::operator [](FAssetDataPtrIndex AssetIndex) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175106)

<a id="sym-1176964"></a>

## UE::AssetRegistry::Private::FAssetDataMap::Enumerate

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 169 · prototype

```
void UE::AssetRegistry::Private::FAssetDataMap::Enumerate(TFunctionRef<bool (FAssetData & AssetData,FAssetDataPtrIndex AssetIndex)> Callback) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175107)

Комментарий исходника

```
Iterator of the FAssetData* that also provides the index of each FAssetData to the calling code.
```

<a id="sym-1176965"></a>

## UE::AssetRegistry::Private::FAssetDataMap::begin

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 171 · prototype

```
FIterator UE::AssetRegistry::Private::FAssetDataMap::begin() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175108)

<a id="sym-1176966"></a>

## UE::AssetRegistry::Private::FAssetDataMap::end

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 172 · prototype

```
FIterator UE::AssetRegistry::Private::FAssetDataMap::end() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175109)

<a id="sym-1176967"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FIterator::FIterator

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 178 · prototype

```
UE::AssetRegistry::Private::FAssetDataMap::FIterator::FIterator(const FAssetDataMap & InOwner,int32 InIndex)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175110)

<a id="sym-1176968"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator *

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 180 · prototype

```
FAssetData * UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator *() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175111)

<a id="sym-1176969"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator ++

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 181 · prototype

```
FIterator & UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator ++()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175112)

<a id="sym-1176970"></a>

## UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator !=

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 182 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataMap::FIterator::operator !=(const FIterator & Other) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175113)

<a id="sym-1176971"></a>

## UE::AssetRegistry::Private::FAssetDataMap::IsInUse

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 196 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataMap::IsInUse(const FAssetData * DataFromAssetDatas)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175114)

Комментарий исходника

```
We keep a FreeList of FAssetData* that are no longer in use, because we need to have stable indices for
AssetData* in AssetDatas. To save memory, we keep the FreeList as a linked list in the AssetDatas structure;
FAssetData* elements that are not in use are in the freelist and we reinterpret them as uint32 NextIndex.
They set the low-bit to distinguish them from inuse pointers (which are 4-byte aligned and so have 0 in that
bit; IsInUse reads this low bit.
```

<a id="sym-1176972"></a>

## UE::AssetRegistry::Private::FAssetDataMap::AddToFreeList

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 197 · prototype

```
void UE::AssetRegistry::Private::FAssetDataMap::AddToFreeList(FAssetDataPtrIndex Index)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175115)

<a id="sym-1176973"></a>

## UE::AssetRegistry::Private::FAssetDataMap::PopFreeIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 198 · prototype

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetDataMap::PopFreeIndex()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175116)

<a id="sym-1176974"></a>

## UE::AssetRegistry::Private::FAssetDataMap::AssetByObjectNameValueToTypeHash

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 199 · prototype

```
uint32 UE::AssetRegistry::Private::FAssetDataMap::AssetByObjectNameValueToTypeHash(FAssetDataPtrIndex Value) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175117)

<a id="sym-1176975"></a>

## UE::AssetRegistry::Private::FAssetDataMap::AssetByObjectNameValueMatches

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 200 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataMap::AssetByObjectNameValueMatches(FAssetDataPtrIndex Value,const FCachedAssetKey & Key) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175118)

<a id="sym-1176976"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::FAssetDataOrArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 223 · prototype

```
UE::AssetRegistry::Private::FAssetDataOrArrayIndex::FAssetDataOrArrayIndex()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1176977"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateEmptyList

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 224 · prototype

```
FAssetDataOrArrayIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateEmptyList()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177039)

<a id="sym-1176978"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateAssetDataPtrIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 225 · prototype

```
FAssetDataOrArrayIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateAssetDataPtrIndex(FAssetDataPtrIndex AssetIndex)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177040)

<a id="sym-1176979"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 226 · prototype

```
FAssetDataOrArrayIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::CreateArrayIndex(FAssetDataArrayIndex ArrayIndex)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177041)

<a id="sym-1176980"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsEmptyList

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 228 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsEmptyList() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177042)

<a id="sym-1176981"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsAssetDataPtrIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 229 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsAssetDataPtrIndex() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177043)

<a id="sym-1176982"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsAssetDataArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 230 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::IsAssetDataArrayIndex() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177044)

<a id="sym-1176983"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::operator ==

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 231 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::operator ==(const FAssetDataOrArrayIndex & Other) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177045)

<a id="sym-1176984"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::operator !=

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 232 · prototype

```
bool UE::AssetRegistry::Private::FAssetDataOrArrayIndex::operator !=(const FAssetDataOrArrayIndex & Other) const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177046)

<a id="sym-1176985"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::AsAssetDataPtrIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 234 · prototype

```
FAssetDataPtrIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::AsAssetDataPtrIndex() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177047)

<a id="sym-1176986"></a>

## UE::AssetRegistry::Private::FAssetDataOrArrayIndex::AsAssetDataArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 235 · prototype

```
FAssetDataArrayIndex UE::AssetRegistry::Private::FAssetDataOrArrayIndex::AsAssetDataArrayIndex() const
```

[Разбор связанной реализации](symbols-1178.md#sym-1177048)

<a id="sym-1176987"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::AddElement

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 259 · prototype

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::AddElement(FAssetDataOrArrayIndex & Array,FAssetDataPtrIndex AssetIndex)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175119)

<a id="sym-1176988"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::RemoveElement

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 260 · prototype

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::RemoveElement(FAssetDataOrArrayIndex & Array,FAssetDataPtrIndex AssetIndex)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175120)

<a id="sym-1176989"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::RemoveAllElements

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 261 · prototype

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::RemoveAllElements(FAssetDataOrArrayIndex & Array)
```

[Разбор связанной реализации](symbols-1176.md#sym-1175121)

<a id="sym-1176990"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::Iterate

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 262 · prototype

```
TConstArrayView<FAssetDataPtrIndex> UE::AssetRegistry::Private::FIndirectAssetDataArrays::Iterate(const FAssetDataOrArrayIndex * ArrayPtr) const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175122)

<a id="sym-1176991"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::GetAllocatedSize

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 264 · prototype

```
SIZE_T UE::AssetRegistry::Private::FIndirectAssetDataArrays::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175123)

<a id="sym-1176992"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::Empty

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 265 · prototype

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::Empty()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175124)

<a id="sym-1176993"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::Shrink

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 266 · prototype

```
void UE::AssetRegistry::Private::FIndirectAssetDataArrays::Shrink()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175125)

<a id="sym-1176994"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 287 · prototype

```
UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177049)

<a id="sym-1176995"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 288 · prototype

```
UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex(FArrayOrNextIndex && Other)
```

[Разбор связанной реализации](symbols-1178.md#sym-1177050)

<a id="sym-1176996"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 289 · prototype

```
UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::FArrayOrNextIndex(const FArrayOrNextIndex & Other)
```

Явное объявление · строки 289–289

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1176997"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::operator =

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 290 · prototype

```
FArrayOrNextIndex & UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::operator =(const FArrayOrNextIndex & Other)
```

Явное объявление · строки 290–290

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1176998"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::operator =

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 291 · prototype

```
FArrayOrNextIndex & UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::operator =(FArrayOrNextIndex && Other)
```

Явное объявление · строки 291–291

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1176999"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::~FArrayOrNextIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 292 · prototype

```
UE::AssetRegistry::Private::FIndirectAssetDataArrays::FArrayOrNextIndex::~FArrayOrNextIndex()
```

[Разбор связанной реализации](symbols-1178.md#sym-1177051)

<a id="sym-1177000"></a>

## UE::AssetRegistry::Private::FIndirectAssetDataArrays::AllocateArrayIndex

Source/Runtime/AssetRegistry/Public/AssetRegistry/AssetDataMap.h, строка 295 · prototype

```
int32 UE::AssetRegistry::Private::FIndirectAssetDataArrays::AllocateArrayIndex()
```

[Разбор связанной реализации](symbols-1176.md#sym-1175126)

