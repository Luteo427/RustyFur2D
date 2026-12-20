# Записи 1295001–1296000

[По модулям](README.md) · [Предыдущий том](symbols-1295.md) · [Следующий том](symbols-1297.md)

<a id="sym-1295001"></a>

## ULevelStreaming::GetShouldBeVisibleFlag

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 430 · function

```
bool ULevelStreaming::GetShouldBeVisibleFlag() const
```

AST · строки 430–430

```
430 Возвращает bShouldBeVisible
```

<a id="sym-1295002"></a>

## ULevelStreaming::SetShouldBeVisible

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 434 · prototype

```
void ULevelStreaming::SetShouldBeVisible(bool bInShouldBeVisible)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332001)

Комментарий исходника

```
Sets the should be visible flag and marks the streaming level as requiring consideration.
```

<a id="sym-1295003"></a>

## ULevelStreaming::ShouldRequireFullVisibilityToRender

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 437 · function

```
bool ULevelStreaming::ShouldRequireFullVisibilityToRender() const
```

AST · строки 437–437

```
437 Возвращает LODPackageNames.Num() > 0
```

<a id="sym-1295004"></a>

## ULevelStreaming::CanReplicateStreamingStatus

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 440 · function

```
bool ULevelStreaming::CanReplicateStreamingStatus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 440–440

```
440 Возвращает true
```

<a id="sym-1295005"></a>

## ULevelStreaming::SetShouldBeLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 447 · prototype

```
void ULevelStreaming::SetShouldBeLoaded(bool bInShouldBeLoaded)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332002)

Комментарий исходника

```
Virtual that can be overridden to change whether a streaming level should be loaded.
Doesn't do anything at the base level as should be loaded defaults to true
```

<a id="sym-1295006"></a>

## ULevelStreaming::GetLevelLODIndex

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 450 · function

```
int32 ULevelStreaming::GetLevelLODIndex() const
```

AST · строки 450–450

```
450 Возвращает LevelLODIndex
```

<a id="sym-1295007"></a>

## ULevelStreaming::SetLevelLODIndex

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 454 · prototype

```
void ULevelStreaming::SetLevelLODIndex(int32 LODIndex)
```

[Разбор связанной реализации](symbols-1332.md#sym-1332000)

Комментарий исходника

```
Sets the world composition level LOD index and marks the streaming level as requiring consideration.
```

<a id="sym-1295008"></a>

## ULevelStreaming::GetPriority

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 457 · function

```
int32 ULevelStreaming::GetPriority() const
```

AST · строки 457–457

```
457 Возвращает StreamingPriority
```

<a id="sym-1295009"></a>

## ULevelStreaming::SetPriority

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 461 · prototype

```
void ULevelStreaming::SetPriority(int32 NewPriority)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331997)

Комментарий исходника

```
Sets the relative priority of considering the streaming level. Changing the priority will not interrupt the currently considered level, but will affect the next time a level is being selected for evaluation.
```

<a id="sym-1295010"></a>

## ULevelStreaming::SetPriorityOverride

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 464 · prototype

```
void ULevelStreaming::SetPriorityOverride(int32 PriorityOverride)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331998)

Комментарий исходника

```
Provide a temporary priority override for the streaming level. Only one override can be specified at a time. Original priority must be restored with ResetPriorityOverride().
```

<a id="sym-1295011"></a>

## ULevelStreaming::ResetPriorityOverride

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 467 · prototype

```
void ULevelStreaming::ResetPriorityOverride()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331999)

Комментарий исходника

```
Restore the original streaming level priority after a call to SetPriorityOverride().
```

<a id="sym-1295012"></a>

## ULevelStreaming::HasLoadRequestPending

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 470 · function

```
bool ULevelStreaming::HasLoadRequestPending() const
```

Результат определяет оператор == для левого операнда CurrentState и правого операнда ELevelStreamingState::Loading.

AST · строки 470–470

```
470 Возвращает CurrentState == ELevelStreamingState::Loading
```

<a id="sym-1295013"></a>

## ULevelStreaming::HasLoadedLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 473 · function

```
bool ULevelStreaming::HasLoadedLevel() const
```

AST · строки 473–476

```
475 Возвращает (LoadedLevel || PendingUnloadLevel)
```

<a id="sym-1295014"></a>

## ULevelStreaming::GetAsyncRequestIDs

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 479 · function

```
const TArray<int32> & ULevelStreaming::GetAsyncRequestIDs() const
```

Границы Ctags · строки 479–482

```
481 Возвращает AsyncRequestIDs
```

<a id="sym-1295015"></a>

## ULevelStreaming::GetIsRequestingUnloadAndRemoval

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 486 · function

```
bool ULevelStreaming::GetIsRequestingUnloadAndRemoval() const
```

AST · строки 486–486

```
486 Возвращает bIsRequestingUnloadAndRemoval
```

<a id="sym-1295016"></a>

## ULevelStreaming::SetIsRequestingUnloadAndRemoval

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 490 · prototype

```
void ULevelStreaming::SetIsRequestingUnloadAndRemoval(bool bInIsRequestingUnloadAndRemoval)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331984)

Комментарий исходника

```
Sets if the streaming level should be unloaded and removed.
```

<a id="sym-1295017"></a>

## ULevelStreaming::GetShouldBeVisibleInEditor

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 494 · function

```
bool ULevelStreaming::GetShouldBeVisibleInEditor() const
```

AST · строки 494–494

```
494 Возвращает bShouldBeVisibleInEditor
```

<a id="sym-1295018"></a>

## ULevelStreaming::SetShouldBeVisibleInEditor

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 498 · prototype

```
void ULevelStreaming::SetShouldBeVisibleInEditor(bool bInShouldBeVisibleInEditor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331985)

Комментарий исходника

```
Sets if the streaming level should be visible in the editor.
```

<a id="sym-1295019"></a>

## ULevelStreaming::ShowInLevelCollection

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 501 · function

```
bool ULevelStreaming::ShowInLevelCollection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 501–501

```
501 Возвращает true
```

<a id="sym-1295020"></a>

## ULevelStreaming::IsUserManaged

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 504 · function

```
bool ULevelStreaming::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 504–504

```
504 Возвращает true
```

<a id="sym-1295021"></a>

## ULevelStreaming::GetWorldAsset

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 508 · function

```
const TSoftObjectPtr<UWorld> & ULevelStreaming::GetWorldAsset() const
```

Границы Ctags · строки 508–508

```
508 Возвращает WorldAsset
```

<a id="sym-1295022"></a>

## ULevelStreaming::SetWorldAsset

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 511 · prototype

```
void ULevelStreaming::SetWorldAsset(const TSoftObjectPtr<UWorld> & NewWorldAsset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331989)

Комментарий исходника

```
Setter for WorldAsset. Use this instead of setting WorldAsset directly to update the cached package name.
```

<a id="sym-1295023"></a>

## ULevelStreaming::GetWorldAssetPackageName

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 514 · prototype

```
FString ULevelStreaming::GetWorldAssetPackageName() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331990)

Комментарий исходника

```
Gets the package name for the world asset referred to by this level streaming
```

<a id="sym-1295024"></a>

## ULevelStreaming::GetWorldAssetPackageFName

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 518 · prototype

```
FName ULevelStreaming::GetWorldAssetPackageFName() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331991)

Комментарий исходника

```
Gets the package name for the world asset referred to by this level streaming as an FName
```

<a id="sym-1295025"></a>

## ULevelStreaming::SetWorldAssetByPackageName

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 521 · prototype

```
void ULevelStreaming::SetWorldAssetByPackageName(FName InPackageName)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331995)

Комментарий исходника

```
Sets the world asset based on the package name assuming it contains a world of the same name.
```

<a id="sym-1295026"></a>

## ULevelStreaming::RenameForPIE

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 524 · prototype

```
void ULevelStreaming::RenameForPIE(int PIEInstanceID,bool bKeepWorldAssetName=false)
```

Комментарий исходника

```
Rename package name to PIE appropriate name
```

<a id="sym-1295027"></a>

## ULevelStreaming::ShouldBeLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 536 · function

```
bool ULevelStreaming::ShouldBeLoaded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 536–536

```
536 Возвращает true
```

<a id="sym-1295028"></a>

## ULevelStreaming::ShouldBeVisible

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 544 · prototype

```
bool ULevelStreaming::ShouldBeVisible() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332003)

Комментарий исходника

```
Return whether this level should be visible/ associated with the world if it is
loaded.

@return true if the level should be visible, false otherwise
```

<a id="sym-1295029"></a>

## ULevelStreaming::ShouldBlockOnUnload

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 546 · function

```
bool ULevelStreaming::ShouldBlockOnUnload() const
```

AST · строки 546–546

```
546 Возвращает bShouldBlockOnUnload
```

<a id="sym-1295030"></a>

## ULevelStreaming::ShouldBeAlwaysLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 548 · function

```
bool ULevelStreaming::ShouldBeAlwaysLoaded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 548–548

```
548 Возвращает false
```

<a id="sym-1295031"></a>

## ULevelStreaming::GetStreamingVolumeBounds

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 551 · prototype

```
FBox ULevelStreaming::GetStreamingVolumeBounds()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332004)

Комментарий исходника

```
Get a bounding box around the streaming volumes associated with this LevelStreaming object
```

<a id="sym-1295032"></a>

## ULevelStreaming::GetLoadedLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 555 · function

```
ULevel * ULevelStreaming::GetLoadedLevel() const
```

AST · строки 555–555

```
555 Возвращает LoadedLevel
```

<a id="sym-1295033"></a>

## ULevelStreaming::ClearLoadedLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 558 · function

```
void ULevelStreaming::ClearLoadedLevel()
```

Передаёт управление SetLoadedLevel с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 558–558

```
558 Вызывает SetLoadedLevel(nullptr)
```

<a id="sym-1295034"></a>

## ULevelStreaming::PostEditUndo

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 562 · prototype

```
void ULevelStreaming::PostEditUndo()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332012)

Комментарий исходника

```
Override Pre/PostEditUndo functions to handle editor transform
```

<a id="sym-1295035"></a>

## ULevelStreaming::FPackageNameMatcher::FPackageNameMatcher

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 568 · function

```
ULevelStreaming::FPackageNameMatcher::FPackageNameMatcher(const FName & InPackageName)
```

AST · строки 568–571

```
569 Инициализирует — : PackageName( InPackageName )
570 Пустое тело функции.
```

<a id="sym-1295036"></a>

## ULevelStreaming::FPackageNameMatcher::operator ()

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 573 · function

```
bool ULevelStreaming::FPackageNameMatcher::operator ()(const ULevelStreaming * Candidate) const
```

AST · строки 573–576

```
575 Возвращает Candidate->GetWorldAssetPackageFName() == PackageName
```

<a id="sym-1295037"></a>

## ULevelStreaming::GetWorld

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 581 · prototype

```
UWorld * ULevelStreaming::GetWorld() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331943)

<a id="sym-1295038"></a>

## ULevelStreaming::GetStreamingWorld

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 584 · prototype

```
UWorld * ULevelStreaming::GetStreamingWorld() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331944)

Комментарий исходника

```
Returns the UWorld that triggered the streaming of this streaming level.
```

<a id="sym-1295039"></a>

## ULevelStreaming::IsLevelVisible

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 588 · prototype

```
bool ULevelStreaming::IsLevelVisible() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331945)

Комментарий исходника

```
Returns whether streaming level is visible
```

<a id="sym-1295040"></a>

## ULevelStreaming::IsLevelLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 592 · function

```
bool ULevelStreaming::IsLevelLoaded() const
```

AST · строки 592–592

```
592 Возвращает (LoadedLevel != nullptr)
```

<a id="sym-1295041"></a>

## ULevelStreaming::IsStreamingStatePending

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 596 · prototype

```
bool ULevelStreaming::IsStreamingStatePending() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331983)

Комментарий исходника

```
Returns whether level has streaming state change pending
```

<a id="sym-1295042"></a>

## ULevelStreaming::CreateInstance

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 600 · prototype

```
ULevelStreaming * ULevelStreaming::CreateInstance(const FString & UniqueInstanceName)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331986)

Комментарий исходника

```
Creates a new instance of this streaming level with a provided unique instance name
```

<a id="sym-1295043"></a>

## ULevelStreaming::GetLevelScriptActor

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 604 · prototype

```
ALevelScriptActor * ULevelStreaming::GetLevelScriptActor()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332007)

Комментарий исходника

```
Returns the Level Script Actor of the level if the level is loaded and valid
```

<a id="sym-1295044"></a>

## ULevelStreaming::IsValidStreamingLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 607 · prototype

```
bool ULevelStreaming::IsValidStreamingLevel() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332008)

Комментарий исходника

```
Returns false if the level package associated to that streaming level is invalid.
```

<a id="sym-1295045"></a>

## ULevelStreaming::GetLevelStreamingStatus

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 610 · prototype

```
EStreamingStatus ULevelStreaming::GetLevelStreamingStatus() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332009)

Комментарий исходника

```
Used for debugging Level's status
```

<a id="sym-1295046"></a>

## ULevelStreaming::GetLevelStreamingStatusColor

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 613 · prototype

```
FColor ULevelStreaming::GetLevelStreamingStatusColor(EStreamingStatus Status)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332010)

Комментарий исходника

```
Utility that gets a color for a particular level status
```

<a id="sym-1295047"></a>

## ULevelStreaming::GetLevelStreamingStatusDisplayName

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 616 · prototype

```
const TCHAR * ULevelStreaming::GetLevelStreamingStatusDisplayName(EStreamingStatus Status)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332011)

Комментарий исходника

```
Utility that returns a string for a streaming level status
```

<a id="sym-1295048"></a>

## ULevelStreaming::DebugDrawLegend

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 619 · prototype

```
void ULevelStreaming::DebugDrawLegend(const UWorld * World,class UCanvas * Canvas,const FVector2D & Offset)
```

Комментарий исходника

```
Utility that draws a legend of level streaming status
```

<a id="sym-1295049"></a>

## ULevelStreaming::GetFolderPath

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 623 · prototype

```
const FName & ULevelStreaming::GetFolderPath() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332014)

Комментарий исходника

```
Get the folder path for this level for use in the world browser. Only available in editor builds
```

<a id="sym-1295050"></a>

## ULevelStreaming::SetFolderPath

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 626 · prototype

```
void ULevelStreaming::SetFolderPath(const FName & InFolderPath)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332015)

Комментарий исходника

```
Sets the folder path for this level in the world browser. Only available in editor builds
```

<a id="sym-1295051"></a>

## ULevelStreaming::GetFolderRootObject

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 628 · prototype

```
TOptional<FFolder::FRootObject> ULevelStreaming::GetFolderRootObject() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332013)

<a id="sym-1295052"></a>

## ULevelStreaming::DefaultAllowClientUseMakingInvisibleTransactionRequests

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 651 · prototype

```
bool ULevelStreaming::DefaultAllowClientUseMakingInvisibleTransactionRequests()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331924)

Комментарий исходника

```
Whether client should be using making invisible transaction requests to the server (default value).
```

<a id="sym-1295053"></a>

## ULevelStreaming::DefaultAllowClientUseMakingVisibleTransactionRequests

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 654 · prototype

```
bool ULevelStreaming::DefaultAllowClientUseMakingVisibleTransactionRequests()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331925)

Комментарий исходника

```
Whether client should be using making visible transaction requests to the server (default value).
```

<a id="sym-1295054"></a>

## ULevelStreaming::ShouldServerUseMakingVisibleTransactionRequest

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 657 · prototype

```
bool ULevelStreaming::ShouldServerUseMakingVisibleTransactionRequest()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331928)

Комментарий исходника

```
If true server will wait for client acknowledgment before making treating streaming levels as visible for the client
```

<a id="sym-1295055"></a>

## ULevelStreaming::ShouldReuseUnloadedButStillAroundLevels

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 660 · prototype

```
bool ULevelStreaming::ShouldReuseUnloadedButStillAroundLevels(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331930)

Комментарий исходника

```
If true level streaming can reuse an unloaded level that wasn't GC'd yet.
```

<a id="sym-1295056"></a>

## ULevelStreaming::AllowIncrementalRemovalWhilePendingVisibility

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 663 · prototype

```
bool ULevelStreaming::AllowIncrementalRemovalWhilePendingVisibility()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331929)

Комментарий исходника

```
Whether incremental removal of a streaming level can be done while there's a pending visible streaming level being processed.
```

<a id="sym-1295057"></a>

## ULevelStreaming::BroadcastLevelLoadedStatus

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 672 · prototype

```
void ULevelStreaming::BroadcastLevelLoadedStatus(UWorld * PersistentWorld,FName LevelPackageName,bool bLoaded)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331987)

Комментарий исходника

```
Traverses all streaming level objects in the persistent world and in all inner worlds and calls appropriate delegate for streaming objects that refer specified level 

@param PersistentWorld	World to traverse
@param LevelPackageName	Level which loaded status was changed
@param bLoaded			Whether level was loaded or unloaded
```

<a id="sym-1295058"></a>

## ULevelStreaming::BroadcastLevelVisibleStatus

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 681 · prototype

```
void ULevelStreaming::BroadcastLevelVisibleStatus(UWorld * PersistentWorld,FName LevelPackageName,bool bVisible)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331988)

Комментарий исходника

```
Traverses all streaming level objects in the persistent world and in all inner worlds and calls appropriate delegate for streaming objects that refer specified level 

@param PersistentWorld	World to traverse
@param LevelPackageName	Level which visibility status was changed
@param bVisible			Whether level become visible or not
```

<a id="sym-1295059"></a>

## ULevelStreaming::RemoveLevelFromCollectionForReload

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 695 · prototype

```
void ULevelStreaming::RemoveLevelFromCollectionForReload()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331971)

Комментарий исходника

```
After a sub level is reloaded in the editor the cache state needs to be refreshed
```

<a id="sym-1295060"></a>

## ULevelStreaming::AddLevelToCollectionAfterReload

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 696 · prototype

```
void ULevelStreaming::AddLevelToCollectionAfterReload()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331972)

<a id="sym-1295061"></a>

## ULevelStreaming::RequestLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 708 · prototype

```
bool ULevelStreaming::RequestLevel(UWorld * PersistentWorld,bool bAllowLevelLoadRequests,EReqLevelBlock BlockPolicy)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331980)

Комментарий исходника

```
Try to find loaded level in memory, issue a loading request otherwise

@param	PersistentWorld			Persistent world
@param	bAllowLevelLoadRequests	Whether to allow level load requests
@param	BlockPolicy				Whether loading operation should block
@return							true if the load request was issued or a package was already loaded
```

<a id="sym-1295062"></a>

## ULevelStreaming::PrepareLoadedLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 711 · prototype

```
void ULevelStreaming::PrepareLoadedLevel(ULevel * InLevel,UPackage * InLevelPackage,int32 InPIEInstanceID)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331978)

Комментарий исходника

```
Sets loaded level, fixups for PIE, notifies level is loaded, apply necessary modifications on level once loaded.
```

<a id="sym-1295063"></a>

## ULevelStreaming::SetLoadedLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 714 · prototype

```
void ULevelStreaming::SetLoadedLevel(ULevel * Level)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331975)

Комментарий исходника

```
Sets the value of LoadedLevel
```

<a id="sym-1295064"></a>

## ULevelStreaming::OnLevelLoadedChanged

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 717 · function

```
void ULevelStreaming::OnLevelLoadedChanged(ULevel * Level)
```

AST · строки 717–717

```
717 Пустое тело функции.
```

<a id="sym-1295065"></a>

## ULevelStreaming::OnCurrentStateChanged

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 720 · function

```
void ULevelStreaming::OnCurrentStateChanged(ELevelStreamingState OldState,ELevelStreamingState NewState)
```

AST · строки 720–720

```
720 Пустое тело функции.
```

<a id="sym-1295066"></a>

## ULevelStreaming::ValidateUniqueWorldAsset

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 723 · prototype

```
bool ULevelStreaming::ValidateUniqueWorldAsset(UWorld * PersistentWorld)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331979)

Комментарий исходника

```
Called by RequestLevel to detect existing streaming level with same world asset
```

<a id="sym-1295067"></a>

## ULevelStreaming::OnLoadingStarted

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 725 · prototype

```
void ULevelStreaming::OnLoadingStarted()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331993)

<a id="sym-1295068"></a>

## ULevelStreaming::OnLoadingFinished

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 726 · prototype

```
void ULevelStreaming::OnLoadingFinished()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331994)

<a id="sym-1295069"></a>

## ULevelStreaming::GetLoadedLevelPackageName

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 729 · prototype

```
FName ULevelStreaming::GetLoadedLevelPackageName() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331992)

Комментарий исходника

```
@return Name of the level package that is currently loaded.
```

<a id="sym-1295070"></a>

## ULevelStreaming::GetLODPackageName

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 741 · prototype

```
FName ULevelStreaming::GetLODPackageName() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331969)

Комментарий исходника

```
@return Name of the LOD level package used for loading.
```

<a id="sym-1295071"></a>

## ULevelStreaming::GetLODPackageNameToLoad

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 744 · prototype

```
FName ULevelStreaming::GetLODPackageNameToLoad() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331970)

Комментарий исходника

```
@return Name of the LOD package on disk to load to the new package named PackageName, Name_None otherwise
```

<a id="sym-1295072"></a>

## ULevelStreaming::DiscardPendingUnloadLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 747 · prototype

```
void ULevelStreaming::DiscardPendingUnloadLevel(UWorld * PersistentWorld)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331976)

Комментарий исходника

```
Hide and queue for unloading previously used level
```

<a id="sym-1295073"></a>

## ULevelStreaming::AsyncLevelLoadComplete

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 754 · prototype

```
void ULevelStreaming::AsyncLevelLoadComplete(const FName & PackageName,UPackage * LevelPackage,EAsyncLoadingResult::Type Result)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331982)

Комментарий исходника

```
Handler for level async loading completion 

@param LevelPackage	Loaded level package
```

<a id="sym-1295074"></a>

## ULevelStreaming::IsConcernedByNetVisibilityTransactionAck

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 773 · prototype

```
bool ULevelStreaming::IsConcernedByNetVisibilityTransactionAck() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331953)

Комментарий исходника

```
Whether streaming level is concerned by net visibility transactions
```

<a id="sym-1295075"></a>

## ULevelStreaming::ServerUpdateLevelVisibility

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 776 · prototype

```
void ULevelStreaming::ServerUpdateLevelVisibility(bool bIsVisible,bool bTryMakeVisible=false,FNetLevelVisibilityTransactionId TransactionId=FNetLevelVisibilityTransactionId ())
```

[Разбор связанной реализации](symbols-1332.md#sym-1331955)

Комментарий исходника

```
Helper method that updates server level visibility for each player controller of streaming level world
```

<a id="sym-1295076"></a>

## FAckNetVisibilityTransaction::Call

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 786 · function

```
void FAckNetVisibilityTransaction::Call(ULevelStreaming * StreamingLevel,FNetLevelVisibilityTransactionId TransactionId,bool bClientAckCanMakeVisibleResponse)
```

Передаёт управление StreamingLevel->AckNetVisibilityTransaction с аргументами TransactionId, bClientAckCanMakeVisibleResponse. Сам вызов записан как отдельная инструкция.

AST · строки 786–789

```
788 Вызывает StreamingLevel->AckNetVisibilityTransaction(TransactionId, bClientAckCanMakeVisibleResponse)
```

<a id="sym-1295077"></a>

## FStreamingLevelPrivateAccessor::SetLoadedLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 798 · function

```
void FStreamingLevelPrivateAccessor::SetLoadedLevel(ULevelStreaming * StreamingLevel,ULevel * Level)
```

Передаёт управление StreamingLevel->SetLoadedLevel с аргументами Level. Сам вызов записан как отдельная инструкция.

AST · строки 798–798

```
798 Вызывает StreamingLevel->SetLoadedLevel(Level)
```

<a id="sym-1295078"></a>

## FStreamingLevelPrivateAccessor::RequestLevel

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 800 · function

```
bool FStreamingLevelPrivateAccessor::RequestLevel(ULevelStreaming * StreamingLevel,UWorld * PersistentWorld,bool bAllowLevelLoadRequests,ULevelStreaming::EReqLevelBlock BlockPolicy)
```

Возвращает результат StreamingLevel->RequestLevel с аргументами PersistentWorld, bAllowLevelLoadRequests, BlockPolicy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–800

```
800 Возвращает StreamingLevel->RequestLevel(PersistentWorld, bAllowLevelLoadRequests, BlockPolicy)
```

<a id="sym-1295079"></a>

## FStreamingLevelPrivateAccessor::OnLevelAdded

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 802 · function

```
void FStreamingLevelPrivateAccessor::OnLevelAdded(ULevelStreaming * StreamingLevel)
```

Передаёт управление StreamingLevel->OnLevelAdded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 802–802

```
802 Вызывает StreamingLevel->OnLevelAdded()
```

<a id="sym-1295080"></a>

## FStreamingLevelPrivateAccessor::OnLevelRemoved

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 804 · function

```
void FStreamingLevelPrivateAccessor::OnLevelRemoved(ULevelStreaming * StreamingLevel)
```

Передаёт управление StreamingLevel->OnLevelRemoved без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 804–804

```
804 Вызывает StreamingLevel->OnLevelRemoved()
```

<a id="sym-1295081"></a>

## FStreamingLevelPrivateAccessor::UpdateTargetState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 806 · function

```
bool FStreamingLevelPrivateAccessor::UpdateTargetState(ULevelStreaming * StreamingLevel)
```

Возвращает результат StreamingLevel->UpdateTargetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает StreamingLevel->UpdateTargetState()
```

<a id="sym-1295082"></a>

## FStreamingLevelPrivateAccessor::UpdateStreamingState

Source/Runtime/Engine/Classes/Engine/LevelStreaming.h, строка 808 · function

```
void FStreamingLevelPrivateAccessor::UpdateStreamingState(ULevelStreaming * StreamingLevel,bool & bOutUpdateAgain,bool & bOutRedetermineTarget,const TOptional<const UE::FTimeout> & InExternalTimeout)
```

Передаёт управление StreamingLevel->UpdateStreamingState с аргументами bOutUpdateAgain, bOutRedetermineTarget, InExternalTimeout. Сам вызов записан как отдельная инструкция.

AST · строки 808–808

```
808 Вызывает StreamingLevel->UpdateStreamingState(bOutUpdateAgain, bOutRedetermineTarget, InExternalTimeout)
```

<a id="sym-1295083"></a>

## ULevelStreamingAlwaysLoaded::GetPrestreamPackages

Source/Runtime/Engine/Classes/Engine/LevelStreamingAlwaysLoaded.h, строка 23 · prototype

```
void ULevelStreamingAlwaysLoaded::GetPrestreamPackages(TArray<UObject * > & OutPrestream)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332028)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1295084"></a>

## ULevelStreamingAlwaysLoaded::ShouldBeLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreamingAlwaysLoaded.h, строка 27 · function

```
bool ULevelStreamingAlwaysLoaded::ShouldBeLoaded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1295085"></a>

## ULevelStreamingAlwaysLoaded::ShouldBeAlwaysLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreamingAlwaysLoaded.h, строка 28 · function

```
bool ULevelStreamingAlwaysLoaded::ShouldBeAlwaysLoaded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-1295086"></a>

## ULevelStreamingDynamic::FLoadLevelInstanceParams::FLoadLevelInstanceParams

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 34 · function

```
ULevelStreamingDynamic::FLoadLevelInstanceParams::FLoadLevelInstanceParams(UWorld * InWorld,const FString & InLongPackageName,FTransform InLevelTransform)
```

AST · строки 34–38

```
35 Инициализирует — : World(InWorld) , LongPackageName(FPackageName::ObjectPathToPackageName(InLongPackageName)) , LevelTransform(InLevelTransform)
38 Пустое тело функции.
```

<a id="sym-1295087"></a>

## ULevelStreamingDynamic::LoadLevelInstance

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 89 · prototype

```
ULevelStreamingDynamic * ULevelStreamingDynamic::LoadLevelInstance(UObject * WorldContextObject,FString LevelName,FVector Location,FRotator Rotation,bool & bOutSuccess,const FString & OptionalLevelNameOverride=TEXT (""),TSubclassOf<ULevelStreamingDynamic> OptionalLevelStreamingClass={},bool bLoadAsTempPackage=false)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332020)

Комментарий исходника

```
Stream in a level with a specific location and rotation. You can create multiple instances of the same level!

The level to be loaded does not have to be in the persistent map's Levels list, however to ensure that the .umap does get
packaged, please be sure to include the .umap in your Packaging Settings:

  Project Settings -> Packaging -> List of Maps to Include in a Packaged Build (you may have to show advanced or type in filter)

@param LevelName - Level package name to load, ex: /Game/Maps/MyMapName, specifying short name like MyMapName will force very slow search on disk
@param Location - World space location where the level should be spawned
@param Rotation - World space rotation for rotating the entire level
@param bOutSuccess - Whether operation was successful (map was found and added to the sub-levels list)
@param OptionalLevelNameOverride - If set, the loaded level package have this name, which is used by other functions like UnloadStreamLevel. Note this is necessary for server and client networking because the level must have the same name on both.
@param OptionalLevelStreamingClass - If set, the level streaming class will be used instead of ULevelStreamingDynamic
@param bLoadAsTempPackage - If set, package path is prefixed by /Temp
@return Streaming level object for a level instance
```

<a id="sym-1295088"></a>

## ULevelStreamingDynamic::LoadLevelInstanceBySoftObjectPtr

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 92 · prototype

```
ULevelStreamingDynamic * ULevelStreamingDynamic::LoadLevelInstanceBySoftObjectPtr(UObject * WorldContextObject,TSoftObjectPtr<UWorld> Level,FVector Location,FRotator Rotation,bool & bOutSuccess,const FString & OptionalLevelNameOverride=TEXT (""),TSubclassOf<ULevelStreamingDynamic> OptionalLevelStreamingClass={},bool bLoadAsTempPackage=false)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332021)

<a id="sym-1295089"></a>

## ULevelStreamingDynamic::LoadLevelInstanceBySoftObjectPtr

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 94 · prototype

```
ULevelStreamingDynamic * ULevelStreamingDynamic::LoadLevelInstanceBySoftObjectPtr(UObject * WorldContextObject,TSoftObjectPtr<UWorld> Level,const FTransform LevelTransform,bool & bOutSuccess,const FString & OptionalLevelNameOverride=TEXT (""),TSubclassOf<ULevelStreamingDynamic> OptionalLevelStreamingClass={},bool bLoadAsTempPackage=false)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332022)

<a id="sym-1295090"></a>

## ULevelStreamingDynamic::LoadLevelInstance

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 96 · prototype

```
ULevelStreamingDynamic * ULevelStreamingDynamic::LoadLevelInstance(const FLoadLevelInstanceParams & Params,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332023)

<a id="sym-1295091"></a>

## ULevelStreamingDynamic::GetLevelInstancePackageName

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 98 · prototype

```
FString ULevelStreamingDynamic::GetLevelInstancePackageName(const FLoadLevelInstanceParams & Params)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332026)

<a id="sym-1295092"></a>

## ULevelStreamingDynamic::PostLoad

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 101 · prototype

```
void ULevelStreamingDynamic::PostLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332018)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1295093"></a>

## ULevelStreamingDynamic::ShouldBeLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 105 · function

```
bool ULevelStreamingDynamic::ShouldBeLoaded() const
```

AST · строки 105–105

```
105 Возвращает bShouldBeLoaded
```

<a id="sym-1295094"></a>

## ULevelStreamingDynamic::SetShouldBeLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 108 · prototype

```
void ULevelStreamingDynamic::SetShouldBeLoaded(bool bShouldBeLoaded)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332019)

<a id="sym-1295095"></a>

## ULevelStreamingDynamic::LoadLevelInstance_Internal

Source/Runtime/Engine/Classes/Engine/LevelStreamingDynamic.h, строка 115 · prototype

```
ULevelStreamingDynamic * ULevelStreamingDynamic::LoadLevelInstance_Internal(const FLoadLevelInstanceParams & Params,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332024)

<a id="sym-1295096"></a>

## FLevelStreamingGCHelper::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 18 · prototype

```
FLevelStreamingGCHelper::DECLARE_MULTICAST_DELEGATE(FOnGCStreamedOutLevelsEvent)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGCStreamedOutLevelsEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1295097"></a>

## FLevelStreamingGCHelper::AddGarbageCollectorCallback

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 24 · prototype

```
void FLevelStreamingGCHelper::AddGarbageCollectorCallback()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332029)

Комментарий исходника

```
Register with the garbage collector to receive callbacks pre and post garbage collection
```

<a id="sym-1295098"></a>

## FLevelStreamingGCHelper::RequestUnload

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 31 · prototype

```
void FLevelStreamingGCHelper::RequestUnload(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332031)

Комментарий исходника

```
Request to be unloaded.

@param InLevel	Level that should be unloaded
```

<a id="sym-1295099"></a>

## FLevelStreamingGCHelper::CancelUnloadRequest

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 36 · prototype

```
void FLevelStreamingGCHelper::CancelUnloadRequest(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332033)

Комментарий исходника

```
Cancel any pending unload requests for passed in Level.
```

<a id="sym-1295100"></a>

## FLevelStreamingGCHelper::GetNumLevelsPendingPurge

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 41 · prototype

```
int32 FLevelStreamingGCHelper::GetNumLevelsPendingPurge()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332041)

Комментарий исходника

```
@return	The number of levels pending a purge by the garbage collector
```

<a id="sym-1295101"></a>

## FLevelStreamingGCHelper::GetNumActorsPendingPurge

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 46 · prototype

```
int32 FLevelStreamingGCHelper::GetNumActorsPendingPurge()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332042)

Комментарий исходника

```
@return	The number of actors (from levels) pending a purge by the garbage collector
```

<a id="sym-1295102"></a>

## FLevelStreamingGCHelper::TrashPackage

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 52 · prototype

```
void FLevelStreamingGCHelper::TrashPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332043)

Комментарий исходника

```
Trash a package, making sure it will be reloaded if needed again by level streaming
```

<a id="sym-1295103"></a>

## FLevelStreamingGCHelper::EnableForCommandlet

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 57 · prototype

```
void FLevelStreamingGCHelper::EnableForCommandlet()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332030)

Комментарий исходника

```
Allows FLevelStreamingGCHelper to be used in a commandlet.
```

<a id="sym-1295104"></a>

## FLevelStreamingGCHelper::PrepareStreamedOutLevelsForGC

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 61 · prototype

```
void FLevelStreamingGCHelper::PrepareStreamedOutLevelsForGC()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332036)

Комментарий исходника

```
Prepares levels that are marked for unload for the next GC call by marking their actors and components as garbage.
```

<a id="sym-1295105"></a>

## FLevelStreamingGCHelper::VerifyLevelsGotRemovedByGC

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 64 · prototype

```
void FLevelStreamingGCHelper::VerifyLevelsGotRemovedByGC()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332040)

Комментарий исходника

```
Verify that the level packages are no longer around.
```

<a id="sym-1295106"></a>

## FLevelStreamingGCHelper::OnPreGarbageCollect

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 67 · prototype

```
void FLevelStreamingGCHelper::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332035)

Комментарий исходника

```
Called before garbage collect.
```

<a id="sym-1295107"></a>

## FLevelStreamingGCHelper::OnWorldTickEnd

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 70 · prototype

```
void FLevelStreamingGCHelper::OnWorldTickEnd(UWorld * InWorld,ELevelTick InTickType,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332034)

Комментарий исходника

```
Called at the end of a world tick.
```

<a id="sym-1295108"></a>

## FLevelStreamingGCHelper::PrepareStreamedOutLevelForGC

Source/Runtime/Engine/Classes/Engine/LevelStreamingGCHelper.h, строка 73 · prototype

```
void FLevelStreamingGCHelper::PrepareStreamedOutLevelForGC(ULevel * Level)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332037)

Комментарий исходника

```
Prepares a level that is marked for unload for the next GC call by marking its actors and components as garbage.
```

<a id="sym-1295109"></a>

## ULevelStreamingPersistent::ShouldBeLoaded

Source/Runtime/Engine/Classes/Engine/LevelStreamingPersistent.h, строка 24 · function

```
bool ULevelStreamingPersistent::ShouldBeLoaded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-1295110"></a>

## ULevelStreamingPersistent::ShouldBeVisible

Source/Runtime/Engine/Classes/Engine/LevelStreamingPersistent.h, строка 28 · function

```
bool ULevelStreamingPersistent::ShouldBeVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-1295111"></a>

## ALevelStreamingVolume::PostLoad

Source/Runtime/Engine/Classes/Engine/LevelStreamingVolume.h, строка 54 · prototype

```
void ALevelStreamingVolume::PostLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332045)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1295112"></a>

## ALevelStreamingVolume::CheckForErrors

Source/Runtime/Engine/Classes/Engine/LevelStreamingVolume.h, строка 59 · prototype

```
void ALevelStreamingVolume::CheckForErrors()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326878)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1295113"></a>

## ALevelStreamingVolume::UpdateStreamingLevelsRefs

Source/Runtime/Engine/Classes/Engine/LevelStreamingVolume.h, строка 63 · prototype

```
void ALevelStreamingVolume::UpdateStreamingLevelsRefs()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332046)

Комментарий исходника

```
Updates list of streaming levels that are referenced by this streaming volume
```

<a id="sym-1295114"></a>

## ALight::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Engine/Light.h, строка 23 · prototype

```
void ALight::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332178)

<a id="sym-1295115"></a>

## ALight::OnRep_bEnabled

Source/Runtime/Engine/Classes/Engine/Light.h, строка 31 · prototype

```
void ALight::OnRep_bEnabled()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332179)

Комментарий исходника

```
Replication Notification Callbacks
```

<a id="sym-1295116"></a>

## ALight::SetMobility

Source/Runtime/Engine/Classes/Engine/Light.h, строка 34 · prototype

```
void ALight::SetMobility(EComponentMobility::Type InMobility)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332180)

Комментарий исходника

```
Function to change mobility type of light
```

<a id="sym-1295117"></a>

## ALight::SetEnabled

Source/Runtime/Engine/Classes/Engine/Light.h, строка 38 · prototype

```
void ALight::SetEnabled(bool bSetEnabled)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332181)

Комментарий исходника

```
BEGIN DEPRECATED (use component functions now in level script)
```

<a id="sym-1295118"></a>

## ALight::IsEnabled

Source/Runtime/Engine/Classes/Engine/Light.h, строка 40 · prototype

```
bool ALight::IsEnabled() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332182)

<a id="sym-1295119"></a>

## ALight::ToggleEnabled

Source/Runtime/Engine/Classes/Engine/Light.h, строка 42 · prototype

```
void ALight::ToggleEnabled()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332183)

<a id="sym-1295120"></a>

## ALight::SetBrightness

Source/Runtime/Engine/Classes/Engine/Light.h, строка 44 · prototype

```
void ALight::SetBrightness(float NewBrightness)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332184)

<a id="sym-1295121"></a>

## ALight::GetBrightness

Source/Runtime/Engine/Classes/Engine/Light.h, строка 46 · prototype

```
float ALight::GetBrightness() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332185)

<a id="sym-1295122"></a>

## ALight::SetLightColor

Source/Runtime/Engine/Classes/Engine/Light.h, строка 48 · prototype

```
void ALight::SetLightColor(FLinearColor NewLightColor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332186)

<a id="sym-1295123"></a>

## ALight::GetLightColor

Source/Runtime/Engine/Classes/Engine/Light.h, строка 50 · prototype

```
FLinearColor ALight::GetLightColor() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332187)

<a id="sym-1295124"></a>

## ALight::SetLightFunctionMaterial

Source/Runtime/Engine/Classes/Engine/Light.h, строка 52 · prototype

```
void ALight::SetLightFunctionMaterial(UMaterialInterface * NewLightFunctionMaterial)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332188)

<a id="sym-1295125"></a>

## ALight::SetLightFunctionScale

Source/Runtime/Engine/Classes/Engine/Light.h, строка 54 · prototype

```
void ALight::SetLightFunctionScale(FVector NewLightFunctionScale)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332189)

<a id="sym-1295126"></a>

## ALight::SetLightFunctionFadeDistance

Source/Runtime/Engine/Classes/Engine/Light.h, строка 56 · prototype

```
void ALight::SetLightFunctionFadeDistance(float NewLightFunctionFadeDistance)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332190)

<a id="sym-1295127"></a>

## ALight::SetCastShadows

Source/Runtime/Engine/Classes/Engine/Light.h, строка 58 · prototype

```
void ALight::SetCastShadows(bool bNewValue)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332191)

<a id="sym-1295128"></a>

## ALight::SetAffectTranslucentLighting

Source/Runtime/Engine/Classes/Engine/Light.h, строка 60 · prototype

```
void ALight::SetAffectTranslucentLighting(bool bNewValue)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332192)

<a id="sym-1295129"></a>

## ALight::PostLoad

Source/Runtime/Engine/Classes/Engine/Light.h, строка 65 · prototype

```
void ALight::PostLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332193)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1295130"></a>

## ALight::CheckForErrors

Source/Runtime/Engine/Classes/Engine/Light.h, строка 70 · prototype

```
void ALight::CheckForErrors()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326877)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1295131"></a>

## ALight::IsToggleable

Source/Runtime/Engine/Classes/Engine/Light.h, строка 77 · prototype

```
bool ALight::IsToggleable() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332205)

Комментарий исходника

```
Return whether the light supports being toggled off and on on-the-fly.
```

<a id="sym-1295132"></a>

## ALight::Destroyed

Source/Runtime/Engine/Classes/Engine/Light.h, строка 80 · prototype

```
void ALight::Destroyed()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332177)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1295133"></a>

## ALight::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/Engine/Light.h, строка 81 · function

```
bool ALight::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-1295134"></a>

## ALight::GetLightComponent

Source/Runtime/Engine/Classes/Engine/Light.h, строка 85 · function

```
class:ULightComponent * ALight::GetLightComponent() const
```

AST · строки 85–85

```
85 Возвращает LightComponent
```

<a id="sym-1295135"></a>

## ULightMapTexture2D::Serialize

Source/Runtime/Engine/Classes/Engine/LightMapTexture2D.h, строка 29 · prototype

```
void ULightMapTexture2D::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332214)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1295136"></a>

## ULightMapTexture2D::GetDesc

Source/Runtime/Engine/Classes/Engine/LightMapTexture2D.h, строка 30 · prototype

```
FString ULightMapTexture2D::GetDesc()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332215)

<a id="sym-1295137"></a>

## ALocalFogVolume::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/Engine/LocalFogVolume.h, строка 22 · function

```
bool ALocalFogVolume::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1295138"></a>

## ALocalFogVolume::GetComponent

Source/Runtime/Engine/Classes/Engine/LocalFogVolume.h, строка 32 · function

```
ULocalFogVolumeComponent * ALocalFogVolume::GetComponent() const
```

AST · строки 32–32

```
32 Возвращает LocalFogVolumeVolume
```

<a id="sym-1295139"></a>

## ALocalFogVolume::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Classes/Engine/LocalFogVolume.h, строка 36 · function

```
bool ALocalFogVolume::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1295140"></a>

## FLocalPlayerContext::FLocalPlayerContext

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 42 · prototype

```
FLocalPlayerContext::FLocalPlayerContext()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332460)

<a id="sym-1295141"></a>

## FLocalPlayerContext::FLocalPlayerContext

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 43 · prototype

```
FLocalPlayerContext::FLocalPlayerContext(const class ULocalPlayer * InLocalPlayer,UWorld * InWorld=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332461)

<a id="sym-1295142"></a>

## FLocalPlayerContext::FLocalPlayerContext

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 44 · prototype

```
FLocalPlayerContext::FLocalPlayerContext(const class APlayerController * InPlayerController)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332462)

<a id="sym-1295143"></a>

## FLocalPlayerContext::IsValid

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 47 · prototype

```
bool FLocalPlayerContext::IsValid() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332463)

Комментарий исходника

```
Is this context initialized and still valid?
```

<a id="sym-1295144"></a>

## FLocalPlayerContext::IsInitialized

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 50 · prototype

```
bool FLocalPlayerContext::IsInitialized() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332464)

Комментарий исходника

```
Is this context initialized
```

<a id="sym-1295145"></a>

## FLocalPlayerContext::IsFromLocalPlayer

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 54 · prototype

```
bool FLocalPlayerContext::IsFromLocalPlayer(const AActor * ActorToTest) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332475)

Комментарий исходника

```
This function tests if the given Actor is connected to the Local Player in any way. 
It tests against the APlayerController, APlayerState, and APawn.
```

<a id="sym-1295146"></a>

## FLocalPlayerContext::GetWorld

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 57 · prototype

```
UWorld * FLocalPlayerContext::GetWorld() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332465)

Комментарий исходника

```
Returns the world context.
```

<a id="sym-1295147"></a>

## FLocalPlayerContext::GetGameInstance

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 60 · prototype

```
UGameInstance * FLocalPlayerContext::GetGameInstance() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332466)

Комментарий исходника

```
Returns the game instance
```

<a id="sym-1295148"></a>

## FLocalPlayerContext::GetLocalPlayer

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 63 · prototype

```
class:ULocalPlayer * FLocalPlayerContext::GetLocalPlayer() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332467)

Комментарий исходника

```
Returns the local player.
```

<a id="sym-1295149"></a>

## FLocalPlayerContext::GetPlayerController

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 66 · prototype

```
class:APlayerController * FLocalPlayerContext::GetPlayerController() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332468)

Комментарий исходника

```
Returns the player controller.
```

<a id="sym-1295150"></a>

## FLocalPlayerContext::GetPlayerController

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 70 · function

```
T * FLocalPlayerContext::GetPlayerController(bool bCastChecked=false) const
```

AST · строки 70–80

```
72 Если (bCastChecked)
74   Возвращает CastChecked<T>(GetPlayerController(), ECastCheckedType::NullAllowed)
76 Иначе
78   Возвращает Cast<T>(GetPlayerController())
```

<a id="sym-1295151"></a>

## FLocalPlayerContext::GetGameState

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 83 · prototype

```
class:AGameStateBase * FLocalPlayerContext::GetGameState() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332469)

Комментарий исходника

```
Getter for the Game State Base
```

<a id="sym-1295152"></a>

## FLocalPlayerContext::GetGameState

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 87 · function

```
T * FLocalPlayerContext::GetGameState(bool bCastChecked=false) const
```

AST · строки 87–97

```
89 Если (bCastChecked)
91   Возвращает CastChecked<T>(GetGameState(), ECastCheckedType::NullAllowed)
93 Иначе
95   Возвращает Cast<T>(GetGameState())
```

<a id="sym-1295153"></a>

## FLocalPlayerContext::GetPlayerState

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 100 · prototype

```
class:APlayerState * FLocalPlayerContext::GetPlayerState() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332470)

Комментарий исходника

```
Getter for the Player State
```

<a id="sym-1295154"></a>

## FLocalPlayerContext::GetPlayerState

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 104 · function

```
T * FLocalPlayerContext::GetPlayerState(bool bCastChecked=false) const
```

AST · строки 104–114

```
106 Если (bCastChecked)
108   Возвращает CastChecked<T>(GetPlayerState(), ECastCheckedType::NullAllowed)
110 Иначе
112   Возвращает Cast<T>(GetPlayerState())
```

<a id="sym-1295155"></a>

## FLocalPlayerContext::GetHUD

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 117 · prototype

```
class:AHUD * FLocalPlayerContext::GetHUD() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332471)

Комментарий исходника

```
Getter for this player's HUD
```

<a id="sym-1295156"></a>

## FLocalPlayerContext::GetHUD

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 121 · function

```
T * FLocalPlayerContext::GetHUD(bool bCastChecked=false) const
```

AST · строки 121–131

```
123 Если (bCastChecked)
125   Возвращает CastChecked<T>(GetHUD(), ECastCheckedType::NullAllowed)
127 Иначе
129   Возвращает Cast<T>(GetHUD())
```

<a id="sym-1295157"></a>

## FLocalPlayerContext::GetPawn

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 134 · prototype

```
class:APawn * FLocalPlayerContext::GetPawn() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332472)

Комментарий исходника

```
Getter for the base pawn of this player
```

<a id="sym-1295158"></a>

## FLocalPlayerContext::GetPawn

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 138 · function

```
T * FLocalPlayerContext::GetPawn(bool bCastChecked=false) const
```

AST · строки 138–148

```
140 Если (bCastChecked)
142   Возвращает CastChecked<T>(GetPawn(), ECastCheckedType::NullAllowed)
144 Иначе
146   Возвращает Cast<T>(GetPawn())
```

<a id="sym-1295159"></a>

## FLocalPlayerContext::SetLocalPlayer

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 153 · prototype

```
void FLocalPlayerContext::SetLocalPlayer(const class ULocalPlayer * InLocalPlayer)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332473)

Комментарий исходника

```
Set the local player.
```

<a id="sym-1295160"></a>

## FLocalPlayerContext::SetPlayerController

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 156 · prototype

```
void FLocalPlayerContext::SetPlayerController(const class APlayerController * InPlayerController)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332474)

Комментарий исходника

```
Set the local player via a player controller.
```

<a id="sym-1295161"></a>

## ULocalPlayer::ULocalPlayer

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 176 · prototype

```
ULocalPlayer::ULocalPlayer(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332477)

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for hot-reload purposes.
```

<a id="sym-1295162"></a>

## ULocalPlayer::GetViewportClient

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 186 · prototype

```
UScriptViewportClient * ULocalPlayer::GetViewportClient() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332478)

Комментарий исходника

```
The primary viewport containing this player's view (different from ViewportClient if override is set).
```

<a id="sym-1295163"></a>

## ULocalPlayer::OverrideViewportClient

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 189 · prototype

```
void ULocalPlayer::OverrideViewportClient(class UScriptViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332479)

Комментарий исходника

```
Declares that a different viewport client will render this player.  Pass nullptr to render in the primary viewport.
```

<a id="sym-1295164"></a>

## ULocalPlayer::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 212 · prototype

```
ULocalPlayer::DECLARE_EVENT_TwoParams(ULocalPlayer,FOnControllerIdChanged,int32,int32)
```

Явное объявление · строки 212–212

```
Объявляет событие. Аргументы объявления — (ULocalPlayer,FOnControllerIdChanged,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1295165"></a>

## ULocalPlayer::OnControllerIdChanged

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 213 · function

```
FOnControllerIdChanged & ULocalPlayer::OnControllerIdChanged() const
```

Границы Ctags · строки 213–213

```
213 Возвращает OnControllerIdChangedEvent
```

<a id="sym-1295166"></a>

## ULocalPlayer::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 216 · prototype

```
ULocalPlayer::DECLARE_EVENT_TwoParams(ULocalPlayer,FOnPlatformUserIdChanged,FPlatformUserId,FPlatformUserId)
```

Явное объявление · строки 216–216

```
Объявляет событие. Аргументы объявления — (ULocalPlayer,FOnPlatformUserIdChanged,FPlatformUserId,FPlatformUserId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1295167"></a>

## ULocalPlayer::OnPlatformUserIdChanged

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 217 · function

```
FOnPlatformUserIdChanged & ULocalPlayer::OnPlatformUserIdChanged()
```

Границы Ctags · строки 217–217

```
217 Возвращает OnPlatformUserIdChangedEvent
```

<a id="sym-1295168"></a>

## ULocalPlayer::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 220 · prototype

```
ULocalPlayer::DECLARE_EVENT_OneParam(ULocalPlayer,FOnPlayerControllerChanged,APlayerController *)
```

Явное объявление · строки 220–220

```
Объявляет событие. Аргументы объявления — (ULocalPlayer,FOnPlayerControllerChanged,APlayerController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1295169"></a>

## ULocalPlayer::OnPlayerControllerChanged

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 221 · function

```
FOnPlayerControllerChanged & ULocalPlayer::OnPlayerControllerChanged()
```

Границы Ctags · строки 221–221

```
221 Возвращает OnPlayerControllerChangedEvent
```

<a id="sym-1295170"></a>

## ULocalPlayer::SetConnectionIdentifier

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 242 · prototype

```
void ULocalPlayer::SetConnectionIdentifier(const int32 Id)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332540)

Комментарий исходника

```
Set the connection identifier for this local user. 

The connection identifier is a unique identifier for this local user on a client and is used to 
associate the local player that began a connection handshake with a player controller replicated
to the client when the connection handshake is complete.

Only set this if you are connecting to a game server outside of the normal connection flow in the 
engine (e.g. you are sending NMT_Join manually to initiate a connection).

This is the expected flow for how the connection identifier should be used:
* (Client) Set the connection identifier before sending NMT_Join, NMT_JoinSplit, NMT_JoinNoPawnSplit or NMT_JoinNoPawn.
	* (Client) The connection identifier is sent with the join message as a URL argument.
* (Server) Set the connection identifier on the player controller spawned on the game server.
* (Client) Match the player controller connection identifier to the correct local user connection identifier.
```

<a id="sym-1295171"></a>

## ULocalPlayer::GetConnectionIdentifier

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 245 · prototype

```
int32 ULocalPlayer::GetConnectionIdentifier() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332541)

Комментарий исходника

```
Get the client connection identifier for this local user.
```

<a id="sym-1295172"></a>

## ULocalPlayer::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 274 · prototype

```
void ULocalPlayer::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332537)

Комментарий исходника

```
UObject interface
```

<a id="sym-1295173"></a>

## ULocalPlayer::ReceivedPlayerController

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 278 · prototype

```
void ULocalPlayer::ReceivedPlayerController(APlayerController * NewController)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332499)

Комментарий исходника

```
Begin UPlayer interface
```

<a id="sym-1295174"></a>

## ULocalPlayer::Exec

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 284 · prototype

```
bool ULocalPlayer::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332519)

<a id="sym-1295175"></a>

## ULocalPlayer::Exec_Editor

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 287 · prototype

```
bool ULocalPlayer::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332520)

<a id="sym-1295176"></a>

## ULocalPlayer::HandleDNCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 295 · prototype

```
bool ULocalPlayer::HandleDNCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332508)

<a id="sym-1295177"></a>

## ULocalPlayer::HandleExitCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 296 · prototype

```
bool ULocalPlayer::HandleExitCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332509)

<a id="sym-1295178"></a>

## ULocalPlayer::HandleListMoveBodyCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 297 · prototype

```
bool ULocalPlayer::HandleListMoveBodyCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332510)

<a id="sym-1295179"></a>

## ULocalPlayer::HandleListAwakeBodiesCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 298 · prototype

```
bool ULocalPlayer::HandleListAwakeBodiesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332511)

<a id="sym-1295180"></a>

## ULocalPlayer::HandleListSimBodiesCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 299 · prototype

```
bool ULocalPlayer::HandleListSimBodiesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332512)

<a id="sym-1295181"></a>

## ULocalPlayer::HandleMoveComponentTimesCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 300 · prototype

```
bool ULocalPlayer::HandleMoveComponentTimesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332513)

<a id="sym-1295182"></a>

## ULocalPlayer::HandleListSkelMeshesCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 301 · prototype

```
bool ULocalPlayer::HandleListSkelMeshesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332514)

<a id="sym-1295183"></a>

## ULocalPlayer::HandleListPawnComponentsCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 302 · prototype

```
bool ULocalPlayer::HandleListPawnComponentsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332515)

<a id="sym-1295184"></a>

## ULocalPlayer::HandleExecCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 303 · prototype

```
bool ULocalPlayer::HandleExecCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332516)

<a id="sym-1295185"></a>

## ULocalPlayer::HandleToggleDrawEventsCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 304 · prototype

```
bool ULocalPlayer::HandleToggleDrawEventsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332517)

<a id="sym-1295186"></a>

## ULocalPlayer::HandleToggleStreamingVolumesCommand

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 305 · prototype

```
bool ULocalPlayer::HandleToggleStreamingVolumesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332518)

<a id="sym-1295187"></a>

## ULocalPlayer::GetViewPoint

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 312 · prototype

```
void ULocalPlayer::GetViewPoint(FMinimalViewInfo & OutViewInfo) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332498)

Комментарий исходника

```
Retrieve the viewpoint of this player.
@param OutViewInfo - Upon return contains the view information for the player.
```

<a id="sym-1295188"></a>

## ULocalPlayer::ExecMacro

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 315 · prototype

```
void ULocalPlayer::ExecMacro(const TCHAR * Filename,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332521)

Комментарий исходника

```
@todo document
```

<a id="sym-1295189"></a>

## ULocalPlayer::GetSlateOperations

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 325 · function

```
FReply & ULocalPlayer::GetSlateOperations()
```

Границы Ctags · строки 325–325

```
325 Возвращает SlateOperations
```

<a id="sym-1295190"></a>

## ULocalPlayer::GetSlateOperations

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 326 · function

```
const FReply & ULocalPlayer::GetSlateOperations() const
```

Границы Ctags · строки 326–326

```
326 Возвращает SlateOperations
```

<a id="sym-1295191"></a>

## ULocalPlayer::GetSlateUser

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 329 · prototype

```
TSharedPtr<FSlateUser> ULocalPlayer::GetSlateUser()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332532)

Комментарий исходника

```
Get the SlateUser that this LocalPlayer corresponds to
```

<a id="sym-1295192"></a>

## ULocalPlayer::GetSlateUser

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 330 · prototype

```
TSharedPtr<const FSlateUser> ULocalPlayer::GetSlateUser() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332533)

<a id="sym-1295193"></a>

## ULocalPlayer::GetWorld

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 337 · prototype

```
UWorld * ULocalPlayer::GetWorld() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332534)

Комментарий исходника

```
Get the world the players actor belongs to

@return  Returns the world of the LocalPlayer's PlayerController. NULL if the LocalPlayer does not have a PlayerController
```

<a id="sym-1295194"></a>

## ULocalPlayer::GetGameInstance

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 344 · prototype

```
UGameInstance * ULocalPlayer::GetGameInstance() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332535)

Комментарий исходника

```
Get the game instance associated with this local player

@return GameInstance related to local player
```

<a id="sym-1295195"></a>

## ULocalPlayer::GetIndexInGameInstance

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 351 · prototype

```
int32 ULocalPlayer::GetIndexInGameInstance() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332536)

Комментарий исходника

```
Returns the index of this player in the Game instances local players array

@return Index in array, will be >= 0 if this is a fully registered player
```

<a id="sym-1295196"></a>

## ULocalPlayer::GetSubsystemBase

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 356 · function

```
ULocalPlayerSubsystem * ULocalPlayer::GetSubsystemBase(TSubclassOf<ULocalPlayerSubsystem> SubsystemClass) const
```

AST · строки 356–359

```
358 Возвращает SubsystemCollection.GetSubsystem<ULocalPlayerSubsystem>(SubsystemClass)
```

<a id="sym-1295197"></a>

## ULocalPlayer::GetSubsystem

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 365 · function

```
TSubsystemClass * ULocalPlayer::GetSubsystem() const
```

AST · строки 365–368

```
367 Возвращает SubsystemCollection.GetSubsystem<TSubsystemClass>(TSubsystemClass::StaticClass())
```

<a id="sym-1295198"></a>

## ULocalPlayer::GetSubsystem

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 375 · function

```
TSubsystemClass * ULocalPlayer::GetSubsystem(const ULocalPlayer * LocalPlayer)
```

AST · строки 375–382

```
377 Если (LocalPlayer)
379   Возвращает LocalPlayer->GetSubsystem<TSubsystemClass>()
381 Возвращает nullptr
```

<a id="sym-1295199"></a>

## ULocalPlayer::GetSubsystemFromController

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 389 · function

```
TSubsystemClass * ULocalPlayer::GetSubsystemFromController(const APlayerController * PC)
```

Границы Ctags · строки 389–397

```
391 Если (PC)
393   Объявляет — const ULocalPlayer* LocalPlayer = PC->GetLocalPlayer();
394   Возвращает LocalPlayer ? LocalPlayer->GetSubsystem<TSubsystemClass>() : nullptr
396 Возвращает nullptr
```

<a id="sym-1295200"></a>

## ULocalPlayer::GetSubsystemArrayCopy

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 403 · function

```
TArray<TSubsystemClass * > ULocalPlayer::GetSubsystemArrayCopy() const
```

AST · строки 403–406

```
405 Возвращает SubsystemCollection.GetSubsystemArrayCopy<TSubsystemClass>(TSubsystemClass::StaticClass())
```

<a id="sym-1295201"></a>

## ULocalPlayer::ForEachSubsystem

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 412 · function

```
void ULocalPlayer::ForEachSubsystem(TFunctionRef<void (TSubsystemClass *)> Operation) const
```

AST · строки 412–418

```
414 Операция — static_assert(TIsDerivedFrom<TSubsystemClass, ULocalPlayerSubsystem>::IsDerived, "TSubsystemClass must be derived from ULocalPlayerSubsystem");
415 Возвращает SubsystemCollection.ForEachSubsystem([Operation=MoveTemp(Operation)](ULocalPlayerSubsystem* Subsystem){ Operation(CastChecked<TSubsystemClass>(Subsystem)); }, TSubsystemClass::StaticClass())
```

<a id="sym-1295202"></a>

## ULocalPlayer::ForEachSubsystem::__anona1c9d32d0102

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 415 · function

```
ULocalPlayer::ForEachSubsystem::__anona1c9d32d0102(ULocalPlayerSubsystem* Subsystem)
```

Лямбда AST · строки 415–417

```
415 Захват лямбды — [Operation=MoveTemp(Operation)]
416 Вызывает Operation(CastChecked<TSubsystemClass>(Subsystem))
```

<a id="sym-1295203"></a>

## ULocalPlayer::CalcSceneViewInitOptions

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 430 · prototype

```
bool ULocalPlayer::CalcSceneViewInitOptions(struct FSceneViewInitOptions & OutInitOptions,FViewport * Viewport,class FViewElementDrawer * ViewDrawer=NULL,int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332501)

Комментарий исходника

```
Calculate the view init settings for drawing from this view actor

@param	OutInitOptions - output view struct. Not every field is initialized, some of them are only filled in by CalcSceneView
@param	Viewport - current client viewport
@param	ViewDrawer - optional drawing in the view
@param	StereoViewIndex - index of the view when using stereoscopy
@return	true if the view options were filled in. false in various fail conditions.
```

<a id="sym-1295204"></a>

## ULocalPlayer::CalcSceneView

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 446 · prototype

```
FSceneView * ULocalPlayer::CalcSceneView(class FSceneViewFamily * ViewFamily,FVector & OutViewLocation,FRotator & OutViewRotation,FViewport * Viewport,class FViewElementDrawer * ViewDrawer=NULL,int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332502)

Комментарий исходника

```
Calculate the view settings for drawing from this view actor

@param	View - output view struct
@param	OutViewLocation - output actor location
@param	OutViewRotation - output actor rotation
@param	Viewport - current client viewport
@param	ViewDrawer - optional drawing in the view
@param	StereoViewIndex - index of the view when using stereoscopy
```

<a id="sym-1295205"></a>

## ULocalPlayer::PlayerAdded

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 456 · prototype

```
void ULocalPlayer::PlayerAdded(class UGameViewportClient * InViewportClient,int32 InControllerID)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332480)

Комментарий исходника

```
Called at creation time for internal setup
```

<a id="sym-1295206"></a>

## ULocalPlayer::PlayerAdded

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 461 · prototype

```
void ULocalPlayer::PlayerAdded(class UGameViewportClient * InViewportClient,FPlatformUserId InUserId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332481)

Комментарий исходника

```
Called at creation time for internal setup
```

<a id="sym-1295207"></a>

## ULocalPlayer::InitOnlineSession

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 466 · prototype

```
void ULocalPlayer::InitOnlineSession()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332482)

Комментарий исходника

```
Called to initialize the online delegates
```

<a id="sym-1295208"></a>

## ULocalPlayer::PlayerRemoved

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 471 · prototype

```
void ULocalPlayer::PlayerRemoved()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332483)

Комментарий исходника

```
Called when the player is removed from the viewport client
```

<a id="sym-1295209"></a>

## ULocalPlayer::SpawnPlayActor

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 480 · prototype

```
bool ULocalPlayer::SpawnPlayActor(const FString & URL,FString & OutError,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332484)

Комментарий исходника

```
Create an actor for this player.
@param URL - The URL the player joined with.
@param OutError - If an error occurred, returns the error description.
@param InWorld - World in which to spawn the play actor
@return False if an error occurred, true if the play actor was successfully spawned.
```

<a id="sym-1295210"></a>

## ULocalPlayer::DECLARE_DELEGATE

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 482 · prototype

```
ULocalPlayer::DECLARE_DELEGATE(FOnPreBeginHandshakeCompleteDelegate)
```

Явное объявление · строки 482–482

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPreBeginHandshakeCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1295211"></a>

## ULocalPlayer::PreBeginHandshake

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 487 · function

```
void ULocalPlayer::PreBeginHandshake(const FOnPreBeginHandshakeCompleteDelegate & OnComplete)
```

Передаёт управление OnComplete.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 487–487

```
487 Вызывает OnComplete.ExecuteIfBound()
```

<a id="sym-1295212"></a>

## ULocalPlayer::SendSplitJoin

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 499 · prototype

```
void ULocalPlayer::SendSplitJoin(TArray<FString> & Options)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332485)

Комментарий исходника

```
Send a splitscreen join command to the server to allow a splitscreen player to connect to the game
the client must already be connected to a server for this function to work
@note this happens automatically for all viewports that exist during the initial server connect
	so it's only necessary to manually call this for viewports created after that
if the join fails (because the server was full, for example) all viewports on this client will be disconnected

This call will send the command using the current net driver associated with world.

@param	Options		array of URL options to append.
```

<a id="sym-1295213"></a>

## ULocalPlayer::SendSplitJoin

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 507 · prototype

```
void ULocalPlayer::SendSplitJoin(TArray<FString> & Options,UNetDriver * NetDriver,UE::Net::EJoinFlags Flags)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332486)

Комментарий исходника

```
Same as SendSplitJoin() above but with additional arguments.

@param	NetDriver		Use this NetDriver to send the join request instead of the NetDriver associated with the world.
@param	Flags			Configuration flags used by the join request sent to the server.
```

<a id="sym-1295214"></a>

## ULocalPlayer::SetControllerId

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 515 · prototype

```
void ULocalPlayer::SetControllerId(int32 NewControllerId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332522)

Комментарий исходника

```
Change the physical ControllerId for this player; if the specified ControllerId is already taken by another player, changes the ControllerId
for the other player to the ControllerId currently in use by this player.

@param	NewControllerId		the ControllerId to assign to this player.
```

<a id="sym-1295215"></a>

## ULocalPlayer::GetControllerId

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 522 · function

```
int32 ULocalPlayer::GetControllerId() const
```

AST · строки 522–522

```
522 Возвращает ControllerId
```

<a id="sym-1295216"></a>

## ULocalPlayer::SetPlatformUserId

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 527 · prototype

```
void ULocalPlayer::SetPlatformUserId(FPlatformUserId InPlatformUserId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332523)

Комментарий исходника

```
Changes the platform user that is assigned to this player
```

<a id="sym-1295217"></a>

## ULocalPlayer::GetPlatformUserId

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 532 · function

```
FPlatformUserId ULocalPlayer::GetPlatformUserId() const
```

AST · строки 532–532

```
532 Возвращает PlatformUserId
```

<a id="sym-1295218"></a>

## ULocalPlayer::GetPlatformUserIndex

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 538 · prototype

```
int32 ULocalPlayer::GetPlatformUserIndex() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332524)

Комментарий исходника

```
Converts the platform user id to an index where 0 is the first logged in user.
This index is used for platform functions like save games, user selection, and slate input.
```

<a id="sym-1295219"></a>

## ULocalPlayer::GetLocalPlayerIndex

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 545 · prototype

```
int32 ULocalPlayer::GetLocalPlayerIndex() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332525)

Комментарий исходника

```
Returns the logical local player index where 0 is the first LocalPlayer that was created.
By default, this uses index in the game instance array.
This index is used for gameplay purposes but will not be correct for platform functions.
```

<a id="sym-1295220"></a>

## ULocalPlayer::GetNickname

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 554 · prototype

```
FString ULocalPlayer::GetNickname() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332526)

Комментарий исходника

```
Retrieves this player's name/tag from the online subsystem
if this function returns a non-empty string, the returned name will replace the "Name" URL parameter
passed around in the level loading and connection code, which normally comes from DefaultEngine.ini

@return Name of player if specified (by onlinesubsystem or otherwise), Empty string otherwise
```

<a id="sym-1295221"></a>

## ULocalPlayer::GetGameLoginOptions

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 564 · function

```
FString ULocalPlayer::GetGameLoginOptions() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–564

```
564 Возвращает TEXT("")
```

<a id="sym-1295222"></a>

## ULocalPlayer::GetUniqueNetIdFromCachedControllerId

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 568 · prototype

```
FUniqueNetIdRepl ULocalPlayer::GetUniqueNetIdFromCachedControllerId() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332527)

Комментарий исходника

```
This should be deprecated when engine code has been changed to expect FPlatformUserId
UE_DEPRECATED(5.x, "Use GetUniqueNetIdForPlatformUser instead")
```

<a id="sym-1295223"></a>

## ULocalPlayer::GetUniqueNetIdForPlatformUser

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 575 · prototype

```
FUniqueNetIdRepl ULocalPlayer::GetUniqueNetIdForPlatformUser() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332528)

Комментарий исходника

```
Retrieves this player's unique net ID from the online subsystem using the platform user Id

@return unique Id associated with this player
```

<a id="sym-1295224"></a>

## ULocalPlayer::GetCachedUniqueNetId

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 582 · prototype

```
FUniqueNetIdRepl ULocalPlayer::GetCachedUniqueNetId() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332529)

Комментарий исходника

```
Retrieves this player's unique net ID that was previously cached

@return unique Id associated with this player
```

<a id="sym-1295225"></a>

## ULocalPlayer::SetCachedUniqueNetId

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 585 · prototype

```
void ULocalPlayer::SetCachedUniqueNetId(const FUniqueNetIdRepl & NewUniqueNetId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332530)

Комментарий исходника

```
Sets the players current cached unique net id
```

<a id="sym-1295226"></a>

## ULocalPlayer::GetPreferredUniqueNetId

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 592 · prototype

```
FUniqueNetIdRepl ULocalPlayer::GetPreferredUniqueNetId() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332531)

Комментарий исходника

```
Retrieves the preferred unique net id. This is for backwards compatibility for games that don't use the cached unique net id logic

@return unique Id associated with this player
```

<a id="sym-1295227"></a>

## ULocalPlayer::GetPixelBoundingBox

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 602 · prototype

```
bool ULocalPlayer::GetPixelBoundingBox(const FBox & ActorBox,FVector2D & OutLowerLeft,FVector2D & OutUpperRight,const FVector2f * OptionalAllotedSize=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332503)

Комментарий исходника

```
This function will give you two points in Pixel Space that surround the World Space box.

@param	ActorBox		The World Space Box
@param	OutLowerLeft	The Lower Left corner of the Pixel Space box
@param	OutUpperRight	The Upper Right corner of the pixel space box
@return  False if there is no viewport, or if the box is behind the camera completely
```

<a id="sym-1295228"></a>

## ULocalPlayer::GetPixelBoundingBox

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 603 · prototype

```
bool ULocalPlayer::GetPixelBoundingBox(const FSceneViewProjectionData & ProjectionData,const FBox & ActorBox,FVector2D & OutLowerLeft,FVector2D & OutUpperRight,const FVector2f * OptionalAllotedSize=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332504)

<a id="sym-1295229"></a>

## ULocalPlayer::GetPixelPoint

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 612 · prototype

```
bool ULocalPlayer::GetPixelPoint(const FVector & InPoint,FVector2D & OutPoint,const FVector2f * OptionalAllotedSize=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332505)

Комментарий исходника

```
This function will give you a point in Pixel Space from a World Space position

@param	InPoint		The point in world space
@param	OutPoint	The point in pixel space
@return  False if there is no viewport, or if the box is behind the camera completely
```

<a id="sym-1295230"></a>

## ULocalPlayer::GetPixelPoint

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 613 · prototype

```
bool ULocalPlayer::GetPixelPoint(const FSceneViewProjectionData & ProjectionData,const FVector & InPoint,FVector2D & OutPoint,const FVector2f * OptionalAllotedSize=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332506)

<a id="sym-1295231"></a>

## ULocalPlayer::GetProjectionData

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 623 · prototype

```
bool ULocalPlayer::GetProjectionData(FViewport * Viewport,FSceneViewProjectionData & ProjectionData,int32 StereoViewIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332507)

Комментарий исходника

```
Helper function for deriving various bits of data needed for projection

@param	Viewport				The ViewClient's viewport
@param	ProjectionData			The structure to be filled with projection data
@param	StereoViewIndex		    The index of the view when using stereoscopy
@return  False if there is no viewport, or if the Actor is null
```

<a id="sym-1295232"></a>

## ULocalPlayer::IsPrimaryPlayer

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 629 · prototype

```
bool ULocalPlayer::IsPrimaryPlayer() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332538)

Комментарий исходника

```
Determines whether this player is the first and primary player on their machine.
@return	true if this player is not using splitscreen, or is the first player in the split-screen layout.
```

<a id="sym-1295233"></a>

## ULocalPlayer::CleanupViewState

Source/Runtime/Engine/Classes/Engine/LocalPlayer.h, строка 634 · prototype

```
void ULocalPlayer::CleanupViewState(FStringView MidParentRootPath={})
```

[Разбор связанной реализации](symbols-1333.md#sym-1332539)

Комментарий исходника

```
Clear cached view state.  Suitable for calling when cleaning up the world but the view state has some references objects (usually mids) owned by the world (thus preventing GC)
```

<a id="sym-1295234"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMapBuildDataRegistry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1295235"></a>

## FPerInstanceLightmapData::FPerInstanceLightmapData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 41 · function

```
FPerInstanceLightmapData::FPerInstanceLightmapData()
```

AST · строки 41–44

```
42 Инициализирует — : LightmapUVBias(ForceInit) , ShadowmapUVBias(ForceInit)
44 Пустое тело функции.
```

<a id="sym-1295236"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 46 · function

```
FArchive & operator <<(FArchive & Ar,FPerInstanceLightmapData & InstanceData)
```

Границы Ctags · строки 46–52

```
50 Операция — Ar << InstanceData.LightmapUVBias << InstanceData.ShadowmapUVBias
51 Возвращает Ar
```

<a id="sym-1295237"></a>

## FMeshMapBuildData::FMeshMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 64 · prototype

```
FMeshMapBuildData::FMeshMapBuildData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332597)

<a id="sym-1295238"></a>

## FMeshMapBuildData::~FMeshMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 67 · prototype

```
FMeshMapBuildData::~FMeshMapBuildData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332598)

Комментарий исходника

```
Destructor.
```

<a id="sym-1295239"></a>

## FMeshMapBuildData::IsDefault

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 73 · function

```
bool FMeshMapBuildData::IsDefault()
```

AST · строки 73–76

```
75 Возвращает LightMap == DefaultAnnotation.LightMap && ShadowMap == DefaultAnnotation.ShadowMap
```

<a id="sym-1295240"></a>

## FMeshMapBuildData::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 78 · prototype

```
void FMeshMapBuildData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332599)

<a id="sym-1295241"></a>

## FMeshMapBuildLegacyData::IsDefault

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 97 · function

```
bool FMeshMapBuildLegacyData::IsDefault()
```

AST · строки 97–100

```
99 Возвращает Data.Num() == 0
```

<a id="sym-1295242"></a>

## FStaticShadowDepthMapData::FStaticShadowDepthMapData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 114 · function

```
FStaticShadowDepthMapData::FStaticShadowDepthMapData()
```

AST · строки 114–118

```
114 Инициализирует — : WorldToLight(FMatrix::Identity), ShadowMapSizeX(0), ShadowMapSizeY(0)
118 Пустое тело функции.
```

<a id="sym-1295243"></a>

## FStaticShadowDepthMapData::Empty

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 120 · prototype

```
void FStaticShadowDepthMapData::Empty()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332600)

<a id="sym-1295244"></a>

## FStaticShadowDepthMapData::GetAllocatedSize

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 122 · function

```
size_t FStaticShadowDepthMapData::GetAllocatedSize() const
```

Возвращает результат DepthSamples.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает DepthSamples.GetAllocatedSize()
```

<a id="sym-1295245"></a>

## FLevelLegacyMapBuildData::FLevelLegacyMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 136 · function

```
FLevelLegacyMapBuildData::FLevelLegacyMapBuildData()
```

AST · строки 136–138

```
136 Инициализирует — : Data(NULL)
138 Пустое тело функции.
```

<a id="sym-1295246"></a>

## FLevelLegacyMapBuildData::IsDefault

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 144 · function

```
bool FLevelLegacyMapBuildData::IsDefault()
```

AST · строки 144–147

```
146 Возвращает Id == FGuid()
```

<a id="sym-1295247"></a>

## FLightComponentMapBuildData::FLightComponentMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 154 · function

```
FLightComponentMapBuildData::FLightComponentMapBuildData()
```

AST · строки 154–156

```
154 Инициализирует — : ShadowMapChannel(INDEX_NONE)
156 Пустое тело функции.
```

<a id="sym-1295248"></a>

## FLightComponentMapBuildData::~FLightComponentMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 158 · prototype

```
FLightComponentMapBuildData::~FLightComponentMapBuildData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332602)

<a id="sym-1295249"></a>

## FLightComponentMapBuildData::FinalizeLoad

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 160 · prototype

```
void FLightComponentMapBuildData::FinalizeLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332603)

<a id="sym-1295250"></a>

## FLightComponentLegacyMapBuildData::FLightComponentLegacyMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 180 · function

```
FLightComponentLegacyMapBuildData::FLightComponentLegacyMapBuildData()
```

AST · строки 180–182

```
180 Инициализирует — : Data(NULL)
182 Пустое тело функции.
```

<a id="sym-1295251"></a>

## FLightComponentLegacyMapBuildData::IsDefault

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 188 · function

```
bool FLightComponentLegacyMapBuildData::IsDefault()
```

AST · строки 188–191

```
190 Возвращает Id == FGuid()
```

<a id="sym-1295252"></a>

## FReflectionCaptureData::FReflectionCaptureData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 203 · function

```
FReflectionCaptureData::FReflectionCaptureData()
```

AST · строки 203–207

```
203 Инициализирует — : CubemapSize(0), AverageBrightness(0.0f), bUploadedFinal(false)
207 Пустое тело функции.
```

<a id="sym-1295253"></a>

## FReflectionCaptureData::HasBeenUploadedFinal

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 209 · function

```
bool FReflectionCaptureData::HasBeenUploadedFinal() const
```

AST · строки 209–212

```
211 Возвращает bUploadedFinal
```

<a id="sym-1295254"></a>

## FReflectionCaptureData::OnDataUploadedToGPUFinal

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 214 · function

```
void FReflectionCaptureData::OnDataUploadedToGPUFinal()
```

AST · строки 214–226

```
216 Вызывает check(!bUploadedFinal)
219 Если (!GIsEditor)
221   Вызывает FullHDRCapturedData.Empty()
222   Вызывает EncodedHDRCapturedData.Empty()
223   Записывает в CubemapSize значение 0
224   Записывает в bUploadedFinal значение true
```

<a id="sym-1295255"></a>

## FReflectionCaptureMapBuildData::FReflectionCaptureMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 239 · function

```
FReflectionCaptureMapBuildData::FReflectionCaptureMapBuildData()
```

AST · строки 239–241

```
239 Инициализирует — : AllocatedSize(0)
241 Пустое тело функции.
```

<a id="sym-1295256"></a>

## FReflectionCaptureMapBuildData::~FReflectionCaptureMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 243 · prototype

```
FReflectionCaptureMapBuildData::~FReflectionCaptureMapBuildData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332606)

<a id="sym-1295257"></a>

## FReflectionCaptureMapBuildData::GetAllocatedSize

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 245 · function

```
size_t FReflectionCaptureMapBuildData::GetAllocatedSize() const
```

AST · строки 245–248

```
247 Возвращает AllocatedSize
```

<a id="sym-1295258"></a>

## FReflectionCaptureMapBuildData::FinalizeLoad

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 250 · prototype

```
void FReflectionCaptureMapBuildData::FinalizeLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332607)

<a id="sym-1295259"></a>

## FReflectionCaptureMapBuildData::IsDefault

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 256 · function

```
bool FReflectionCaptureMapBuildData::IsDefault()
```

AST · строки 256–259

```
258 Возвращает CubemapSize == DefaultAnnotation.CubemapSize && FullHDRCapturedData.Num() == DefaultAnnotation.FullHDRCapturedData.Num()
```

<a id="sym-1295260"></a>

## FReflectionCaptureMapBuildData::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 261 · prototype

```
void FReflectionCaptureMapBuildData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332608)

<a id="sym-1295261"></a>

## FReflectionCaptureMapBuildLegacyData::IsDefault

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 281 · function

```
bool FReflectionCaptureMapBuildLegacyData::IsDefault()
```

AST · строки 281–284

```
283 Возвращает Id == FGuid()
```

<a id="sym-1295262"></a>

## UMapBuildDataRegistry::Serialize

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 304 · prototype

```
void UMapBuildDataRegistry::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332612)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1295263"></a>

## UMapBuildDataRegistry::PostLoad

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 305 · prototype

```
void UMapBuildDataRegistry::PostLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332613)

<a id="sym-1295264"></a>

## UMapBuildDataRegistry::DeclareConstructClasses

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 307 · prototype

```
void UMapBuildDataRegistry::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332614)

<a id="sym-1295265"></a>

## UMapBuildDataRegistry::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 310 · prototype

```
void UMapBuildDataRegistry::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332616)

<a id="sym-1295266"></a>

## UMapBuildDataRegistry::BeginDestroy

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 311 · prototype

```
void UMapBuildDataRegistry::BeginDestroy()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332617)

<a id="sym-1295267"></a>

## UMapBuildDataRegistry::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 312 · prototype

```
bool UMapBuildDataRegistry::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332618)

<a id="sym-1295268"></a>

## UMapBuildDataRegistry::FinishDestroy

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 313 · prototype

```
void UMapBuildDataRegistry::FinishDestroy()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332619)

<a id="sym-1295269"></a>

## UMapBuildDataRegistry::AllocateMeshBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 320 · prototype

```
FMeshMapBuildData & UMapBuildDataRegistry::AllocateMeshBuildData(const FGuid & MeshId,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332620)

Комментарий исходника

```
Allocates a new FMeshMapBuildData from the registry.
Warning: Further allocations will invalidate the returned reference.
```

<a id="sym-1295270"></a>

## UMapBuildDataRegistry::GetMeshBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 321 · prototype

```
const FMeshMapBuildData * UMapBuildDataRegistry::GetMeshBuildData(FGuid MeshId) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332621)

<a id="sym-1295271"></a>

## UMapBuildDataRegistry::GetMeshBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 322 · prototype

```
FMeshMapBuildData * UMapBuildDataRegistry::GetMeshBuildData(FGuid MeshId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332622)

<a id="sym-1295272"></a>

## UMapBuildDataRegistry::GetMeshBuildDataDuringBuild

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 323 · prototype

```
FMeshMapBuildData * UMapBuildDataRegistry::GetMeshBuildDataDuringBuild(FGuid MeshId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332623)

<a id="sym-1295273"></a>

## UMapBuildDataRegistry::AllocateLevelPrecomputedLightVolumeBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 329 · prototype

```
FPrecomputedLightVolumeData & UMapBuildDataRegistry::AllocateLevelPrecomputedLightVolumeBuildData(const FGuid & LevelId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332624)

Комментарий исходника

```
Allocates a new FPrecomputedLightVolumeData from the registry.
Warning: Further allocations will invalidate the returned reference.
```

<a id="sym-1295274"></a>

## UMapBuildDataRegistry::AddLevelPrecomputedLightVolumeBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 330 · prototype

```
void UMapBuildDataRegistry::AddLevelPrecomputedLightVolumeBuildData(const FGuid & LevelId,FPrecomputedLightVolumeData * InData)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332625)

<a id="sym-1295275"></a>

## UMapBuildDataRegistry::GetLevelPrecomputedLightVolumeBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 331 · prototype

```
const FPrecomputedLightVolumeData * UMapBuildDataRegistry::GetLevelPrecomputedLightVolumeBuildData(FGuid LevelId) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332626)

<a id="sym-1295276"></a>

## UMapBuildDataRegistry::GetLevelPrecomputedLightVolumeBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 332 · prototype

```
FPrecomputedLightVolumeData * UMapBuildDataRegistry::GetLevelPrecomputedLightVolumeBuildData(FGuid LevelId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332627)

<a id="sym-1295277"></a>

## UMapBuildDataRegistry::AllocateLevelPrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 338 · prototype

```
FPrecomputedVolumetricLightmapData & UMapBuildDataRegistry::AllocateLevelPrecomputedVolumetricLightmapBuildData(const FGuid & LevelId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332628)

Комментарий исходника

```
Allocates a new FPrecomputedVolumetricLightmapData from the registry.
Warning: Further allocations will invalidate the returned reference.
```

<a id="sym-1295278"></a>

## UMapBuildDataRegistry::AddLevelPrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 339 · prototype

```
void UMapBuildDataRegistry::AddLevelPrecomputedVolumetricLightmapBuildData(const FGuid & LevelId,FPrecomputedVolumetricLightmapData * InData)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332629)

<a id="sym-1295279"></a>

## UMapBuildDataRegistry::GetLevelPrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 340 · prototype

```
const FPrecomputedVolumetricLightmapData * UMapBuildDataRegistry::GetLevelPrecomputedVolumetricLightmapBuildData(FGuid LevelId) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332630)

<a id="sym-1295280"></a>

## UMapBuildDataRegistry::GetLevelPrecomputedVolumetricLightmapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 341 · prototype

```
FPrecomputedVolumetricLightmapData * UMapBuildDataRegistry::GetLevelPrecomputedVolumetricLightmapBuildData(FGuid LevelId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332631)

<a id="sym-1295281"></a>

## UMapBuildDataRegistry::FindOrAllocateLightBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 347 · prototype

```
FLightComponentMapBuildData & UMapBuildDataRegistry::FindOrAllocateLightBuildData(FGuid LightId,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332632)

Комментарий исходника

```
Allocates a new FLightComponentMapBuildData from the registry.
Warning: Further allocations will invalidate the returned reference.
```

<a id="sym-1295282"></a>

## UMapBuildDataRegistry::GetLightBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 348 · prototype

```
const FLightComponentMapBuildData * UMapBuildDataRegistry::GetLightBuildData(FGuid LightId) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332633)

<a id="sym-1295283"></a>

## UMapBuildDataRegistry::GetLightBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 349 · prototype

```
FLightComponentMapBuildData * UMapBuildDataRegistry::GetLightBuildData(FGuid LightId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332634)

<a id="sym-1295284"></a>

## UMapBuildDataRegistry::AllocateReflectionCaptureBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 355 · prototype

```
FReflectionCaptureMapBuildData & UMapBuildDataRegistry::AllocateReflectionCaptureBuildData(const FGuid & CaptureId,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332635)

Комментарий исходника

```
Allocates a new FReflectionCaptureMapBuildData from the registry.
Warning: Further allocations will invalidate the returned reference.
```

<a id="sym-1295285"></a>

## UMapBuildDataRegistry::GetReflectionCaptureBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 356 · prototype

```
const FReflectionCaptureMapBuildData * UMapBuildDataRegistry::GetReflectionCaptureBuildData(FGuid CaptureId) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332636)

<a id="sym-1295286"></a>

## UMapBuildDataRegistry::GetReflectionCaptureBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 357 · prototype

```
FReflectionCaptureMapBuildData * UMapBuildDataRegistry::GetReflectionCaptureBuildData(FGuid CaptureId)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332637)

<a id="sym-1295287"></a>

## UMapBuildDataRegistry::FindOrAllocateSkyAtmosphereBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 363 · prototype

```
FSkyAtmosphereMapBuildData & UMapBuildDataRegistry::FindOrAllocateSkyAtmosphereBuildData(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332638)

Комментарий исходника

```
Allocates a new FSkyAtmosphereMapBuildData from the registry.
Warning: Further allocations will invalidate the returned reference.
```

<a id="sym-1295288"></a>

## UMapBuildDataRegistry::GetSkyAtmosphereBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 367 · prototype

```
const FSkyAtmosphereMapBuildData * UMapBuildDataRegistry::GetSkyAtmosphereBuildData(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332639)

Комментарий исходника

```
@returns pointer to the FSkyAtmosphereMapBuildData, nullptr if built data has not been built yet.
```

<a id="sym-1295289"></a>

## UMapBuildDataRegistry::ClearSkyAtmosphereBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 368 · prototype

```
void UMapBuildDataRegistry::ClearSkyAtmosphereBuildData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332640)

<a id="sym-1295290"></a>

## UMapBuildDataRegistry::InvalidateStaticLighting

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 370 · prototype

```
void UMapBuildDataRegistry::InvalidateStaticLighting(UWorld * World,bool bRecreateRenderState=true,const TSet<FGuid> * ResourcesToKeep=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332641)

<a id="sym-1295291"></a>

## UMapBuildDataRegistry::InvalidateSurfaceLightmaps

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 371 · prototype

```
void UMapBuildDataRegistry::InvalidateSurfaceLightmaps(UWorld * World,bool bRecreateRenderState=true,const TSet<FGuid> * ResourcesToKeep=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332642)

<a id="sym-1295292"></a>

## UMapBuildDataRegistry::InvalidateReflectionCaptures

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 372 · prototype

```
void UMapBuildDataRegistry::InvalidateReflectionCaptures(const TSet<FGuid> * ResourcesToKeep=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332644)

<a id="sym-1295293"></a>

## UMapBuildDataRegistry::IsLegacyBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 374 · prototype

```
bool UMapBuildDataRegistry::IsLegacyBuildData() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332645)

<a id="sym-1295294"></a>

## UMapBuildDataRegistry::IsLightingValid

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 376 · prototype

```
bool UMapBuildDataRegistry::IsLightingValid(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332646)

<a id="sym-1295295"></a>

## UMapBuildDataRegistry::SetupLightmapResourceClusters

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 379 · prototype

```
void UMapBuildDataRegistry::SetupLightmapResourceClusters()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332648)

Комментарий исходника

```
Must be called once MeshBuildData is done being modified, to build resource clusters.
```

<a id="sym-1295296"></a>

## UMapBuildDataRegistry::GetLightmapResourceClusterStats

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 381 · prototype

```
void UMapBuildDataRegistry::GetLightmapResourceClusterStats(int32 & NumMeshes,int32 & NumClusters) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332649)

<a id="sym-1295297"></a>

## UMapBuildDataRegistry::InitializeClusterRenderingResources

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 384 · prototype

```
void UMapBuildDataRegistry::InitializeClusterRenderingResources(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332650)

Комментарий исходника

```
Initializes rendering resources for all lightmap resource clusters.
```

<a id="sym-1295298"></a>

## UMapBuildDataRegistry::HandleLegacyEncodedCubemapData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 390 · prototype

```
void UMapBuildDataRegistry::HandleLegacyEncodedCubemapData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332615)

Комментарий исходника

```
Called by HandleLegacyMapBuildData with legacy BuildData without ReflectionCapture Data
or called by PostLoad for legacy BuildData with old EncodedData
```

<a id="sym-1295299"></a>

## UMapBuildDataRegistry::Get

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 398 · prototype

```
UMapBuildDataRegistry * UMapBuildDataRegistry::Get(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332655)

Комментарий исходника

```
Returns the associated UUMapBuildDataRegistry for an Actor Component
```

<a id="sym-1295300"></a>

## UMapBuildDataRegistry::Get

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 401 · prototype

```
UMapBuildDataRegistry * UMapBuildDataRegistry::Get(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332662)

Комментарий исходника

```
Returns the associated UUMapBuildDataRegistry for an Actor
```

<a id="sym-1295301"></a>

## UMapBuildDataRegistry::Get

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 404 · prototype

```
UMapBuildDataRegistry * UMapBuildDataRegistry::Get(ULevel * OwnerLevel,UWorld * World)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332663)

Комментарий исходника

```
Returns the associated UUMapBuildDataRegistry for a pair of Level/World
```

<a id="sym-1295302"></a>

## UMapBuildDataRegistry::GetVolumetricLightMapGridDesc

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 406 · function

```
FVolumetricLightMapGridDesc * UMapBuildDataRegistry::GetVolumetricLightMapGridDesc()
```

AST · строки 406–406

```
406 Возвращает VolumetricLightMapGridDesc
```

<a id="sym-1295303"></a>

## UMapBuildDataRegistry::SetVolumetricLightMapGridDesc

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 407 · prototype

```
void UMapBuildDataRegistry::SetVolumetricLightMapGridDesc(FVolumetricLightMapGridDesc * GridDesc)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332664)

<a id="sym-1295304"></a>

## UMapBuildDataRegistry::RedirectToRegistry

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 410 · prototype

```
void UMapBuildDataRegistry::RedirectToRegistry(TArray<FGuid> & ActorInstances,UMapBuildDataRegistry * Registry)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332656)

<a id="sym-1295305"></a>

## UMapBuildDataRegistry::RemoveRedirect

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 411 · prototype

```
void UMapBuildDataRegistry::RemoveRedirect(TArray<FGuid> & ActorInstances,UMapBuildDataRegistry * Registry)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332657)

<a id="sym-1295306"></a>

## UMapBuildDataRegistry::RemoveRegistry

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 413 · prototype

```
void UMapBuildDataRegistry::RemoveRegistry(UMapBuildDataRegistry * Registry)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332658)

<a id="sym-1295307"></a>

## UMapBuildDataRegistry::HandleAssetPostCompileEvent

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 419 · prototype

```
void UMapBuildDataRegistry::HandleAssetPostCompileEvent(const TArray<FAssetCompileData> & CompiledAssets)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332610)

<a id="sym-1295308"></a>

## UMapBuildDataRegistry::ReleaseResources

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 422 · prototype

```
void UMapBuildDataRegistry::ReleaseResources(const TSet<FGuid> * ResourcesToKeep=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332652)

<a id="sym-1295309"></a>

## UMapBuildDataRegistry::EmptyLevelData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 423 · prototype

```
void UMapBuildDataRegistry::EmptyLevelData(const TSet<FGuid> * ResourcesToKeep=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332653)

<a id="sym-1295310"></a>

## UMapBuildDataRegistry::CleanupTransientOverrideMapBuildData

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 424 · prototype

```
void UMapBuildDataRegistry::CleanupTransientOverrideMapBuildData()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332654)

<a id="sym-1295311"></a>

## UMapBuildDataRegistry::FindRegistryWorldPartition

Source/Runtime/Engine/Classes/Engine/MapBuildDataRegistry.h, строка 440 · prototype

```
UMapBuildDataRegistry * UMapBuildDataRegistry::FindRegistryWorldPartition(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332659)

<a id="sym-1295312"></a>

## FMaterialProxySettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 35 · prototype

```
FMaterialProxySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295313"></a>

## FMaterialProxySettings::FMaterialProxySettings

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 184 · prototype

```
FMaterialProxySettings::FMaterialProxySettings()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332712)

<a id="sym-1295314"></a>

## FMaterialProxySettings::operator ==

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 186 · prototype

```
bool FMaterialProxySettings::operator ==(const FMaterialProxySettings & Other) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332713)

<a id="sym-1295315"></a>

## FMaterialProxySettings::operator !=

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 187 · prototype

```
bool FMaterialProxySettings::operator !=(const FMaterialProxySettings & Other) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332714)

<a id="sym-1295316"></a>

## FMaterialProxySettings::GetMaxTextureSize

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 189 · prototype

```
FIntPoint FMaterialProxySettings::GetMaxTextureSize() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332715)

<a id="sym-1295317"></a>

## FMaterialProxySettings::ResolveTexelDensity

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 192 · prototype

```
bool FMaterialProxySettings::ResolveTexelDensity(const TArray<class UPrimitiveComponent * > & InComponents)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332717)

<a id="sym-1295318"></a>

## FMaterialProxySettings::ResolveTexelDensity

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 193 · prototype

```
bool FMaterialProxySettings::ResolveTexelDensity(const TArray<class UPrimitiveComponent * > & InComponents,float & OutTexelDensity) const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332718)

<a id="sym-1295319"></a>

## FMaterialProxySettings::ResolveTextureSize

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 195 · prototype

```
void FMaterialProxySettings::ResolveTextureSize(const FMeshDescription & InMesh)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332720)

<a id="sym-1295320"></a>

## FMaterialProxySettings::ResolveTextureSize

Source/Runtime/Engine/Classes/Engine/MaterialMerging.h, строка 196 · prototype

```
void FMaterialProxySettings::ResolveTextureSize(const float InWorldSpaceRadius,const double InWorldSpaceArea,const double InUVSpaceArea=1.0)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332721)

<a id="sym-1295321"></a>

## FFieldRemapInfo::operator ==

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 26 · function

```
bool FFieldRemapInfo::operator ==(const FFieldRemapInfo & Other) const
```

AST · строки 26–29

```
28 Возвращает FieldName == Other.FieldName && FieldClass == Other.FieldClass
```

<a id="sym-1295322"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 31 · function

```
uint32 GetTypeHash(const FFieldRemapInfo & RemapInfo)
```

AST · строки 31–34

```
33 Возвращает GetTypeHash(RemapInfo.FieldName) + GetTypeHash(RemapInfo.FieldClass) * 23
```

<a id="sym-1295323"></a>

## FFieldRemapInfo::FFieldRemapInfo

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 36 · function

```
FFieldRemapInfo::FFieldRemapInfo()
```

AST · строки 36–40

```
37 Инициализирует — : FieldName(NAME_None) , FieldClass(NAME_None)
39 Пустое тело функции.
```

<a id="sym-1295324"></a>

## FParamRemapInfo::FParamRemapInfo

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 53 · function

```
FParamRemapInfo::FParamRemapInfo()
```

AST · строки 53–58

```
54 Инициализирует — : OldParam(NAME_None) , NewParam(NAME_None) , NodeTitle(NAME_None)
57 Пустое тело функции.
```

<a id="sym-1295325"></a>

## FMemberReference::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 66 · prototype

```
FMemberReference::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295326"></a>

## FMemberReference::FMemberReference

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 98 · function

```
FMemberReference::FMemberReference()
```

AST · строки 98–104

```
99 Инициализирует — : MemberParent(nullptr) , MemberName(NAME_None) , bSelfContext(false) , bWasDeprecated(false)
103 Пустое тело функции.
```

<a id="sym-1295327"></a>

## FMemberReference::SetFromField

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 108 · function

```
void FMemberReference::SetFromField(const typename TFieldType::BaseFieldClass * InField,const bool bIsConsideredSelfContext,UClass * OwnerClass=nullptr)
```

AST · строки 108–142

```
111 Если (!OwnerClass)
113   Записывает в OwnerClass значение InField->GetOwnerClass()
115 Записывает в MemberParent значение OwnerClass
117 Если (bIsConsideredSelfContext)
119   Записывает в MemberParent значение nullptr
121 Иначе
121   Если ((MemberParent == nullptr) && InField->GetName().EndsWith(HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX))
123     Записывает в MemberParent значение InField->GetOutermost()
126 Записывает в MemberName значение InField->GetFName()
127 Записывает в bSelfContext значение bIsConsideredSelfContext
128 Записывает в bWasDeprecated значение false
130 Ветка препроцессора — #if WITH_EDITOR
131   Если (UClass* ParentAsClass = GetMemberParentClass())
133     Записывает в MemberParent значение ParentAsClass->GetAuthoritativeClass()
137 Вызывает MemberGuid.Invalidate()
138 Если (OwnerClass != nullptr)
140   Вызывает UBlueprint::GetGuidFromClassByFieldName<TFieldType>(OwnerClass, InField->GetFName(), MemberGuid)
```

<a id="sym-1295328"></a>

## FMemberReference::SetFromField

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 146 · function

```
void FMemberReference::SetFromField(const typename TFieldType::BaseFieldClass * InField,UClass * SelfScope)
```

AST · строки 146–157

```
148 Объявляет — UClass* OwnerClass = InField->GetOwnerClass();
150 Объявляет — FGuid FieldGuid;
151 Если (OwnerClass != nullptr)
153   Вызывает UBlueprint::GetGuidFromClassByFieldName<TFieldType>(OwnerClass, InField->GetFName(), FieldGuid)
156 Вызывает SetGivenSelfScope(InField->GetFName(), FieldGuid, OwnerClass, SelfScope)
```

<a id="sym-1295329"></a>

## FMemberReference::RefreshGivenNewSelfScope

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 161 · function

```
void FMemberReference::RefreshGivenNewSelfScope(UClass * SelfScope)
```

AST · строки 161–173

```
163 Объявляет — UClass* ParentAsClass = GetMemberParentClass();
164 Если ((ParentAsClass != nullptr) && (SelfScope != nullptr))
166   Вызывает UBlueprint::GetGuidFromClassByFieldName<TFieldType>((ParentAsClass), MemberName, MemberGuid)
167   Вызывает SetGivenSelfScope(MemberName, MemberGuid, ParentAsClass, SelfScope)
169 Иначе
```

<a id="sym-1295330"></a>

## FMemberReference::SetExternalMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 177 · prototype

```
void FMemberReference::SetExternalMember(FName InMemberName,TSubclassOf<class UObject> InMemberParentClass)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339044)

Комментарий исходника

```
Set to a non-'self' member, so must include reference to class owning the member.
```

<a id="sym-1295331"></a>

## FMemberReference::SetExternalMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 178 · prototype

```
void FMemberReference::SetExternalMember(FName InMemberName,TSubclassOf<class UObject> InMemberParentClass,const FGuid & InMemberGuid)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339045)

<a id="sym-1295332"></a>

## FMemberReference::SetGlobalField

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 181 · prototype

```
void FMemberReference::SetGlobalField(FName InFieldName,UPackage * InParentPackage)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339046)

Комментарий исходника

```
Set to reference a global field (intended for things like natively defined delegate signatures)
```

<a id="sym-1295333"></a>

## FMemberReference::SetExternalDelegateMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 184 · prototype

```
void FMemberReference::SetExternalDelegateMember(FName InMemberName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339047)

Комментарий исходника

```
Set to a non-'self' delegate member, this is not self-context but is not given a parent class
```

<a id="sym-1295334"></a>

## FMemberReference::SetSelfMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 187 · prototype

```
void FMemberReference::SetSelfMember(FName InMemberName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339048)

Комментарий исходника

```
Set up this reference to a 'self' member name
```

<a id="sym-1295335"></a>

## FMemberReference::SetSelfMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 188 · prototype

```
void FMemberReference::SetSelfMember(FName InMemberName,const FGuid & InMemberGuid)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339049)

<a id="sym-1295336"></a>

## FMemberReference::SetLocalMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 191 · prototype

```
void FMemberReference::SetLocalMember(FName InMemberName,UStruct * InScope,const FGuid InMemberGuid)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339052)

Комментарий исходника

```
Set up this reference to a 'self' member name, scoped to a struct
```

<a id="sym-1295337"></a>

## FMemberReference::SetLocalMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 194 · prototype

```
void FMemberReference::SetLocalMember(FName InMemberName,FString InScopeName,const FGuid InMemberGuid)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339053)

Комментарий исходника

```
Set up this reference to a 'self' member name, scoped to a struct name
```

<a id="sym-1295338"></a>

## FMemberReference::SetDirect

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 197 · prototype

```
void FMemberReference::SetDirect(const FName InMemberName,const FGuid InMemberGuid,TSubclassOf<class UObject> InMemberParentClass,bool bIsConsideredSelfContext)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339050)

Комментарий исходника

```
Only intended for backwards compat!
```

<a id="sym-1295339"></a>

## FMemberReference::InvalidateScope

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 200 · prototype

```
void FMemberReference::InvalidateScope()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339054)

Комментарий исходника

```
Invalidate the current MemberParent, if this is a self scope, or the MemberScope if it is not (and set).  Intended for PostDuplication fixups
```

<a id="sym-1295340"></a>

## FMemberReference::GetMemberName

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 203 · function

```
FName FMemberReference::GetMemberName() const
```

AST · строки 203–206

```
205 Возвращает MemberName
```

<a id="sym-1295341"></a>

## FMemberReference::SetMemberName

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 210 · function

```
void FMemberReference::SetMemberName(FName NewName)
```

Выполняет присваивание MemberName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в MemberName значение NewName
```

<a id="sym-1295342"></a>

## FMemberReference::GetMemberGuid

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 216 · function

```
FGuid FMemberReference::GetMemberGuid() const
```

AST · строки 216–219

```
218 Возвращает MemberGuid
```

<a id="sym-1295343"></a>

## FMemberReference::GetMemberParentClass

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 221 · function

```
UClass * FMemberReference::GetMemberParentClass() const
```

AST · строки 221–224

```
223 Возвращает Cast<UClass>(MemberParent)
```

<a id="sym-1295344"></a>

## FMemberReference::GetMemberParentPackage

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 226 · function

```
UPackage * FMemberReference::GetMemberParentPackage() const
```

AST · строки 226–237

```
228 Если (UPackage* ParentAsPackage = Cast<UPackage>(MemberParent))
230   Возвращает ParentAsPackage
232 Иначе
232   Если (MemberParent != nullptr)
234     Возвращает MemberParent->GetOutermost()
236 Возвращает nullptr
```

<a id="sym-1295345"></a>

## FMemberReference::IsSelfContext

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 240 · function

```
bool FMemberReference::IsSelfContext() const
```

AST · строки 240–243

```
242 Возвращает bSelfContext
```

<a id="sym-1295346"></a>

## FMemberReference::IsLocalScope

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 246 · function

```
bool FMemberReference::IsLocalScope() const
```

AST · строки 246–249

```
248 Возвращает !MemberScope.IsEmpty()
```

<a id="sym-1295347"></a>

## FMemberReference::IsSparseClassData

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 252 · prototype

```
bool FMemberReference::IsSparseClassData(const UClass * OwningClass) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339055)

Комментарий исходника

```
Returns true if this is in the sparse data struct for OwningClass
```

<a id="sym-1295348"></a>

## FMemberReference::GetReferenceSearchString

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 261 · prototype

```
FString FMemberReference::GetReferenceSearchString(UClass * InFieldOwner) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339056)

Комментарий исходника

```
Returns a search string to submit to Find-in-Blueprints to find references to this reference

@param InFieldOwner		The owner of the field, cannot be resolved internally
@return					Search string to find this reference in other Blueprints
```

<a id="sym-1295349"></a>

## FMemberReference::RefreshLocalVariableName

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 271 · prototype

```
FName FMemberReference::RefreshLocalVariableName(UClass * InSelfScope) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339057)

Комментарий исходника

```
Refreshes a local variable reference name if it has changed

@param InSelfScope		Scope to lookup the variable in, to see if it has changed
```

<a id="sym-1295350"></a>

## FMemberReference::SetGivenSelfScope

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 277 · prototype

```
void FMemberReference::SetGivenSelfScope(const FName InMemberName,const FGuid InMemberGuid,TSubclassOf<class UObject> InMemberParentClass,TSubclassOf<class UObject> SelfScope) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339051)

Комментарий исходника

```
Only intended for backwards compat!
```

<a id="sym-1295351"></a>

## FMemberReference::GetMemberParentClass

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 282 · function

```
UClass * FMemberReference::GetMemberParentClass(UClass * SelfScope) const
```

AST · строки 282–286

```
285 Возвращает (bSelfContext || !MemberScope.IsEmpty())? SelfScope : GetMemberParentClass()
```

<a id="sym-1295352"></a>

## FMemberReference::GetMemberScope

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 289 · function

```
UStruct * FMemberReference::GetMemberScope(UClass * InMemberParentClass) const
```

AST · строки 289–292

```
291 Возвращает FindUField<UStruct>(InMemberParentClass, *MemberScope)
```

<a id="sym-1295353"></a>

## FMemberReference::GetMemberScopeName

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 295 · function

```
FString FMemberReference::GetMemberScopeName() const
```

AST · строки 295–298

```
297 Возвращает MemberScope
```

<a id="sym-1295354"></a>

## FMemberReference::IsSameReference

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 301 · function

```
bool FMemberReference::IsSameReference(const FMemberReference & InReference) const
```

AST · строки 301–309

```
303 Возвращает bSelfContext == InReference.bSelfContext && MemberParent == InReference.MemberParent && MemberName == InReference.MemberName && MemberGuid == InReference.MemberGuid && MemberScope == InReference.MemberScope
```

<a id="sym-1295355"></a>

## FMemberReference::IsDeprecated

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 312 · function

```
bool FMemberReference::IsDeprecated() const
```

AST · строки 312–315

```
314 Возвращает bWasDeprecated
```

<a id="sym-1295356"></a>

## FMemberReference::GetScope

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 318 · function

```
UClass * FMemberReference::GetScope(UClass * SelfScope=nullptr) const
```

AST · строки 318–321

```
320 Возвращает bSelfContext ? SelfScope : GetMemberParentClass()
```

<a id="sym-1295357"></a>

## FMemberReference::ResolveMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 329 · function

```
TFieldType * FMemberReference::ResolveMember(UClass * SelfScope=nullptr,const bool bAlwaysFollowRedirects=false) const
```

AST · строки 329–332

```
331 Возвращает static_cast<TFieldType*>(ResolveMemberProperty(SelfScope, bAlwaysFollowRedirects, TFieldType::StaticClass()))
```

<a id="sym-1295358"></a>

## FMemberReference::ResolveMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 334 · function

```
UFunction * FMemberReference::ResolveMember(UClass * SelfScope,const bool bAlwaysFollowRedirects) const
```

Возвращает результат ResolveMemberFunction с аргументами SelfScope, bAlwaysFollowRedirects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает ResolveMemberFunction(SelfScope, bAlwaysFollowRedirects)
```

<a id="sym-1295359"></a>

## FMemberReference::ResolveMember

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 341 · function

```
TFieldType * FMemberReference::ResolveMember(UBlueprint * SelfScope)
```

AST · строки 341–344

```
343 Возвращает ResolveMember<TFieldType>(SelfScope->SkeletonGeneratedClass)
```

<a id="sym-1295360"></a>

## FMemberReference::FindRemappedField

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 356 · prototype

```
UField * FMemberReference::FindRemappedField(UClass * FieldClass,UClass * InitialScope,FName InitialName,bool bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect=false)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339071)

Комментарий исходника

```
Searches the field redirect map for the specified named field in the scope, and returns the remapped field if found

@param	FieldClass		UClass of field type we are looking for
@param	InitialScope	The scope the field was initially defined in.  The function will search up into parent scopes to attempt to find remappings
@param	InitialName		The name of the field to attempt to find a redirector for
@param	bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect If true, and a redirect is found in a parent scope, and the targetscope of the redirect
         is a child scope of the parent scope that is not the initial scope or a parent of the initial scope, then the redirect will be ignored.
@return	The remapped field, if one exists
```

<a id="sym-1295361"></a>

## FMemberReference::FindRemappedField

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 358 · prototype

```
FField * FMemberReference::FindRemappedField(FFieldClass * FieldClass,UClass * InitialScope,FName InitialName,bool bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect=false)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339072)

<a id="sym-1295362"></a>

## FMemberReference::FindRemappedField

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 363 · function

```
TFieldType * FMemberReference::FindRemappedField(UClass * InitialScope,FName InitialName,bool bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect=false)
```

AST · строки 363–368

```
366 Возвращает FFieldVariant(FindRemappedField(TFieldType::StaticClass(), InitialScope, InitialName, bInitialScopeMustBeOwnerOfFieldForParentScopeRedirect)).Get<TFieldType>()
```

<a id="sym-1295363"></a>

## FMemberReference::InitFieldRedirectMap

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 372 · prototype

```
void FMemberReference::InitFieldRedirectMap()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339058)

Комментарий исходника

```
Init the field redirect map (if not already done) from .ini file entries
```

<a id="sym-1295364"></a>

## FMemberReference::GetClassToUse

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 380 · prototype

```
UClass * FMemberReference::GetClassToUse(UClass * InClass,bool bUseUpToDateClass)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339059)

Комментарий исходника

```
@return the 'real' generated class for blueprint classes, but only if we're already passed through CompileClassLayout
```

<a id="sym-1295365"></a>

## FMemberReference::ResolveMemberImpl

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 383 · prototype

```
TFieldType * FMemberReference::ResolveMemberImpl(UClass * SelfScope,TFieldTypeClass * FieldClas,const bool bAlwaysFollowRedirects,const bool bIsUFunctionOrMulticastDelegate) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339066)

<a id="sym-1295366"></a>

## FMemberReference::ResolveMemberProperty

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 385 · prototype

```
FProperty * FMemberReference::ResolveMemberProperty(UClass * SelfScope,const bool bAlwaysFollowRedirects,FFieldClass * FieldClass) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339068)

<a id="sym-1295367"></a>

## FMemberReference::ResolveMemberFunction

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 386 · prototype

```
UFunction * FMemberReference::ResolveMemberFunction(UClass * SelfScope,const bool bAlwaysFollowRedirects) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339069)

<a id="sym-1295368"></a>

## FMemberReference::FillSimpleMemberReference

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 390 · function

```
void FMemberReference::FillSimpleMemberReference(const TFieldType * InField,FSimpleMemberReference & OutReference)
```

AST · строки 390–403

```
392 Вызывает OutReference.Reset()
394 Если (InField)
396   Объявляет — FMemberReference TempMemberReference;
397   Вызывает TempMemberReference.SetFromField<TFieldType>(InField, false)
399   Записывает в OutReference.MemberName значение TempMemberReference.MemberName
400   Записывает в OutReference.MemberParent значение TempMemberReference.MemberParent
401   Записывает в OutReference.MemberGuid значение TempMemberReference.MemberGuid
```

<a id="sym-1295369"></a>

## FMemberReference::ResolveSimpleMemberReference

Source/Runtime/Engine/Classes/Engine/MemberReference.h, строка 406 · function

```
TFieldType * FMemberReference::ResolveSimpleMemberReference(const FSimpleMemberReference & Reference,UClass * SelfScope=nullptr)
```

AST · строки 406–423

```
408 Объявляет — FMemberReference TempMemberReference;
410 Объявляет — const FName Name = Reference.MemberGuid.IsValid() ? NAME_None : Reference.MemberName;
411 Записывает в TempMemberReference.MemberName значение Name
412 Записывает в TempMemberReference.MemberGuid значение Reference.MemberGuid
413 Записывает в TempMemberReference.MemberParent значение Reference.MemberParent
415 Объявляет — auto Result = TempMemberReference.ResolveMember<TFieldType>(SelfScope);
416 Если (!Result && (Name != Reference.MemberName))
418   Записывает в TempMemberReference.MemberName значение Reference.MemberName
419   Записывает в Result значение TempMemberReference.ResolveMember<TFieldType>(SelfScope)
422 Возвращает Result
```

<a id="sym-1295370"></a>

## UMeshSimplificationSettings::GetContainerName

Source/Runtime/Engine/Classes/Engine/MeshSimplificationSettings.h, строка 16 · prototype

```
FName UMeshSimplificationSettings::GetContainerName() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339186)

<a id="sym-1295371"></a>

## UMeshSimplificationSettings::GetCategoryName

Source/Runtime/Engine/Classes/Engine/MeshSimplificationSettings.h, строка 17 · prototype

```
FName UMeshSimplificationSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339187)

<a id="sym-1295372"></a>

## UMeshSimplificationSettings::SetMeshReductionModuleName

Source/Runtime/Engine/Classes/Engine/MeshSimplificationSettings.h, строка 19 · prototype

```
void UMeshSimplificationSettings::SetMeshReductionModuleName(FName InMeshReductionModuleName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339188)

<a id="sym-1295373"></a>

## UMeshSimplificationSettings::PostInitProperties

Source/Runtime/Engine/Classes/Engine/MeshSimplificationSettings.h, строка 29 · prototype

```
void UMeshSimplificationSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339189)

<a id="sym-1295374"></a>

## UMeshSimplificationSettings::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/MeshSimplificationSettings.h, строка 31 · prototype

```
void UMeshSimplificationSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339190)

<a id="sym-1295375"></a>

## FPurchaseInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/MicroTransactionBase.h, строка 60 · prototype

```
FPurchaseInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295376"></a>

## UMicroTransactionBase::Init

Source/Runtime/Engine/Classes/Engine/MicroTransactionBase.h, строка 101 · prototype

```
void UMicroTransactionBase::Init()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349553)

<a id="sym-1295377"></a>

## UMicroTransactionBase::QueryForAvailablePurchases

Source/Runtime/Engine/Classes/Engine/MicroTransactionBase.h, строка 109 · prototype

```
bool UMicroTransactionBase::QueryForAvailablePurchases()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349554)

Комментарий исходника

```
Query system for what purchases are available. Will fire a MTD_PurchaseQueryComplete
if this function returns true.

@return True if the query started successfully (delegate will receive final result)
```

<a id="sym-1295378"></a>

## UMicroTransactionBase::IsAllowedToMakePurchases

Source/Runtime/Engine/Classes/Engine/MicroTransactionBase.h, строка 114 · prototype

```
bool UMicroTransactionBase::IsAllowedToMakePurchases()
```

[Разбор связанной реализации](symbols-1350.md#sym-1349555)

Комментарий исходника

```
@return True if the user is allowed to make purchases - should give a nice message if not
```

<a id="sym-1295379"></a>

## UMicroTransactionBase::BeginPurchase

Source/Runtime/Engine/Classes/Engine/MicroTransactionBase.h, строка 124 · prototype

```
bool UMicroTransactionBase::BeginPurchase(int32 Index)
```

Комментарий исходника

```
Triggers a product purchase. Will fire a MTF_PurchaseComplete if this function
returns true.

@param Index which product to purchase

@param True if the purchase was kicked off (delegate will receive final result)
```

<a id="sym-1295380"></a>

## FNaniteAssemblyBoneInfluence::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 18 · prototype

```
FNaniteAssemblyBoneInfluence::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295381"></a>

## FNaniteAssemblyBoneInfluence::operator ==

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 26 · function

```
bool FNaniteAssemblyBoneInfluence::operator ==(const FNaniteAssemblyBoneInfluence & Other) const
```

AST · строки 26–29

```
28 Возвращает BoneIndex == Other.BoneIndex && FMath::IsNearlyEqual(BoneWeight, Other.BoneWeight)
```

<a id="sym-1295382"></a>

## FNaniteAssemblyBoneInfluence::operator !=

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 30 · function

```
bool FNaniteAssemblyBoneInfluence::operator !=(const FNaniteAssemblyBoneInfluence & Other) const
```

AST · строки 30–30

```
30 Возвращает !(*this == Other)
```

<a id="sym-1295383"></a>

## FNaniteAssemblyNode::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 47 · prototype

```
FNaniteAssemblyNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295384"></a>

## FNaniteAssemblyNode::operator ==

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 65 · function

```
bool FNaniteAssemblyNode::operator ==(const FNaniteAssemblyNode & Other) const
```

AST · строки 65–71

```
67 Возвращает PartIndex == Other.PartIndex && TransformSpace == Other.TransformSpace && Transform.Equals(Other.Transform) && BoneInfluences == Other.BoneInfluences
```

<a id="sym-1295385"></a>

## FNaniteAssemblyNode::operator !=

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 72 · function

```
bool FNaniteAssemblyNode::operator !=(const FNaniteAssemblyNode & Other) const
```

AST · строки 72–72

```
72 Возвращает !(*this == Other)
```

<a id="sym-1295386"></a>

## FNaniteAssemblyPart::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 79 · prototype

```
FNaniteAssemblyPart::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295387"></a>

## FNaniteAssemblyPart::operator ==

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 89 · function

```
bool FNaniteAssemblyPart::operator ==(const FNaniteAssemblyPart & Other) const
```

AST · строки 89–93

```
91 Возвращает MeshObjectPath == Other.MeshObjectPath && MaterialRemap == Other.MaterialRemap
```

<a id="sym-1295388"></a>

## FNaniteAssemblyPart::operator !=

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 94 · function

```
bool FNaniteAssemblyPart::operator !=(const FNaniteAssemblyPart & Other) const
```

AST · строки 94–94

```
94 Возвращает !(*this == Other)
```

<a id="sym-1295389"></a>

## FNaniteAssemblyData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 101 · prototype

```
FNaniteAssemblyData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295390"></a>

## FNaniteAssemblyData::IsValid

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 111 · function

```
const bool FNaniteAssemblyData::IsValid() const
```

AST · строки 111–111

```
111 Возвращает Parts.Num() > 0 && Nodes.Num() > 0
```

<a id="sym-1295391"></a>

## FNaniteAssemblyData::operator ==

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 112 · function

```
bool FNaniteAssemblyData::operator ==(const FNaniteAssemblyData & Other) const
```

AST · строки 112–112

```
112 Возвращает Parts == Other.Parts && Nodes == Other.Nodes
```

<a id="sym-1295392"></a>

## FNaniteAssemblyData::operator !=

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 113 · function

```
bool FNaniteAssemblyData::operator !=(const FNaniteAssemblyData & Other) const
```

AST · строки 113–113

```
113 Возвращает !(*this == Other)
```

<a id="sym-1295393"></a>

## FNaniteAssemblyData::SerializeForDDC

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 115 · function

```
void FNaniteAssemblyData::SerializeForDDC(FArchive & Ar)
```

AST · строки 115–130

```
117 Объявляет — bool bValid = IsValid();
118 Операция — Ar << bValid
119 Если (bValid)
121   Перебор — for (FNaniteAssemblyPart& Part : Parts)
123     Объявляет — FString Path = Part.MeshObjectPath.ToString();
124     Операция — Ar << Path
125     Операция — Ar << Part.MaterialRemap
127   Операция — Ar << Nodes
```

<a id="sym-1295394"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 134 · function

```
FArchive & operator <<(FArchive & Ar,FNaniteAssemblyBoneInfluence & Influence)
```

Границы Ctags · строки 134–140

```
136 Операция — Ar << Influence.BoneIndex
137 Операция — Ar << Influence.BoneWeight
139 Возвращает Ar
```

<a id="sym-1295395"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 143 · function

```
FArchive & operator <<(FArchive & Ar,FNaniteAssemblyNode & Node)
```

Границы Ctags · строки 143–151

```
145 Операция — Ar << Node.PartIndex
146 Операция — Ar << Node.TransformSpace
147 Операция — Ar << Node.Transform
148 Операция — Ar << Node.BoneInfluences
150 Возвращает Ar
```

<a id="sym-1295396"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 154 · function

```
FArchive & operator <<(FArchive & Ar,FNaniteAssemblyPart & Part)
```

Границы Ctags · строки 154–160

```
156 Операция — Ar << Part.MeshObjectPath
157 Операция — Ar << Part.MaterialRemap
159 Возвращает Ar
```

<a id="sym-1295397"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/NaniteAssemblyData.h, строка 163 · function

```
FArchive & operator <<(FArchive & Ar,FNaniteAssemblyData & Data)
```

Границы Ctags · строки 163–169

```
165 Операция — Ar << Data.Parts
166 Операция — Ar << Data.Nodes
168 Возвращает Ar
```

<a id="sym-1295398"></a>

## ANavigationObjectBase::GetSimpleCollisionCylinder

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 36 · prototype

```
void ANavigationObjectBase::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339450)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1295399"></a>

## ANavigationObjectBase::PostEditMove

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 39 · prototype

```
void ANavigationObjectBase::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339451)

<a id="sym-1295400"></a>

## ANavigationObjectBase::PostEditUndo

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 40 · prototype

```
void ANavigationObjectBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339452)

<a id="sym-1295401"></a>

## ANavigationObjectBase::ShouldBeBased

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 45 · prototype

```
bool ANavigationObjectBase::ShouldBeBased()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339454)

Комментарий исходника

```
@todo document
```

<a id="sym-1295402"></a>

## ANavigationObjectBase::FindBase

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 47 · prototype

```
void ANavigationObjectBase::FindBase()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339455)

Комментарий исходника

```
@todo document
```

<a id="sym-1295403"></a>

## ANavigationObjectBase::Validate

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 54 · prototype

```
void ANavigationObjectBase::Validate()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339456)

Комментарий исходника

```
Check to make sure the navigation is at a valid point. 
Detect when path building is going to move a pathnode around
This may be undesirable for LDs (ie b/c cover links define slots by offsets)
```

<a id="sym-1295404"></a>

## ANavigationObjectBase::GetNavPhysicsVolume

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 57 · prototype

```
class:APhysicsVolume * ANavigationObjectBase::GetNavPhysicsVolume()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339453)

Комментарий исходника

```
Return Physics Volume for this Actor. *
```

<a id="sym-1295405"></a>

## ANavigationObjectBase::GetNavAgentLocation

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 60 · function

```
FVector ANavigationObjectBase::GetNavAgentLocation() const
```

Возвращает результат GetActorLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает GetActorLocation()
```

<a id="sym-1295406"></a>

## ANavigationObjectBase::GetMoveGoalReachTest

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 61 · prototype

```
void ANavigationObjectBase::GetMoveGoalReachTest(const AActor * MovingActor,const FVector & MoveOffset,FVector & GoalOffset,float & GoalRadius,float & GoalHalfHeight) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339457)

<a id="sym-1295407"></a>

## ANavigationObjectBase::GetCapsuleComponent

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 66 · function

```
class:UCapsuleComponent * ANavigationObjectBase::GetCapsuleComponent() const
```

AST · строки 66–66

```
66 Возвращает CapsuleComponent
```

<a id="sym-1295408"></a>

## ANavigationObjectBase::GetGoodSprite

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 68 · function

```
class:UBillboardComponent * ANavigationObjectBase::GetGoodSprite() const
```

AST · строки 68–68

```
68 Возвращает GoodSprite
```

<a id="sym-1295409"></a>

## ANavigationObjectBase::GetBadSprite

Source/Runtime/Engine/Classes/Engine/NavigationObjectBase.h, строка 70 · function

```
class:UBillboardComponent * ANavigationObjectBase::GetBadSprite() const
```

AST · строки 70–70

```
70 Возвращает BadSprite
```

<a id="sym-1295410"></a>

## NetConnectionHelper::HasDisabledBandwidthThrottling

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 73 · prototype

```
bool NetConnectionHelper::HasDisabledBandwidthThrottling()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339976)

<a id="sym-1295411"></a>

## LexToString

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 102 · prototype

```
const TCHAR * LexToString(const EConnectionState Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1318.md#sym-1317345)

<a id="sym-1295412"></a>

## EClientLoginState::ToString

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 128 · function

```
const TCHAR * EClientLoginState::ToString(const EClientLoginState::Type EnumVal)
```

AST · строки 128–154

```
130 Выбор ветви — switch (EnumVal)
132   Ветка Invalid
134     Возвращает TEXT("Invalid")
136   Ветка LoggingIn
138     Возвращает TEXT("LoggingIn")
140   Ветка Welcomed
142     Возвращает TEXT("Welcomed")
144   Ветка ReceivedJoin
146     Возвращает TEXT("ReceivedJoin")
148   Ветка CleanedUp
150     Возвращает TEXT("CleanedUp")
153 Возвращает TEXT("")
```

<a id="sym-1295413"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 174 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnReceivedRawPacket,void *,int32,bool &)
```

Явное объявление · строки 174–174

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReceivedRawPacket,void *,int32,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1295414"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 183 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnLowLevelSend,void *,int32,bool &)
```

Явное объявление · строки 183–183

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLowLevelSend,void *,int32,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1295415"></a>

## FDelayedPacket::FDelayedPacket

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 213 · function

```
FDelayedPacket::FDelayedPacket(uint8 * InData,int32 InSizeBits,FOutPacketTraits & InTraits)
```

AST · строки 213–222

```
214 Инициализирует — : Data() , SizeBits(InSizeBits) , Traits(InTraits)
218 Объявляет — int32 SizeBytes = FMath::DivideAndRoundUp(SizeBits, 8);
220 Вызывает Data.AddUninitialized(SizeBytes)
221 Вызывает FMemory::Memcpy(Data.GetData(), InData, SizeBytes)
```

<a id="sym-1295416"></a>

## FDelayedPacket::CountBytes

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 224 · function

```
void FDelayedPacket::CountBytes(FArchive & Ar) const
```

Передаёт управление Data.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает Data.CountBytes(Ar)
```

<a id="sym-1295417"></a>

## FDelayedIncomingPacket::CountBytes

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 240 · function

```
void FDelayedIncomingPacket::CountBytes(FArchive & Ar) const
```

AST · строки 240–247

```
242 Если (PacketData.IsValid())
244   Вызывает PacketData->CountMemory(Ar)
246 Вызывает Ar.CountBytes(sizeof(ReinjectionTime), sizeof(ReinjectionTime))
```

<a id="sym-1295418"></a>

## FWrittenChannelsRecord::FWrittenChannelsRecord

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 276 · function

```
FWrittenChannelsRecord::FWrittenChannelsRecord(size_t InitialSize=DefaultInitialSize)
```

AST · строки 276–280

```
277 Инициализирует — : ChannelRecord(InitialSize) , LastPacketId(-1)
279 Пустое тело функции.
```

<a id="sym-1295419"></a>

## UNetConnection::IsInternalAck

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 346 · function

```
bool UNetConnection::IsInternalAck() const
```

AST · строки 346–346

```
346 Возвращает bInternalAck
```

<a id="sym-1295420"></a>

## UNetConnection::SetInternalAck

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 347 · function

```
void UNetConnection::SetInternalAck(bool bValue)
```

AST с фрагментами · строки 347–353

```
349 Записывает в bInternalAck значение bValue
350 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InternalAck = bValue;
352 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1295421"></a>

## UNetConnection::IsReplay

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 355 · function

```
bool UNetConnection::IsReplay() const
```

AST · строки 355–355

```
355 Возвращает bReplay
```

<a id="sym-1295422"></a>

## UNetConnection::SetReplay

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 356 · function

```
void UNetConnection::SetReplay(bool bValue)
```

Выполняет присваивание bReplay из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–359

```
358 Записывает в bReplay значение bValue
```

<a id="sym-1295423"></a>

## UNetConnection::IsReplayReady

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 361 · function

```
bool UNetConnection::IsReplayReady() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 361–361

```
361 Возвращает false
```

<a id="sym-1295424"></a>

## UNetConnection::IsForceInitialDirty

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 363 · function

```
bool UNetConnection::IsForceInitialDirty() const
```

AST · строки 363–363

```
363 Возвращает bForceInitialDirty
```

<a id="sym-1295425"></a>

## UNetConnection::SetForceInitialDirty

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 364 · function

```
void UNetConnection::SetForceInitialDirty(bool bValue)
```

Выполняет присваивание bForceInitialDirty из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–367

```
366 Записывает в bForceInitialDirty значение bValue
```

<a id="sym-1295426"></a>

## UNetConnection::IsUnlimitedBunchSizeAllowed

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 375 · function

```
bool UNetConnection::IsUnlimitedBunchSizeAllowed() const
```

AST · строки 375–375

```
375 Возвращает bUnlimitedBunchSizeAllowed
```

<a id="sym-1295427"></a>

## UNetConnection::SetUnlimitedBunchSizeAllowed

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 376 · function

```
void UNetConnection::SetUnlimitedBunchSizeAllowed(bool bValue)
```

Выполняет присваивание bUnlimitedBunchSizeAllowed из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–379

```
378 Записывает в bUnlimitedBunchSizeAllowed значение bValue
```

<a id="sym-1295428"></a>

## UNetConnection::~UNetConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 382 · prototype

```
UNetConnection::~UNetConnection()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339991)

Комментарий исходника

```
Destructor
```

<a id="sym-1295429"></a>

## UNetConnection::ResetPacketBitCounts

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 414 · prototype

```
void UNetConnection::ResetPacketBitCounts()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340129)

Комментарий исходника

```
Sets all of the bit-tracking variables to zero.
```

<a id="sym-1295430"></a>

## UNetConnection::GetActorsStarvedByClassTimeMap

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 425 · function

```
TMap<FString,TArray<float>> & UNetConnection::GetActorsStarvedByClassTimeMap()
```

Границы Ctags · строки 425–425

```
425 Возвращает ActorsStarvedByClassTimeMap
```

<a id="sym-1295431"></a>

## UNetConnection::ResetActorsStarvedByClassTimeMap

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 428 · function

```
void UNetConnection::ResetActorsStarvedByClassTimeMap()
```

Передаёт управление ActorsStarvedByClassTimeMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 428–428

```
428 Вызывает ActorsStarvedByClassTimeMap.Empty()
```

<a id="sym-1295432"></a>

## UNetConnection::GetClientHandshakeId

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 431 · prototype

```
uint32 UNetConnection::GetClientHandshakeId() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340016)

Комментарий исходника

```
Get the client handshake id for this connection.
```

<a id="sym-1295433"></a>

## UNetConnection::SetClientHandshakeId

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 434 · prototype

```
void UNetConnection::SetClientHandshakeId(uint32 InClientHandshakeId)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340017)

Комментарий исходника

```
Set the client handshake id for this connection.
```

<a id="sym-1295434"></a>

## UNetConnection::GetConnectionState

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 444 · prototype

```
const EConnectionState UNetConnection::GetConnectionState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1295435"></a>

## UNetConnection::SetConnectionState

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 445 · prototype

```
void UNetConnection::SetConnectionState(EConnectionState ConnectionState)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340019)

<a id="sym-1295436"></a>

## UNetConnection::IsClosingOrClosed

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 448 · prototype

```
bool UNetConnection::IsClosingOrClosed() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340021)

Комментарий исходника

```
Returns true if this connection's state is USOCK_Closing or USOCK_Closed. No new data should be sent in this case.
```

<a id="sym-1295437"></a>

## UNetConnection::GetLastRecvAckTime

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 500 · function

```
double UNetConnection::GetLastRecvAckTime() const
```

AST · строки 500–500

```
500 Возвращает LastRecvAckTimestamp
```

<a id="sym-1295438"></a>

## UNetConnection::GetConnectTime

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 501 · function

```
double UNetConnection::GetConnectTime() const
```

AST · строки 501–501

```
501 Возвращает ConnectTimestamp
```

<a id="sym-1295439"></a>

## UNetConnection::GetAverageJitterInMS

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 563 · function

```
float UNetConnection::GetAverageJitterInMS() const
```

AST · строки 563–563

```
563 Возвращает AverageJitterInMS
```

<a id="sym-1295440"></a>

## UNetConnection::GetInTotalHandlerPackets

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 602 · function

```
int32 UNetConnection::GetInTotalHandlerPackets() const
```

AST · строки 602–605

```
604 Возвращает InTotalHandlerPackets
```

<a id="sym-1295441"></a>

## UNetConnection::GetInLossPercentage

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 609 · function

```
const FNetConnectionPacketLoss & UNetConnection::GetInLossPercentage() const
```

Границы Ctags · строки 609–609

```
609 Возвращает InPacketsLossPercentage
```

<a id="sym-1295442"></a>

## UNetConnection::GetOutLossPercentage

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 610 · function

```
const FNetConnectionPacketLoss & UNetConnection::GetOutLossPercentage() const
```

Границы Ctags · строки 610–610

```
610 Возвращает OutPacketsLossPercentage
```

<a id="sym-1295443"></a>

## UNetConnection::GetNetworkCustomVersion

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 667 · prototype

```
uint32 UNetConnection::GetNetworkCustomVersion(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340161)

<a id="sym-1295444"></a>

## UNetConnection::SetNetworkCustomVersions

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 668 · prototype

```
void UNetConnection::SetNetworkCustomVersions(const FCustomVersionContainer & CustomVersions)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340162)

<a id="sym-1295445"></a>

## UNetConnection::GetSharedNetTickMutex

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 675 · prototype

```
FTransactionallySafeCriticalSection & UNetConnection::GetSharedNetTickMutex()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340163)

<a id="sym-1295446"></a>

## UNetConnection::GetConnectionHandle

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 686 · function

```
UE::Net::FConnectionHandle UNetConnection::GetConnectionHandle() const
```

AST · строки 686–689

```
688 Возвращает ConnectionHandle
```

<a id="sym-1295447"></a>

## UNetConnection::GetConnectionId

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 692 · function

```
uint32 UNetConnection::GetConnectionId() const
```

AST · строки 692–695

```
694 Возвращает ConnectionHandle.IsParentConnection() ? ConnectionHandle.GetParentConnectionId() : UE::Net::FConnectionHandle().GetParentConnectionId()
```

<a id="sym-1295448"></a>

## UNetConnection::SetConnectionId

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 698 · function

```
void UNetConnection::SetConnectionId(uint32 InConnectionId)
```

AST · строки 698–702

```
701 Записывает в ConnectionHandle значение UE::Net::FConnectionHandle(InConnectionId)
```

<a id="sym-1295449"></a>

## UNetConnection::GetParentConnectionId

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 706 · prototype

```
uint32 UNetConnection::GetParentConnectionId() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340157)

Комментарий исходника

```
If this is a child connection it will return the topmost parent coonnection ID, otherwise it will return its own ID.
```

<a id="sym-1295450"></a>

## UNetConnection::GetInTraceCollector

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 708 · prototype

```
FNetTraceCollector * UNetConnection::GetInTraceCollector() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1296.md#sym-1295677) · [вариант 2](symbols-1296.md#sym-1295679)

<a id="sym-1295451"></a>

## UNetConnection::GetOutTraceCollector

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 709 · prototype

```
FNetTraceCollector * UNetConnection::GetOutTraceCollector() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1296.md#sym-1295678) · [вариант 2](symbols-1296.md#sym-1295680)

<a id="sym-1295452"></a>

## UNetConnection::GetConnectionViewTarget

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 712 · prototype

```
AActor * UNetConnection::GetConnectionViewTarget() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340008)

Комментарий исходника

```
Returns the view target for this connection. Controlled by the player controller when one is assigned. The view target is the owning actor when no PC's are assigned or the PC's view target is invalid
```

<a id="sym-1295453"></a>

## UNetConnection::RemoveActorChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 718 · function

```
void UNetConnection::RemoveActorChannel(AActor * Actor)
```

AST · строки 718–725

```
720 Вызывает ActorChannels.Remove(Actor)
721 Если (ReplicationConnectionDriver)
723   Вызывает ReplicationConnectionDriver->NotifyActorChannelRemoved(Actor)
```

<a id="sym-1295454"></a>

## UNetConnection::AddActorChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 727 · function

```
void UNetConnection::AddActorChannel(AActor * Actor,UActorChannel * Channel)
```

AST · строки 727–734

```
729 Вызывает ActorChannels.Add(Actor, Channel)
730 Если (ReplicationConnectionDriver)
732   Вызывает ReplicationConnectionDriver->NotifyActorChannelAdded(Actor, Channel)
```

<a id="sym-1295455"></a>

## UNetConnection::FindActorChannelRef

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 736 · function

```
UActorChannel * UNetConnection::FindActorChannelRef(const TWeakObjectPtr<AActor> & Actor)
```

Возвращает результат ActorChannels.FindRef с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает ActorChannels.FindRef(Actor)
```

<a id="sym-1295456"></a>

## UNetConnection::FindActorChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 741 · function

```
UActorChannel ** UNetConnection::FindActorChannel(const TWeakObjectPtr<AActor> & Actor)
```

Возвращает результат ActorChannels.Find с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает ActorChannels.Find(Actor)
```

<a id="sym-1295457"></a>

## UNetConnection::ContainsActorChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 746 · function

```
bool UNetConnection::ContainsActorChannel(const TWeakObjectPtr<AActor> & Actor)
```

Возвращает результат ActorChannels.Contains с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает ActorChannels.Contains(Actor)
```

<a id="sym-1295458"></a>

## UNetConnection::ActorChannelsNum

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 751 · function

```
int32 UNetConnection::ActorChannelsNum() const
```

Возвращает результат ActorChannels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 751–754

```
753 Возвращает ActorChannels.Num()
```

<a id="sym-1295459"></a>

## UNetConnection::ActorChannelConstIterator

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 756 · function

```
FActorChannelMap::TConstIterator UNetConnection::ActorChannelConstIterator() const
```

Возвращает результат ActorChannels.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает ActorChannels.CreateConstIterator()
```

<a id="sym-1295460"></a>

## UNetConnection::ActorChannelMap

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 761 · function

```
const FActorChannelMap & UNetConnection::ActorChannelMap() const
```

Границы Ctags · строки 761–764

```
763 Возвращает ActorChannels
```

<a id="sym-1295461"></a>

## UNetConnection::GetReplicationConnectionDriver

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 766 · function

```
UReplicationConnectionDriver * UNetConnection::GetReplicationConnectionDriver()
```

AST · строки 766–769

```
768 Возвращает ReplicationConnectionDriver
```

<a id="sym-1295462"></a>

## UNetConnection::SetReplicationConnectionDriver

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 771 · function

```
void UNetConnection::SetReplicationConnectionDriver(UReplicationConnectionDriver * NewReplicationConnectionDriver)
```

Выполняет присваивание ReplicationConnectionDriver из NewReplicationConnectionDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 771–774

```
773 Записывает в ReplicationConnectionDriver значение NewReplicationConnectionDriver
```

<a id="sym-1295463"></a>

## UNetConnection::TearDownReplicationConnectionDriver

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 776 · function

```
void UNetConnection::TearDownReplicationConnectionDriver()
```

AST · строки 776–783

```
778 Если (ReplicationConnectionDriver)
780   Вызывает ReplicationConnectionDriver->TearDown()
781   Записывает в ReplicationConnectionDriver значение nullptr
```

<a id="sym-1295464"></a>

## UNetConnection::SetPackageVersionUE

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 802 · function

```
void UNetConnection::SetPackageVersionUE(FPackageFileVersion InPackageVersionUE)
```

Выполняет присваивание PackageVersionUE из InPackageVersionUE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 802–802

```
802 Записывает в PackageVersionUE значение InPackageVersionUE
```

<a id="sym-1295465"></a>

## UNetConnection::SetPackageVersionLicenseeUE

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 805 · function

```
void UNetConnection::SetPackageVersionLicenseeUE(int32 InPackageVersionLicenseeUE)
```

Выполняет присваивание PackageVersionLicenseeUE из InPackageVersionLicenseeUE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 805–805

```
805 Записывает в PackageVersionLicenseeUE значение InPackageVersionLicenseeUE
```

<a id="sym-1295466"></a>

## UNetConnection::SetEngineVersion

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 808 · function

```
void UNetConnection::SetEngineVersion(const FEngineVersion & InEngineVersion)
```

Выполняет присваивание EngineVersion из InEngineVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 808–808

```
808 Записывает в EngineVersion значение InEngineVersion
```

<a id="sym-1295467"></a>

## UNetConnection::SetNetVersionsOnArchive

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 811 · prototype

```
void UNetConnection::SetNetVersionsOnArchive(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340160)

Комментарий исходника

```
Set version information on an archive that can be used for compatibility checks
```

<a id="sym-1295468"></a>

## UNetConnection::AddDestructionInfo

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 813 · function

```
void UNetConnection::AddDestructionInfo(FActorDestructionInfo * DestructionInfo)
```

AST · строки 813–827

```
815 Если (Driver && Driver->GetReplicationSystem())
817   Завершает вызов без значения
819 Если (ReplicationConnectionDriver)
821   Вызывает ReplicationConnectionDriver->NotifyAddDestructionInfo(DestructionInfo)
823 Иначе
825   Вызывает DestroyedStartupOrDormantActorGUIDs.Add(DestructionInfo->NetGUID)
```

<a id="sym-1295469"></a>

## UNetConnection::RemoveDestructionInfo

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 829 · function

```
void UNetConnection::RemoveDestructionInfo(FActorDestructionInfo * DestructionInfo)
```

AST · строки 829–843

```
831 Если (Driver && Driver->GetReplicationSystem())
833   Завершает вызов без значения
835 Если (ReplicationConnectionDriver)
837   Вызывает ReplicationConnectionDriver->NotifyRemoveDestructionInfo(DestructionInfo)
839 Иначе
841   Вызывает DestroyedStartupOrDormantActorGUIDs.Remove(DestructionInfo->NetGUID)
```

<a id="sym-1295470"></a>

## UNetConnection::ResetDestructionInfos

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 845 · function

```
void UNetConnection::ResetDestructionInfos()
```

AST · строки 845–859

```
847 Если (Driver && Driver->GetReplicationSystem())
849   Завершает вызов без значения
851 Если (ReplicationConnectionDriver)
853   Вызывает ReplicationConnectionDriver->NotifyResetDestructionInfo()
855 Иначе
857   Вызывает DestroyedStartupOrDormantActorGUIDs.Reset()
```

<a id="sym-1295471"></a>

## UNetConnection::GetDestroyedStartupOrDormantActorGUIDs

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 861 · function

```
TSet<FNetworkGUID> & UNetConnection::GetDestroyedStartupOrDormantActorGUIDs()
```

Границы Ctags · строки 861–861

```
861 Возвращает DestroyedStartupOrDormantActorGUIDs
```

<a id="sym-1295472"></a>

## UNetConnection::GetClientWorldPackageName

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 886 · function

```
FName UNetConnection::GetClientWorldPackageName() const
```

AST · строки 886–886

```
886 Возвращает ClientWorldPackageName
```

<a id="sym-1295473"></a>

## UNetConnection::SetClientWorldPackageName

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 888 · prototype

```
void UNetConnection::SetClientWorldPackageName(FName NewClientWorldPackageName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340057)

<a id="sym-1295474"></a>

## UNetConnection::UpdateLevelVisibility

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 898 · prototype

```
void UNetConnection::UpdateLevelVisibility(const struct FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340053)

Комментарий исходника

```
Called by PlayerController to tell connection about client level visibility change
```

<a id="sym-1295475"></a>

## UNetConnection::UpdateContainerVisibility

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 901 · prototype

```
void UNetConnection::UpdateContainerVisibility(UObject * Container,bool bVisible)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340055)

Комментарий исходника

```
Called by PlayerController to tell connection about client container visibility change
```

<a id="sym-1295476"></a>

## UNetConnection::GetClientMakingVisibleLevelNames

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 903 · function

```
const TSet<FName> & UNetConnection::GetClientMakingVisibleLevelNames() const
```

Границы Ctags · строки 903–903

```
903 Возвращает ClientMakingVisibleLevelNames
```

<a id="sym-1295477"></a>

## UNetConnection::UpdatePacketSimulationSettings

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 911 · prototype

```
void UNetConnection::UpdatePacketSimulationSettings()
```

Комментарий исходника

```
Copies the settings from the net driver to our local copy
```

<a id="sym-1295478"></a>

## UNetConnection::ReinjectDelayedPackets

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 937 · prototype

```
void UNetConnection::ReinjectDelayedPackets()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340064)

Комментарий исходника

```
Process incoming packets that have been delayed for long enough
```

<a id="sym-1295479"></a>

## UNetConnection::UpdateDelayedPackets

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 940 · prototype

```
void UNetConnection::UpdateDelayedPackets(const double CurrentRealtimeSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340105)

Комментарий исходника

```
Update local packets we queued to add latency and send those that are due
```

<a id="sym-1295480"></a>

## UNetConnection::SetLocalPlayerFunction

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 963 · prototype

```
void UNetConnection::SetLocalPlayerFunction(TFunction<class ULocalPlayer * (UNetConnection *,APlayerController *)> GetPlayerFunction)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340116)

Комментарий исходника

```
Set a callback that returns a local player to be used by HandleClientPlayer().
```

<a id="sym-1295481"></a>

## UNetConnection::GetLocalPlayerFunction

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 964 · prototype

```
TFunction<class ULocalPlayer * (UNetConnection *,APlayerController *)> UNetConnection::GetLocalPlayerFunction()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340117)

<a id="sym-1295482"></a>

## UNetConnection::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 976 · prototype

```
UNetConnection::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnConnectionOpened,UNetConnection *,APlayerController *,UNetConnection *)
```

Явное объявление · строки 976–976

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConnectionOpened,UNetConnection *,APlayerController *,UNetConnection *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1295483"></a>

## UNetConnection::GetOnConnectionOpened

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 980 · function

```
FOnConnectionOpened & UNetConnection::GetOnConnectionOpened()
```

Границы Ctags · строки 980–980

```
980 Возвращает OnConnectionOpened
```

<a id="sym-1295484"></a>

## UNetConnection::ShouldReplicateVoicePacketFrom

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 997 · prototype

```
bool UNetConnection::ShouldReplicateVoicePacketFrom(const FUniqueNetId & Sender)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340118)

Комментарий исходника

```
Called to determine if a voice packet should be replicated to this
connection or any of its child connections

@param Sender - the sender of the voice packet

@return true if it should be sent on this connection, false otherwise
```

<a id="sym-1295485"></a>

## UNetConnection::UNetConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1006 · prototype

```
UNetConnection::UNetConnection(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339989)

Комментарий исходника

```
Constructors and destructors.
```

<a id="sym-1295486"></a>

## UNetConnection::UNetConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1008 · prototype

```
UNetConnection::UNetConnection(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339990)

<a id="sym-1295487"></a>

## UNetConnection::Serialize

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1012 · prototype

```
void UNetConnection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340015)

<a id="sym-1295488"></a>

## UNetConnection::FinishDestroy

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1014 · prototype

```
void UNetConnection::FinishDestroy()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340043)

<a id="sym-1295489"></a>

## UNetConnection::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1016 · prototype

```
void UNetConnection::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340044)

<a id="sym-1295490"></a>

## UNetConnection::GetWorld

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1023 · prototype

```
UWorld * UNetConnection::GetWorld() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340045)

Комментарий исходника

```
Get the world the connection belongs to

@return  Returns the world of the net driver, or the owning actor on this connection
```

<a id="sym-1295491"></a>

## UNetConnection::Exec

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1030 · prototype

```
bool UNetConnection::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340046)

<a id="sym-1295492"></a>

## UNetConnection::ReadInput

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1035 · prototype

```
void UNetConnection::ReadInput(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340071)

Комментарий исходника

```
read input
```

<a id="sym-1295493"></a>

## UNetConnection::GetUChildConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1041 · function

```
UChildConnection * UNetConnection::GetUChildConnection()
```

AST · строки 1041–1044

```
1043 Возвращает NULL
```

<a id="sym-1295494"></a>

## UNetConnection::LowLevelGetRemoteAddress

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1047 · prototype

```
FString UNetConnection::LowLevelGetRemoteAddress(bool bAppendPort=false)
```

Явное объявление · строки 1047–1047

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295495"></a>

## UNetConnection::LowLevelDescribe

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1050 · prototype

```
FString UNetConnection::LowLevelDescribe()
```

Явное объявление · строки 1050–1050

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295496"></a>

## UNetConnection::Describe

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1053 · prototype

```
FString UNetConnection::Describe()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340030)

Комментарий исходника

```
Describe the connection.
```

<a id="sym-1295497"></a>

## UNetConnection::LowLevelSend

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1063 · prototype

```
void UNetConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

Явное объявление · строки 1063–1063

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295498"></a>

## UNetConnection::ValidateSendBuffer

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1067 · prototype

```
void UNetConnection::ValidateSendBuffer()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340058)

Комментарий исходника

```
Validates the FBitWriter to make sure it's not in an error state
```

<a id="sym-1295499"></a>

## UNetConnection::InitSendBuffer

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1070 · prototype

```
void UNetConnection::InitSendBuffer()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340059)

Комментарий исходника

```
Resets the FBitWriter to its default state
```

<a id="sym-1295500"></a>

## UNetConnection::AssertValid

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1073 · prototype

```
void UNetConnection::AssertValid()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340047)

Комментарий исходника

```
Make sure this connection is in a reasonable state.
```

<a id="sym-1295501"></a>

## UNetConnection::FlushNet

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1079 · prototype

```
void UNetConnection::FlushNet(bool bIgnoreSimulation=false)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340065)

Комментарий исходника

```
flushes any pending data, bundling it into a packet and sending it via LowLevelSend()
also handles network simulation settings (simulated lag, packet loss, etc) unless bIgnoreSimulation is true
```

<a id="sym-1295502"></a>

## UNetConnection::Tick

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1082 · prototype

```
void UNetConnection::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340103)

Комментарий исходника

```
Poll the connection. If it is timed out, close it.
```

<a id="sym-1295503"></a>

## UNetConnection::IsNetReady

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1086 · prototype

```
int32 UNetConnection::IsNetReady(bool bSaturate)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340068)

Комментарий исходника

```
Return whether this connection is ready for sending.
```

<a id="sym-1295504"></a>

## UNetConnection::IsNetReady

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1089 · prototype

```
bool UNetConnection::IsNetReady() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340069)

Комментарий исходника

```
Returns true if the connection is ready to send and has not exceeded the bandwidth limit yet.
```

<a id="sym-1295505"></a>

## UNetConnection::IsPacketSequenceWindowFull

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1095 · prototype

```
bool UNetConnection::IsPacketSequenceWindowFull(uint32 SafetyMargin=0U)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340070)

Комментарий исходника

```
Return whether this connection can send packets without exhausting the packet sequence history window, as it could cause packets to be NAKed even when they've been received by the remote peer. 
@param SafetyMargin A small number representing how many packets you would like to keep as a safety margin for heart beats or other important packets.
```

<a id="sym-1295506"></a>

## UNetConnection::HandleClientPlayer

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1103 · prototype

```
void UNetConnection::HandleClientPlayer(class APlayerController * PC,class UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340108)

Комментарий исходника

```
Handle the player controller client

@param PC player controller for this player
@param NetConnection the connection the player is communicating on
```

<a id="sym-1295507"></a>

## UNetConnection::GetAddrPort

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1106 · function

```
int32 UNetConnection::GetAddrPort(void)
```

AST · строки 1106–1113

```
1108 Если (RemoteAddr.IsValid())
1110   Возвращает RemoteAddr->GetPort()
1112 Возвращает 0
```

<a id="sym-1295508"></a>

## UNetConnection::GetChildConnectionWithNetPlayerIndex

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1116 · prototype

```
UChildConnection * UNetConnection::GetChildConnectionWithNetPlayerIndex(const int32 NetPlayerIndex)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340109)

Комментарий исходника

```
Return the child connection that uses the provided NetPlayerIndex.
```

<a id="sym-1295509"></a>

## UNetConnection::GetNetPlayerIndex

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1119 · prototype

```
bool UNetConnection::GetNetPlayerIndex(UChildConnection * ChildConnection,int32 * OutNetPlayerIndex)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340110)

Комментарий исходника

```
Return true if the provided child connection belongs to the parent and the NetPlayerIndex output to OutNetPlayerIndex.
```

<a id="sym-1295510"></a>

## UNetConnection::CreateChild

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1126 · prototype

```
UChildConnection * UNetConnection::CreateChild(int32 * OutNetPlayerIndex)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340111)

Комментарий исходника

```
Create and return a child connection and assign it a new NetPlayerIndex.

The new NetPlayerIndex is output in the argument OutNetPlayerIndex.
```

<a id="sym-1295511"></a>

## UNetConnection::CreateChildWithNetPlayerIndex

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1131 · prototype

```
UChildConnection * UNetConnection::CreateChildWithNetPlayerIndex(int32 NetPlayerIndex)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340112)

Комментарий исходника

```
Create and return a child connection and assign it a NetPlayerIndex provided as an argument.
```

<a id="sym-1295512"></a>

## UNetConnection::RemoveChild

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1139 · prototype

```
void UNetConnection::RemoveChild(UChildConnection * ChildConnection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340113)

Комментарий исходника

```
Remove a child connection from internal data structures.

This function won't actually close the child connection or perform any other clean-up. To close
the child connection call UChildConnection::CloseAndRemoveChild().
```

<a id="sym-1295513"></a>

## UNetConnection::GetRemoteAddr

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1147 · function

```
TSharedPtr<const FInternetAddr> UNetConnection::GetRemoteAddr()
```

AST · строки 1147–1147

```
1147 Возвращает RemoteAddr
```

<a id="sym-1295514"></a>

## UNetConnection::Close

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1153 · function

```
void UNetConnection::Close()
```

AST · строки 1153–1156

```
1155 Вызывает Close(FNetCloseResult())
```

<a id="sym-1295515"></a>

## UNetConnection::Close

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1163 · function

```
void UNetConnection::Close(FNetCloseResult && CloseReason)
```

AST · строки 1163–1166

```
1165 Вызывает Close(static_cast<FNetResult&&>(MoveTemp(CloseReason)))
```

<a id="sym-1295516"></a>

## UNetConnection::Close

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1173 · prototype

```
void UNetConnection::Close(FNetResult && CloseReason)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340022)

Комментарий исходника

```
Closes the connection (including sending a close notify across the network)

@param CloseReason	Specifies the reason for the Close
```

<a id="sym-1295517"></a>

## UNetConnection::GracefulClose

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1182 · prototype

```
void UNetConnection::GracefulClose(FNetResult && CloseReason)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340023)

Комментарий исходника

```
Starts a graceful close. If net.EnableGracefulClose is true, waits longer for reliable RPCs to be acknowledged before fully cleaning up the connection.
If net.EnableGracefulClose is false, immediately sends the control channel close bunch. Reliable RPCs may be lost.

@param CloseReason	Specifies the reason for the Close
```

<a id="sym-1295518"></a>

## UNetConnection::GracefulClose

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1190 · function

```
void UNetConnection::GracefulClose(FNetCloseResult && CloseReason)
```

AST · строки 1190–1193

```
1192 Вызывает GracefulClose(static_cast<FNetResult&&>(MoveTemp(CloseReason)))
```

<a id="sym-1295519"></a>

## UNetConnection::CleanUp

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1196 · prototype

```
void UNetConnection::CleanUp()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340032)

Комментарий исходника

```
closes the control channel, cleans up structures, and prepares for deletion
```

<a id="sym-1295520"></a>

## UNetConnection::InitBase

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1208 · prototype

```
void UNetConnection::InitBase(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339993)

Комментарий исходника

```
Initialize common settings for this connection instance

@param InDriver the net driver associated with this connection
@param InSocket the socket associated with this connection
@param InURL the URL to init with
@param InState the connection state to start with for this connection
@param InMaxPacket the max packet size that will be used for sending
@param InPacketOverhead the packet overhead for this connection type
```

<a id="sym-1295521"></a>

## UNetConnection::InitRemoteConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1221 · prototype

```
void UNetConnection::InitRemoteConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

Явное объявление · строки 1221–1221

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295522"></a>

## UNetConnection::InitLocalConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1234 · prototype

```
void UNetConnection::InitLocalConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

Явное объявление · строки 1234–1234

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295523"></a>

## UNetConnection::InitConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1244 · prototype

```
void UNetConnection::InitConnection(UNetDriver * InDriver,EConnectionState InState,const FURL & InURL,int32 InConnectionSpeed=0,int32 InMaxPacket=0)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339999)

Комментарий исходника

```
Initializes an "addressless" connection with the passed in settings

@param InDriver the net driver associated with this connection
@param InState the connection state to start with for this connection
@param InURL the URL to init with
@param InConnectionSpeed Optional connection speed override
```

<a id="sym-1295524"></a>

## UNetConnection::InitHandler

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1249 · prototype

```
void UNetConnection::InitHandler()
```

[Разбор связанной реализации](symbols-1340.md#sym-1340000)

Комментарий исходника

```
Initializes the PacketHandler
```

<a id="sym-1295525"></a>

## UNetConnection::InitSequence

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1257 · prototype

```
void UNetConnection::InitSequence(int32 IncomingSequence,int32 OutgoingSequence)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340003)

Комментарий исходника

```
Initializes the sequence numbers for the connection, usually from shared randomized data

@param IncomingSequence	The initial sequence number for incoming packets
@param OutgoingSequence	The initial sequence number for outgoing packets
```

<a id="sym-1295526"></a>

## UNetConnection::NotifyAnalyticsProvider

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1263 · prototype

```
void UNetConnection::NotifyAnalyticsProvider()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340005)

Комментарий исходника

```
Notification that the NetDriver analytics provider has been updated
NOTE: Can also mean disabled, e.g. during hotfix
```

<a id="sym-1295527"></a>

## UNetConnection::EnableEncryption

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1268 · prototype

```
void UNetConnection::EnableEncryption(const FEncryptionData & EncryptionData)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340009)

Комментарий исходника

```
Sets the encryption data and enables encryption.
```

<a id="sym-1295528"></a>

## UNetConnection::EnableEncryptionServer

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1273 · prototype

```
void UNetConnection::EnableEncryptionServer(const FEncryptionData & EncryptionData)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340010)

Комментарий исходника

```
Sets the encryption data, enables encryption, and sends the encryption ack to the client.
```

<a id="sym-1295529"></a>

## UNetConnection::SetEncryptionData

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1278 · prototype

```
void UNetConnection::SetEncryptionData(const FEncryptionData & EncryptionData)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340012)

Комментарий исходника

```
Sets the data for the underlying encryption packet handler component, but doesn't modify encryption enabled state.
```

<a id="sym-1295530"></a>

## UNetConnection::SendClientEncryptionAck

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1283 · prototype

```
void UNetConnection::SendClientEncryptionAck()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340011)

Комментарий исходника

```
Sends an NMT_EncryptionAck message
```

<a id="sym-1295531"></a>

## UNetConnection::EnableEncryption

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1288 · prototype

```
void UNetConnection::EnableEncryption()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340013)

Комментарий исходника

```
Enables encryption for the underlying encryption packet handler component.
```

<a id="sym-1295532"></a>

## UNetConnection::IsEncryptionEnabled

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1293 · prototype

```
bool UNetConnection::IsEncryptionEnabled() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340014)

Комментарий исходника

```
Returns true if encryption is enabled for this connection.
```

<a id="sym-1295533"></a>

## UNetConnection::RemoteAddressToString

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1299 · function

```
FString UNetConnection::RemoteAddressToString()
```

AST · строки 1299–1306

```
1301 Если (RemoteAddr.IsValid())
1303   Возвращает RemoteAddr->ToString(true)
1305 Возвращает TEXT("Invalid")
```

<a id="sym-1295534"></a>

## UNetConnection::CreateReplicatorForNewActorChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1310 · prototype

```
TSharedPtr<FObjectReplicator> UNetConnection::CreateReplicatorForNewActorChannel(UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340097)

Комментарий исходника

```
Called by UActorChannel. Handles creating a new replicator for an actor
```

<a id="sym-1295535"></a>

## UNetConnection::WriteBitsToSendBuffer

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1322 · prototype

```
int32 UNetConnection::WriteBitsToSendBuffer(const uint8 * Bits,const int32 SizeInBits,const uint8 * ExtraBits=NULL,const int32 ExtraSizeInBits=0,EWriteBitsDataType DataType=EWriteBitsDataType::Unknown)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340094)

Комментарий исходника

```
Appends the passed in data to the SendBuffer to be sent when FlushNet is called
@param Bits Data as bits to be appended to the send buffer
@param SizeInBits Number of bits to append
@param ExtraBits (optional) Second set of bits to be appended to the send buffer that need to send with the first set of bits
@param ExtraSizeInBits (optional) Number of secondary bits to append
@param TypeOfBits (optional) The type of data being written, for profiling and bandwidth tracking purposes
```

<a id="sym-1295536"></a>

## UNetConnection::GetFreeSendBufferBits

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1330 · prototype

```
int64 UNetConnection::GetFreeSendBufferBits()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340095)

Комментарий исходника

```
Returns number of bits left in current packet that can be used without causing a flush.
```

<a id="sym-1295537"></a>

## UNetConnection::PopLastStart

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1333 · prototype

```
void UNetConnection::PopLastStart()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340096)

Комментарий исходника

```
Pops the LastStart bits off of the send buffer, used for merging bunches
```

<a id="sym-1295538"></a>

## UNetConnection::ClientHasInitializedLevel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1339 · prototype

```
bool UNetConnection::ClientHasInitializedLevel(const ULevel * TestLevel) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340049)

Комментарий исходника

```
returns whether the client has initialized the given level
@return true if the client has initialized the given level, false otherwise
```

<a id="sym-1295539"></a>

## UNetConnection::ClientHasInitializedLevelFor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1346 · prototype

```
bool UNetConnection::ClientHasInitializedLevelFor(const AActor * TestActor) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340050)

Комментарий исходника

```
returns whether the client has initialized the level required for the given object
@return true if the client has initialized the level the object is in or the object is not in a level, false otherwise
```

<a id="sym-1295540"></a>

## UNetConnection::ReceivedRawPacket

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1354 · prototype

```
void UNetConnection::ReceivedRawPacket(void * Data,int32 Count)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340060)

Комментарий исходника

```
Allows the connection to process the raw data that was received

@param Data the data to process
@param Count the size of the data buffer to process
```

<a id="sym-1295541"></a>

## UNetConnection::SendRawBunch

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1357 · prototype

```
int32 UNetConnection::SendRawBunch(FOutBunch & Bunch,bool InAllowMerge,const FNetTraceCollector * BunchCollector)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340098)

Комментарий исходника

```
Send a raw bunch
```

<a id="sym-1295542"></a>

## UNetConnection::SendRawBunch

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1358 · function

```
int32 UNetConnection::SendRawBunch(FOutBunch & Bunch,bool InAllowMerge)
```

Возвращает результат SendRawBunch с аргументами Bunch, InAllowMerge, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1358–1358

```
1358 Возвращает SendRawBunch(Bunch, InAllowMerge, nullptr)
```

<a id="sym-1295543"></a>

## UNetConnection::GetMaxSingleBunchSizeBits

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1361 · function

```
int32 UNetConnection::GetMaxSingleBunchSizeBits() const
```

AST · строки 1361–1364

```
1363 Возвращает (MaxPacket * 8) - MAX_BUNCH_HEADER_BITS - MAX_PACKET_TRAILER_BITS - MAX_PACKET_HEADER_BITS - MaxPacketHandlerBits
```

<a id="sym-1295544"></a>

## UNetConnection::GetDriver

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1367 · function

```
UNetDriver * UNetConnection::GetDriver()
```

AST · строки 1367–1367

```
1367 Возвращает Driver
```

<a id="sym-1295545"></a>

## UNetConnection::GetDriver

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1368 · function

```
const UNetDriver * UNetConnection::GetDriver() const
```

AST · строки 1368–1368

```
1368 Возвращает Driver
```

<a id="sym-1295546"></a>

## UNetConnection::CreateChannelByName

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1371 · prototype

```
UChannel * UNetConnection::CreateChannelByName(const FName & ChName,EChannelCreateFlags CreateFlags,int32 ChannelIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340100)

Комментарий исходника

```
Create a channel.
```

<a id="sym-1295547"></a>

## UNetConnection::ReceivedPacket

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1378 · prototype

```
void UNetConnection::ReceivedPacket(FBitReader & Reader,bool bIsReinjectedPacket=false,bool bDispatchPacket=true)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340082)

Комментарий исходника

```
Handle a packet we just received. 
bIsReinjectedPacket is true if a packet is reprocessed after getting cached 
bDispatchPacket if true the packet will be processed (passed to DispatchPacket)
```

<a id="sym-1295548"></a>

## UNetConnection::DispatchPacket

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1385 · prototype

```
void UNetConnection::DispatchPacket(FBitReader & Reader,int32 PacketId,bool & bOutSkipAck,bool & bOutHasBunchErrors)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340084)

Комментарий исходника

```
Disassemble and dispatch packet.
PacketId is an id of the packet to dispatch
bOutSkipAck Flag that marks packet as dropped
```

<a id="sym-1295549"></a>

## UNetConnection::ReceivedNak

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1388 · prototype

```
void UNetConnection::ReceivedNak(int32 NakPacketId)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340074)

Комментарий исходника

```
Packet was negatively acknowledged.
```

<a id="sym-1295550"></a>

## UNetConnection::ResetGameWorldState

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1391 · prototype

```
void UNetConnection::ResetGameWorldState()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340119)

Комментарий исходника

```
Clear all Game specific state. Called during seamless travel
```

<a id="sym-1295551"></a>

## UNetConnection::SlowAssertValid

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1394 · function

```
void UNetConnection::SlowAssertValid()
```

AST · строки 1394–1399

```
1396 Ветка препроцессора — #if DO_GUARD_SLOW
1397   Вызывает AssertValid()
```

<a id="sym-1295552"></a>

## UNetConnection::GetVoiceChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1404 · prototype

```
class:UVoiceChannel * UNetConnection::GetVoiceChannel()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340101)

Комментарий исходника

```
@return Finds the voice channel for this connection or NULL if none
```

<a id="sym-1295553"></a>

## UNetConnection::FlushDormancy

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1406 · prototype

```
void UNetConnection::FlushDormancy(class AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340122)

<a id="sym-1295554"></a>

## UNetConnection::ForcePropertyCompare

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1409 · prototype

```
void UNetConnection::ForcePropertyCompare(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340123)

Комментарий исходника

```
Forces properties on this actor to do a compare for one frame (rather than share shadow state)
```

<a id="sym-1295555"></a>

## UNetConnection::FlushDormancyForObject

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1417 · prototype

```
void UNetConnection::FlushDormancyForObject(AActor * DormantActor,UObject * ReplicatedObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340124)

Комментарий исходника

```
Validate an objects dormancy state and prepare the object for replication again

@param DormantActor The dormant actor that owns the replicated object that needs to be flushed
@param ReplicatedObject The replicated object that is flushed.
```

<a id="sym-1295556"></a>

## UNetConnection::SetClientLoginState

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1423 · prototype

```
void UNetConnection::SetClientLoginState(const EClientLoginState::Type NewState)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340125)

Комментарий исходника

```
Wrapper for setting the current client login state, so we can trap for debugging, and verbosity purposes. 
Only valid on the server
```

<a id="sym-1295557"></a>

## UNetConnection::SetExpectedClientLoginMsgType

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1429 · prototype

```
void UNetConnection::SetExpectedClientLoginMsgType(const uint8 NewType)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340126)

Комментарий исходника

```
Wrapper for setting the current expected client login msg type. 
Only valid on the server
```

<a id="sym-1295558"></a>

## UNetConnection::IsClientMsgTypeValid

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1435 · prototype

```
bool UNetConnection::IsClientMsgTypeValid(const uint8 ClientMsgType)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340127)

Комментарий исходника

```
This function validates that ClientMsgType is the next expected msg type. 
Only valid on the server
```

<a id="sym-1295559"></a>

## UNetConnection::TrackLogsPerSecond

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1441 · prototype

```
bool UNetConnection::TrackLogsPerSecond()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340128)

Комментарий исходника

```
This function tracks the number of log calls per second for this client, 
and disconnects the client if it detects too many calls are made per second
```

<a id="sym-1295560"></a>

## UNetConnection::GetTimeoutValue

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1446 · prototype

```
float UNetConnection::GetTimeoutValue()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340102)

Комментарий исходника

```
Return current timeout value that should be used
```

<a id="sym-1295561"></a>

## UNetConnection::StartTickingChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1449 · function

```
void UNetConnection::StartTickingChannel(UChannel * Channel)
```

Передаёт управление ChannelsToTick.AddUnique с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 1449–1449

```
1449 Вызывает ChannelsToTick.AddUnique(Channel)
```

<a id="sym-1295562"></a>

## UNetConnection::StopTickingChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1452 · function

```
void UNetConnection::StopTickingChannel(UChannel * Channel)
```

Передаёт управление ChannelsToTick.Remove с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 1452–1452

```
1452 Вызывает ChannelsToTick.Remove(Channel)
```

<a id="sym-1295563"></a>

## UNetConnection::GetNumTickingChannels

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1454 · function

```
int32 UNetConnection::GetNumTickingChannels() const
```

Возвращает результат ChannelsToTick.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1454–1454

```
1454 Возвращает ChannelsToTick.Num()
```

<a id="sym-1295564"></a>

## UNetConnection::GetNetHistogram

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1456 · function

```
FHistogram UNetConnection::GetNetHistogram() const
```

AST · строки 1456–1456

```
1456 Возвращает NetConnectionHistogram
```

<a id="sym-1295565"></a>

## UNetConnection::HasReceivedClientPacket

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1459 · function

```
bool UNetConnection::HasReceivedClientPacket()
```

AST · строки 1459–1464

```
1463 Возвращает IsInternalAck() || Driver->ServerConnection != nullptr || InReliable[0] != InitInReliable
```

<a id="sym-1295566"></a>

## UNetConnection::SetPlayerOnlinePlatformName

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1470 · prototype

```
void UNetConnection::SetPlayerOnlinePlatformName(const FName InPlayerOnlinePlatformName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340130)

Комментарий исходника

```
Sets the PlayerOnlinePlatformName member.
Called by the engine during the login process with the NMT_Login message parameter.
```

<a id="sym-1295567"></a>

## UNetConnection::GetPlayerOnlinePlatformName

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1473 · function

```
FName UNetConnection::GetPlayerOnlinePlatformName() const
```

AST · строки 1473–1473

```
1473 Возвращает PlayerOnlinePlatformName
```

<a id="sym-1295568"></a>

## UNetConnection::SetAllowExistingChannelIndex

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1476 · prototype

```
void UNetConnection::SetAllowExistingChannelIndex(bool bAllow)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340086)

Комментарий исходника

```
Sets whether we handle opening channels with an index that already exists, used by replays to fast forward the packet stream
```

<a id="sym-1295569"></a>

## UNetConnection::SetProxyConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1479 · prototype

```
void UNetConnection::SetProxyConnection(bool bEnabled)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340087)

Комментарий исходника

```
Set to true if this connection's remote endpoint is a proxy.
```

<a id="sym-1295570"></a>

## UNetConnection::IsProxyConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1480 · prototype

```
bool UNetConnection::IsProxyConnection() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340088)

<a id="sym-1295571"></a>

## UNetConnection::RestoreRemappedChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1483 · prototype

```
void UNetConnection::RestoreRemappedChannel(const int32 ChIndex)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340085)

<a id="sym-1295572"></a>

## UNetConnection::SetIgnoreActorBunches

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1493 · prototype

```
void UNetConnection::SetIgnoreActorBunches(bool bInIgnoreActorBunches,TSet<FNetworkGUID> && InIgnoredBunchGuids)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340089)

Комментарий исходника

```
Sets whether or not we should ignore bunches for a specific set of NetGUIDs.
Should only be used with InternalAck.
```

<a id="sym-1295573"></a>

## UNetConnection::SetReserveDestroyedChannels

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1499 · prototype

```
void UNetConnection::SetReserveDestroyedChannels(bool bInReserveChannels)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340090)

Комментарий исходника

```
Sets whether or not we should track released channel indices, see also SetIgnoreReservedChannels
Should only be used with InternalAck.
```

<a id="sym-1295574"></a>

## UNetConnection::IsReservingDestroyedChannels

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1501 · function

```
bool UNetConnection::IsReservingDestroyedChannels() const
```

AST · строки 1501–1501

```
1501 Возвращает bReserveDestroyedChannels
```

<a id="sym-1295575"></a>

## UNetConnection::AddReservedChannel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1503 · function

```
void UNetConnection::AddReservedChannel(int32 ChIndex)
```

Передаёт управление ReservedChannels.Add с аргументами ChIndex. Сам вызов записан как отдельная инструкция.

AST · строки 1503–1503

```
1503 Вызывает ReservedChannels.Add(ChIndex)
```

<a id="sym-1295576"></a>

## UNetConnection::SetIgnoreReservedChannels

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1509 · prototype

```
void UNetConnection::SetIgnoreReservedChannels(bool bInIgnoreReservedChannels)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340091)

Комментарий исходника

```
Sets whether or not GetFreeChannelIndex should ignore reserved channels
Should only be used with InternalAck.
```

<a id="sym-1295577"></a>

## UNetConnection::GetOutgoingBunches

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1512 · function

```
TArray<FOutBunch * > & UNetConnection::GetOutgoingBunches()
```

Границы Ctags · строки 1512–1512

```
1512 Возвращает OutgoingBunches
```

<a id="sym-1295578"></a>

## UNetConnection::StoreDormantReplicator

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1515 · prototype

```
void UNetConnection::StoreDormantReplicator(AActor * OwnerActor,UObject * Object,const TSharedRef<FObjectReplicator> & ObjectReplicator)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340132)

Комментарий исходника

```
Store a replicator to the dormancy map and release its strong pointer to its object
```

<a id="sym-1295579"></a>

## UNetConnection::FindAndRemoveDormantReplicator

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1518 · prototype

```
TSharedPtr<FObjectReplicator> UNetConnection::FindAndRemoveDormantReplicator(AActor * OwnerActor,UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340133)

Комментарий исходника

```
Find a dormant replicator for the channel actor or one of its subobjects. Removes it from the map if found.
```

<a id="sym-1295580"></a>

## UNetConnection::RemoveDormantReplicator

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1521 · prototype

```
void UNetConnection::RemoveDormantReplicator(AActor * Actor,UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340134)

Комментарий исходника

```
Remove any reference to the dormant object replicator
```

<a id="sym-1295581"></a>

## UNetConnection::CleanupDormantReplicatorsForActor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1524 · prototype

```
void UNetConnection::CleanupDormantReplicatorsForActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340137)

Комментарий исходника

```
Remove the reference of all dormant object replicators owned by an actor
```

<a id="sym-1295582"></a>

## UNetConnection::ExecuteOnAllDormantReplicators

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1527 · prototype

```
void UNetConnection::ExecuteOnAllDormantReplicators(UE::Net::FExecuteForEachDormantReplicator ExecuteFunction)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340135)

Комментарий исходника

```
Trigger a callback on all dormant replicators of every dormant actor we stored
```

<a id="sym-1295583"></a>

## UNetConnection::ExecuteOnAllDormantReplicatorsOfActor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1530 · prototype

```
void UNetConnection::ExecuteOnAllDormantReplicatorsOfActor(AActor * OwnerActor,UE::Net::FExecuteForEachDormantReplicator ExecuteFunction)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340136)

Комментарий исходника

```
Trigger a callback on all dormant replicators owned by a dormant actor
```

<a id="sym-1295584"></a>

## UNetConnection::CleanupStaleDormantReplicators

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1533 · prototype

```
void UNetConnection::CleanupStaleDormantReplicators()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340139)

Комментарий исходника

```
Removes dormant object replicators from objects now invalid.
```

<a id="sym-1295585"></a>

## UNetConnection::PreTickDispatch

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1536 · prototype

```
void UNetConnection::PreTickDispatch()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340061)

Комментарий исходника

```
Called before Driver.TickDispatch processes received packets
```

<a id="sym-1295586"></a>

## UNetConnection::PostTickDispatch

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1539 · prototype

```
void UNetConnection::PostTickDispatch()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340062)

Комментарий исходника

```
Called after Driver.TickDispatch has processed received packets
```

<a id="sym-1295587"></a>

## UNetConnection::FlushPacketOrderCache

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1546 · prototype

```
void UNetConnection::FlushPacketOrderCache(bool bFlushWholeCache=false)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340063)

Комментарий исходника

```
Flush the cache of sequenced packets waiting for a missing packet. Will flush only up to the next missing packet, unless bFlushWholeCache is set.

@param bFlushWholeCache	Whether or not the whole cache should be flushed, or only flush up to the next missing packet
```

<a id="sym-1295588"></a>

## UNetConnection::GetTotalOutOfOrderPackets

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1553 · function

```
int32 UNetConnection::GetTotalOutOfOrderPackets() const
```

AST · строки 1553–1556

```
1555 Возвращает TotalOutOfOrderPacketsLost + TotalOutOfOrderPacketsRecovered + TotalOutOfOrderPacketsDuplicate
```

<a id="sym-1295589"></a>

## UNetConnection::GetTotalOutOfOrderPacketsLost

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1563 · function

```
int32 UNetConnection::GetTotalOutOfOrderPacketsLost() const
```

AST · строки 1563–1566

```
1565 Возвращает TotalOutOfOrderPacketsLost
```

<a id="sym-1295590"></a>

## UNetConnection::GetTotalOutOfOrderPacketsRecovered

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1573 · function

```
int32 UNetConnection::GetTotalOutOfOrderPacketsRecovered() const
```

AST · строки 1573–1576

```
1575 Возвращает TotalOutOfOrderPacketsRecovered
```

<a id="sym-1295591"></a>

## UNetConnection::GetTotalOutOfOrderPacketsDuplicate

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1583 · function

```
int32 UNetConnection::GetTotalOutOfOrderPacketsDuplicate() const
```

AST · строки 1583–1586

```
1585 Возвращает TotalOutOfOrderPacketsDuplicate
```

<a id="sym-1295592"></a>

## UNetConnection::SetPacketOSReceiveTime

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1594 · function

```
void UNetConnection::SetPacketOSReceiveTime(const FPacketTimestamp & InOSReceiveTime,bool bInIsOSReceiveTimeLocal)
```

AST · строки 1594–1598

```
1596 Записывает в LastOSReceiveTime значение InOSReceiveTime
1597 Записывает в bIsOSReceiveTimeLocal значение bInIsOSReceiveTimeLocal
```

<a id="sym-1295593"></a>

## UNetConnection::NotifyActorNetGUID

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1601 · function

```
void UNetConnection::NotifyActorNetGUID(UActorChannel * Channel)
```

AST · строки 1601–1601

```
1601 Пустое тело функции.
```

<a id="sym-1295594"></a>

## UNetConnection::ConsumeQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1608 · prototype

```
void UNetConnection::ConsumeQueuedActorDelinquencyAnalytics(FNetQueuedActorDelinquencyAnalytics & Out)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340144)

Комментарий исходника

```
Returns the current delinquency analytics and resets them.
This would be similar to calls to Get and Reset separately, except that the caller
will assume ownership of data in this case.
```

<a id="sym-1295595"></a>

## UNetConnection::GetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1611 · prototype

```
const FNetQueuedActorDelinquencyAnalytics & UNetConnection::GetQueuedActorDelinquencyAnalytics() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340145)

Комментарий исходника

```
Returns the current delinquency analytics.
```

<a id="sym-1295596"></a>

## UNetConnection::ResetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1614 · prototype

```
void UNetConnection::ResetQueuedActorDelinquencyAnalytics()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340146)

Комментарий исходника

```
Resets the current delinquency analytics.
```

<a id="sym-1295597"></a>

## UNetConnection::ConsumeSaturationAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1621 · prototype

```
void UNetConnection::ConsumeSaturationAnalytics(FNetConnectionSaturationAnalytics & Out)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340147)

Комментарий исходника

```
Returns the current saturation analytics and resets them.
This would be similar to calls to Get and Reset separately, except that the caller
will assume ownership of data in this case.
```

<a id="sym-1295598"></a>

## UNetConnection::GetSaturationAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1624 · prototype

```
const FNetConnectionSaturationAnalytics & UNetConnection::GetSaturationAnalytics() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340148)

Комментарий исходника

```
Returns the current saturation analytics.
```

<a id="sym-1295599"></a>

## UNetConnection::ResetSaturationAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1627 · prototype

```
void UNetConnection::ResetSaturationAnalytics()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340149)

Комментарий исходника

```
Resets the current saturation analytics.
```

<a id="sym-1295600"></a>

## UNetConnection::ConsumePacketAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1634 · prototype

```
void UNetConnection::ConsumePacketAnalytics(FNetConnectionPacketAnalytics & Out)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340150)

Комментарий исходника

```
Returns the current packet stability analytics and resets them.
This would be similar to calls to Get and Reset separately, except that the caller
will assume ownership of the data in this case.
```

<a id="sym-1295601"></a>

## UNetConnection::GetPacketAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1637 · prototype

```
const FNetConnectionPacketAnalytics & UNetConnection::GetPacketAnalytics() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340151)

Комментарий исходника

```
Returns the current packet stability analytics.
```

<a id="sym-1295602"></a>

## UNetConnection::ResetPacketAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1640 · prototype

```
void UNetConnection::ResetPacketAnalytics()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340152)

Комментарий исходника

```
Resets the current packet stability analytics.
```

<a id="sym-1295603"></a>

## UNetConnection::TrackReplicationForAnalytics

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1648 · prototype

```
void UNetConnection::TrackReplicationForAnalytics(const bool bWasSaturated)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340153)

Комментарий исходника

```
Called to notify the connection that we attempted to replicate its actors this frame.
This is primarily for analytics book keeping.

@param bWasSaturated		True if we failed to replicate all data because we were saturated.
```

<a id="sym-1295604"></a>

## UNetConnection::GetOutTotalNotifiedPackets

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1653 · function

```
uint32 UNetConnection::GetOutTotalNotifiedPackets() const
```

AST · строки 1653–1653

```
1653 Возвращает OutTotalNotifiedPackets
```

<a id="sym-1295605"></a>

## UNetConnection::SendChallengeControlMessage

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1656 · prototype

```
void UNetConnection::SendChallengeControlMessage()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340155)

Комментарий исходника

```
Sends the NMT_Challenge message
```

<a id="sym-1295606"></a>

## UNetConnection::SendChallengeControlMessage

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1659 · prototype

```
void UNetConnection::SendChallengeControlMessage(const FEncryptionKeyResponse & Response)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340156)

Комментарий исходника

```
Sends the NMT_Challenge message based on encryption response
```

<a id="sym-1295607"></a>

## UNetConnection::GetPendingCloseDueToReplicationFailure

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1661 · function

```
bool UNetConnection::GetPendingCloseDueToReplicationFailure() const
```

AST · строки 1661–1664

```
1663 Возвращает bConnectionPendingCloseDueToReplicationFailure
```

<a id="sym-1295608"></a>

## UNetConnection::SetPendingCloseDueToReplicationFailure

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1666 · prototype

```
void UNetConnection::SetPendingCloseDueToReplicationFailure()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340142)

<a id="sym-1295609"></a>

## UNetConnection::NotifyActorDestroyed

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1669 · prototype

```
void UNetConnection::NotifyActorDestroyed(AActor * Actor,bool IsSeamlessTravel=false)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340158)

Комментарий исходника

```
Called when owning network driver receives NotifyActorDestroyed.
```

<a id="sym-1295610"></a>

## UNetConnection::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1671 · prototype

```
void UNetConnection::NotifyActorChannelCleanedUp(UActorChannel * Channel,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340159)

<a id="sym-1295611"></a>

## UNetConnection::UpdateLevelStreamStatusChangedTransactionId

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1674 · prototype

```
FNetLevelVisibilityTransactionId UNetConnection::UpdateLevelStreamStatusChangedTransactionId(const ULevelStreaming * LevelObject,const FName PackageName,bool bShouldBeVisible)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340048)

Комментарий исходника

```
Update FNetLevelVisibilityTransactionId for server instigated level streaming
```

<a id="sym-1295612"></a>

## UNetConnection::GetPendingCloseDueToSocketSendFailure

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1678 · function

```
bool UNetConnection::GetPendingCloseDueToSocketSendFailure() const
```

AST · строки 1678–1681

```
1680 Возвращает bConnectionPendingCloseDueToSocketSendFailure
```

<a id="sym-1295613"></a>

## UNetConnection::SetPendingCloseDueToSocketSendFailure

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1683 · prototype

```
void UNetConnection::SetPendingCloseDueToSocketSendFailure()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340143)

<a id="sym-1295614"></a>

## UNetConnection::CleanupDormantActorState

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1685 · prototype

```
void UNetConnection::CleanupDormantActorState()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340120)

<a id="sym-1295615"></a>

## UNetConnection::ClearDormantReplicatorsReference

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1687 · prototype

```
void UNetConnection::ClearDormantReplicatorsReference()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340121)

<a id="sym-1295616"></a>

## UNetConnection::DestroyOwningActor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1690 · prototype

```
void UNetConnection::DestroyOwningActor()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340033)

Комментарий исходника

```
During cleanup this will destroy the actor owned by this connection (generally a PlayerController)
```

<a id="sym-1295617"></a>

## UNetConnection::DestroyIgnoredActor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1693 · prototype

```
void UNetConnection::DestroyIgnoredActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340131)

Комментарий исходника

```
Called internally to destroy an actor during replay fast-forward when the actor channel index will be recycled
```

<a id="sym-1295618"></a>

## UNetConnection::HandleConnectionTimeout

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1696 · prototype

```
void UNetConnection::HandleConnectionTimeout(const FString & Error)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340107)

Комментарий исходника

```
This is called whenever a connection has passed the relative time to be considered timed out.
```

<a id="sym-1295619"></a>

## UNetConnection::NotifyConnectionUpdated

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1701 · prototype

```
void UNetConnection::NotifyConnectionUpdated()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340006)

Комментарий исходника

```
Notification that information about this connection may have been updated
```

<a id="sym-1295620"></a>

## UNetConnection::GetLastNotifiedPacketId

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1706 · prototype

```
int32 UNetConnection::GetLastNotifiedPacketId() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340007)

Комментарий исходника

```
Return last notified packet id
```

<a id="sym-1295621"></a>

## UNetConnection::OnStatelessHandshakeFailure

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1736 · prototype

```
void UNetConnection::OnStatelessHandshakeFailure(UE::Net::FStatelessHandshakeFailureInfo HandshakeFailureInfo)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340004)

Комментарий исходника

```
Called when the stateless handshake component is enabled and we received an handshake failure
```

<a id="sym-1295622"></a>

## UNetConnection::UpdateLevelVisibilityInternal

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1739 · prototype

```
void UNetConnection::UpdateLevelVisibilityInternal(const struct FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340054)

Комментарий исходника

```
Called by PlayerController to tell connection about client level visibility change
```

<a id="sym-1295623"></a>

## UNetConnection::UpdateContainerVisibilityInternal

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1742 · prototype

```
void UNetConnection::UpdateContainerVisibilityInternal(UObject * Container,bool bVisible)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340056)

Комментарий исходника

```
Called by PlayerController to tell connection about client container visibility change
```

<a id="sym-1295624"></a>

## UNetConnection::UpdateCachedLevelVisibility

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1745 · prototype

```
bool UNetConnection::UpdateCachedLevelVisibility(const FName & PackageName) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340051)

Комментарий исходника

```
Called internally to update cached acceleration map
```

<a id="sym-1295625"></a>

## UNetConnection::UpdateAllCachedLevelVisibility

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1748 · prototype

```
void UNetConnection::UpdateAllCachedLevelVisibility() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340052)

Комментарий исходника

```
Updates entire cached LevelVisibility map
```

<a id="sym-1295626"></a>

## UNetConnection::ShouldDropOutgoingPacketForLossSimulation

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1752 · prototype

```
bool UNetConnection::ShouldDropOutgoingPacketForLossSimulation(int64 NumBits) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340067)

<a id="sym-1295627"></a>

## UNetConnection::CheckOutgoingPacketEmulation

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1760 · prototype

```
bool UNetConnection::CheckOutgoingPacketEmulation(double CurrentTimeInS,FOutPacketTraits & Traits)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340066)

<a id="sym-1295628"></a>

## UNetConnection::CheckIncomingPacketEmulation

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1761 · prototype

```
bool UNetConnection::CheckIncomingPacketEmulation(double CurrentTimeInS,FBitReader & Reader)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340081)

<a id="sym-1295629"></a>

## UNetConnection::WritePacketHeader

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1765 · prototype

```
void UNetConnection::WritePacketHeader(FBitWriter & Writer)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340076)

Комментарий исходника

```
Write packetHeader
```

<a id="sym-1295630"></a>

## UNetConnection::WriteDummyPacketInfo

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1768 · prototype

```
void UNetConnection::WriteDummyPacketInfo(FBitWriter & Writer)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340077)

Комментарий исходника

```
Write placeholder bits for data filled before the real send (ServerFrameTime, JitterClockTime)
```

<a id="sym-1295631"></a>

## UNetConnection::WriteFinalPacketInfo

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1771 · prototype

```
void UNetConnection::WriteFinalPacketInfo(FBitWriter & Writer,double PacketSentTimeInS)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340078)

Комментарий исходника

```
Overwrite the dummy packet info values with real values before sending
```

<a id="sym-1295632"></a>

## UNetConnection::ReadPacketInfo

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1774 · prototype

```
bool UNetConnection::ReadPacketInfo(FBitReader & Reader,bool bHasPacketInfoPayload,FEngineNetworkCustomVersion::Type EngineNetVer)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340079)

Комментарий исходника

```
Read extended packet header information (ServerFrameTime)
```

<a id="sym-1295633"></a>

## UNetConnection::ReceivedAck

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1777 · prototype

```
void UNetConnection::ReceivedAck(int32 AckPacketId,FChannelsToClose & OutChannelsToClose)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340072)

Комментарий исходника

```
Packet was acknowledged as delivered
```

<a id="sym-1295634"></a>

## UNetConnection::ProcessJitter

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1780 · prototype

```
void UNetConnection::ProcessJitter(uint32 PacketJitterClockTimeMS)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340154)

Комментарий исходника

```
Calculate the average jitter while adding the new packet's jitter value
```

<a id="sym-1295635"></a>

## UNetConnection::PrepareWriteBitsToSendBuffer

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1783 · prototype

```
void UNetConnection::PrepareWriteBitsToSendBuffer(const int32 SizeInBits,const int32 ExtraSizeInBits)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340092)

Комментарий исходника

```
Flush outgoing packet if needed before we write data to it
```

<a id="sym-1295636"></a>

## UNetConnection::WriteBitsToSendBufferInternal

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1787 · prototype

```
int32 UNetConnection::WriteBitsToSendBufferInternal(const uint8 * Bits,const int32 SizeInBits,const uint8 * ExtraBits,const int32 ExtraSizeInBits,EWriteBitsDataType DataType=EWriteBitsDataType::Unknown)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340093)

Комментарий исходника

```
Write data to outgoing send buffer, PrepareWriteBitsToSendBuffer should be called before to make sure that
data will fit in packet.
```

<a id="sym-1295637"></a>

## UNetConnection::GetActorGUIDFromOpenBunch

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1852 · prototype

```
FNetworkGUID UNetConnection::GetActorGUIDFromOpenBunch(FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340080)

<a id="sym-1295638"></a>

## UNetConnection::GetFreeChannelIndex

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1927 · prototype

```
int32 UNetConnection::GetFreeChannelIndex(const FName & ChName) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340099)

<a id="sym-1295639"></a>

## UNetConnection::GetRepContextActor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1930 · function

```
AActor * UNetConnection::GetRepContextActor() const
```

AST · строки 1930–1930

```
1930 Возвращает RepContextActor
```

<a id="sym-1295640"></a>

## UNetConnection::GetRepContextLevel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1931 · function

```
ULevel * UNetConnection::GetRepContextLevel() const
```

AST · строки 1931–1931

```
1931 Возвращает RepContextLevel
```

<a id="sym-1295641"></a>

## UNetConnection::GetAutoFlush

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1933 · function

```
bool UNetConnection::GetAutoFlush() const
```

AST · строки 1933–1933

```
1933 Возвращает bAutoFlush
```

<a id="sym-1295642"></a>

## UNetConnection::SetAutoFlush

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1934 · function

```
void UNetConnection::SetAutoFlush(bool bValue)
```

Выполняет присваивание bAutoFlush из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1934–1934

```
1934 Записывает в bAutoFlush значение bValue
```

<a id="sym-1295643"></a>

## UNetConnection::GetRPCDoS

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1936 · function

```
FRPCDoSDetection * UNetConnection::GetRPCDoS()
```

Возвращает результат RPCDoS.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1936–1939

```
1938 Возвращает RPCDoS.Get()
```

<a id="sym-1295644"></a>

## UNetConnection::GetFaultRecovery

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1941 · function

```
UE::Net::FNetConnectionFaultRecovery * UNetConnection::GetFaultRecovery()
```

Возвращает результат FaultRecovery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1941–1944

```
1943 Возвращает FaultRecovery.Get()
```

<a id="sym-1295645"></a>

## UNetConnection::GetNetPing

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1946 · function

```
UE::Net::FNetPing * UNetConnection::GetNetPing()
```

Возвращает результат NetPing.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1946–1949

```
1948 Возвращает NetPing.Get()
```

<a id="sym-1295646"></a>

## UNetConnection::SendCloseReason

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1957 · function

```
void UNetConnection::SendCloseReason(FNetCloseResult && CloseReason)
```

AST · строки 1957–1960

```
1959 Вызывает SendCloseReason(static_cast<FNetResult&&>(MoveTemp(CloseReason)))
```

<a id="sym-1295647"></a>

## UNetConnection::SendCloseReason

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1968 · prototype

```
void UNetConnection::SendCloseReason(FNetResult && CloseReason)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340026)

Комментарий исходника

```
Sends an NMT_CloseReason message, with the specified close reason or close reason chain.
Called automatically by UNetConnection::Close, but should be called beforehand if sending a packet that will trigger a remote close.

@param CloseReason	The close reason or close reason chain to send
```

<a id="sym-1295648"></a>

## UNetConnection::HandleReceiveCloseReason

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1975 · prototype

```
void UNetConnection::HandleReceiveCloseReason(const FString & CloseReasonList)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340027)

Комментарий исходника

```
Handles parsing/validation and logging of NMT_CloseReason messages

@param CloseReasonList	Delimited list of close reasons
```

<a id="sym-1295649"></a>

## UNetConnection::HandleReceiveNetUpgrade

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1985 · prototype

```
bool UNetConnection::HandleReceiveNetUpgrade(uint32 RemoteNetworkVersion,EEngineNetworkRuntimeFeatures RemoteNetworkFeatures,UE::Net::ENetUpgradeSource NetUpgradeSource=UE::Net::ENetUpgradeSource::ControlChannel)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340029)

Комментарий исходника

```
Handles receiving NMT_Upgrade messages (including at stateless handshake level)

@param RemoteNetworkVersion		The net version of the remote side
@param RemoteNetworkFeatures		The net runtime features of the remote side
@param NetUpgradeSource			The source of the net upgrade message
@return Return true if the connection could be upgraded and we can restart the handshake process. Return false if the upgrade was impossible and the connection must disconnect.
```

<a id="sym-1295650"></a>

## UNetConnection::HandleNetResultOrClose

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1994 · prototype

```
void UNetConnection::HandleNetResultOrClose(ENetCloseResult InResult)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340025)

Комментарий исходника

```
Attempts to recover from a NetConnection error, and closes the connection if that fails

@param InResult		The type of error result being handled
```

<a id="sym-1295651"></a>

## UNetConnection::TryClosePendingGracefulClose

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 1999 · prototype

```
void UNetConnection::TryClosePendingGracefulClose()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340024)

Комментарий исходника

```
If this connection is in the USOCK_Closing state, check whether all reliables have been acknowledged, if so, actually Close (send control channel close bunch).
```

<a id="sym-1295652"></a>

## UNetConnection::InitChannelData

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2004 · prototype

```
void UNetConnection::InitChannelData()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339992)

<a id="sym-1295653"></a>

## UNetConnection::SetConnectionHandle

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2006 · function

```
void UNetConnection::SetConnectionHandle(UE::Net::FConnectionHandle Handle)
```

Выполняет присваивание ConnectionHandle из Handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2006–2009

```
2008 Записывает в ConnectionHandle значение Handle
```

<a id="sym-1295654"></a>

## UNetConnection::GetDormantFlushedObjectsForActor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2019 · prototype

```
UE::Net::FDormantObjectMap * UNetConnection::GetDormantFlushedObjectsForActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340140)

Комментарий исходника

```
Retrieve stored set of replicated sub-objects of the given actor at the time of the last dormancy flush
This data is cleared when the actor is processed by ReplicateActor

@param Actor		The actor to retrieve the object map for
@return A map of network guids to weak object pointers
```

<a id="sym-1295655"></a>

## UNetConnection::ClearDormantFlushedObjectsForActor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2026 · prototype

```
void UNetConnection::ClearDormantFlushedObjectsForActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340141)

Комментарий исходника

```
Clear stored flushed replicated sub-objects for a given actor, generally after replication or when the actor is destroyed

@param Actor		The actor to clear the flushed object data for
```

<a id="sym-1295656"></a>

## FScopedRepContext::FScopedRepContext

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2032 · prototype

```
FScopedRepContext::FScopedRepContext(UNetConnection * InConnection,AActor * InActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340176)

<a id="sym-1295657"></a>

## FScopedRepContext::FScopedRepContext

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2034 · function

```
FScopedRepContext::FScopedRepContext(UNetConnection * InConnection,ULevel * InLevel)
```

AST · строки 2034–2044

```
2035 Инициализирует — : Connection(InConnection)
2037 Если (Connection)
2039   Вызывает check(!Connection->RepContextActor)
2040   Вызывает check(!Connection->RepContextLevel)
2042   Записывает в Connection->RepContextLevel значение InLevel
```

<a id="sym-1295658"></a>

## FScopedRepContext::~FScopedRepContext

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2046 · function

```
FScopedRepContext::~FScopedRepContext()
```

AST · строки 2046–2053

```
2048 Если (Connection)
2050   Записывает в Connection->RepContextActor значение nullptr
2051   Записывает в Connection->RepContextLevel значение nullptr
```

<a id="sym-1295659"></a>

## FScopedRepContext::FScopedRepContext

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2055 · prototype

```
FScopedRepContext::FScopedRepContext(FScopedRepContext &&)
```

Явное объявление · строки 2055–2055

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1295660"></a>

## FScopedRepContext::FScopedRepContext

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2056 · prototype

```
FScopedRepContext::FScopedRepContext(const FScopedRepContext &)
```

Явное объявление · строки 2056–2056

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1295661"></a>

## FScopedRepContext::operator =

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2057 · prototype

```
FScopedRepContext & FScopedRepContext::operator =(const FScopedRepContext &)
```

Явное объявление · строки 2057–2057

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1295662"></a>

## FScopedRepContext::operator =

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2058 · prototype

```
FScopedRepContext & FScopedRepContext::operator =(FScopedRepContext &&)
```

Явное объявление · строки 2058–2058

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1295663"></a>

## FNetConnectionSettings::FNetConnectionSettings

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2067 · function

```
FNetConnectionSettings::FNetConnectionSettings(UNetConnection * InConnection)
```

AST · строки 2067–2076

```
2069 Ветка препроцессора — #if DO_ENABLE_NET_TEST
2070   Записывает в PacketLag значение InConnection->PacketSimulationSettings.PktLag
2071   Записывает в PacketLoss значение InConnection->PacketSimulationSettings.PktLoss
2072   Ветка препроцессора — #else
2073     Записывает в PacketLag значение 0
2074     Записывает в PacketLoss значение 0
```

<a id="sym-1295664"></a>

## FNetConnectionSettings::FNetConnectionSettings

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2078 · function

```
FNetConnectionSettings::FNetConnectionSettings(int32 InPacketLag)
```

AST · строки 2078–2082

```
2080 Записывает в PacketLag значение InPacketLag
2081 Записывает в PacketLoss значение 0
```

<a id="sym-1295665"></a>

## FNetConnectionSettings::ApplyTo

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2084 · function

```
void FNetConnectionSettings::ApplyTo(UNetConnection * Connection)
```

AST · строки 2084–2090

```
2086 Ветка препроцессора — #if DO_ENABLE_NET_TEST
2087   Записывает в Connection->PacketSimulationSettings.PktLag значение PacketLag
2088   Записывает в Connection->PacketSimulationSettings.PktLoss значение PacketLoss
```

<a id="sym-1295666"></a>

## FScopedNetConnectionSettings::FScopedNetConnectionSettings

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2101 · function

```
FScopedNetConnectionSettings::FScopedNetConnectionSettings(UNetConnection * InConnection,FNetConnectionSettings NewSettings,bool Apply=true)
```

AST · строки 2101–2109

```
2101 Инициализирует — : Connection(InConnection), OldSettings(InConnection), ShouldApply(Apply)
2104 Если (ShouldApply)
2106   Вызывает Connection->FlushNet()
2107   Вызывает NewSettings.ApplyTo(Connection.Get())
```

<a id="sym-1295667"></a>

## FScopedNetConnectionSettings::~FScopedNetConnectionSettings

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2110 · function

```
FScopedNetConnectionSettings::~FScopedNetConnectionSettings()
```

AST · строки 2110–2118

```
2112 Объявляет — UNetConnection* LocalConnection = Connection.Get();
2113 Если (LocalConnection && ShouldApply)
2115   Вызывает LocalConnection->FlushNet()
2116   Вызывает OldSettings.ApplyTo(LocalConnection)
```

<a id="sym-1295668"></a>

## USimulatedClientNetConnection::LowLevelSend

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2133 · function

```
void USimulatedClientNetConnection::LowLevelSend(void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

AST · строки 2133–2133

```
2133 Пустое тело функции.
```

<a id="sym-1295669"></a>

## USimulatedClientNetConnection::HandleClientPlayer

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2134 · prototype

```
void USimulatedClientNetConnection::HandleClientPlayer(APlayerController * PC,UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340165)

<a id="sym-1295670"></a>

## USimulatedClientNetConnection::LowLevelGetRemoteAddress

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2135 · function

```
FString USimulatedClientNetConnection::LowLevelGetRemoteAddress(bool bAppendPort=false)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2135–2135

```
2135 Возвращает FString()
```

<a id="sym-1295671"></a>

## USimulatedClientNetConnection::ClientHasInitializedLevel

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2136 · function

```
bool USimulatedClientNetConnection::ClientHasInitializedLevel(const ULevel * TestLevel) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2136–2136

```
2136 Возвращает true
```

<a id="sym-1295672"></a>

## USimulatedClientNetConnection::DestroyOwningActor

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2138 · function

```
void USimulatedClientNetConnection::DestroyOwningActor()
```

AST · строки 2138–2138

```
2138 Пустое тело функции.
```

<a id="sym-1295673"></a>

## USimulatedClientNetConnection::GetRemoteAddr

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2140 · function

```
TSharedPtr<const FInternetAddr> USimulatedClientNetConnection::GetRemoteAddr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2140–2140

```
2140 Возвращает nullptr
```

<a id="sym-1295674"></a>

## USimulatedClientNetConnection::InitRemoteConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2142 · function

```
void USimulatedClientNetConnection::InitRemoteConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

AST · строки 2142–2142

```
2142 Пустое тело функции.
```

<a id="sym-1295675"></a>

## USimulatedClientNetConnection::InitLocalConnection

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2143 · function

```
void USimulatedClientNetConnection::InitLocalConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

AST · строки 2143–2143

```
2143 Пустое тело функции.
```

<a id="sym-1295676"></a>

## USimulatedClientNetConnection::LowLevelDescribe

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2145 · function

```
FString USimulatedClientNetConnection::LowLevelDescribe()
```

Возвращает результат TEXT с аргументами "Simulated Client". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2145–2145

```
2145 Возвращает TEXT("Simulated Client")
```

<a id="sym-1295677"></a>

## UNetConnection::GetInTraceCollector

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2150 · function

```
FNetTraceCollector * UNetConnection::GetInTraceCollector() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_NET_TRACE_ENABLED
```

AST · строки 2150–2150

```
2150 Возвращает InTraceCollector
```

<a id="sym-1295678"></a>

## UNetConnection::GetOutTraceCollector

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2151 · function

```
FNetTraceCollector * UNetConnection::GetOutTraceCollector() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_NET_TRACE_ENABLED
```

AST · строки 2151–2151

```
2151 Возвращает OutTraceCollector
```

<a id="sym-1295679"></a>

## UNetConnection::GetInTraceCollector

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2153 · function

```
FNetTraceCollector * UNetConnection::GetInTraceCollector() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_NET_TRACE_ENABLED → #else
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2153–2153

```
2153 Возвращает nullptr
```

<a id="sym-1295680"></a>

## UNetConnection::GetOutTraceCollector

Source/Runtime/Engine/Classes/Engine/NetConnection.h, строка 2154 · function

```
FNetTraceCollector * UNetConnection::GetOutTraceCollector() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_NET_TRACE_ENABLED → #else
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2154–2154

```
2154 Возвращает nullptr
```

<a id="sym-1295681"></a>

## UE::Net::FScopedIgnoreStaticActorDestruction::FScopedIgnoreStaticActorDestruction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 370 · prototype

```
UE::Net::FScopedIgnoreStaticActorDestruction::FScopedIgnoreStaticActorDestruction()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340246)

<a id="sym-1295682"></a>

## UE::Net::FScopedIgnoreStaticActorDestruction::~FScopedIgnoreStaticActorDestruction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 371 · prototype

```
UE::Net::FScopedIgnoreStaticActorDestruction::~FScopedIgnoreStaticActorDestruction()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340247)

<a id="sym-1295683"></a>

## UE::Net::FScopedIgnoreStaticActorDestruction::UE_NONCOPYABLE

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 373 · prototype

```
UE::Net::FScopedIgnoreStaticActorDestruction::UE_NONCOPYABLE(FScopedIgnoreStaticActorDestruction)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1295684"></a>

## UE::Net::ShouldIgnoreStaticActorDestruction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 379 · prototype

```
bool UE::Net::ShouldIgnoreStaticActorDestruction()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340248)

<a id="sym-1295685"></a>

## UE::Net::CountReplicatedSubObjectsOfActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 382 · prototype

```
uint32 UE::Net::CountReplicatedSubObjectsOfActor(AActor * ReplicatedActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340249)

Комментарий исходника

```
Utility function that counts the number of replicated subobjects owned by a given actor. Be aware that this function is not cheap because it needs to iterate and count all replicated components and their subobjects too.
```

<a id="sym-1295686"></a>

## DECLARE_DELEGATE_SevenParams

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 421 · prototype

```
DECLARE_DELEGATE_SevenParams(FOnSendRPC,AActor *,UFunction *,void *,FOutParmRec *,FFrame *,UObject *,bool &)
```

Явное объявление · строки 421–421

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSendRPC,AActor *,UFunction *,void *,FOutParmRec *,FFrame *,UObject *,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:102  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type, Param7Type))
```

<a id="sym-1295687"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 427 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FShouldSkipRepNotifies)
```

Явное объявление · строки 427–427

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldSkipRepNotifies). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1295688"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 445 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnConsiderListUpdate,const ConsiderListUpdateParams & UpdateParams,int32 & OutUpdated,const TArray<FNetworkObjectInfo * > & ConsiderList)
```

Явное объявление · строки 445–445

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConsiderListUpdate,const ConsiderListUpdateParams & UpdateParams,int32 & OutUpdated,const TArray<FNetworkObjectInfo * > & ConsiderList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1295689"></a>

## FPacketSimulationSettings::LoadConfig

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 590 · prototype

```
void FPacketSimulationSettings::LoadConfig(const TCHAR * OptionalQualifier=nullptr)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339757)

Комментарий исходника

```
reads in settings from the .ini file 
@note: overwrites all previous settings
```

<a id="sym-1295690"></a>

## FPacketSimulationSettings::LoadEmulationProfile

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 596 · prototype

```
bool FPacketSimulationSettings::LoadEmulationProfile(const TCHAR * ProfileName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339758)

Комментарий исходника

```
Load a preconfigured emulation profile from the .ini
Returns true if the given profile existed
```

<a id="sym-1295691"></a>

## FPacketSimulationSettings::ApplySettings

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 601 · prototype

```
void FPacketSimulationSettings::ApplySettings(const FPacketSimulationSettings & NewSettings)
```

Комментарий исходника

```
Force new emulation settings and ignore config or cmdline values
```

<a id="sym-1295692"></a>

## FPacketSimulationSettings::ValidateSettings

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 606 · prototype

```
void FPacketSimulationSettings::ValidateSettings()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339760)

Комментарий исходника

```
Ensure that settings have proper values
```

<a id="sym-1295693"></a>

## FPacketSimulationSettings::ResetSettings

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 607 · prototype

```
void FPacketSimulationSettings::ResetSettings()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339759)

<a id="sym-1295694"></a>

## FPacketSimulationSettings::ShouldDropPacketOfSize

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 612 · function

```
bool FPacketSimulationSettings::ShouldDropPacketOfSize(int32 NumBits) const
```

AST · строки 612–617

```
614 Объявляет — const bool bIsBigEnough = NumBits > PktLossMinSize * 8;
615 Объявляет — const bool bIsSmallEnough = PktLossMaxSize == 0 || NumBits < PktLossMaxSize * 8;
616 Возвращает bIsBigEnough && bIsSmallEnough
```

<a id="sym-1295695"></a>

## FPacketSimulationSettings::ParseSettings

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 625 · prototype

```
bool FPacketSimulationSettings::ParseSettings(const TCHAR * Stream,const TCHAR * OptionalQualifier=nullptr)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339763)

Комментарий исходника

```
Reads the settings from a string: command line or an exec

@param Stream the string to read the settings from
@Param OptionalQualifier: optional string to prepend to Pkt* settings. E.g, "GameNetDriverPktLoss=50"
```

<a id="sym-1295696"></a>

## FPacketSimulationSettings::ParseHelper

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 627 · prototype

```
bool FPacketSimulationSettings::ParseHelper(const TCHAR * Cmd,const TCHAR * Name,int32 & Value,const TCHAR * OptionalQualifier)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339764)

<a id="sym-1295697"></a>

## FPacketSimulationSettings::ConfigHelperInt

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 629 · prototype

```
bool FPacketSimulationSettings::ConfigHelperInt(const TCHAR * Name,int32 & Value,const TCHAR * OptionalQualifier)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339761)

<a id="sym-1295698"></a>

## FPacketSimulationSettings::ConfigHelperBool

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 630 · prototype

```
bool FPacketSimulationSettings::ConfigHelperBool(const TCHAR * Name,bool & Value,const TCHAR * OptionalQualifier)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339762)

<a id="sym-1295699"></a>

## FActorDestructionInfo::FActorDestructionInfo

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 636 · function

```
FActorDestructionInfo::FActorDestructionInfo()
```

AST · строки 636–639

```
637 Инициализирует — : Reason(EChannelCloseReason::Destroyed) , bIgnoreDistanceCulling(false)
639 Пустое тело функции.
```

<a id="sym-1295700"></a>

## FActorDestructionInfo::CountBytes

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 652 · function

```
void FActorDestructionInfo::CountBytes(FArchive & Ar)
```

Передаёт управление PathName.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 652–655

```
654 Вызывает PathName.CountBytes(Ar)
```

<a id="sym-1295701"></a>

## FNetDriverReplicationSystemConfig::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 662 · prototype

```
FNetDriverReplicationSystemConfig::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295702"></a>

## FActorPriority::FActorPriority

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 720 · function

```
FActorPriority::FActorPriority()
```

AST · строки 720–722

```
720 Инициализирует — : Priority(0), ActorInfo(NULL), Channel(NULL), DestructionInfo(NULL)
722 Пустое тело функции.
```

<a id="sym-1295703"></a>

## FActorPriority::FActorPriority

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 724 · prototype

```
FActorPriority::FActorPriority(class UNetConnection * InConnection,UActorChannel * InChannel,FNetworkObjectInfo * InActorInfo,const TArray<struct FNetViewer> & Viewers,bool bLowBandwidth)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340386)

<a id="sym-1295704"></a>

## FActorPriority::FActorPriority

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 725 · prototype

```
FActorPriority::FActorPriority(class UNetConnection * InConnection,FActorDestructionInfo * DestructInfo,const TArray<struct FNetViewer> & Viewers)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340387)

<a id="sym-1295705"></a>

## FCompareFActorPriority::operator ()

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 730 · function

```
bool FCompareFActorPriority::operator ()(const FActorPriority & A,const FActorPriority & B) const
```

Результат определяет оператор < для левого операнда B.Priority и правого операнда A.Priority.

AST · строки 730–733

```
732 Возвращает B.Priority < A.Priority
```

<a id="sym-1295706"></a>

## FChannelDefinition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 740 · prototype

```
FChannelDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1295707"></a>

## FChannelDefinition::FChannelDefinition

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 769 · function

```
FChannelDefinition::FChannelDefinition()
```

AST · строки 769–780

```
769 Инициализирует — : ChannelName(NAME_None), ClassName(NAME_None), ChannelClass(nullptr), StaticChannelIndex(INDEX_NONE), bTickOnCreate(false), bServerOpen(false), bClientOpen(false), bInitialServer(false), bInitialClient(false)
779 Пустое тело функции.
```

<a id="sym-1295708"></a>

## FDisconnectedClient::FDisconnectedClient

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 794 · function

```
FDisconnectedClient::FDisconnectedClient(TSharedRef<const FInternetAddr> & InAddress,double InDisconnectTime)
```

AST · строки 794–798

```
795 Инициализирует — : Address(InAddress) , DisconnectTime(InDisconnectTime)
797 Пустое тело функции.
```

<a id="sym-1295709"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 807 · prototype

```
ENUM_CLASS_FLAGS(EProcessRemoteFunctionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1295710"></a>

## UNetDriver::InternalProcessRemoteFunction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 816 · prototype

```
void UNetDriver::InternalProcessRemoteFunction(class AActor * Actor,class UObject * SubObject,class UNetConnection * Connection,class UFunction * Function,void * Parms,FOutParmRec * OutParms,FFrame * Stack,bool bIsServer)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340330)

<a id="sym-1295711"></a>

## UNetDriver::InternalProcessRemoteFunctionPrivate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 828 · prototype

```
void UNetDriver::InternalProcessRemoteFunctionPrivate(class AActor * Actor,class UObject * SubObject,class UNetConnection * Connection,class UFunction * Function,void * Parms,FOutParmRec * OutParms,FFrame * Stack,const bool bIsServer,EProcessRemoteFunctionFlags & RemoteFunctionFlags)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340331)

<a id="sym-1295712"></a>

## UNetDriver::~UNetDriver

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 842 · prototype

```
UNetDriver::~UNetDriver()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340253)

Комментарий исходника

```
Destructor
```

<a id="sym-1295713"></a>

## UNetDriver::GetNetServerMaxTickRate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 880 · function

```
int32 UNetDriver::GetNetServerMaxTickRate() const
```

AST с фрагментами · строки 880–885

```
882 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return NetServerMaxTickRate;
884 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1295714"></a>

## UNetDriver::SetNetServerMaxTickRate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 888 · prototype

```
void UNetDriver::SetNetServerMaxTickRate(int32 InServerMaxTickRate)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340503)

Комментарий исходника

```
Override the configured server tick rate. Value is in ticks per second.
```

<a id="sym-1295715"></a>

## UNetDriver::TryUpgradeNetworkFeatures

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 891 · prototype

```
void UNetDriver::TryUpgradeNetworkFeatures(EEngineNetworkRuntimeFeatures RemoteFeatures)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340320)

Комментарий исходника

```
Change the netdriver to have runtime features compatible with the remote connection.
```

<a id="sym-1295716"></a>

## UNetDriver::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 899 · prototype

```
UNetDriver::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnNetServerMaxTickRateChanged,UNetDriver *,int32,int32)
```

Явное объявление · строки 899–899

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNetServerMaxTickRateChanged,UNetDriver *,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1295717"></a>

## UNetDriver::IsKnownChannelName

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1043 · function

```
bool UNetDriver::IsKnownChannelName(const FName & ChName) const
```

Возвращает результат ChannelDefinitionMap.Contains с аргументами ChName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1043–1046

```
1045 Возвращает ChannelDefinitionMap.Contains(ChName)
```

<a id="sym-1295718"></a>

## UNetDriver::CreateInitialClientChannels

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1049 · prototype

```
void UNetDriver::CreateInitialClientChannels()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340482)

Комментарий исходника

```
Creates a channel of each type that is set as bInitialClient.
```

<a id="sym-1295719"></a>

## UNetDriver::CreateInitialServerChannels

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1052 · prototype

```
void UNetDriver::CreateInitialServerChannels(UNetConnection * ClientConnection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340483)

Комментарий исходника

```
Creates a channel of each type that is set as bIniitalServer for the given connection.
```

<a id="sym-1295720"></a>

## UNetDriver::AddObjectToNetworkIdCache

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1059 · prototype

```
void UNetDriver::AddObjectToNetworkIdCache(UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340484)

Комментарий исходника

```
Utility function that adds an object and, if an actor or component, their sub-objects to the driver's NetGUID cache.

Only currently supports generic replication.
```

<a id="sym-1295721"></a>

## UNetDriver::RemoveObjectFromNetworkIdCache

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1066 · prototype

```
void UNetDriver::RemoveObjectFromNetworkIdCache(UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340486)

Комментарий исходника

```
Utility function that removes an object and, if an actor or component, their sub-objects from the driver's NetGUID cache.

Only currently supports generic replication.
```

<a id="sym-1295722"></a>

## UNetDriver::SetupNetworkMetrics

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1075 · prototype

```
void UNetDriver::SetupNetworkMetrics()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340295)

Комментарий исходника

```
Register each metric used by the networking system. 

If a sub-class needs to create new metrics, those metrics should be added to the metrics database in the sub-class
implementation of this function. Metrics should only be added to the database after calling Super::SetupNetworkMetrics().
```

<a id="sym-1295723"></a>

## UNetDriver::SetupNetworkMetricsListeners

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1098 · prototype

```
void UNetDriver::SetupNetworkMetricsListeners(bool bIsClient)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340296)

Комментарий исходника

```
Register metric listeners provided by the *.ini file.
```

<a id="sym-1295724"></a>

## UNetDriver::RegisterStatsListener

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1101 · prototype

```
void UNetDriver::RegisterStatsListener(const FName MetricName,const FName StatName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340414)

Комментарий исходника

```
Create an instance of UNetworkMetricsStats that is associated with a given Stat and cached with other listeners in NetworkMetricsListeners.
```

<a id="sym-1295725"></a>

## UNetDriver::ResetNetworkMetrics

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1104 · prototype

```
void UNetDriver::ResetNetworkMetrics()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340415)

Комментарий исходника

```
Reset any network metrics database values at the beginning of a frame.
```

<a id="sym-1295726"></a>

## UNetDriver::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1108 · prototype

```
UNetDriver::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNetUpdateFrequencyChanged,const AActor * Actor)
```

Явное объявление · строки 1108–1108

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNetUpdateFrequencyChanged,const AActor * Actor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1295727"></a>

## UNetDriver::GetOnNetUpdateFrequencyChanged

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1109 · function

```
FOnNetUpdateFrequencyChanged & UNetDriver::GetOnNetUpdateFrequencyChanged()
```

Границы Ctags · строки 1109–1109

```
1109 Возвращает OnNetUpdateFrequencyChanged
```

<a id="sym-1295728"></a>

## UNetDriver::GetMaxChannelsOverride

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1116 · function

```
int32 UNetDriver::GetMaxChannelsOverride() const
```

AST · строки 1116–1116

```
1116 Возвращает MaxChannelsOverride
```

<a id="sym-1295729"></a>

## UNetDriver::GetOrCreateChannelByName

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1119 · prototype

```
UChannel * UNetDriver::GetOrCreateChannelByName(const FName & ChName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340412)

Комментарий исходника

```
Creates a new channel of the specified type name. If the type is pooled, it will return a pre-created channel
```

<a id="sym-1295730"></a>

## UNetDriver::ReleaseToChannelPool

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1122 · prototype

```
void UNetDriver::ReleaseToChannelPool(UChannel * Channel)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340416)

Комментарий исходника

```
If the channel's type is pooled, this will add the channel to the pool. Otherwise, nothing will happen.
```

<a id="sym-1295731"></a>

## UNetDriver::SetNetDriverName

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1125 · prototype

```
void UNetDriver::SetNetDriverName(FName NewNetDriverNamed)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340417)

Комментарий исходника

```
Change the NetDriver's NetDriverName. This will also reinit packet simulation settings so that settings can be qualified to a specific driver.
```

<a id="sym-1295732"></a>

## UNetDriver::SetNetDriverDefinition

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1128 · prototype

```
void UNetDriver::SetNetDriverDefinition(FName NewNetDriverDefinition)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340418)

Комментарий исходника

```
Set the NetDriver's NetDriverDefinition.
```

<a id="sym-1295733"></a>

## UNetDriver::GetNetDriverDefinition

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1131 · function

```
FName UNetDriver::GetNetDriverDefinition() const
```

AST · строки 1131–1131

```
1131 Возвращает NetDriverDefinition
```

<a id="sym-1295734"></a>

## UNetDriver::PostCreation

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1134 · prototype

```
void UNetDriver::PostCreation(bool bInitializeWithIris,bool bEnableParallelNetTick)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340421)

Комментарий исходника

```
Callback after the engine created the NetDriver and set our name for the first time
```

<a id="sym-1295735"></a>

## UNetDriver::ReinitBase

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1137 · prototype

```
void UNetDriver::ReinitBase()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340420)

Комментарий исходника

```
Reset some NetDriver settings after destroying and recreating a replication system or replication driver
```

<a id="sym-1295736"></a>

## UNetDriver::InitPacketSimulationSettings

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1139 · prototype

```
void UNetDriver::InitPacketSimulationSettings()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340254)

<a id="sym-1295737"></a>

## UNetDriver::IsSimulatingPacketLossBurst

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1143 · prototype

```
bool UNetDriver::IsSimulatingPacketLossBurst() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340255)

<a id="sym-1295738"></a>

## UNetDriver::GetElapsedTime

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1149 · function

```
double UNetDriver::GetElapsedTime() const
```

AST · строки 1149–1149

```
1149 Возвращает ElapsedTime
```

<a id="sym-1295739"></a>

## UNetDriver::ResetElapsedTime

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1150 · function

```
void UNetDriver::ResetElapsedTime()
```

Выполняет присваивание ElapsedTime из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1150–1150

```
1150 Записывает в ElapsedTime значение 0.0
```

<a id="sym-1295740"></a>

## UNetDriver::RequestNetDriverDestruction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1153 · prototype

```
void UNetDriver::RequestNetDriverDestruction()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340476)

Комментарий исходника

```
Trigger the destruction of this NetDriver. If called while the NetDriver is ticking it will queue the destruction request and execute it after all the NetDriver work is finished.
```

<a id="sym-1295741"></a>

## UNetDriver::IsInTick

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1156 · function

```
bool UNetDriver::IsInTick() const
```

AST · строки 1156–1156

```
1156 Возвращает bInTick
```

<a id="sym-1295742"></a>

## UNetDriver::GetPendingDestruction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1159 · function

```
bool UNetDriver::GetPendingDestruction() const
```

AST · строки 1159–1159

```
1159 Возвращает bPendingDestruction
```

<a id="sym-1295743"></a>

## UNetDriver::SetPendingDestruction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1162 · prototype

```
void UNetDriver::SetPendingDestruction(bool bDestroy)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340477)

<a id="sym-1295744"></a>

## UNetDriver::GetNetGuidCache

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1168 · function

```
const TSharedPtr<class FNetGUIDCache> & UNetDriver::GetNetGuidCache() const
```

Границы Ctags с фрагментами · строки 1168–1176

```
1173 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GuidCache;
1175 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1295745"></a>

## UNetDriver::GetNetGuidCache

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1182 · function

```
TSharedPtr<class FNetGUIDCache> & UNetDriver::GetNetGuidCache()
```

Границы Ctags с фрагментами · строки 1182–1190

```
1187 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GuidCache;
1189 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1295746"></a>

## UNetDriver::LockNetDriverStats

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1193 · function

```
void UNetDriver::LockNetDriverStats(const bool bWriteLock)
```

AST · строки 1193–1203

```
1195 Если (bWriteLock)
1197   Вызывает NetDriverStatsMutex.WriteLock()
1199 Иначе
1201   Вызывает NetDriverStatsMutex.ReadLock()
```

<a id="sym-1295747"></a>

## UNetDriver::UnlockNetDriverStats

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1205 · function

```
void UNetDriver::UnlockNetDriverStats(const bool bWriteLock)
```

AST · строки 1205–1215

```
1207 Если (bWriteLock)
1209   Вызывает NetDriverStatsMutex.WriteUnlock()
1211 Иначе
1213   Вызывает NetDriverStatsMutex.ReadUnlock()
```

<a id="sym-1295748"></a>

## UNetDriver::PrintDebugRelevantActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1381 · prototype

```
void UNetDriver::PrintDebugRelevantActors()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340422)

<a id="sym-1295749"></a>

## UNetDriver::GetDestroyedStartupOrDormantActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1405 · function

```
const TSet<FNetworkGUID> & UNetDriver::GetDestroyedStartupOrDormantActors(const FName & LevelName)
```

Возвращает результат DestroyedStartupOrDormantActorsByLevel.FindOrAdd с аргументами LevelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1405–1408

```
1407 Возвращает DestroyedStartupOrDormantActorsByLevel.FindOrAdd(LevelName)
```

<a id="sym-1295750"></a>

## UNetDriver::SetNetAnalyticsAttributes

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1416 · function

```
void UNetDriver::SetNetAnalyticsAttributes(const FString & AttributeKey,const FString & AttributeValue)
```

Передаёт управление CachedNetAnalyticsAttributes.Add с аргументами AttributeKey, AttributeValue. Сам вызов записан как отдельная инструкция.

AST · строки 1416–1416

```
1416 Вызывает CachedNetAnalyticsAttributes.Add(AttributeKey, AttributeValue)
```

<a id="sym-1295751"></a>

## UNetDriver::GetObjectClassRepLayout

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1430 · prototype

```
TSharedPtr<FRepLayout> UNetDriver::GetObjectClassRepLayout(UClass * InClass)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340466)

Комментарий исходника

```
Creates if necessary, and returns a FRepLayout that maps to the passed in UClass
```

<a id="sym-1295752"></a>

## UNetDriver::GetFunctionRepLayout

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1433 · prototype

```
TSharedPtr<FRepLayout> UNetDriver::GetFunctionRepLayout(UFunction * Function)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340467)

Комментарий исходника

```
Creates if necessary, and returns a FRepLayout that maps to the passed in UFunction
```

<a id="sym-1295753"></a>

## UNetDriver::GetStructRepLayout

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1436 · prototype

```
TSharedPtr<FRepLayout> UNetDriver::GetStructRepLayout(UStruct * Struct)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340468)

Комментарий исходника

```
Creates if necessary, and returns a FRepLayout that maps to the passed in UStruct
```

<a id="sym-1295754"></a>

## UNetDriver::GetReplicationChangeListMgr

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1444 · prototype

```
TSharedPtr<FReplicationChangelistMgr> UNetDriver::GetReplicationChangeListMgr(UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340469)

Комментарий исходника

```
Returns the FReplicationChangelistMgr that is associated with the passed in object,
creating one if none exist.

This should **never** be called on client NetDrivers!
```

<a id="sym-1295755"></a>

## UNetDriver::UpdateStandbyCheatStatus

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1478 · prototype

```
void UNetDriver::UpdateStandbyCheatStatus(void)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340335)

Комментарий исходника

```
Updates the standby cheat information and
causes the dialog to be shown/hidden as needed
```

<a id="sym-1295756"></a>

## UNetDriver::SetAnalyticsProvider

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1481 · prototype

```
void UNetDriver::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InProvider)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340336)

Комментарий исходника

```
Sets the analytics provider
```

<a id="sym-1295757"></a>

## UNetDriver::SetPacketSimulationSettings

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1489 · prototype

```
void UNetDriver::SetPacketSimulationSettings(const FPacketSimulationSettings & NewSettings)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340382)

Комментарий исходника

```
Modify the current emulation settings
```

<a id="sym-1295758"></a>

## UNetDriver::OnPacketSimulationSettingsChanged

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1491 · prototype

```
void UNetDriver::OnPacketSimulationSettingsChanged()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340383)

<a id="sym-1295759"></a>

## UNetDriver::UNetDriver

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1495 · prototype

```
UNetDriver::UNetDriver(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1341.md#sym-1340251)

Комментарий исходника

```
Constructors.
```

<a id="sym-1295760"></a>

## UNetDriver::UNetDriver

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1497 · prototype

```
UNetDriver::UNetDriver(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340252)

<a id="sym-1295761"></a>

## UNetDriver::PostInitProperties

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1501 · prototype

```
void UNetDriver::PostInitProperties()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340256)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1295762"></a>

## UNetDriver::PostReloadConfig

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1502 · prototype

```
void UNetDriver::PostReloadConfig(FProperty * PropertyToLoad)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340258)

<a id="sym-1295763"></a>

## UNetDriver::FinishDestroy

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1503 · prototype

```
void UNetDriver::FinishDestroy()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340338)

<a id="sym-1295764"></a>

## UNetDriver::Serialize

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1504 · prototype

```
void UNetDriver::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340337)

<a id="sym-1295765"></a>

## UNetDriver::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1505 · prototype

```
void UNetDriver::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340381)

<a id="sym-1295766"></a>

## UNetDriver::Exec_Dev

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1519 · prototype

```
bool UNetDriver::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340354)

Комментарий исходника

```
Handle exec commands

@param InWorld	the world context
@param Cmd		the exec command being executed
@param Ar		the archive to log results to

@return true if the handler consumed the input, false to continue searching handlers
```

<a id="sym-1295767"></a>

## UNetDriver::EnableExecuteRPCFunctions

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1525 · prototype

```
void UNetDriver::EnableExecuteRPCFunctions(bool bEnable)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340300)

Комментарий исходника

```
Enable/disable the execution of received RPC functions.
```

<a id="sym-1295768"></a>

## UNetDriver::IsExecuteRPCFunctionsEnabled

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1526 · prototype

```
bool UNetDriver::IsExecuteRPCFunctionsEnabled() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340301)

<a id="sym-1295769"></a>

## UNetDriver::EnablePreReplication

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1529 · prototype

```
void UNetDriver::EnablePreReplication(bool bEnable)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340302)

Комментарий исходника

```
Enable/disable calls to AActor::PreReplication().
```

<a id="sym-1295770"></a>

## UNetDriver::IsPreReplicationEnabled

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1530 · prototype

```
bool UNetDriver::IsPreReplicationEnabled() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340303)

<a id="sym-1295771"></a>

## UNetDriver::EnableRoleSwappingOfAllActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1533 · prototype

```
void UNetDriver::EnableRoleSwappingOfAllActors(bool bEnable)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340304)

Комментарий исходника

```
Enable/disable swapping local and remote roles of all actors when replicating actors (overrides calls to SetRoleSwapOnReplicate()).
```

<a id="sym-1295772"></a>

## UNetDriver::IsRoleSwappingOnAllActorsEnabled

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1534 · prototype

```
bool UNetDriver::IsRoleSwappingOnAllActorsEnabled() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340305)

<a id="sym-1295773"></a>

## UNetDriver::EnableReplicationOfActorsWithAnyRole

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1537 · prototype

```
void UNetDriver::EnableReplicationOfActorsWithAnyRole(bool bEnable)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340306)

Комментарий исходника

```
(Iris replication only) Enable/disable replication of actors that have a local role other than ROLE_Authority.
```

<a id="sym-1295774"></a>

## UNetDriver::IsReplicationOfActorsWithAnyRoleEnabled

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1538 · prototype

```
bool UNetDriver::IsReplicationOfActorsWithAnyRoleEnabled() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340307)

<a id="sym-1295775"></a>

## UNetDriver::SetProxyType

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1541 · prototype

```
void UNetDriver::SetProxyType(UE::Net::EProxyType InProxyType)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340308)

Комментарий исходника

```
(Iris replication only) Set the proxy type of the replication system.
```

<a id="sym-1295776"></a>

## UNetDriver::GetProxyType

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1542 · prototype

```
UE::Net::EProxyType UNetDriver::GetProxyType() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340309)

<a id="sym-1295777"></a>

## UNetDriver::CanDowngradeActorRole

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1545 · function

```
bool UNetDriver::CanDowngradeActorRole(UNetConnection * Connection,AActor * Actor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1545–1545

```
1545 Возвращает true
```

<a id="sym-1295778"></a>

## UNetDriver::GetNetMode

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1561 · prototype

```
ENetMode UNetDriver::GetNetMode() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340310)

<a id="sym-1295779"></a>

## UNetDriver::IsAvailable

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1569 · prototype

```
bool UNetDriver::IsAvailable() const
```

Явное объявление · строки 1569–1569

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295780"></a>

## UNetDriver::InitConnect

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1593 · prototype

```
bool UNetDriver::InitConnect(class FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

Явное объявление · строки 1593–1593

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295781"></a>

## UNetDriver::InitListen

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1605 · prototype

```
bool UNetDriver::InitListen(class FNetworkNotify * InNotify,FURL & ListenURL,bool bReuseAddressAndPort,FString & Error)
```

Явное объявление · строки 1605–1605

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295782"></a>

## UNetDriver::InitDestroyedStartupActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1608 · prototype

```
void UNetDriver::InitDestroyedStartupActors()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340432)

Комментарий исходника

```
Initialize the list of destroyed net startup actors from the current World
```

<a id="sym-1295783"></a>

## UNetDriver::InitConnectionlessHandler

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1614 · prototype

```
void UNetDriver::InitConnectionlessHandler()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340298)

Комментарий исходника

```
Initialize a PacketHandler for serverside net drivers, for handling connectionless packets
NOTE: Only triggered by net driver subclasses that support it - from within InitListen.
```

<a id="sym-1295784"></a>

## UNetDriver::FlushHandler

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1620 · prototype

```
void UNetDriver::FlushHandler()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340299)

Комментарий исходника

```
Flushes all packets queued by the connectionless PacketHandler
NOTE: This should be called shortly after all calls to PacketHandler::IncomingConnectionless, to minimize packet buffer buildup.
```

<a id="sym-1295785"></a>

## UNetDriver::InitConnectionClass

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1623 · prototype

```
bool UNetDriver::InitConnectionClass(void)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340291)

Комментарий исходника

```
Initializes the net connection class to use for new connections
```

<a id="sym-1295786"></a>

## UNetDriver::InitReplicationDriverClass

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1626 · prototype

```
bool UNetDriver::InitReplicationDriverClass()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340292)

Комментарий исходника

```
Initialized the replication driver class to use for this driver
```

<a id="sym-1295787"></a>

## UNetDriver::InitReplicationBridgeClass

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1629 · prototype

```
bool UNetDriver::InitReplicationBridgeClass()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340447)

Комментарий исходника

```
Initialized the replication bridge class to use for this driver if using iris replication
```

<a id="sym-1295788"></a>

## UNetDriver::Shutdown

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1631 · prototype

```
void UNetDriver::Shutdown()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340315)

Комментарий исходника

```
Shutdown all connections managed by this net driver
```

<a id="sym-1295789"></a>

## UNetDriver::LowLevelDestroy

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1634 · prototype

```
void UNetDriver::LowLevelDestroy()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340339)

Комментарий исходника

```
Close socket and Free the memory the OS allocated for this socket
```

<a id="sym-1295790"></a>

## UNetDriver::LowLevelGetNetworkNumber

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1637 · prototype

```
FString UNetDriver::LowLevelGetNetworkNumber()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340340)

Комментарий исходника

```
@return network number
```

<a id="sym-1295791"></a>

## UNetDriver::GetLocalAddr

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1640 · function

```
TSharedPtr<const FInternetAddr> UNetDriver::GetLocalAddr()
```

AST · строки 1640–1640

```
1640 Возвращает LocalAddr
```

<a id="sym-1295792"></a>

## UNetDriver::AssertValid

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1643 · prototype

```
void UNetDriver::AssertValid()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340264)

Комментарий исходника

```
Make sure this connection is in a reasonable state.
```

<a id="sym-1295793"></a>

## UNetDriver::ServerReplicateActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1660 · prototype

```
int32 UNetDriver::ServerReplicateActors(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340406)

Комментарий исходника

```
Called to replicate any relevant actors to the connections contained within this net driver

Process as many clients as allowed given Engine.NetClientTicksPerSecond, first building a list of actors to consider for relevancy checking,
and then attempting to replicate each actor for each connection that it is relevant to until the connection becomes saturated.

NetClientTicksPerSecond is used to throttle how many clients are updated each frame, hoping to avoid saturating the server's upstream bandwidth, although
the current solution is far from optimal.  Ideally the throttling could be based upon the server connection becoming saturated, at which point each
connection is reduced to priority only updates, and spread out amongst several ticks.  Also might want to investigate eliminating the redundant consider/relevancy
checks for Actors that were successfully replicated for some channels but not all, since that would make a decent CPU optimization.

@param DeltaSeconds elapsed time since last call

@return the number of actors that were replicated
```

<a id="sym-1295794"></a>

## UNetDriver::ProcessRemoteFunction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1672 · prototype

```
void UNetDriver::ProcessRemoteFunction(class AActor * Actor,class UFunction * Function,void * Parms,struct FOutParmRec * OutParms,struct FFrame * Stack,class UObject * SubObject=nullptr)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340481)

Комментарий исходника

```
Process a remote function call on some actor destined for a remote location

@param Actor actor making the function call
@param Function function definition called
@param Parms parameters in a UObject memory layout
@param OutParms out parameter information (irrelevant for RPC's)
@param Stack stack frame the UFunction is called in
@param SubObject optional: sub object to actually call function on
```

<a id="sym-1295795"></a>

## UNetDriver::GetMetrics

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1675 · function

```
TObjectPtr<UNetworkMetricsDatabase> UNetDriver::GetMetrics()
```

AST · строки 1675–1675

```
1675 Возвращает NetworkMetricsDatabase
```

<a id="sym-1295796"></a>

## UNetDriver::ProcessRemoteFunctionForChannel

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1696 · prototype

```
void UNetDriver::ProcessRemoteFunctionForChannel(UActorChannel * Ch,const class FClassNetCache * ClassCache,const FFieldNetCache * FieldCache,UObject * TargetObj,UNetConnection * Connection,UFunction * Function,void * Parms,FOutParmRec * OutParms,FFrame * Stack,const bool IsServer,const ERemoteFunctionSendPolicy SendPolicy=ERemoteFunctionSendPolicy::Default)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340332)

Комментарий исходника

```
Process a remote function on given actor channel. This is called by ::ProcessRemoteFunction.
```

<a id="sym-1295797"></a>

## UNetDriver::ProcessRemoteFunctionForChannel

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1709 · prototype

```
void UNetDriver::ProcessRemoteFunctionForChannel(UActorChannel * Ch,const class FClassNetCache * ClassCache,const FFieldNetCache * FieldCache,UObject * TargetObj,UNetConnection * Connection,UFunction * Function,void * Parms,FOutParmRec * OutParms,FFrame * Stack,const bool IsServer,const ERemoteFunctionSendPolicy SendPolicy,EProcessRemoteFunctionFlags & RemoteFunctionFlags)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340333)

<a id="sym-1295798"></a>

## UNetDriver::ProcessRemoteFunctionForChannelPrivate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1725 · prototype

```
void UNetDriver::ProcessRemoteFunctionForChannelPrivate(UActorChannel * Ch,const class FClassNetCache * ClassCache,const FFieldNetCache * FieldCache,UObject * TargetObj,UNetConnection * Connection,UFunction * Function,void * Parms,FOutParmRec * OutParms,FFrame * Stack,const bool bIsServer,const ERemoteFunctionSendPolicy SendPolicy,EProcessRemoteFunctionFlags & RemoteFunctionFlags)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340334)

<a id="sym-1295799"></a>

## UNetDriver::TickDispatch

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1742 · prototype

```
void UNetDriver::TickDispatch(float DeltaTime)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340325)

Комментарий исходника

```
handle time update: read and process packets
```

<a id="sym-1295800"></a>

## UNetDriver::PostTickDispatch

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1745 · prototype

```
void UNetDriver::PostTickDispatch()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340326)

Комментарий исходника

```
PostTickDispatch actions
```

<a id="sym-1295801"></a>

## UNetDriver::TickFlush

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1748 · prototype

```
void UNetDriver::TickFlush(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340276)

Комментарий исходника

```
ReplicateActors and Flush
```

<a id="sym-1295802"></a>

## UNetDriver::PostTickFlush

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1751 · prototype

```
void UNetDriver::PostTickFlush()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340290)

Комментарий исходника

```
PostTick actions
```

<a id="sym-1295803"></a>

## UNetDriver::LowLevelSend

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1762 · prototype

```
void UNetDriver::LowLevelSend(TSharedPtr<const FInternetAddr> Address,void * Data,int32 CountBits,FOutPacketTraits & Traits)
```

Явное объявление · строки 1762–1762

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295804"></a>

## UNetDriver::ProcessLocalServerPackets

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1768 · prototype

```
void UNetDriver::ProcessLocalServerPackets()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340288)

Комментарий исходника

```
Process any local talker packets that need to be sent to clients
```

<a id="sym-1295805"></a>

## UNetDriver::ProcessLocalClientPackets

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1773 · prototype

```
void UNetDriver::ProcessLocalClientPackets()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340289)

Комментарий исходника

```
Process any local talker packets that need to be sent to the server
```

<a id="sym-1295806"></a>

## UNetDriver::UpdateNetworkLagState

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1778 · prototype

```
void UNetDriver::UpdateNetworkLagState()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340286)

Комментарий исходника

```
Update the LagState based on a heuristic to determine if we are network lagging
```

<a id="sym-1295807"></a>

## UNetDriver::ReplicateVoicePacket

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1787 · prototype

```
void UNetDriver::ReplicateVoicePacket(TSharedPtr<class FVoicePacket> VoicePacket,class UNetConnection * CameFromConn)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340287)

Комментарий исходника

```
Determines which other connections should receive the voice packet and
queues the packet for those connections. Used for sending both local/remote voice packets.

@param VoicePacket the packet to be queued
@param CameFromConn the connection this packet came from (NULL if local)
```

<a id="sym-1295808"></a>

## UNetDriver::HandleSocketsCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1793 · prototype

```
bool UNetDriver::HandleSocketsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340341)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1295809"></a>

## UNetDriver::HandlePackageMapCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1794 · prototype

```
bool UNetDriver::HandlePackageMapCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340342)

<a id="sym-1295810"></a>

## UNetDriver::HandleNetFloodCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1795 · prototype

```
bool UNetDriver::HandleNetFloodCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340343)

<a id="sym-1295811"></a>

## UNetDriver::HandleNetDebugTextCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1796 · prototype

```
bool UNetDriver::HandleNetDebugTextCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340344)

<a id="sym-1295812"></a>

## UNetDriver::HandleNetDisconnectCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1797 · prototype

```
bool UNetDriver::HandleNetDisconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340345)

<a id="sym-1295813"></a>

## UNetDriver::HandleNetDumpServerRPCCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1798 · prototype

```
bool UNetDriver::HandleNetDumpServerRPCCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340346)

<a id="sym-1295814"></a>

## UNetDriver::HandleNetDumpDormancy

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1799 · prototype

```
bool UNetDriver::HandleNetDumpDormancy(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340347)

<a id="sym-1295815"></a>

## UNetDriver::HandleDumpSubObjectsCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1800 · prototype

```
bool UNetDriver::HandleDumpSubObjectsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340348)

<a id="sym-1295816"></a>

## UNetDriver::HandleDumpRepLayoutFlagsCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1801 · prototype

```
bool UNetDriver::HandleDumpRepLayoutFlagsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340349)

<a id="sym-1295817"></a>

## UNetDriver::HandlePushModelMemCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1802 · prototype

```
bool UNetDriver::HandlePushModelMemCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340350)

<a id="sym-1295818"></a>

## UNetDriver::HandlePropertyConditionsMemCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1803 · prototype

```
bool UNetDriver::HandlePropertyConditionsMemCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340351)

<a id="sym-1295819"></a>

## UNetDriver::HandlePacketLossBurstCommand

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1806 · prototype

```
void UNetDriver::HandlePacketLossBurstCommand(int32 DurationInMilliseconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340352)

<a id="sym-1295820"></a>

## UNetDriver::ForceNetUpdate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1812 · prototype

```
void UNetDriver::ForceNetUpdate(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340372)

<a id="sym-1295821"></a>

## UNetDriver::ForceAllActorsNetUpdateTime

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1814 · prototype

```
void UNetDriver::ForceAllActorsNetUpdateTime(float NetUpdateTimeOffset,TFunctionRef<bool (const AActor * const)> ValidActorTestFunc)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340373)

<a id="sym-1295822"></a>

## UNetDriver::FlushActorDormancy

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1817 · prototype

```
void UNetDriver::FlushActorDormancy(AActor * Actor,bool bWasDormInitial=false)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340374)

Комментарий исходника

```
Flushes actor from NetDriver's dormancy list, but does not change any state on the Actor itself
```

<a id="sym-1295823"></a>

## UNetDriver::NotifyActorDormancyChange

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1822 · prototype

```
void UNetDriver::NotifyActorDormancyChange(AActor * Actor,ENetDormancy OldDormancyState)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340375)

Комментарий исходника

```
Notifies the NetDriver that the desired Dormancy state for this Actor has changed.
```

<a id="sym-1295824"></a>

## UNetDriver::NotifyActorClientDormancyChanged

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1825 · prototype

```
void UNetDriver::NotifyActorClientDormancyChanged(AActor * Actor,ENetDormancy OldDormancyState)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340433)

Комментарий исходника

```
Called after an actor channel is opened on a client when the actor was previously dormant.
```

<a id="sym-1295825"></a>

## UNetDriver::ForcePropertyCompare

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1828 · prototype

```
void UNetDriver::ForcePropertyCompare(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340377)

Комментарий исходника

```
Forces properties on this actor to do a compare for one frame (rather than share shadow state)
```

<a id="sym-1295826"></a>

## UNetDriver::ForceActorRelevantNextUpdate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1831 · prototype

```
void UNetDriver::ForceActorRelevantNextUpdate(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340378)

Комментарий исходника

```
Force this actor to be relevant for at least one update
```

<a id="sym-1295827"></a>

## UNetDriver::AddNetworkActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1834 · prototype

```
void UNetDriver::AddNetworkActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340266)

Комментарий исходника

```
Tells the net driver about a networked actor that was spawned
```

<a id="sym-1295828"></a>

## UNetDriver::NotifyActorDestroyed

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1837 · prototype

```
void UNetDriver::NotifyActorDestroyed(AActor * Actor,bool IsSeamlessTravel=false,EChannelCloseReason CloseReason=EChannelCloseReason::Destroyed)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340358)

Комментарий исходника

```
Called when a spawned actor is destroyed.
```

<a id="sym-1295829"></a>

## UNetDriver::NotifySubObjectDestroyed

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1839 · prototype

```
void UNetDriver::NotifySubObjectDestroyed(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340359)

<a id="sym-1295830"></a>

## UNetDriver::NotifyActorRenamed

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1843 · prototype

```
void UNetDriver::NotifyActorRenamed(AActor * Actor,FName PreviousName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340366)

Комментарий исходника

```
Called when an actor is renamed.
```

<a id="sym-1295831"></a>

## UNetDriver::NotifyActorRenamed

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1846 · prototype

```
void UNetDriver::NotifyActorRenamed(AActor * Actor,UObject * PreviousOuter,FName PreviousName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340367)

Комментарий исходника

```
Called when an actor is renamed.
```

<a id="sym-1295832"></a>

## UNetDriver::RemoveNetworkActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1848 · prototype

```
void UNetDriver::RemoveNetworkActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340360)

<a id="sym-1295833"></a>

## UNetDriver::DeleteSubObjectOnClients

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1851 · prototype

```
void UNetDriver::DeleteSubObjectOnClients(AActor * Actor,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340364)

Комментарий исходника

```
Called when an authoritative actor wants to delete a replicated subobject on the clients it was already replicated to
```

<a id="sym-1295834"></a>

## UNetDriver::TearOffSubObjectOnClients

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1854 · prototype

```
void UNetDriver::TearOffSubObjectOnClients(AActor * Actor,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340365)

Комментарий исходника

```
Called when an authoritative actor wants to tear off a subobject on the clients it was already replicated to
```

<a id="sym-1295835"></a>

## UNetDriver::NotifyActorLevelUnloaded

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1856 · prototype

```
void UNetDriver::NotifyActorLevelUnloaded(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340369)

<a id="sym-1295836"></a>

## UNetDriver::NotifyActorTearOff

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1858 · prototype

```
void UNetDriver::NotifyActorTearOff(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340370)

<a id="sym-1295837"></a>

## UNetDriver::NotifyActorIsTraveling

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1861 · prototype

```
void UNetDriver::NotifyActorIsTraveling(AActor * TravelingActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340371)

Комментарий исходника

```
Called when an actor is about to be carried during a seamless travel
```

<a id="sym-1295838"></a>

## UNetDriver::SetRoleSwapOnReplicate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1864 · prototype

```
void UNetDriver::SetRoleSwapOnReplicate(AActor * Actor,bool bSwapRoles)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340267)

Комментарий исходника

```
Set whether this actor should swap roles before replicating properties.
```

<a id="sym-1295839"></a>

## UNetDriver::NotifyStreamingLevelUnload

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1870 · prototype

```
void UNetDriver::NotifyStreamingLevelUnload(ULevel *)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340368)

<a id="sym-1295840"></a>

## UNetDriver::CreateChild

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1873 · prototype

```
class:UChildConnection * UNetDriver::CreateChild(UNetConnection * Parent)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340379)

Комментарий исходника

```
creates a child connection and adds it to the given parent connection
```

<a id="sym-1295841"></a>

## UNetDriver::GetDescription

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1876 · function

```
FString UNetDriver::GetDescription() const
```

AST · строки 1876–1879

```
1878 Возвращает FString::Printf(TEXT("Name:%s Def:%s %s%s"), *NetDriverName.ToString(), *NetDriverDefinition.ToString(), *GetName(), bIsPeer ? TEXT("(PEER)") : TEXT(""))
```

<a id="sym-1295842"></a>

## UNetDriver::IsServer

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1882 · prototype

```
bool UNetDriver::IsServer() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340316)

Комментарий исходника

```
@return true if this netdriver is handling accepting connections
```

<a id="sym-1295843"></a>

## UNetDriver::CleanPackageMaps

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1884 · prototype

```
void UNetDriver::CleanPackageMaps()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340439)

<a id="sym-1295844"></a>

## UNetDriver::RemoveClassRepLayoutReferences

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1886 · prototype

```
void UNetDriver::RemoveClassRepLayoutReferences(UClass * Class)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340440)

<a id="sym-1295845"></a>

## UNetDriver::CleanupWorldForSeamlessTravel

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1888 · prototype

```
void UNetDriver::CleanupWorldForSeamlessTravel()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340441)

<a id="sym-1295846"></a>

## UNetDriver::PreSeamlessTravelGarbageCollect

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1890 · prototype

```
void UNetDriver::PreSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340442)

<a id="sym-1295847"></a>

## UNetDriver::PostSeamlessTravelGarbageCollect

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1892 · prototype

```
void UNetDriver::PostSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340443)

<a id="sym-1295848"></a>

## UNetDriver::GetSocketSubsystem

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1897 · prototype

```
class:ISocketSubsystem * UNetDriver::GetSocketSubsystem()
```

Явное объявление · строки 1897–1897

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295849"></a>

## UNetDriver::SetWorld

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1905 · prototype

```
void UNetDriver::SetWorld(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340437)

Комментарий исходника

```
Associate a world with this net driver. 
Disassociates any previous world first.

@param InWorld the world to associate with this netdriver
```

<a id="sym-1295850"></a>

## UNetDriver::GetWorld

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1910 · function

```
class:UWorld * UNetDriver::GetWorld() const
```

AST · строки 1910–1910

```
1910 Возвращает World
```

<a id="sym-1295851"></a>

## UNetDriver::GetWorldPackage

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1912 · function

```
class:UPackage * UNetDriver::GetWorldPackage() const
```

AST · строки 1912–1912

```
1912 Возвращает WorldPackage
```

<a id="sym-1295852"></a>

## UNetDriver::ResetGameWorldState

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1915 · prototype

```
void UNetDriver::ResetGameWorldState()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340438)

Комментарий исходника

```
Called during seamless travel to clear all state that was tied to the previous game world (actor lists, etc)
```

<a id="sym-1295853"></a>

## UNetDriver::IsNetResourceValid

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1918 · prototype

```
bool UNetDriver::IsNetResourceValid(void)
```

Явное объявление · строки 1918–1918

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1295854"></a>

## UNetDriver::NetObjectIsDynamic

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1920 · prototype

```
bool UNetDriver::NetObjectIsDynamic(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340426)

<a id="sym-1295855"></a>

## UNetDriver::DrawNetDriverDebug

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1923 · prototype

```
void UNetDriver::DrawNetDriverDebug()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340425)

Комментарий исходника

```
Draws debug markers in the world based on network state
```

<a id="sym-1295856"></a>

## UNetDriver::FindOrCreateRepChangedPropertyTracker

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1929 · prototype

```
TSharedPtr<FRepChangedPropertyTracker> UNetDriver::FindOrCreateRepChangedPropertyTracker(UObject * Obj)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340464)

Комментарий исходника

```
Finds a FRepChangedPropertyTracker associated with an object.
If not found, creates one.
```

<a id="sym-1295857"></a>

## UNetDriver::FindRepChangedPropertyTracker

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1932 · prototype

```
TSharedPtr<FRepChangedPropertyTracker> UNetDriver::FindRepChangedPropertyTracker(UObject * Obj)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340465)

Комментарий исходника

```
Finds a FRepChangedPropertyTracker associated with an object.
```

<a id="sym-1295858"></a>

## UNetDriver::ShouldClientDestroyTearOffActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1935 · function

```
bool UNetDriver::ShouldClientDestroyTearOffActors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1935–1935

```
1935 Возвращает false
```

<a id="sym-1295859"></a>

## UNetDriver::ShouldSkipRepNotifies

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1938 · prototype

```
bool UNetDriver::ShouldSkipRepNotifies() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340475)

Комментарий исходника

```
Returns whether or not properties that are replicating using this driver should not call RepNotify functions.
```

<a id="sym-1295860"></a>

## UNetDriver::ShouldQueueBunchesForActorGUID

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1941 · function

```
bool UNetDriver::ShouldQueueBunchesForActorGUID(FNetworkGUID InGUID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1941–1941

```
1941 Возвращает false
```

<a id="sym-1295861"></a>

## UNetDriver::ShouldIgnoreRPCs

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1944 · function

```
bool UNetDriver::ShouldIgnoreRPCs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1944–1944

```
1944 Возвращает false
```

<a id="sym-1295862"></a>

## UNetDriver::GetGUIDForActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1947 · function

```
FNetworkGUID UNetDriver::GetGUIDForActor(const AActor * InActor) const
```

Возвращает результат FNetworkGUID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1947–1947

```
1947 Возвращает FNetworkGUID()
```

<a id="sym-1295863"></a>

## UNetDriver::GetActorForGUID

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1950 · function

```
AActor * UNetDriver::GetActorForGUID(FNetworkGUID InGUID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1950–1950

```
1950 Возвращает nullptr
```

<a id="sym-1295864"></a>

## UNetDriver::ShouldReceiveRepNotifiesForObject

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1953 · function

```
bool UNetDriver::ShouldReceiveRepNotifiesForObject(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1953–1953

```
1953 Возвращает true
```

<a id="sym-1295865"></a>

## UNetDriver::GetNetworkObjectList

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1956 · function

```
FNetworkObjectList & UNetDriver::GetNetworkObjectList()
```

Границы Ctags · строки 1956–1956

```
1956 Возвращает *NetworkObjects
```

<a id="sym-1295866"></a>

## UNetDriver::GetNetworkObjectList

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1959 · function

```
const FNetworkObjectList & UNetDriver::GetNetworkObjectList() const
```

Границы Ctags · строки 1959–1959

```
1959 Возвращает *NetworkObjects
```

<a id="sym-1295867"></a>

## UNetDriver::FindOrAddNetworkObjectInfo

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1966 · prototype

```
FNetworkObjectInfo * UNetDriver::FindOrAddNetworkObjectInfo(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340268)

Комментарий исходника

```
Get the network object matching the given Actor.
If the Actor is not present in the NetworkObjectInfo list, it will be added.
```

<a id="sym-1295868"></a>

## UNetDriver::FindNetworkObjectInfo

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1970 · prototype

```
FNetworkObjectInfo * UNetDriver::FindNetworkObjectInfo(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340269)

Комментарий исходника

```
Get the network object matching the given Actor.
```

<a id="sym-1295869"></a>

## UNetDriver::FindNetworkObjectInfo

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1973 · function

```
const FNetworkObjectInfo * UNetDriver::FindNetworkObjectInfo(const AActor * InActor) const
```

AST с фрагментами · строки 1973–1978

```
1975 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return const_cast<UNetDriver*>(this)->FindNetworkObjectInfo(InActor);
1977 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1295870"></a>

## UNetDriver::IsAdaptiveNetUpdateFrequencyEnabled

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1984 · prototype

```
bool UNetDriver::IsAdaptiveNetUpdateFrequencyEnabled()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340265)

Комментарий исходника

```
Returns whether adaptive net frequency is enabled. If enabled, update frequency is allowed to ramp down to MinNetUpdateFrequency for an actor when no replicated properties have changed.
This is currently controlled by the CVar "net.UseAdaptiveNetUpdateFrequency".
```

<a id="sym-1295871"></a>

## UNetDriver::IsNetworkActorUpdateFrequencyThrottled

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1987 · prototype

```
bool UNetDriver::IsNetworkActorUpdateFrequencyThrottled(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340271)

Комментарий исходника

```
Returns true if adaptive net update frequency is enabled and the given actor is having its update rate lowered from its standard rate.
```

<a id="sym-1295872"></a>

## UNetDriver::IsNetworkActorUpdateFrequencyThrottled

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1991 · prototype

```
bool UNetDriver::IsNetworkActorUpdateFrequencyThrottled(const FNetworkObjectInfo & InNetworkActor) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340270)

Комментарий исходника

```
Returns true if adaptive net update frequency is enabled and the given actor is having its update rate lowered from its standard rate.
```

<a id="sym-1295873"></a>

## UNetDriver::CancelAdaptiveReplication

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1995 · prototype

```
void UNetDriver::CancelAdaptiveReplication(FNetworkObjectInfo & InNetworkActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340273)

Комментарий исходника

```
Stop adaptive replication for the given actor if it's currently throttled. It maybe be allowed to throttle again later.
```

<a id="sym-1295874"></a>

## UNetDriver::CancelAdaptiveReplication

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 1997 · prototype

```
void UNetDriver::CancelAdaptiveReplication(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340272)

<a id="sym-1295875"></a>

## UNetDriver::IsPendingNetUpdate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2000 · prototype

```
bool UNetDriver::IsPendingNetUpdate(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340274)

Комментарий исходника

```
Returns true if the driver's world time has exceeded the next replication update time for this actor, or if it is pending replication from a previous frame.
```

<a id="sym-1295876"></a>

## UNetDriver::GetDuplicateLevelID

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2003 · function

```
int32 UNetDriver::GetDuplicateLevelID() const
```

AST · строки 2003–2003

```
2003 Возвращает DuplicateLevelID
```

<a id="sym-1295877"></a>

## UNetDriver::SetDuplicateLevelID

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2006 · function

```
void UNetDriver::SetDuplicateLevelID(const int32 InDuplicateLevelID)
```

Выполняет присваивание DuplicateLevelID из InDuplicateLevelID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2006–2006

```
2006 Записывает в DuplicateLevelID значение InDuplicateLevelID
```

<a id="sym-1295878"></a>

## UNetDriver::SetReplicationDriver

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2009 · prototype

```
void UNetDriver::SetReplicationDriver(UReplicationDriver * NewReplicationManager)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340444)

Комментарий исходника

```
Explicitly sets the ReplicationDriver instance (you instantiate it and initialize it). Shouldn't be done during gameplay: ok to do in GameMode startup or via console commands for testing. Existing ReplicationDriver (if set) is destroyed when this is called.
```

<a id="sym-1295879"></a>

## UNetDriver::GetReplicationDriver

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2011 · function

```
UReplicationDriver * UNetDriver::GetReplicationDriver() const
```

AST · строки 2011–2011

```
2011 Возвращает ReplicationDriver
```

<a id="sym-1295880"></a>

## UNetDriver::IsUsingIrisReplication

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2014 · function

```
bool UNetDriver::IsUsingIrisReplication() const
```

AST · строки 2014–2017

```
2016 Возвращает bIsUsingIris
```

<a id="sym-1295881"></a>

## UNetDriver::GetNetworkRuntimeFeatures

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2020 · prototype

```
EEngineNetworkRuntimeFeatures UNetDriver::GetNetworkRuntimeFeatures() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340319)

Комментарий исходника

```
Returns the bitflag telling which network features are activated for this NetDriver.
```

<a id="sym-1295882"></a>

## UNetDriver::RestartIrisSystem

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2027 · prototype

```
void UNetDriver::RestartIrisSystem()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340453)

Комментарий исходника

```
Destroy and recreate the iris replication system for an active netdriver.
This will re-add all existing replicated actors back in the system.
Useful if you need to reapply hotfix configs downloaded post-initialization.
```

<a id="sym-1295883"></a>

## UNetDriver::DestroyIrisSystem

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2030 · prototype

```
void UNetDriver::DestroyIrisSystem()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340454)

Комментарий исходника

```
Destroy the Iris replication system before it gets recreated.
```

<a id="sym-1295884"></a>

## UNetDriver::RecreateIrisSystem

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2033 · prototype

```
void UNetDriver::RecreateIrisSystem()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340455)

Комментарий исходника

```
Create the Iris replication system after it got destroyed.
```

<a id="sym-1295885"></a>

## UNetDriver::GetReplicationDriver

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2036 · function

```
T * UNetDriver::GetReplicationDriver() const
```

AST · строки 2036–2036

```
2036 Возвращает Cast<T>(ReplicationDriver)
```

<a id="sym-1295886"></a>

## UNetDriver::GetReplicationSystem

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2038 · function

```
UReplicationSystem * UNetDriver::GetReplicationSystem()
```

AST · строки 2038–2038

```
2038 Возвращает ReplicationSystem
```

<a id="sym-1295887"></a>

## UNetDriver::GetReplicationSystem

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2039 · function

```
UReplicationSystem * UNetDriver::GetReplicationSystem() const
```

AST · строки 2039–2039

```
2039 Возвращает ReplicationSystem
```

<a id="sym-1295888"></a>

## UNetDriver::UpdateGroupFilterStatusForLevel

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2041 · prototype

```
void UNetDriver::UpdateGroupFilterStatusForLevel(const ULevel * Level,UE::Net::FNetObjectGroupHandle LevelGroupHandle)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340448)

<a id="sym-1295889"></a>

## UNetDriver::DisallowReplicationOfAllLevelGroupsForConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2042 · prototype

```
void UNetDriver::DisallowReplicationOfAllLevelGroupsForConnection(UE::Net::FConnectionHandle Handle)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340449)

<a id="sym-1295890"></a>

## UNetDriver::UpdateGroupFilterStatusForAllLevelsForConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2043 · prototype

```
void UNetDriver::UpdateGroupFilterStatusForAllLevelsForConnection(UE::Net::FConnectionHandle Handle)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340450)

<a id="sym-1295891"></a>

## UNetDriver::UpdateGroupFilterStatusForAllLevelsForAllConnections

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2044 · prototype

```
void UNetDriver::UpdateGroupFilterStatusForAllLevelsForAllConnections()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340451)

<a id="sym-1295892"></a>

## UNetDriver::GetNetTokenStore

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2047 · function

```
const UE::Net::FNetTokenStore * UNetDriver::GetNetTokenStore() const
```

Возвращает результат NetTokenStore.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2047–2047

```
2047 Возвращает NetTokenStore.Get()
```

<a id="sym-1295893"></a>

## UNetDriver::GetNetTokenStore

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2048 · function

```
UE::Net::FNetTokenStore * UNetDriver::GetNetTokenStore()
```

Возвращает результат NetTokenStore.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2048–2048

```
2048 Возвращает NetTokenStore.Get()
```

<a id="sym-1295894"></a>

## UNetDriver::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2050 · prototype

```
UNetDriver::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNetTokenStoreReady,UNetDriver *)
```

Явное объявление · строки 2050–2050

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNetTokenStoreReady,UNetDriver *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1295895"></a>

## UNetDriver::ShouldUpdateStats

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2054 · prototype

```
bool UNetDriver::ShouldUpdateStats() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340473)

Комментарий исходника

```
Return true if this driver should update network stats in UpdateNetworkStats().
```

<a id="sym-1295896"></a>

## UNetDriver::ShouldRegisterMetricsDatabaseListeners

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2057 · prototype

```
bool UNetDriver::ShouldRegisterMetricsDatabaseListeners() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340474)

Комментарий исходника

```
Return true if this driver should register metrics database listeners based on UNetworkMetricsConfig ini configuration.
```

<a id="sym-1295897"></a>

## UNetDriver::OnNetTokenStoreReady

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2063 · function

```
FOnNetTokenStoreReady::RegistrationType & UNetDriver::OnNetTokenStoreReady()
```

Границы Ctags · строки 2063–2066

```
2065 Возвращает OnNetTokenStoreReadyDelegate
```

<a id="sym-1295898"></a>

## UNetDriver::RemoveClientConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2070 · prototype

```
void UNetDriver::RemoveClientConnection(UNetConnection * ClientConnectionToRemove)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340436)

<a id="sym-1295899"></a>

## UNetDriver::AddClientConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2073 · prototype

```
void UNetDriver::AddClientConnection(UNetConnection * NewConnection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340427)

Комментарий исходника

```
Adds (fully initialized, ready to go) client connection to the ClientConnections list + any other game related setup
```

<a id="sym-1295900"></a>

## UNetDriver::ForEachClientConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2082 · prototype

```
void UNetDriver::ForEachClientConnection(TFunction<bool (TObjectPtr<UNetConnection>)> Func)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340429)

Комментарий исходника

```
Enumerate through each client connection (including any child connections).

Func is a function that is called with the current instance of UNetConnection in the enumeration, and
should return true if the enumeration must stop (i.e. no more calls to Func) or false for the enumeration
to continue.
```

<a id="sym-1295901"></a>

## UNetDriver::NotifyActorFullyDormantForConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2085 · prototype

```
void UNetDriver::NotifyActorFullyDormantForConnection(AActor * Actor,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340435)

Комментарий исходника

```
~ This method should only be called by internal networking systems.
```

<a id="sym-1295902"></a>

## UNetDriver::IsLevelInitializedForActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2088 · prototype

```
bool UNetDriver::IsLevelInitializedForActor(const AActor * InActor,const UNetConnection * InConnection) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340329)

Комментарий исходника

```
Returns true if this actor is considered to be in a loaded level
```

<a id="sym-1295903"></a>

## UNetDriver::NotifyRPCProcessed

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2091 · prototype

```
void UNetDriver::NotifyRPCProcessed(UFunction * Function,UNetConnection * Connection,double ElapsedTimeSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340328)

Комментарий исходника

```
Called after processing RPC to track time spent
```

<a id="sym-1295904"></a>

## UNetDriver::ShouldReplicateFunction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2094 · prototype

```
bool UNetDriver::ShouldReplicateFunction(AActor * Actor,UFunction * Function) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340488)

Комментарий исходника

```
Returns true if this network driver will handle the remote function call for the given actor.
```

<a id="sym-1295905"></a>

## UNetDriver::ShouldForwardFunction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2097 · prototype

```
bool UNetDriver::ShouldForwardFunction(AActor * Actor,UFunction * Function,void * Parms) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340489)

Комментарий исходника

```
Returns true if this network driver will forward a received remote function call to other active net drivers.
```

<a id="sym-1295906"></a>

## UNetDriver::ShouldReplicateActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2100 · prototype

```
bool UNetDriver::ShouldReplicateActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340491)

Комментарий исходника

```
Returns true if this network driver will replicate the given actor.
```

<a id="sym-1295907"></a>

## UNetDriver::ShouldCallRemoteFunction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2103 · prototype

```
bool UNetDriver::ShouldCallRemoteFunction(UObject * Object,UFunction * Function,const FReplicationFlags & RepFlags) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340492)

Комментарий исходника

```
Returns true if this network driver should execute this remote call locally.
```

<a id="sym-1295908"></a>

## UNetDriver::ShouldClientDestroyActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2106 · prototype

```
bool UNetDriver::ShouldClientDestroyActor(AActor * Actor,EChannelCloseReason CloseReason=EChannelCloseReason::Destroyed) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340493)

Комментарий исходника

```
Returns true if clients should destroy the actor when the channel is closed.
```

<a id="sym-1295909"></a>

## UNetDriver::NotifyActorChannelOpen

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2109 · prototype

```
void UNetDriver::NotifyActorChannelOpen(UActorChannel * Channel,AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340494)

Комментарий исходника

```
Called when an actor channel is remotely opened for an actor.
```

<a id="sym-1295910"></a>

## UNetDriver::NotifyActorChannelCleanedUp

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2112 · prototype

```
void UNetDriver::NotifyActorChannelCleanedUp(UActorChannel * Channel,EChannelCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340495)

Комментарий исходника

```
Called when an actor channel is cleaned up for an actor.
```

<a id="sym-1295911"></a>

## UNetDriver::NotifyActorTornOff

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2114 · prototype

```
void UNetDriver::NotifyActorTornOff(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340497)

<a id="sym-1295912"></a>

## UNetDriver::ClientSetActorDormant

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2117 · prototype

```
void UNetDriver::ClientSetActorDormant(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340434)

Комментарий исходника

```
Called on clients when an actor channel is closed because it went dormant.
```

<a id="sym-1295913"></a>

## UNetDriver::ClientSetActorTornOff

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2120 · prototype

```
void UNetDriver::ClientSetActorTornOff(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340496)

Комментарий исходника

```
Called on clients when an actor is torn off.
```

<a id="sym-1295914"></a>

## UNetDriver::ConsumeAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2127 · prototype

```
void UNetDriver::ConsumeAsyncLoadDelinquencyAnalytics(FNetAsyncLoadDelinquencyAnalytics & Out)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340498)

Комментарий исходника

```
Returns the current delinquency analytics and resets them.
This would be similar to calls to Get and Reset separately, except that the caller
will assume ownership of data in this case.
```

<a id="sym-1295915"></a>

## UNetDriver::GetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2130 · prototype

```
const FNetAsyncLoadDelinquencyAnalytics & UNetDriver::GetAsyncLoadDelinquencyAnalytics() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340499)

Комментарий исходника

```
Returns the current delinquency analytics.
```

<a id="sym-1295916"></a>

## UNetDriver::ResetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2133 · prototype

```
void UNetDriver::ResetAsyncLoadDelinquencyAnalytics()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340500)

Комментарий исходника

```
Resets the current delinquency analytics.
```

<a id="sym-1295917"></a>

## UNetDriver::AllocateConnectionId

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2135 · function

```
uint32 UNetDriver::AllocateConnectionId()
```

Возвращает результат ConnectionIdHandler.Allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2135–2135

```
2135 Возвращает ConnectionIdHandler.Allocate()
```

<a id="sym-1295918"></a>

## UNetDriver::FreeConnectionId

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2136 · function

```
void UNetDriver::FreeConnectionId(uint32 Id)
```

Возвращает результат ConnectionIdHandler.Free с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2136–2136

```
2136 Возвращает ConnectionIdHandler.Free(Id)
```

<a id="sym-1295919"></a>

## UNetDriver::GetConnectionById

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2140 · prototype

```
UNetConnection * UNetDriver::GetConnectionById(uint32 ParentConnectionId) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340445)

Комментарий исходника

```
Returns the NetConnection associated with the ParentConnectionId. Slow.
```

<a id="sym-1295920"></a>

## UNetDriver::GetConnectionByHandle

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2143 · prototype

```
UNetConnection * UNetDriver::GetConnectionByHandle(UE::Net::FConnectionHandle ConnectionHandle) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340446)

Комментарий исходника

```
Returns the NetConnection associated with the ConnectionHandle. Slow as it iterates over all connections to find one with matching handle.
```

<a id="sym-1295921"></a>

## UNetDriver::GetNetTraceId

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2146 · function

```
uint32 UNetDriver::GetNetTraceId() const
```

AST · строки 2146–2146

```
2146 Возвращает NetTraceId
```

<a id="sym-1295922"></a>

## UNetDriver::CanCreateDestructionInfo

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2149 · prototype

```
bool UNetDriver::CanCreateDestructionInfo() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340357)

Комментарий исходника

```
Is the netdriver allowed to create destruction infos
```

<a id="sym-1295923"></a>

## UNetDriver::SendDestructionInfo

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2152 · prototype

```
int64 UNetDriver::SendDestructionInfo(UNetConnection * Connection,FActorDestructionInfo * DestructionInfo)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340400)

Комментарий исходника

```
Sends a message to a client to destroy an actor to the client.  The actor may already be destroyed locally.
```

<a id="sym-1295924"></a>

## UNetDriver::SendDestructionInfoForLevelUnloadIfDormant

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2158 · prototype

```
bool UNetDriver::SendDestructionInfoForLevelUnloadIfDormant(AActor * ThisActor,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340355)

Комментарий исходника

```
Creates and sends a destruction info with the LevelUnloaded reason, only if ThisActor is dormant or recently dormant on Connection.
Returns true if the destruction info was sent, false if the actor isn't replicated or dormant/recently dormant.
```

<a id="sym-1295925"></a>

## UNetDriver::CreateNetIDForObject

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2171 · prototype

```
UE::Net::FNetIDVariant UNetDriver::CreateNetIDForObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340511)

Комментарий исходника

```
Explicitly generates and assigns a new network ID (FNetRefHandle if using Iris, FNetworkGUID if using generic replication)
to Object and returns it. This can be used in combination with AssignNetIDToObject to associate actor instances
that are spawned manually for replication, as opposed to the default behavior of letting the engine spawn
the client's instance of a replicated actor automatically.
This function would typically be called on a server, and the caller is responsible for communicating
the returned ID to the remote/client side and calling AssignNetIDToObject to associate the ID with
the client instance of the object.
Only actors or Iris root objects are supported.
@see UNetDriver::AssignNetIDToObject
```

<a id="sym-1295926"></a>

## UNetDriver::AssignNetIDToObject

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2181 · prototype

```
void UNetDriver::AssignNetIDToObject(UE::Net::FNetIDVariant NetID,const UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340512)

Комментарий исходника

```
Explicitly assigns NetID to Object. Can be called on clients that have received a NetID generated on
the server by a call to CreateNetIDForObject. These functions can be used to associate actor instances
that are spawned manually for replication, as opposed to the default behavior of letting the engine spawn
the client's instance of a replicated actor automatically.
Only actors or Iris root objects are supported.
@see UNetDriver::CreateNetIDForObject
```

<a id="sym-1295927"></a>

## UNetDriver::SetIsInTick

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2185 · function

```
void UNetDriver::SetIsInTick(bool bIsInTick)
```

Выполняет присваивание bInTick из bIsInTick. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2185–2185

```
2185 Записывает в bInTick значение bIsInTick
```

<a id="sym-1295928"></a>

## UNetDriver::RegisterTickEvents

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2188 · prototype

```
void UNetDriver::RegisterTickEvents(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340311)

Комментарий исходника

```
Register all TickDispatch, TickFlush, PostTickFlush to tick in World
```

<a id="sym-1295929"></a>

## UNetDriver::UnregisterTickEvents

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2190 · prototype

```
void UNetDriver::UnregisterTickEvents(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340312)

Комментарий исходника

```
Unregister all TickDispatch, TickFlush, PostTickFlush to tick in World
```

<a id="sym-1295930"></a>

## UNetDriver::InternalTickDispatch

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2193 · prototype

```
void UNetDriver::InternalTickDispatch(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340313)

<a id="sym-1295931"></a>

## UNetDriver::InternalTickFlush

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2194 · prototype

```
void UNetDriver::InternalTickFlush(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340314)

<a id="sym-1295932"></a>

## UNetDriver::InternalCreateChannelByName

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2198 · prototype

```
UChannel * UNetDriver::InternalCreateChannelByName(const FName & ChName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340413)

Комментарий исходника

```
Subclasses may override this to customize channel creation. Called by GetOrCreateChannel if the pool is exhausted and a new channel must be allocated.
```

<a id="sym-1295933"></a>

## UNetDriver::UpdateNetworkStats

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2201 · prototype

```
void UNetDriver::UpdateNetworkStats()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340509)

Комментарий исходника

```
Update stats related to networking.
```

<a id="sym-1295934"></a>

## UNetDriver::ResetNetConnectionStats

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2205 · prototype

```
void UNetDriver::ResetNetConnectionStats()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340510)

Комментарий исходника

```
Reset all the per-frame net connection stats
```

<a id="sym-1295935"></a>

## UNetDriver::ServerReplicateActors_PrepConnections

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2213 · prototype

```
int32 UNetDriver::ServerReplicateActors_PrepConnections(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340388)

Комментарий исходника

```
Helper functions for ServerReplicateActors
```

<a id="sym-1295936"></a>

## UNetDriver::ServerReplicateActors_BuildConsiderList

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2214 · prototype

```
void UNetDriver::ServerReplicateActors_BuildConsiderList(TArray<FNetworkObjectInfo * > & OutConsiderList,const float ServerTickTime)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340389)

<a id="sym-1295937"></a>

## UNetDriver::ServerReplicateActors_PrioritizeActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2217 · prototype

```
int32 UNetDriver::ServerReplicateActors_PrioritizeActors(UNetConnection * Connection,const TArray<FNetViewer> & ConnectionViewers,const TArray<FNetworkObjectInfo * > & ConsiderList,const bool bCPUSaturated,FActorPriority * & OutPriorityList,FActorPriority ** & OutPriorityActors)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340394)

Комментарий исходника

```
Actor prioritization
```

<a id="sym-1295938"></a>

## UNetDriver::ServerReplicateActors_ProcessPrioritizedActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2220 · prototype

```
int32 UNetDriver::ServerReplicateActors_ProcessPrioritizedActors(UNetConnection * Connection,const TArray<FNetViewer> & ConnectionViewers,FActorPriority ** PriorityActors,const int32 FinalSortedCount,int32 & OutUpdated)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340395)

<a id="sym-1295939"></a>

## UNetDriver::ServerReplicateActors_ProcessPrioritizedActorsRange

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2223 · prototype

```
int32 UNetDriver::ServerReplicateActors_ProcessPrioritizedActorsRange(UNetConnection * Connection,const TArray<FNetViewer> & ConnectionViewers,FActorPriority ** PriorityActors,const TInterval<int32> & ActorsIndexRange,int32 & OutUpdated,bool bIgnoreSaturation=false)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340396)

Комментарий исходника

```
Actor relevancy processing within specified range
```

<a id="sym-1295940"></a>

## UNetDriver::ServerReplicateActors_MarkRelevantActors

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2226 · prototype

```
void UNetDriver::ServerReplicateActors_MarkRelevantActors(UNetConnection * Connection,const TArray<FNetViewer> & ConnectionViewers,int32 StartActorIndex,int32 EndActorIndex,FActorPriority ** PriorityActors)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340397)

Комментарий исходника

```
Relevant actors that could not be processed this frame are marked to be considered for next frame
```

<a id="sym-1295941"></a>

## UNetDriver::RemoveInvalidNetworkActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2250 · prototype

```
void UNetDriver::RemoveInvalidNetworkActor(const AActor * BadActor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340362)

Комментарий исходника

```
Version of RemoveNetworkActor where the actor pointer must be assumed to be inaccessible.
```

<a id="sym-1295942"></a>

## UNetDriver::OnLevelRemovedFromWorld

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2253 · prototype

```
void UNetDriver::OnLevelRemovedFromWorld(class ULevel * Level,class UWorld * World)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340472)

Комментарий исходника

```
Used to handle any NetDriver specific cleanup once a level has been removed from the world.
```

<a id="sym-1295943"></a>

## UNetDriver::OnLevelAddedToWorld

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2256 · prototype

```
void UNetDriver::OnLevelAddedToWorld(class ULevel * Level,class UWorld * World)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340471)

Комментарий исходника

```
Used to handle any NetDriver specific setup when a level has been added to the world.
```

<a id="sym-1295944"></a>

## UNetDriver::MaySendProperties

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2273 · function

```
const bool UNetDriver::MaySendProperties() const
```

AST · строки 2273–2276

```
2275 Возвращает bMaySendProperties
```

<a id="sym-1295945"></a>

## UNetDriver::GetOutTotalNotifiedPackets

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2281 · function

```
uint32 UNetDriver::GetOutTotalNotifiedPackets() const
```

AST · строки 2281–2281

```
2281 Возвращает OutTotalNotifiedPackets
```

<a id="sym-1295946"></a>

## UNetDriver::IncreaseOutTotalNotifiedPackets

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2286 · function

```
void UNetDriver::IncreaseOutTotalNotifiedPackets()
```

AST · строки 2286–2286

```
2286 Операция — ++OutTotalNotifiedPackets
```

<a id="sym-1295947"></a>

## UNetDriver::GetTotalOutOfOrderPackets

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2293 · function

```
int32 UNetDriver::GetTotalOutOfOrderPackets() const
```

AST · строки 2293–2296

```
2295 Возвращает TotalOutOfOrderPacketsLost + TotalOutOfOrderPacketsRecovered + TotalOutOfOrderPacketsDuplicate
```

<a id="sym-1295948"></a>

## UNetDriver::GetTotalOutOfOrderPacketsLost

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2303 · function

```
int32 UNetDriver::GetTotalOutOfOrderPacketsLost() const
```

AST · строки 2303–2306

```
2305 Возвращает TotalOutOfOrderPacketsLost
```

<a id="sym-1295949"></a>

## UNetDriver::IncreaseTotalOutOfOrderPacketsLost

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2313 · function

```
void UNetDriver::IncreaseTotalOutOfOrderPacketsLost(int32 Count=1)
```

AST · строки 2313–2316

```
2315 Обновляет TotalOutOfOrderPacketsLost операцией += с Count
```

<a id="sym-1295950"></a>

## UNetDriver::GetTotalOutOfOrderPacketsRecovered

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2323 · function

```
int32 UNetDriver::GetTotalOutOfOrderPacketsRecovered() const
```

AST · строки 2323–2326

```
2325 Возвращает TotalOutOfOrderPacketsRecovered
```

<a id="sym-1295951"></a>

## UNetDriver::IncreaseTotalOutOfOrderPacketsRecovered

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2333 · function

```
void UNetDriver::IncreaseTotalOutOfOrderPacketsRecovered(int32 Count=1)
```

AST · строки 2333–2336

```
2335 Обновляет TotalOutOfOrderPacketsRecovered операцией += с Count
```

<a id="sym-1295952"></a>

## UNetDriver::GetTotalOutOfOrderPacketsDuplicate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2343 · function

```
int32 UNetDriver::GetTotalOutOfOrderPacketsDuplicate() const
```

AST · строки 2343–2346

```
2345 Возвращает TotalOutOfOrderPacketsDuplicate
```

<a id="sym-1295953"></a>

## UNetDriver::IncreaseTotalOutOfOrderPacketsDuplicate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2353 · function

```
void UNetDriver::IncreaseTotalOutOfOrderPacketsDuplicate(int32 Count=1)
```

AST · строки 2353–2356

```
2355 Обновляет TotalOutOfOrderPacketsDuplicate операцией += с Count
```

<a id="sym-1295954"></a>

## UNetDriver::GetCachedGlobalNetTravelCount

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2358 · function

```
uint32 UNetDriver::GetCachedGlobalNetTravelCount() const
```

AST · строки 2358–2361

```
2360 Возвращает CachedGlobalNetTravelCount
```

<a id="sym-1295955"></a>

## UNetDriver::DidHitchLastFrame

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2363 · prototype

```
bool UNetDriver::DidHitchLastFrame() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340501)

<a id="sym-1295956"></a>

## UNetDriver::IsDormInitialStartupActor

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2365 · prototype

```
bool UNetDriver::IsDormInitialStartupActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340502)

<a id="sym-1295957"></a>

## UNetDriver::MoveMappedObjectToUnmapped

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2368 · prototype

```
void UNetDriver::MoveMappedObjectToUnmapped(const UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340505)

Комментарий исходника

```
Unmap all references to this object, so that if later we receive this object again, we can remap the original references
```

<a id="sym-1295958"></a>

## UNetDriver::HasReplayConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2371 · function

```
bool UNetDriver::HasReplayConnection() const
```

AST · строки 2371–2371

```
2371 Возвращает bHasReplayConnection
```

<a id="sym-1295959"></a>

## UNetDriver::DoesSupportEncryption

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2378 · function

```
bool UNetDriver::DoesSupportEncryption() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2378–2381

```
2380 Возвращает true
```

<a id="sym-1295960"></a>

## UNetDriver::IsEncryptionRequired

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2388 · prototype

```
bool UNetDriver::IsEncryptionRequired() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340506)

Комментарий исходника

```
Whether or not this NetDriver requires encryption. Does signify that encryption is enabled, but does not signify that it's setup properly.

@return		Whether or not encryption is presently required for connections.
```

<a id="sym-1295961"></a>

## UNetDriver::GetIncomingBunchFrameProcessingTimeLimit

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2391 · prototype

```
float UNetDriver::GetIncomingBunchFrameProcessingTimeLimit() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340507)

Комментарий исходника

```
Returns the value of cvar net.ClientIncomingBunchFrameTimeLimitMS on clients, or 0 otherwise. 0 = no limit.
```

<a id="sym-1295962"></a>

## UNetDriver::HasExceededIncomingBunchFrameProcessingTime

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2394 · prototype

```
bool UNetDriver::HasExceededIncomingBunchFrameProcessingTime() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340508)

Комментарий исходника

```
Returns true if the cvar net.ClientIncomingBunchFrameTimeLimitMS is set and the limit was exceeded
```

<a id="sym-1295963"></a>

## UNetDriver::AddBunchProcessingFrameTimeMS

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2397 · function

```
void UNetDriver::AddBunchProcessingFrameTimeMS(float Milliseconds)
```

AST · строки 2397–2397

```
2397 Обновляет IncomingBunchProcessingElapsedFrameTimeMS операцией += с Milliseconds
```

<a id="sym-1295964"></a>

## UNetDriver::AddQueuedBunchFailsafeChannel

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2400 · function

```
void UNetDriver::AddQueuedBunchFailsafeChannel()
```

AST · строки 2400–2400

```
2400 Операция — ++QueuedBunchFailsafeNumChannels
```

<a id="sym-1295965"></a>

## UNetDriver::SetReplicateTransactionally

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2403 · function

```
void UNetDriver::SetReplicateTransactionally(bool bInReplicateTransactionally)
```

Выполняет присваивание bReplicateTransactionally из bInReplicateTransactionally. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2403–2406

```
2405 Записывает в bReplicateTransactionally значение bInReplicateTransactionally
```

<a id="sym-1295966"></a>

## UNetDriver::ShouldReplicateTransactionally

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2410 · function

```
bool UNetDriver::ShouldReplicateTransactionally() const
```

AST · строки 2410–2413

```
2412 Возвращает bReplicateTransactionally
```

<a id="sym-1295967"></a>

## UNetDriver::ShouldReplicateTransactionally

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2416 · function

```
bool UNetDriver::ShouldReplicateTransactionally() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2416–2419

```
2418 Возвращает false
```

<a id="sym-1295968"></a>

## UNetDriver::SetDeferTransactionalSend

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2422 · function

```
void UNetDriver::SetDeferTransactionalSend(bool bInDeferTransactionalSend)
```

Выполняет присваивание bDeferTransactionalSend из bInDeferTransactionalSend. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2422–2425

```
2424 Записывает в bDeferTransactionalSend значение bInDeferTransactionalSend
```

<a id="sym-1295969"></a>

## UNetDriver::ShouldDeferTransactionalSend

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2427 · function

```
bool UNetDriver::ShouldDeferTransactionalSend() const
```

AST · строки 2427–2430

```
2429 Возвращает bDeferTransactionalSend
```

<a id="sym-1295970"></a>

## UNetDriver::IsUsingRemoteObjectReferences

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2433 · function

```
bool UNetDriver::IsUsingRemoteObjectReferences() const
```

AST · строки 2433–2433

```
2433 Возвращает bUseRemoteObjectRefs
```

<a id="sym-1295971"></a>

## UNetDriver::SetUsingRemoteObjectReferences

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2436 · function

```
void UNetDriver::SetUsingRemoteObjectReferences(bool bValue)
```

Выполняет присваивание bUseRemoteObjectRefs из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2436–2439

```
2438 Записывает в bUseRemoteObjectRefs значение bValue
```

<a id="sym-1295972"></a>

## UNetDriver::SetSupportForNoPawnConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2442 · function

```
void UNetDriver::SetSupportForNoPawnConnection(bool bInSupportNoPawnConnection)
```

Выполняет присваивание bSupportNoPawnConnection из bInSupportNoPawnConnection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2442–2445

```
2444 Записывает в bSupportNoPawnConnection значение bInSupportNoPawnConnection
```

<a id="sym-1295973"></a>

## UNetDriver::HasSupportForNoPawnConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2448 · prototype

```
bool UNetDriver::HasSupportForNoPawnConnection()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340261)

Комментарий исходника

```
Return true if the driver supports NMT_JoinNoPawn and NMT_JoinNoPawnSplit.
```

<a id="sym-1295974"></a>

## UNetDriver::FindConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2451 · prototype

```
TObjectPtr<UNetConnection> UNetDriver::FindConnection(struct FUniqueNetIdRepl & PlayerId)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340262)

Комментарий исходника

```
Enumerate all connections to find one that matches a particular player id.
```

<a id="sym-1295975"></a>

## UNetDriver::IsSendingImmediateAcks

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2457 · function

```
bool UNetDriver::IsSendingImmediateAcks() const
```

AST · строки 2457–2460

```
2459 Возвращает bSendImmediateAcks
```

<a id="sym-1295976"></a>

## UNetDriver::NotifyGameInstanceUpdated

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2468 · prototype

```
void UNetDriver::NotifyGameInstanceUpdated()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340260)

Комментарий исходника

```
Creates a trace event that updates the name and properties of the associated Game Instance
```

<a id="sym-1295977"></a>

## UNetDriver::GetCreateReplicationChangelistMgrFlags

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2476 · prototype

```
ECreateReplicationChangelistMgrFlags UNetDriver::GetCreateReplicationChangelistMgrFlags() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340504)

<a id="sym-1295978"></a>

## UNetDriver::PostGarbageCollect

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2479 · prototype

```
void UNetDriver::PostGarbageCollect()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340380)

<a id="sym-1295979"></a>

## UNetDriver::CreateDestructionInfo

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2481 · prototype

```
FActorDestructionInfo * UNetDriver::CreateDestructionInfo(AActor * ThisActor,FActorDestructionInfo * DestructionInfo)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340356)

<a id="sym-1295980"></a>

## UNetDriver::CreateReplicatedStaticActorDestructionInfo

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2483 · prototype

```
void UNetDriver::CreateReplicatedStaticActorDestructionInfo(ULevel * Level,const FReplicatedStaticActorDestructionInfo & Info)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340431)

<a id="sym-1295981"></a>

## UNetDriver::FlushActorDormancyInternal

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2485 · prototype

```
void UNetDriver::FlushActorDormancyInternal(AActor * Actor)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340376)

<a id="sym-1295982"></a>

## UNetDriver::LoadChannelDefinitions

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2487 · prototype

```
void UNetDriver::LoadChannelDefinitions()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340259)

<a id="sym-1295983"></a>

## UNetDriver::ReportSyncLoad

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2490 · prototype

```
void UNetDriver::ReportSyncLoad(const FNetSyncLoadReport & Report)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340401)

Комментарий исходника

```
Used with FNetDelegates::OnSyncLoadDetected to log sync loads
```

<a id="sym-1295984"></a>

## UNetDriver::UpdateCrashContext

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2498 · prototype

```
void UNetDriver::UpdateCrashContext(ECrashContextUpdate UpdateType=ECrashContextUpdate::Default)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340430)

<a id="sym-1295985"></a>

## UNetDriver::RemoveDestroyedGuidsByLevel

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2500 · prototype

```
void UNetDriver::RemoveDestroyedGuidsByLevel(const ULevel * Level,const TArray<FNetworkGUID> & RemovedGUIDs)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340470)

<a id="sym-1295986"></a>

## UNetDriver::ServerReplicateActors_ForConnection

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2503 · prototype

```
void UNetDriver::ServerReplicateActors_ForConnection(UE::Net::FServerReplicateActors_ForConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340398)

Комментарий исходника

```
Private helper for ServerReplicateActors
```

<a id="sym-1295987"></a>

## UNetDriver::InitIrisSettings

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2508 · prototype

```
void UNetDriver::InitIrisSettings(FName NewDriverName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1295988"></a>

## UNetDriver::SetReplicationSystem

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2509 · prototype

```
void UNetDriver::SetReplicationSystem(UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340452)

<a id="sym-1295989"></a>

## UNetDriver::CreateReplicationSystem

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2510 · prototype

```
void UNetDriver::CreateReplicationSystem(bool bInitAsClient)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340456)

<a id="sym-1295990"></a>

## UNetDriver::UpdateIrisReplicationViews

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2511 · prototype

```
void UNetDriver::UpdateIrisReplicationViews() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340457)

<a id="sym-1295991"></a>

## UNetDriver::SendClientMoveAdjustments

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2512 · prototype

```
void UNetDriver::SendClientMoveAdjustments()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340459)

<a id="sym-1295992"></a>

## UNetDriver::PostDispatchSendUpdate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2513 · prototype

```
void UNetDriver::PostDispatchSendUpdate()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340460)

<a id="sym-1295993"></a>

## UNetDriver::InternalIrisUpdateTransactional

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2514 · prototype

```
void UNetDriver::InternalIrisUpdateTransactional(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340281)

<a id="sym-1295994"></a>

## UNetDriver::InternalIrisUpdate

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2515 · prototype

```
void UNetDriver::InternalIrisUpdate(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340283)

<a id="sym-1295995"></a>

## UNetDriver::SendNetAnalytics

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2518 · prototype

```
void UNetDriver::SendNetAnalytics()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340317)

Комментарий исходника

```
Tell the registered NetAnalytics to send their analytics via the provider
```

<a id="sym-1295996"></a>

## UNetDriver::GetReplicationModelName

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2521 · prototype

```
FString UNetDriver::GetReplicationModelName() const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340297)

Комментарий исходника

```
Description of the replication model used by this Driver (RepGraph, Iris or Generic)
```

<a id="sym-1295997"></a>

## UNetDriver::InitNetTraceId

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2523 · prototype

```
void UNetDriver::InitNetTraceId()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340462)

<a id="sym-1295998"></a>

## UNetDriver::ForwardRemoteFunction

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2527 · prototype

```
void UNetDriver::ForwardRemoteFunction(UObject * RootObject,UObject * SubObject,UFunction * Function,void * Parms)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340490)

Комментарий исходника

```
Called from RPC processing code to forward RPC to other NetDrivers if ShouldForwardFunction returns true.
```

<a id="sym-1295999"></a>

## UNetDriver::EvaluateNoTimeouts

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2530 · prototype

```
void UNetDriver::EvaluateNoTimeouts()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340257)

Комментарий исходника

```
Determine the correct value for bNoTimeouts based on config/command line/PIE
```

<a id="sym-1296000"></a>

## UNetDriver::UpdateUnmappedObjects

Source/Runtime/Engine/Classes/Engine/NetDriver.h, строка 2534 · prototype

```
void UNetDriver::UpdateUnmappedObjects()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340284)

Комментарий исходника

```
Go over imported network guids and map them to the newly created object.
```

